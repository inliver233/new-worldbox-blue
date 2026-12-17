# I-01 探索报告：可编程生物行为 API、脚本化智能体与编程对抗游戏范式

> - 议题：I-01（天马行空实验室）| 阶段：exploration | 日期：2026-12-17
> - 范围：编程对抗/可编程智能体游戏的 API 设计、行为脚本 API 的技术设计（DSL/脚本语言/可视化/LLM、沙箱、确定性）、与《新世界盒》蓝图的结合点与性能风险、供 `debate.md` 使用的 A/B/C/D 备选方案。
> - 资料快照：`web_refs/idea-01/`（97 个文件，均 2026-12-17 抓取）；源码克隆：`repos/idea-01/warriorjs`（commit `db6c17c443a96284932706df3c86162cb54e1b7c`）、`repos/idea-01/microrts`（commit `72f2fd94039adf3323f4591947e98661a572f927`）、`repos/idea-01/halite3`（commit `e1050ee924292997b3a446b4be4c821848944fd8`，仅 `game_engine/` 稀疏检出，`.git` 已移除以控制体积在 30MB 内）。联网经代理 `http://127.0.0.1:7892`，只做只读抓取，未运行任何被调研项目。
> - 证据口径：蓝图锚点写 `文件:行号`；网页写 URL + 抓取日期 + 页面版本/仓库 commit；推断与归纳分别标 `[推断]`/`[归纳]`，项目自述标 `[自述]`，未核验处标 `[待验证]`。全文采用《新世界盒》统一术语（如逻辑刻 tick、意图 Intent、命令 Command、帧预算、回放、原型、规则 DSL、脚本绑定，见 `synthesis/TERMINOLOGY_GLOSSARY.md` T02/T13/T33/T36/T45/T124/T123）。

---

## 0. 结论速览（先给判断，后文给证据）

1. **可编程智能体游戏的共同骨架已经高度收敛**：受限/只读的当前状态视图 → 每个逻辑刻（或回合）由玩家代码产出"意图/命令" → 引擎在刻末统一按优先级裁决并提交（下一逻辑刻生效）→ 跨刻记忆靠显式 `Memory`/全局实例/序列化 → 每刻有硬预算（CPU 毫秒、燃料、操作数或 API 调用次数）并配超限中止/禁用 → 固定步长 + 确定性执行使回放/排行成立。Screeps、Robocode、Halite、microRTS、Lux AI 在骨架上高度一致，差别主要在"编程介质"（JS/Java/任意语言子进程/数组动作/节点图）与"隔离手段"（VM、子进程、JVM 安全策略、WASM）。
2. **"每刻 API = 查询（只读）+ 意图（声明式命令）"是反复被验证的正确形态**。Screeps 的 `Game` 对象每刻重建、命令在刻末累积并在下一 tick 开始时生效（`web_refs/idea-01/screeps-docs-game-loop.html`）；Robocode 用阻塞式动作与事件回调把"查询—动作"折叠进 Java 调用；Halite/Lux/microRTS 则把"返回动作"显式做成 JSON 文本、动作队列或 `PlayerAction` 对象。没有任何成熟案例允许脚本直接修改世界数组。
3. **隔离与预算是两件事，必须同时有**。Screeps 用 Node.js `vm.runInContext` + 独立 fork + 每玩家超时，超时无法优雅中止时直接杀掉整个 fork 并从零重建上下文（`screeps-docs-architecture.html`）；Node 官方明确 `node:vm` "不是安全机制"（`nodejs-vm.html`）。Robocode 以每回合 10,000 次 `getXXX()` 上限与"抛异常即禁用"约束机器人（`robocode-faq.html`）。Halite 把 bot 做成独立进程，每回合 2 秒超时、初始化 30 秒超时（`repos/idea-01/halite3/game_engine/config/NetworkingConfig.hpp:13`、`networking/common/Networking.cpp:92-93`）。WASM 以线性内存隔离 + 燃料计量 + 显式导入成为目前最干净的"能力边界"方案；Luau 的 `sandbox()` 与 Rhai 的 `set_max_operations` 是较轻量的替代。
4. **确定性不是"用了脚本语言就自动有"**，而是若干约束的合取：固定逻辑刻、无墙钟、无外部 I/O、受控 RNG（由种子+系统+实体+刻+盐派生）、确定的中止条件（燃料/操作数，而不是"跑了多少毫秒"）、确定的状态序列化与合并顺序、浮点的可复现处理（定点或 NaN 规范化）。Wasmtime 提供 `cranelift_nan_canonicalization` 用于"entirely deterministic WebAssembly computation"（`wasmtime-config.html`）；wasmi 声明"Simple, correct and deterministic execution"且可关闭浮点（`wasmi-README.md`、`wasmi-config.html`）。
5. **对《新世界盒》的定位判断**：蓝图 `05-生物与神话生物AI.md` 已经用 RON 关系表 + `when` 条件 + 效用评分 + 小 FSM + 神话生物状态转换表覆盖了生物行为的绝大部分，并明确"行为树不用、GOAP 不用"（`从零开始的全新worldbox文档大全（也是最初的草案）/05-生物与神话生物AI.md:196-206`）；`01-需求与约束.md:113` 仅把"Mod 脚本接口（Lua/RON 回调）"列为 MAY。因此 I-01 的合理形态是 **opt-in 的"行为脚本层"**：内核保持零依赖、默认不启用；脚本只对少量英雄/神话生物/派系领袖/竞技场单位生效；以只读 `WorldView` + 意图输出接入既有八阶段管线，而非替代效用 AI。
6. **Rust 生态选型（2026-12-17 版本）**：`wasmtime 51.0.1`（Cranelift JIT/AOT，燃料 + epoch 中断 + NaN 规范化，但体积与编译开销大）、`wasmi 2.0.6`（纯 Rust 解释器，确定性、可 `no_std`、燃料计量、两次第三方审计、可禁浮点）、`mlua 0.12.3`（Lua 5.1–5.5/LuaJIT/Luau；`sandbox()` 仅 Luau、`set_memory_limit`、`set_interrupt`/`set_hook`）、`rhai 1.27.0`（纯 Rust、无 C 依赖、AST/可选字节码、`set_max_operations` 等一整套上限、可禁用循环与关键字）。若只做"少量钩子"，Rhai 与 mlua+Luau 都够用，WASM 更适合作为面向第三方语言无关 bot 的长期 ABI。
7. **推荐路线**：**B（现在）→ C-lite（核心稳定后可选）→ D（作为独立"竞技场"模式后置）**。B = 把现有数据规则层做扎实并为脚本预留端口（trait/阶段/预算常量）；C-lite = 新增独立 crate `wb_script`（feature 默认关闭），先以 Rhai 或 Luau 单方案原型，只接 `on_spawn`/`think`/`on_event` 等少量钩子，严格预算与确定性；D = 若玩家需求被验证，再以 WASM ABI + `wb_headless arena` + 回放/ELO/幽灵异步对战做"无上帝编程对抗"平台，不阻塞主游戏。**不建议**直接跳到 D，也不建议让脚本进入默认 4ms 主循环。

---

## 1. 问题、边界与调研方法

I-01 设想（`synthesis/ideas/IDEAS_REGISTRY.md:5`）包含三层：① 为生物/聚落/国家提供脚本化行为接口；② 允许玩家/Mod 编写 AI；③ 进而做"算法对抗"式玩法（Screeps/Robocode/Gladiabots/WarriorJS/Halite 等）。本报告回答六个问题：

- Q1 成熟编程对抗/可编程智能体游戏的编程模型、每刻 API、预算、沙箱、确定性、错误处理、调试回放、匹配排行分别是怎样设计的？
- Q2 行为脚本 API 在"DSL vs 通用脚本语言 vs 可视化节点图 vs LLM 生成脚本"之间如何取舍？
- Q3 沙箱与确定性如何工程化（WASM 隔离、燃料计量、内存上限、无系统调用、固定步长、受控 RNG）？
- Q4 与《新世界盒》现有数据规则层/内核管线/确定性铁律如何结合？接口应长什么样？
- Q5 性能与复杂度代价多少（mlua/Luau vs wasmtime/wasmi vs Rhai；预算如何分配）？
- Q6 不做什么、A/B/C/D 方案怎么选、辩论前还有哪些必须验证的问题？

方法：先读蓝图草案 01/02/05/12/13 与既有 43 项摘要中与脚本/Mod/确定性相关的 15-ss14-docs、08-dwarfcorp、27-neighborly、14-space-station-14、12-mindustry、31-neomodloader、32-worldbox-mcp；再对 11 个外部对象做一手网页/源码调研（Screeps、Robocode/Tank Royale、Gladiabots、WarriorJS、Halite III、Lux AI S2、microRTS、Neural MMO 2.0、CodeCombat/Aether、CheckiO、Voyager），并核对 Rust 运行时文档与 crates.io 版本。抓取快照统一存于 `web_refs/idea-01/`，便于复核。

局限：① 未做任何运行时基准，"µs/实体"等均为 `[推断]` 或基于文档自述；② Gladiabots 闭源，仅依据官方 wiki 与商店页；③ Neural MMO 的官方文档停留在 2.0（仓库仍为 `NeuralMMO/environment`，`Metta-AI/metta` 在 2026-12-17 返回 404），与后续 Metta 版本可能有差异；④ Halite 仅稀疏检出 `game_engine/`；⑤ 部分页面为 JS 渲染（Lux specs-s2、WarriorJS 文档站），改以仓库文档与 README 为准。

---

## 2. 编程对抗 / 可编程智能体案例拆解

### 2.0 总表：九个主案例 + 两个补充

| 案例 | 编程模型 | 每逻辑刻/回合 API 形态 | 预算与限额 | 沙箱/隔离 | 确定性 | 错误处理 | 调试/回放 | 匹配/排行 |
|---|---|---|---|---|---|---|---|---|
| **Screeps: World/Arena** | JavaScript 原生（TypeScript 等社区包）；官方商店页自述其他语言经 **WebAssembly** 支持：C/C++、Rust、TypeScript、Go、C#、F#、Kotlin、Swift、D、Pascal、Zig（`screeps-arena.html`）；Arena 为 1v1 快速异步 PvP，World 为持久 MMO | 每 tick 执行 `main` 模块；`Game` 全局对象从零重建；对象方法返回错误码（如 `ERR_NOT_IN_RANGE`、`OK`）；命令刻末累积、下一 tick 生效 | CPU 毫秒：默认 20 ms/tick（未解锁），可升至 100+；bucket 上限 10,000，单 tick 最多透支 500；`Memory` JSON ≤ 2 MB；creep 最多 50 个部件、寿命 1500 tick | Node.js `vm.runInContext` + 独立 fork；每玩家超时；无法优雅中止则杀 fork 重建上下文 | 引擎驱动 tick；所有玩家脚本跑完后统一执行命令并按预定义优先级解冲突；脚本全局作用域每刻清空；读档/回放依赖命令日志 | 错误码机制；脚本超限被终止；异常由 VM 抛出 | 游戏内 console/控制台、`Memory`、历史回放 | World 持久 MMO 生态；Arena 分赛季、评分、异步 PvP |
| **Robocode / Tank Royale** | Java 事件驱动 API（经典）；Tank Royale 改为 WebSocket 协议，官方支持 Python/Java/.NET/TS 四种 Bot API | `run()` 主循环 + 回调 `onScannedRobot`/`onHitByBullet`/`onHitWall`…；阻塞式 `ahead/turnRight/fire` 与 `AdvancedRobot` 的 setter+`execute()` 两种风格；雷达/炮塔/车身可独立转动 | 每回合最多 10,000 次 `getXXX()` 调用，超限禁用；枪口冷却 `gunHeat=1+power/5`，0.1/回合；最大速度 8、加速度 1/减速 2；单回合转角 车身 10°/炮 20°/雷达 45° | JVM 内运行（经典版自带 Robocode 安全层，1.10.1 为适配 Java 24 移除 SecurityManager 而重构）；[推断] 非强敌意沙箱 | 回合制确定性模拟；固定物理公式 | 抛异常禁用机器人；10,000 次调用禁用 | 回放录制；Battle Runner API 无头批量对局；Tank Royale Viewer 分析录像 | Rumble 天梯（Tank Royale）；经典版排行榜/上传 |
| **Gladiabots** | 可视化节点图 AI（根/动作/条件/连接器/子 AI 节点） | 每 tick 只执行一个动作；从根节点逆时针深度优先检查，命中首个有效动作即停；求值瞬时、不耗 tick；条件/动作共用"目标类型→过滤→选择器→判定"四步 | 无代码级算力预算（节点图天然有界）；队伍与地图规则限制 | 无代码执行，天然安全 | 节点求值与遍历顺序（逆时针 DFS）确定 | 无效动作/条件即视为 false；无有效动作则待机 | 调试窗口、子 AI 调试、AI 命名分组规范 | 幽灵（ghost）异步对战：每次多人对局部署你的队伍为幽灵；Elo 起始 3000 分（三模式各 1000），K 随分段 50→20；匹配近 200 幽灵 ±100 分 |
| **WarriorJS** | JavaScript/TypeScript；`Player` 类实现 `playTurn(warrior)` | 每回合一次 `playTurn`；"感知"能力可调用任意次（`feel` 等），"动作"能力每回合仅一个（`walk`/`attack`…）；能力随关卡解锁 | 单次加载/执行 `vm` 超时 3000 ms；每回合一个动作天然限流 | Node `vm.createContext` + `vm.runInContext(..., {timeout: 3000})`，清空 `Error.stackTraceLimit` | 回合制；`Player` 实例跨回合保留（可存状态） | 编译/语法/运行错误转为 `InvalidPlayerCode` 并提示行号 | 关卡阶梯、总分与奖励回合；CLI 重跑 | 无天梯；社区塔（tower）与关卡分享 |
| **Halite III** | 任意语言：每个 bot 是独立子进程，按行文本协议交互（starter kits 多语言） | 引擎每回合向 bot 发：回合号、各玩家实体与 dropoff、变化格；bot 回一行命令（`m`/`g`/`c` 三种） | 每回合 2000 ms 超时、初始化 30 s 超时；地图默认 48×48，最多 16 玩家；`MAX_TURNS` 400–500（随地图尺寸插值）；能量上限 1000、新实体成本 1000、初始 5000 | 独立进程 + stdin/stdout 管道；语言无关；无共享内存 | 回合制、引擎内 `std::mt19937` 仅用于平局裁决；bot 侧算力不定但按超时截断 | 超时/协议错误记入 `PlayerLog` 并 `handle_player_error` | 引擎产出 replay 对象供可视化；bot 可写 stderr 日志 | 在线天梯、赛季（Two Sigma 主办）；本地 CLI 可跑对局 |
| **Lux AI Season 2** | 任意语言 starter kit（Python/C++/JS/Java/Go/RL），每步返回动作字典；也可接 RL/Jax | `early_setup`（竞价+放工厂）+ `act(step, obs, remainingOverageTime)`；obs 为 JSON（units/factories/board/teams/`real_env_steps`/`global_id`）；每单位动作队列（move/dig/transfer/pickup/self_destruct/recharge），队列有长度上限、可指定重复次数 | 每回合约 2 s，超出消耗 `remainingOverageTime` 池；默认 1000 步；64×64 棋盘；刷新动作队列耗电（Light 1、Heavy 10） | 官方比赛服务器运行提交的 tar.gz；本地 `luxai-s2` 子进程运行 | 固定种子步进；`luxai-s2` 可导出 replay（json/html） | 动作不合法/电力不足时不执行且不计数；日志写 stderr 被记录 | replay 可视化、本地批量锦标赛（`luxai_runner`） | Kaggle 竞赛：提交先与自身跑一局冒烟，再入匹配池；NeurIPS 2023 Competition Track |
| **microRTS** | Java `AI` 抽象类：拉取式 `getAction(player, gs) -> PlayerAction`；也有 MCTS/HTN 等实现 | 每帧同时向双方 AI 要 `PlayerAction`（每单位一个 `UnitAction`，含类型/方向/时长），`issueSafe` 后 `gs.cycle()`；动作可持续多帧（durative） | `AIWithComputationBudget` 提供 `TIME_BUDGET=100 ms` 与 `ITERATIONS_BUDGET=100`（-1 为不限）；默认 `maxCycles=5000` | 进程内 Java 调用；不做强沙箱（研究用途） | 默认确定性、实时、同时行动；可选部分可观测包装与非确定性设置 | `issueSafe` 过滤冲突动作；异常由对局框架报告 | 自带 GUI/无头；trace 记录；年度 IEEE CoG 竞赛 | microRTS 年度竞赛；项目 2025-08 已宣布弃更 |
| **Neural MMO 2.0** | Python PettingZoo 接口；`nmmo.Agent.__call__(obs)` 供脚本化智能体；也支持 RL | `env.step(actions)`，`actions = {agent_id: {action_name: {...}}}`；动作/观测为结构化离散空间；持久世界 | 默认 1024×1024、最多 2048 agents + 1024 NPC（v1.5）；小图约 1000 步、大图 5000+ 步；无逐 tick 代码超时机制（调用方控制） | 进程内 Python，靠调用方隔离；[推断] 不适合直接承载不可信第三方代码 | 种子化环境；OpenSkill 评估 | 非法动作按环境规则忽略/报错（以框架为准） | 任务系统、日志、overlay 可视化、OpenSkill 评分 | NeurIPS 2023 竞赛、OpenSkill 评估、任务泛化 |
| **CodeCombat / Aether** | 浏览器内 JS/Python（Aether 为 JS 解释器，支持 lint/转换/插桩/时间旅行调试） | 关卡内每帧/每步驱动英雄 API；玩家写循环与条件；执行由 Aether 解释 | 依赖关卡步数与课程限制；[待验证] 具体指令上限 | Aether 解释器 + 沙箱/插桩（README 自述 "sandboxing, instrumentation, time-travel debugging"） | 关卡内步进模拟 | lint/运行错误可视化提示 | 单步、时间旅行调试、关卡 530+；AI League 电竞 | AI League 电竞；CodeCombat Worlds（Roblox Lua） |
| **CheckiO** | Python/TypeScript 解题与"游戏化任务"（含 Empire of Code 策略编程） | 提交函数/代码，对隐藏测试用例运行 | 平台判题时限（[待验证]） | 服务端判题隔离（[待验证]） | 判题式确定性 | 测试用例失败反馈 | 可分析平台其他成员的解法（平台自述） | 任务排行/社区 |

### 2.1 Screeps：最完整的"持久化脚本 MMO"样本

**编程模型**：玩家用 JavaScript 写 `main` 模块，每逻辑刻执行一次；官方商店页同时自述"其他语言经 WebAssembly 支持：C/C++、Rust、TypeScript、Go、C#、F#、Kotlin、Swift、D、Pascal、Zig"，可在游戏内编辑器或外部 IDE 编辑（`screeps-arena.html`）；`Game` 是"每刻从零创建并用数据填充"的全局对象，"对 Game 属性的任何手动修改都不会影响游戏状态"，改变世界只能通过对象方法（`screeps-docs-global-objects.html`）。抓取的 API 页面含 666 个带 `id="…"` 的条目，覆盖 `Creep`（`move`/`moveTo`/`harvest`/`attack`/`say`/`transfer`/`build`…）、`StructureSpawn.spawnCreep(body, name, [opts])`、`StructureTower.attack(target)`、`Room.find(type, [opts])`、`Game.getObjectById(id)`、`Game.cpu` 等（`web_refs/idea-01/screeps-docs-api.html`）。

**每 tick 形态（查询 + 意图）**：`docs/game-loop.html` 把 tick 分为三段——开头是固定局面；中段执行所有玩家的 `main`；结尾累积命令并在下一 tick 开头"瞬时且彼此独立"地应用，冲突按预定义优先级解决。同一 tick 内先 `creep.move()` 再 `creep.attack()`，攻击仍按旧坐标结算；`move` 的位置要到下一 tick 才变。`simultaneous-actions.html` 进一步规定同一管线的动作只有"最右边"的会执行（如 `build` 压过 `harvest`），同一方法以最后一次调用为准；`moveTo` 与 `rangedMassAttack`/`heal` 等不同管线可同时成功。这套"意图排队 + 刻末统一裁决"与蓝图《12》的"并行阶段只产 Intent、串行阶段唯一写入"同构，是 I-01 最值得直接借鉴的规则语义。

**预算与限额**：CPU 以毫秒计，账号未解锁时为固定 20 ms/tick，解锁后随 GCL 提升（如 100、150）；未用完的 CPU 进入 bucket，上限 10,000，单 tick 最多额外透支 500；`Game.cpu.tickLimit` 永不低于账号 limit（`screeps-docs-cpu-limit.html`）。`Memory` 是可 JSON 化的全局对象，上限 2 MB，"每次首次访问用 `JSON.parse` 解析，CPU 计入脚本开销"，可换 `RawMemory` 自行序列化；官方明确不要存活对象，应存 `id` 再用 `Game.getObjectById` 取回（`screeps-docs-global-objects.html`）。creep 由最多 50 个部件构成、寿命 1500 tick；移动有疲劳（道路 1、平地 2、沼泽 10 每部件，每个 MOVE 抵 2）（`screeps-docs-creeps.html`）。

**沙箱与隔离**：服务端架构页说明脚本阶段用 Node.js `vm` 库，每个 node 实例启动独立 fork，fork 内创建用户上下文并 `vm.runInContext`；上下文被保留以复用全局对象与 `require` 缓存；`runInContext` 带每玩家执行超时，但"对某些负载类型无法优雅结束，此时终止整个 fork 而不是 vm，所有玩家上下文消失并从零重建"（`screeps-docs-architecture.html`）。这给出一条重要工程经验：**进程内解释器的软超时不可靠，必须有"硬崩溃/重建"兜底**；但 fork-per-player 的代价是延迟（每个 tick 结束取决于所有玩家脚本），因此不适用于《新世界盒》"2000 具名个体同刻"的场景。

**确定性、错误与调试**：tick 只有在所有玩家 `main` 全部执行后才推进；全局作用域每 tick 清空，跨刻状态只能进 `Memory`；命令执行冲突有优先级规则，互相攻击可同归于尽。错误以返回值错误码（`OK=0`、`ERR_NOT_OWNER=-1`、`ERR_NO_PATH=-2`、`ERR_NOT_IN_RANGE=-9` 等）为主，CPU 超限则终止脚本。客户端提供控制台与 `Memory` 查看、以及基于命令日志的回放。Arena 把同一语言模型压缩到 1v1、分赛季、评分、异步 PvP、快节奏对局（`screeps-arena.html`）。

**对《新世界盒》的启示**：① 借鉴"Game 视图每刻重建 + 命令刻末裁决 + 下一 tick 生效"；② 借鉴 CPU 毫秒预算与 bucket 的"可攒可透支"思想，但我们的中止必须由确定性指令预算（燃料/操作数）触发，bucket 只做体验层；③ 不照搬 fork-per-player 与 2 MB `Memory` JSON 全量序列化；④ `Memory` 只存 ID 不存活对象的规则，正好对应本项目"实体引用（EntityRef）序列化为稳定 ID"（术语表 T31）。

### 2.2 Robocode / Tank Royale：事件驱动与"物理即 API"

**编程模型**：Java 机器人继承 `Robot`/`AdvancedRobot`，实现 `run()` 并在事件回调（`onScannedRobot(ScannedRobotEvent)`、`onHitByBullet`、`onHitWall`、`onBulletHit`、`onRoundEnded`、`onBattleEnded` 等）中反应（`robocode-api-robot.html`）。API 分两种风格：`Robot` 的 `ahead(double)`、`turnRight(double)`、`fire(double)`、`scan()` 是**阻塞调用**——"立即执行且直到动作完成（剩余转角为 0）才返回"，一个命令可跨多个回合；`AdvancedRobot` 用 `setAhead/setTurnGunLeft/setFire` 等 setter 加显式 `execute()` 在同回合提交多个意图（`robocode-faq.html`）。这正是"意图分层 + 单刻提交"在单语言里的另一种表达。

**雷达/炮塔/车身独立转动**：`setAdjustGunForRobotTurn(true)` 让炮塔抵消车身转动、`setAdjustRadarForGunTurn`/`setAdjustRadarForRobotTurn` 让雷达相对炮或车身独立；`getTime()` 返回当前回合号（每 round 重置）。雷达扫描"只要机器人移动、转车身、转炮或转雷达就自动触发"，扫描弧最大 45°、扫描长度固定 1200 单位（`robocode-book-radar-basics.txt`）。这套"身体—炮—雷达三层独立自由度"对《新世界盒》的启示不是物理，而是**同一实体可有多个独立可编程子通道**（移动/朝向/感知），脚本钩子不必大而全。

**物理参数（可摘录为脚本 API 的数值约定）**：`robocode-book-quick-reference.txt` 给出：最大速度 8 单位/回合；加速度 1、减速度 2；转率 `turnRate = 10 − 0.75×|v|`（静止 10°/回合，满速 4°/回合）；车身/炮（相对车身）/雷达（相对炮）每回合最多 10°/20°/45°，合成最大 30°/75°；子弹速度 `20 − 3×power`（power 0.1→19.7，3.0→11.0）；伤害 `4×power`（power≤1）或 `4×power + 2×(power−1)`（>1）；`gunHeat = 1 + power/5`，冷却 0.1/回合（power 0.1 约 11 回合，3.0 约 16 回合）。这些是"脚本可见的规则常量"，而不是脚本自己去算的内部状态，正符合"数据规则层提供规则、脚本只做决策"的分工。

**预算与错误**：RoboWiki FAQ 记载，每回合调用 `getXXX()`（如 `getVelocity()`）超过 10,000 次会被禁用（"Too many calls to getXX methods"），抛异常也会使机器人被禁用；建议把状态缓存到局部变量或 `StatusEvent` 的 `RobotStatus`。2005 年前后很多人把这当作"物理反作弊"，本质上是一个**每回合 API 调用配额**——与我们要给脚本设的"host 调用次数上限"一致。

**沙箱、Tank Royale 与赛事**：经典 Robocode 依赖 Java 安全层（1.10.1 为支持 Java 24、在 SecurityManager 退役后做了重构），机器人以可信代码为前提（`robocode-readme.html`）。Robocode Tank Royale 是协议化的下一代：bot 通过 WebSocket 与服务器通信，官方提供 Python、Java/.NET、TypeScript 四种 Bot API，其他语言按 schema 自行实现；提供无头 `Battle Runner API` 做自动化测试/基准/锦标赛；社区天梯为 Rumble（`robocode-tank-royale-readme.html`）。这提示了一条"外置 bot 进程通过协议接入"的路线，但它与《新世界盒》的单进程确定性内核并不兼容（除非只用于独立的 offline 竞技场）。

### 2.3 Gladiabots：可视化节点图与"幽灵异步 PvP"

**编程模型**：玩家用节点图构造机器人小队的 AI：根节点（唯一）、动作节点（矩形）、条件节点（椭圆）、连接器节点（菱形）、子 AI 节点；节点从底部逆时针连接。每个 tick 机器人只执行一个动作；求值为逆时针深度优先搜索，找到第一个有效动作立即停止，没有则待机；"节点的求值是瞬时的，不消耗当前 tick 的时间"（`gladiabots-wiki-BotProgramming_Basics.html`）。条件与动作共用四步：取目标类型全部实体 → 按目标过滤器剔除（对一个不剩时条件为假，除计数条件外）→ 按目标选择器（`any`/`all`/最强/最弱/比例等）选最佳 → 条件判定或动作执行（`gladiabots-wiki-Conditions_and_actions.html`）。子 AI 可嵌套复用，且"拆成子 AI 还能提升查看与编辑性能"。

**匹配与排行**：每次多人对局都会把你部署的队伍变成"幽灵"（ghost），由匹配系统代表你出战；对局结果按 Elo 同时结算给幽灵与玩家，幽灵"出战越多评分越准"。匹配时取最近 200 个幽灵（每玩家只保留最新）、分数在你 ±100 内、幽灵分数不低于其初始分 −50（低于即禁用）、且过滤最近 30 分钟已交手玩家；不足则放宽到 ±200/±300/±400。联赛分起始 3000（三种模式各 1000），K 因子从 ≤1000 分的 50 递减到 >2000 分的 20（`gladiabots-wiki-Matchmaking_rules.html`、`gladiabots-wiki-Leagues_and_league_score.html`）。

**对《新世界盒》的启示**：① 可视化节点图对非程序员玩家最友好，且天然无代码安全风险，可直接编译为 RON 规则或执行期树；② 若未来做"AI 竞技场"，Gladiabots 的**幽灵异步对战 + Elo** 非常适合单机/弱联网沙盒（玩家不必同时在线，种子+脚本包即可离线评测）；③ 每个 tick 仅一个动作、求值瞬时，与蓝图"每个 IntentKind 对应一个小 FSM"（《05》§3.5）兼容；但节点图编辑器本身是一笔不小的 UI 投入，前期不如数据规则划算。

### 2.4 WarriorJS：教学向、最小 API 面

**编程模型**：玩家在 `Player.js` 中写 `class Player { playTurn(warrior) { ... } }`；每回合按单位顺序行动（以 warrior 开始）。两种能力：动作（`attack`/`walk`/`rest` 等）——**每回合只能一个**；感知（`feel` 及其返回 `space` 的 `isEmpty`/`isStairs`/`isWall`/`getUnit` 等）——**每回合可调用任意次**。能力随关卡解锁，关卡不能中途改代码（`repos/idea-01/warriorjs/docs/player/gameplay.md`、`abilities.md`、`space-api.md`）。计分：击败敌人加其最大生命、救俘虏加分、奖励回合内通关加剩余回合、全清加 20%；杀俘虏扣分（`scoring.md`）。

**沙箱实现（源码级）**：`libs/core/src/loadPlayer.ts` 用 `vm.createContext({module:{exports:{}}, exports:{}})`，先 `vm.runInContext('Error.stackTraceLimit = 0;', sandbox)`，再以 `timeout: 3000` 执行转译后的代码并 `new Player()`，`playTurn(turn)` 被包装为只在出错时转为 `InvalidPlayerCode`。也就是说：**执行与对象构造有 3 秒超时，但每回合 `playTurn` 调用本身没有单独超时**，一个死循环的 `playTurn` 不会触发这个 3 秒限制——这是"教学玩具"与"线上对抗"的差别，也是我们做脚本层时必须补的洞：超时必须包住每次钩子调用。

**对《新世界盒》的启示**：① "动作 + 无限感知"的分离很干净：感知只读、动作受限——对应我们的 `WorldView` 查询与 `Intent` 输出；② 用 `Player` 实例跨回合自然保留状态，比强制每刻 JSON 序列化 `Memory` 更轻；③ 关卡/谜题式的教学递进可以用于《新世界盒》脚本层的"入门教程"（例如"教你的英雄在狼群来袭时避险"）。

### 2.5 Halite III：多语言子进程 + 行协议 + 超时契约

**引擎常量（源码）**：`repos/idea-01/halite3/game_engine/config/Constants.hpp:19-52`：最多 16 玩家；默认地图 48×48；实体最大能量 1000；新实体成本 1000；初始能量 5000；dropoff 成本 4000；移动消耗为源格能量/10；采集比例 1/4；`MIN_TURNS=400`、`MAX_TURNS=500`（按地图尺寸在阈值 32–64 间插值，`core/HaliteImpl.cpp:20-22`）；`STRICT_ERRORS` 可开严格错误模式；平局用 `std::mt19937 rng`（`game_engine/core/Halite.hpp`）。

**协议与预算**：`networking/common/Networking.cpp:70-166` 显示：初始化时把常量 JSON、玩家数/自身 ID、各玩家工厂位置、整张地图写给 bot，并以 30 s 超时读回一行名字（截断到 30 字符）；每回合把回合号、所有玩家的实体与 dropoff、变化过的格子写给 bot，再按配置的 2000 ms 超时读回命令文本；命令字符只有三种：`Move='m'`、`Spawn='g'`、`Construct='c'`（`core/command/Command.hpp:19-23`）。读失败/超时统一走 `handle_player_error` 并把原始输入记入 `PlayerLog`。超时是**墙钟**，这对天梯是合理的（真人写 bot），但意味着 Halite 对局并非严格可重放——这正是《新世界盒》主世界不能照搬的地方。

**对《新世界盒》的启示**：① "语言无关 = 子进程 + 行协议"最省事、生态最好（任何语言都能参赛），代价是每回合 IPC、进程管理、墙钟超时、不可确定性回放；② 适合独立"竞技场"模式的 **非确定性/娱乐分支**，不适合作为主世界生物行为的执行模型；③ 其"把规则常量随初始化一次性发送、每回合只发状态"的设计，可迁移为脚本 manifest 中的 `rules_version` 与 per-tick 只传 `WorldView` 增量。

### 2.6 Lux AI Season 2：动作队列与"超时透支池"

**编程模型**：每个 agent 是带 `main.py` 的文件夹，写 `agent.py` 的 `early_setup(step, obs, remainingOverageTime)` 与 `act(step, obs, remainingOverageTime)`；`obs` 是结构化 JSON：`units[player][unit]`（team_id、power、unit_type、pos、cargo、action_queue）、`factories`、`board`（64×64 的 rubble/ice/ore/lichen/lichen_strains/valid_spawns_mask）、`teams`、`real_env_steps`、`global_id`。默认每局 1000 步。工厂动作 3 种（`build_light`、`build_heavy`、`water`），机器人动作 5 类（move/dig/transfer/pickup/self_destruct/recharge）。**动作是队列**：每单位提交不超过 `UNIT_ACTION_QUEUE_SIZE` 的动作数组，每回合执行队首并重复 `n` 次（仅成功执行才计数），`repeat>0` 时回收队尾并重置 `n`；更新队列本身耗电（Light 1、Heavy 10）（`web_refs/idea-01/lux-s2-kits-readme.md`）。`kits/python/main.py` 与 `luxai-s2` CLI 负责把本地 JSON 观测喂给 agent、收集动作、跑对局与导出 replay。

**预算**：每回合约 2 s，超出消耗 `remainingOverageTime` 池（官方比赛服务器另有时限策略，[待验证] 具体数值）。Kaggle 提交流程要求 `main.py` 在 tar.gz 顶层，提交后先与自己跑一局冒烟再进入匹配池（`lux-s2-kits_python_README.md`）。

**对《新世界盒》的启示**：① "动作队列 + 重复次数"把高频重复行为（巡逻、采矿、往返）从每刻脚本调用降为"一次提交、多刻执行"，大幅降低脚本调用频率与燃料消耗——比每刻调用 `think` 更适合策略型脚本，尤其适合"英雄/派系 AI"；② "更新队列要付电费"是把"决策成本"内化到游戏经济的巧妙设计，可作为脚本预算的游戏化表达（[推断] 可迁移为"神力/行政成本"）；③ `remainingOverageTime` 的"软超时 + 池"体验友好，但若用于确定性主世界，应以燃料计量为准。

### 2.7 microRTS：研究型"拉取式 AI + 预算接口"

**编程模型**：`src/ai/core/AI.java` 定义 `getAction(int player, GameState gs) -> PlayerAction`、`reset()`、`clone()`、`getParameters()`，以及 `preGameAnalysis`、`gameOver` 钩子；`PlayerAction` 是每单位一个 `UnitAction` 的集合。`src/rts/UnitAction.java:29-59` 定义 6 种动作类型（NONE/MOVE/HARVEST/RETURN/PRODUCE/ATTACK_LOCATION）、方向与 `duration`（持续帧数），并带 `resourceUsage(unit, pgs)`（如生产单位的资源消耗）。`src/rts/Game.java:126-140` 的主循环：双方 `getAction` → `gs.issueSafe(pa1)`/`issueSafe(pa2)` → `gs.cycle()`。`GameSettings.java:46` 默认 `maxCycles=5000`。

**预算接口**：`src/ai/core/AIWithComputationBudget.java:16-31`：`TIME_BUDGET = 100` 毫秒、`ITERATIONS_BUDGET = 100` 次内部迭代（如 MCTS rollout 次数），`-1` 表示不限；子类自报进度。它把"时间预算"和"迭代预算"并列，鼓励作者用**可数迭代**替代墙钟——这正是把不确定的时间预算换成确定性工作预算的雏形（[归纳]）。

**确定性与可见性**：README 自述"默认确定性且实时（玩家可同时下命令，动作有时长）"，并提供完全可观测/部分可观测、确定/非确定配置；`PartiallyObservableGameState` 包装对手方 `GameState` 只暴露己方可见信息，是"同一 API、不同视野"的范本。项目于 2025-08-11 因社区使用不足弃更（`microrts-readme.md`）。

**对《新世界盒》的启示**：`AIWithComputationBudget` 的"双预算"接口值得直接抄到脚本宿主（燃料 + `max_host_calls`）；`PartiallyObservableGameState` 对应我们的"`WorldView` 必须按感知过滤，而非全知"（《05》H2）；`issueSafe` 的冲突过滤对应我们的裁决阶段。

### 2.8 Neural MMO 2.0：持久多智能体研究环境

**API**：`nmmo.Env(config, seed)` 遵循 PettingZoo：`reset`、`step(actions)`、`action_space(agent)`、`observation_space(agent)`、`state()`（集中训练/分散执行用）；`actions` 形态为 `{agent_id: {action_name: {...}}}`；每个动作由离散参数组成（固定 k 选一与从观测空间选目标）。官方提供 `nmmo.Agent` 基类，`__call__(obs)` "由脚本化智能体用于计算动作，在子类中重写"（`neuralmmo-docs-api.txt`）。默认配置 v1.5：1024×1024 地图、最多 2048 agents + 1024 NPC，适合 8192+ 步；`SmallMaps` 推荐约 1000 步。世界含 8 种职业、资源采集、制造、全局市场、NPC、三类战斗（近战/远程/魔法）、任务系统与 OpenSkill 评估（`neuralmmo-docs-landing.html`）。

**对《新世界盒》的启示**：① "动作名 + 参数字典"的结构化动作（而非任意函数调用）能让脚本输出易于校验、可回放、可被 RL 使用；② `state()` 全局视图与每 agent 观测分离，对应我们的"观察器/上帝视图 vs 个体 `WorldView`"；③ 脚本化智能体与 RL 策略共用同一动作空间，未来若做 I-02（极小决策模型），可让"规则/脚本/小模型"三类提供者输出同一 `Intent`。

### 2.9 CodeCombat（Aether）与 CheckiO：教育/判题范式

**CodeCombat**：官网自述 530 个关卡，并已扩展到 AI League 电竞、CodeCombat Worlds（Roblox 上用 Lua 编程）与 AI HackStack（`web_refs/idea-01/codecombat-home.html`）；仓库 README 说明其为开源学习编程的多人编程游戏（代码 MIT、素材 CC-BY，但线上关卡不开源），并提供合作方 API（`codecombat-readme.md`）。其执行核心 **Aether** 的 README 自述：把用户代码经 JSHint/Esprima/escodegen 等做 transpilation，提供 linting、transformation、**sandboxing、instrumentation、time-travel debugging**、风格分析与自动补全，并"包含一个解释器以获得更好的正确性与性能"（`codecombat-aether-readme.md`）。对 I-01 的意义：**调试体验（单步、时间旅行、可视化变量）是脚本玩法留存率的关键**，且"解释执行 + 插桩"让超时/指令计数天然可控；Aether 的实现细节未逐行核对，标 `[待验证]`。

**CheckiO**：首页自述为 Python/TypeScript 编程游戏平台，玩家通过"任务/岛屿"练习并可"分析其他成员的解法"；同时提到其策略编程游戏 Empire of Code，以及被 100+ 学校使用（`checkio-home.html`）。对 I-01 的意义：**"通过后公开解法"的社区学习闭环**与**判题式确定性反馈**是 UGC 生态的低成本增长点，适合镜像到《新世界盒》的"脚本竞赛/解法分享"。

### 2.10 两个补充参照：LLM 生成脚本（Voyager）与单步计费 VM（Mindustry 逻辑块）

**Voyager（arXiv:2305.16291v2）**：GPT-4 驱动的 Minecraft 具身智能体，三大组件是自动课程、**可执行代码技能库**（"ever-growing skill library of executable code"）以及结合环境反馈、执行错误与自验证的迭代提示；技能"时序扩展、可解释、可组合"，可迁移到新世界解决新任务（`voyager-arxiv.html`）。它说明 LLM 可以**写脚本**而不是每步直接决策：LLM 离线产出可执行代码、经环境报错迭代、入库存档复用——这恰好规避了"LLM 每 tick 调用破坏确定性与预算"的问题。对《新世界盒》的启发：若未来接 LLM，只应让其生成/修补脚本或 DSL 规则（离线、可审查），再由沙箱执行。

**Mindustry 逻辑块（沿用既有报告 `reports/12-mindustry/SUMMARY.md`）**：游戏内玩家可编程逻辑块由单步 VM `LExecutor` 在服务端更新循环执行，按块计费：`ipt=1`、`maxInstructionScale=5`（`core/src/mindustry/world/blocks/logic/LogicBlock.java:45-48, 556-571`），指令文本互转由注解生成。这是"脚本嵌入实时模拟但以**每 tick 指令数**计费"的现成证据，说明在 60Hz/20Hz 实时循环里跑脚本的前提是：脚本规模小、指令可数、每 tick 有上限。

### 2.11 横向归纳：可编程智能体 API 的 12 条规律

1. **视图每刻重建，命令下一拍生效**（Screeps/Lux/Halite/microRTS 皆然）；不允许脚本直接写世界。
2. **意图是声明式数据**（动作名+参数/错误码/对象集合），由引擎做合法性、可达性、资源、冲突裁决；脚本只提"想做什么"。
3. **预算必须硬且可观测**：CPU ms（Screeps）、API 调用数（Robocode 10,000）、动作数（WarriorJS 每回合 1 个）、时间+迭代（microRTS）、墙钟超时（Halite 2 s、Lux 2 s+池）、指令/块（Mindustry）。
4. **硬中止兜底**：超时无法优雅停止就杀进程/禁用机器人；脚本错误不能拖垮宿主。
5. **跨刻状态要显式**：Screeps `Memory`（JSON、≤2 MB）、WarriorJS 的 `Player` 实例、脚本实例内存；Save/Replay 必须涵盖它。
6. **语言无关的代价是进程/协议/墙钟**（Halite/Tank Royale）；强确定性与低延迟要求进程内沙箱（WASM/Luau/Rhai）。
7. **每刻 API 越"窄"越稳**：WarriorJS 的"动作+感知"、Gladiabots 的节点原语、Neural MMO 的离散动作空间，都比暴露全对象图更易版本化与校验。
8. **感知受限是一等设计**：microRTS 的 `PartiallyObservableGameState`、Lux/Neural MMO 的 per-player obs 都只给可见信息——与《05》H2 完全一致，脚本 API 不应提供全知查询。
9. **调试与解释是留存关键**：Gladiabots 调试窗口、CodeCombat Aether 时间旅行、Screeps 控制台、Tank Royale Viewer、Halite/Lux replay。
10. **匹配与长期激励**：Elo（Gladiabots，起始 3000/K 50→20）、幽灵异步（Gladiabots）、赛季与平台天梯（Screeps Arena、Halite、Kaggle/Lux、Tank Royale Rumble）。
11. **可视化节点图 = 零代码安全 + 低门槛**，但表达力与编辑器成本介于 DSL 与通用语言之间（Gladiabots）。
12. **LLM 适合离线生成/修补可执行资产**（Voyager），不适合放进每刻热路径。

---

## 3. 行为脚本 API 的技术设计

### 3.1 四种编程介质的对比

| 介质 | 代表 | 表达力 | 作者门槛 | 确定性与沙箱 | 主要代价 | 在《新世界盒》的适配 |
|---|---|---|---|---|---|---|
| **数据规则 DSL**（条件-动作、效用权重、状态表） | 《05》RON 关系表/`when`/神话状态表；SS14 YAML 效果；KeeperRL `Def…End`；Worlds 表达式树 | 中（单步/反应式为主，多步规划需组合） | 低（可配可视化编辑器） | 最好：纯数据、可启动期校验、无执行器 | 复杂算法/长程规划难表达；字段膨胀后难维护 | **默认层**：覆盖 90%+ 生物与聚落行为 |
| **可视化节点图**（行为树/条件-动作图） | Gladiabots 节点图；08-dwarfcorp 协程行为树（引擎内）；Godot/Unreal 蓝图 | 中高（可组合、可复用子树） | 低–中（鼠标操作） | 好：结构有界、可静态校验；但需规定遍历顺序 | 编辑器 UI 成本；图规模大后调试难；每 tick 全树求值开销 | 可作为"脚本层之上的玩家编辑器"，编译为 RON 或脚本中间表示；不建议内核直接解释节点树 |
| **通用脚本语言**（Lua/Luau/Rhai/JS） | Screeps JS、WarriorJS JS、Widelands/DFHack/Porcupine Lua、Mindustry Rhino | 高（任意算法、状态机、寻路、记忆） | 中–高（需编程） | 取决于引擎与配置：Luau sandbox / Rhai limits / WASM fuel；裸 Lua 或 Node vm 不够 | 沙箱与确定性工程量大；API 稳定性/迁移；性能与调试工具 | **可选扩展层**：仅英雄/神话/派系领袖/Mod；须指令计量、无 I/O、受控 RNG |
| **WASM 模块**（任意源语言编译） | Screeps: World 官方支持经 WebAssembly 使用 C/C++、Rust、TypeScript、Go、C# 等（商店页自述，运行时细节未抓取，[待验证]） | 高且语言无关（Rust/C/Go/AssemblyScript） | 高（工具链） | 最强：线性内存隔离、显式导入、燃料计量、可禁浮点/规范化 NaN | 每次调用跨边界序列化；实例内存/编译开销；调试需 DWARF/source map；ABI 需自行设计 | **长期 ABI**：面向"编程对抗平台"的第三方 bot 与高性能 Mod |
| **LLM 生成脚本** | Voyager（代码技能库）；CodeCombat AI HackStack | 高（自然语言→代码/DSL） | 低（会说话即可） | 取决于生成物的执行沙箱；LLM 本身不确定、有延迟与成本 | 不可复现、提示注入、成本、审核；绝不能进 tick | **离线工具链**：生成/修补 DSL 或脚本 → 人工/自动校验 → 沙箱执行；主世界不实时调用 |

**讨论**：《05》已经给出明确取舍——"效用选目标，小 FSM 执行，并发状态机拆维度"，行为树与 GOAP 都不用（`05-生物与神话生物AI.md:196-206`）。因此 I-01 若落为"通用脚本层"，其价值不是替代效用 AI，而是提供三类现有 RON 难表达的东西：① 跨多个逻辑刻的自定义记忆与策略（例如一个"会记仇、会伪装、会谈判"的派系领袖）；② Mod 作者对特定生物的"改写/叠加"（类似 SS14 的 partial 原型覆盖，但作用于决策）；③ 外部竞技 bot 的统一入口。故建议：**数据 DSL 为默认、脚本为 opt-in、WASM 为远期 ABI、LLM 只做离线生成**。

### 3.2 每逻辑刻的 API 形态：只读查询 + 意图/命令

综合各案例，一个对《新世界盒》友好的钩子调用约定应是：

```text
host: 组装只读 WorldView（按感知/权限过滤） → 调用 guest 钩子（计量燃料/操作数与调用数）
guest: 仅通过 host 导入读取视图、取随机数、写日志、输出 Intent（+可选调试信息）
host: 校验 Intent（种类/目标/数量/数值范围）→ 合并进既有 Intent 缓冲 → 裁决阶段统一裁决
      失败/非法：记 reason code，投递 Fact::ScriptRejected，永不 panic、不改世界
```

这与 Screeps（命令刻末统一执行）、microRTS（`issueSafe`）、Lux（动作合法性在环境侧判定）一致，也与《12》"阶段 3/4 只读共享状态、只写分区 `Intent` 缓冲；阶段 5 串行裁决"（`12-确定性存档与重放.md:31-45`）的结构相同。**关键约束**：脚本钩子不应直接返回"已执行的动作"，而是返回意图，由引擎完成可行性（`canReach`/`canContact`/资源）与冲突裁决；这样脚本无论多恶意/多错误，都不会破坏守恒账本与实体不变量。

钩子集合（建议最小集，按需扩展）：

| 钩子 | 触发时机与频率 | 读取 | 输出 | 说明 |
|---|---|---|---|---|
| `on_spawn` | 实体创建时一次（阶段 6 提交后/阶段 8 前） | 实体初始属性、位置、拥有者；初始化 RNG | 可选初始状态/意图 | 类似 SS14 `MapInitEvent`；禁止在生成期改全局 |
| `think`（或 `on_tick`） | 每 N 刻（可配 `think_rate`，并哈希错峰） | 感知过滤后的 `WorldView` | `Intent` 列表（≤ `max_intents`） | **替代**（而非叠加）内置效用评分时使用；与《05》"所有个体共用一个循环"一致 |
| `on_event` | 仅当实体收到定向事件（受击、目击、听到消息、关系变化、进入某格） | 事件视图 + 最小上下文 | `Intent` 列表 / 状态更新 | 如 `on_damaged`、`on_hear`、`on_belief_changed`；事件驱动可显著减少调用数 |
| `on_cycle` | 每次聚落/政权周期结算（如每 40 刻或每月，对应阶段 7） | 派系聚合视图（仓库、人口摘要、邻国关系摘要） | `Proposal`（议案/预算/宣战意向） | 不直接改派系字段；由阶段 7 校验并落账 |
| `on_save` / `on_load` | 存档/读档时 | 无（只读写自身 state 缓冲区） | 状态字节或 key-value | 保证回放与迁移显式化 |
| `on_death` | 实体死亡提交时 | 死亡原因、击杀者（若可见） | 仅允许更新自身残留影响（如遗产/遗嘱数据） | 禁止复活或生成实体（可改为 `Proposal`） |

**WorldView 草案**（必须感知过滤，不泄露未感知信息）：

```rust
// wb_sim::script_port（仅 trait 与只读视图，零外部依赖）
pub struct WorldView<'a> {
    pub tick: Tick,
    pub me: EntityRef,                       // 稳定 ID（T31）
    pub species: &'a str,
    pub self_view: SelfView,                 // pos/layer/altitude/needs/health/carry/posture/…
    pub visible: &'a [EntityObs],            // 仅 canSense 命中的实体（含 last_cell、confidence、distance）
    pub cells: &'a [CellObs],                // 视野/感知半径内的地形、火、水、建筑摘要
    pub events: &'a [EventObs],              // 自上次 think 起本实体“知道”的定向事件
    pub faction: Option<FactionSummary>,     // 阶段 7 快照，非实时
    pub rng: RngHandle,                      // 只能通过 host.rng(salt) 取数
}
pub struct EntityObs { pub id: EntityRef, pub kind: EntityKind, pub cell: Cell,
                       pub distance: u16, pub confidence: u8, pub bearing: i16,
                       pub flags: u32 /* armed, hostile, wounded, … */ }
pub struct RngHandle { /* 不暴露内部状态 */ }
```

`RngHandle` 的取数语义固定为 `hash(seed, SystemId::Script, script_id, entity_id, tick, salt)`（与《02》§5 的确定性随机流一致），脚本无法读到种子、无法影响其他实体的随机序列；同一 `(tick, salt)` 的重复取数在脚本内必须得到同一值或按显式调用序号推进（建议后者并记录调用计数）。

### 3.3 沙箱技术：隔离、计量与"无系统调用"

- **WASM（wasmtime/wasmi）**：guest 只能访问自己的线性内存与 host 显式导入的函数；默认无文件、无网络、无时钟。`wasmtime` 的 `Config::consume_fuel(true)` + `Store::set_fuel` 以燃料确定性中止无限执行；`Config::epoch_interruption(true)` 用"epoch"做协作式时间片（比燃料插桩便宜，适合 async 调度）；`StoreLimitsBuilder::memory_size/table_elements/instances/trap_on_grow_failure` 限制内存与表；`Config::cranelift_nan_canonicalization(true)` 将 NaN 规范为单一值，用于"entirely deterministic WebAssembly computation"（`web_refs/idea-01/wasmtime-config.html`、`wasmtime-store.html`、`wasmtime-limiter.html`）。`wasmi 2.0.6` 自述"简单、正确、确定性的 Wasm 解释器"、内置燃料计量、抵抗编译/JIT 炸弹、通过两次审计、100% 规范测试；`Config::floats(false)` 可禁用浮点指令，`Config::enforced_limits` 限制模块解析/编译资源，`fuel_cost` 可自定义内存拷贝等的燃料开销；`StoreLimitsBuilder` 同样提供内存/表/实例上限（`wasmi-README.md`、`wasmi-config.html`、`wasmi-limits.html`）。注意：若使用 wasmtime 的 JIT 与 SIMD/浮点，需额外验证跨平台逐位一致；若要跨平台逐位一致，优先 wasmi 解释器 + 整数/定点 API 或禁用浮点。
- **Lua / Luau（mlua）**：`mlua::Lua::new()` 提供安全保证（不加载不安全标准库/C 模块），可用 `new_with` 选择标准库；`Lua::sandbox(true)`（**仅 `luau` feature**）把库、内置元表、全局设为只读、启用 safeenv、建立本地环境表代理读、限制 `collectgarbage`；`set_memory_limit(bytes)` 超限返回 `Error::MemoryError`；`set_interrupt` 周期性回调（Luau 保证"任何函数调用或循环迭代时最终会调用"）可返回 `VmState::Yield/Interrupt`；非 Luau 的 Lua 用 `set_hook(HookTriggers, …)` 按指令计数触发，但开销更高（`web_refs/idea-01/mlua-lua.html`）。Luau 官方沙箱页明确：移除 `io`、`package`、`dofile/loadfile`，`os` 只留 `clock/date/difftime/time`，`debug` 只留 `traceback/info`，禁止加载字节码，并配合只读全局与中断（`luau-sandbox.html`）。关键警示：**裸 Lua 5.4 默认带 `io`/`os`/`debug`/`load`，必须删库并用 hook 限额；`mlua::sandbox()` 只对 Luau 有效**。Lua 的 `pairs` 遍历顺序、`math.random`、`os.clock`、GC 终结器都可能破坏确定性，需在 API 层规避或禁用 [待验证：Luau 的 table 遍历与随机种子细节]。
- **Rhai**：纯 Rust 脚本引擎，默认无宿主 I/O、无文件/网络访问，`Engine` 不可变即不能改宿主环境；README 自述"不 panic 保证"、防栈溢出/超大字符串/失控脚本、可追踪进度并中止、通过 Miri；`max_operations`（默认 0 不限）"粗略计量 CPU 消耗"，文档称一个简单非平凡表达式平均耗 5–10 个操作；还提供 `set_max_call_levels`、`set_max_expr_depths`、`set_max_string_size`、`set_max_array_size`、`set_max_map_size`、`set_max_modules`、`set_max_variables`、`set_max_functions`、`on_progress` 回调，并可禁用循环/关键字/运算符，甚至当 DSL 用（`rhai-README.md`、`rhai-book-safety-max-operations.html`、`rhai-engine-docs.html`）。可一次编译成 AST 重复求值，可选 `grain` 字节码 VM（自述约 1.8–2×）。注意 `max_operations` 默认不限，必须显式设置；外部 Rust 函数调用只计 1 个操作，因此**自定义 host 函数内部也要计入预算/限次**。
- **子进程/协议**（Halite/Tank Royale/Node vm）：隔离强（独立地址空间/语言无关），但墙钟超时不确定、IPC 开销大、部署复杂；只适合作为离线竞技场的"任意语言 bot"入口，或作为"硬崩溃兜底"的最外层。
- **反例**：`node:vm` 官方声明不是安全边界；Screeps 之所以能用它，是因为配合独立 fork、超时杀进程与赛事方封禁机制；《新世界盒》不应把 `vm`/`eval` 式方案引入主进程。

### 3.4 确定性与可回放：脚本层必须满足的 10 条

1. **固定步长**（《02》§5、《12》§1）：脚本只在固定 `tick` 上以固定顺序被调用；`think_rate` 用哈希错峰 `hash(id) % N`，不依赖运行时 `rand`。
2. **无墙钟**：脚本 API 不暴露时间；墙钟超时只能作为宿主级"熔断器"，一旦触发必须写入 `Fact::ScriptWatchdog` 并让该实体回退内置规则；在确定性模式下若熔断发生，该世界的后续重放标记为"不可保证"或强制从最近快照分叉（需产品决策，见 §8）。
3. **受控 RNG**：`host.rng(salt)` 返回 `hash(seed, SystemId, script_id, entity_id, tick, salt)` 的低 64 位；不暴露 `math.random`（Lua/JS）或需重定向；脚本不能读取/写入全局 RNG 状态。
4. **确定性中止**：以燃料（WASM）或操作数（Rhai）或指令计数 hook（Lua）为**唯一**中止依据；单实体单刻燃料上限 + 单刻全局燃料上限；后者耗尽时按稳定 ID 顺序截断（剩余实体回退内置规则），结果只取决于状态而非机器速度。
5. **固定的合并与执行顺序**：脚本输出合并进 `Intent` 时沿用 `OrderKey { tick, phase, priority, id }`（《12》§3）；脚本优先级属于 manifest 的静态字段（同实体多脚本用 `(priority, script_id, entity_id)` 排序），不使用插入顺序/HashMap 遍历顺序。
6. **无外部 I/O、无线程、无网络**：guest 只有 host 导入的白名单函数；禁用 `os`/`io`/`package`/`load`/`debug` 等；WASM 不导入 WASI；禁止脚本自起线程/异步任务。
7. **浮点与数值**：视图对外只给整数/定点（《05》的 `i32` 千分位/4096 定点）；如 guest 内部用浮点，WASM 需 NaN 规范化；更稳妥是默认禁用浮点或用定点辅助函数（wasmi 可 `floats(false)`），避免跨平台 `libm`/SIMD 差异。Lua/Rhai 的浮点数学函数若暴露给脚本，应替换为定点实现或标为"不保证跨平台一致"。
8. **显式状态**：脚本跨刻状态由 host 持有（如每个脚本实例一块线性内存/一个 `Dynamic` 表），并在 `world_hash` 中纳入脚本状态哈希；存档保存 `script_id、abi_version、content_hash（源码/模块 SHA-256）、state_bytes`。
9. **内容哈希与版本**：脚本属于"内容"而非"存档状态"：加载时校验 `content_hash` 与 `abi_version`；不符则告警/拒绝，不静默运行（对应《02》§7 的 `data_hash` 与术语表 T48 内容指纹）。
10. **回放测试**：`wb_headless replay` 除现有 `--threads 1,8`、`--batch 1,2,5` 外，增加"带脚本"用例：同种子跑两遍、开启脚本，`world_hash` 相同；单测覆盖脚本燃料耗尽、非法 Intent、脚本读档恢复。

### 3.5 错误处理、调试与回放 UI

- **分级错误**：编译期（语法/ABI 版本/导入不在白名单/缺少必需导出）→ 加载期禁用整个脚本并给可读错误（行号/偏移 + 解释）；运行期（trap/燃料耗尽/非法 Intent/超时）→ 记录 `Fact::ScriptFault { script_id, entity, tick, code, used_fuel }`，该实体回退内置规则，脚本累计错误超阈值（如 3 次/1000 刻）则自动禁用并可一键重试；**永不 panic 宿主**（Rust 宿主回调与 FFI 边界要防止 unwind 跨越，`catch_unwind` 作为最后手段）。
- **可解释输出**：脚本可调用 `host.log`/`host.emit_reason(code)`；观察器面板（《01》U2、《11》）显示"当前动作、原因、目标、放弃上一任务的原因"；脚本实体的 `reason` 带上脚本 id/版本/钩子名/燃料与 intent 列表，玩家点开一生轨迹时能看到"此决策由脚本 X 做出"。
- **调试 UI**：① 脚本检查器（每实体：脚本、版本、上次钩子、燃料/调用数、输出 Intent、回退标志、错误计数）；② 决策轨迹环形缓冲（最近 N 次，可跳到 tick 回放）；③ 单步运行（暂停 + `Step`，见《12》§5）；④ 脚本竞技场观看器（回放 JSON/HTML、双方脚本哈希、ELO 变化）；⑤ 可选"沙箱内 REPL"（仅对开发者、只读世界、限时/限燃料）。
- **回放**：脚本世界的回放 = 初始快照 + 命令日志 + 脚本包（内容哈希）+ 确定性 RNG；模式类似《12》§10 的 `replay`。若脚本包缺失/哈希不符，明确拒绝回放而非静默降级。

### 3.6 匹配、排行与异步幽灵

若做竞技玩法（方案 D），可复用 Gladiabots/Screeps/Lux 的经验：① **Elo/OpenSkill**（Gladiabots 起始 3000、K 50→20；Neural MMO 用 OpenSkill）；② **幽灵异步**（部署脚本包为 ghost，离线与对手 ghost 对战计分，天然适合单机沙盒）；③ **赛季与规则版本**（Screeps Arena 分赛季；Lux 用 env 版本与 Kaggle 赛季）；④ **种子挑战**（固定种子+固定地图+固定脚本预算，比较分数/生存时间，天然可回放）；⑤ **降级防滥用**：同一脚本只保留最新 ghost、限制近期对手重复匹配、新下载默认禁用（对应 `reports/31-neomodloader/SUMMARY.md` 的"新下载一律禁用 + 首次安全确认"）。

---

## 4. 与《新世界盒》蓝图的结合点

### 4.1 现有"数据规则层"已经覆盖了什么

- **内容与关系数据**：`02-技术栈与架构.md:214-237` 用 RON 定义 `Species(id, diet, predator_of, prey_of, perception, needs, habitat, moves, reproduce, relations, art)`；启动时 `wb_data::validate()` 校验 ID 唯一、引用可达、数值范围、关系对称性；数据热重载只影响新世界或显式"应用"，进行中的世界记录 `data_hash`。
- **行为决策**：`05-生物与神话生物AI.md:143-206` 的效用评分 `score(a)=Σ w_i·sat(need_i)·benefit_i(a)·cred(a) − …`（全部 Q12 定点 `i32`，4096=1.0），候选按 `(score DESC, kind_rank ASC, target_id ASC)` 稳定排序；迟滞阈值、硬约束抢占表、冷却与 `commit_bias`；执行层"每个 `IntentKind` 一个小 FSM"，并明确"行为树不用、GOAP 不用"。
- **关系与条件 DSL**：`05:208-247` 的 `Relations([...])` 带 `when: [Seen, Hunger(0.30), Altitude(0,60), …]` 与 `When` 枚举（含 `Not/All/Any`），`BTreeMap<(SpeciesId, SpeciesId), RelEntry>` 启动时冻结；对称性校验（`Hunt` 必须对应 `prey_of` 与 `diet`，`Pack` 必须双向）。
- **神话生物**：`05:310-419` 用显式状态转换表描述恶龙/海怪/独眼巨人/峰巅鹫/蛟龙/鹏（状态 × 条件 × 高度 × 副作用），并规定每次转换写 `Event::Myth`。
- **统一循环与线程模型**：`05:21-72` 的九阶段 `Cue→Observation→Message→Belief→Intent→可行性→裁决→提交→事实归档`；`02-技术栈与架构.md:165-185` 与 `12-确定性存档与重放.md:29-60` 的八阶段：apply_commands → environment → perception（并行）→ planning（并行）→ adjudicate（串行）→ move/commit → cycle → event，外加 publish。
- **确定性**：`02:187-194` 六条清单（随机流 `stream(seed, SystemId, EntityId, tick, salt)`、裁决用整数/定点、固定合并顺序、平局用稳定 ID、UI/帧率不进内核、CI 回放）；`12:119-155` 的 `OrderKey` 与三条不变性测试（`intent_reverse_invariant`、`slot_swap_invariant`、`replay_batch_1_2_5`）；`12:420-447` 的 `world_hash` 与回放命令。
- **性能预算**：`13-性能工程与基准.md:30-60` 默认档 1024²、2000 具名个体 + 20,000 抽象乡民，单步 P95 ≤ 4 ms；阶段预算 planning 0.80 ms、adjudicate 0.25 ms、commit 0.60 ms、cycles 0.40 ms 等。
- **既有调研的旁证**：`31-neomodloader` 的 Mod 治理（事务式启用计划、运行时 Roslyn 编译、Workshop 新下载默认禁用、`SerializedCustomData{ModId,DataVersion,Data}` 入档、无法卸载）；`12-mindustry` 的单步 VM 按块计费与 revision JSON 字段级迁移；`14-space-station-14`/`15-ss14-docs` 的 YAML 效果 DSL、定向事件、Toolshed 调试、HTN 4ms/128 NPC 配额；`27-neighborly` 的 `EventConsiderations` 外部注入考虑项、可逆特质效果束；`08-dwarfcorp` 的协程行为树（引擎内实现，非玩家脚本）。

**结论**：就"生物/神话生物/聚落行为"本身，现有数据规则层 + 效用 AI + 小 FSM + 状态表已覆盖绝大部分需求；脚本层不是补全 AI 的必需品。缺的是：**跨刻自定义策略与记忆、第三方对特定实体的改写/叠加、以及面向玩家的"编程/AI 对抗"外延玩法**。

### 4.2 不缺什么，缺什么：脚本层的合理定位

| 能力 | 现有 RON 规则层 | 是否需要脚本层 |
|---|---|---|
| 感知/需求/关系/追赶/逃离/捕猎/避雨 | ✅ `when` + 效用 + FSM（05） | 否 |
| 神话生物固定状态机 | ✅ 状态转换表（05 §6） | 否（除非要"可变策略"） |
| 聚落/政权周期结算 | ✅ 阶段 7 + RON 参数 | 周期提案可由脚本产出（可选） |
| 个体跨刻记忆、记仇、计划、欺骗、学习 | ❌ 只有 Belief TTL/置信度；无通用记忆 | **是**（脚本/有限状态扩展） |
| Mod 对某物种/英雄的决策改写 | 部分（原型覆盖字段，但行为逻辑在代码） | **是**（脚本钩子叠加或替换 `think`） |
| 玩家编写的 AI 对战/无上帝观战 | ❌ | **是**（独立竞技场模式） |
| 规则数值/关系/状态表编辑 | ✅ RON + 校验 | 否（先做编辑器/Mod 覆盖即可） |

### 4.3 "行为脚本层"总体设计：内核解耦

遵循 `02:27-60` 的依赖方向（`wb_app → wb_render → wb_save → wb_sim → wb_world → wb_path → wb_data → wb_core`，`wb_core` 只依赖 `std`，`wb_sim` 只允许 `rayon/serde/ron/thiserror`，`wb_app` 是唯一依赖 Bevy 的 crate），建议：

```text
新增（可选）：
crates/wb_script/        # 唯一依赖脚本引擎（mlua 或 wasmi/wasmtime 或 rhai）；依赖 wb_core + wb_data + wb_sim（仅用其公开的 port 类型）
wb_sim 内部新增：
  src/script_port.rs     # 只含 trait / 只读视图 / 预算常量，零外部依赖（不引用 wb_script）
  src/planning.rs        # 阶段 4b：对挂载脚本的实体调用 BehaviorHost（trait 对象），产出 Intent
wb_app / wb_headless     # 装配点：feature = ["script-rhai"] / ["script-luau"] / ["script-wasm"] 时构造具体 Host 注入
```

- **默认构建不启用任何脚本引擎**：Cargo feature 默认关闭；`wb_core/wb_sim` 不新增依赖，二进制体积与性能零影响；`wb_headless` 增加 `--script-mod <path>` 仅用于竞技场/测试。
- **依赖倒置**：`wb_sim` 只定义 `BehaviorHost` trait 与视图/输出类型；具体运行时在 `wb_script` 实现并在 `wb_app`/`wb_headless` 装配。这样即便将来换 Rhai→Luau→WASM，也不动内核与存档格式（manifest 抽象 `ScriptRuntime`）。
- **阶段位置**：放在阶段 4 planning 之后、阶段 5 adjudicate 之前，作为**阶段 4b `ScriptPlanning`**（单线程、按稳定实体 ID 序遍历挂脚本实体，写同一 `Intent` 缓冲）。理由：① 脚本需要读取"本刻感知/规划后的视图"，且必须在裁决前插入意图；② 单线程 + 固定顺序可先保证确定性，避免一开始就处理"每分区多实例 + guest 状态切分"；③ 脚本预算从 planning 的 0.80 ms 中切出或单独计入总预算（见 §5.3）。若后续基准证明需要并行，再按 `entity_id % PARTS` 分区（每分区独立脚本实例/状态，合并沿用 `OrderKey`），与现有并行阶段一致。
- **触发频率**：非每刻都调脚本。默认可配 `think_rate`（如每 5/10/40 刻，错峰哈希），事件钩子只在定向事件到达时调用；"每刻脚本"只在竞技场模式（所有单位由脚本控制）开放。这样 2000 具名个体中即便 2% 挂脚本（40 个），每刻也只有 8 个实体真正进入脚本（`think_rate=5` 错峰）[推断示例]。
- **不新增"神谕式"写入口**：脚本只能通过 `Intent`/`Proposal` 起作用；不提供 `world.set_hp()` 之类 API。脚本若要"施法/消耗资源/建造"，通过 `IntentKind` 扩展（数据定义，走可行性检查与账本）。

### 4.4 接口草案（供后续 `debate.md` 与原型细化）

**A. 端口 trait（`wb_sim::script_port`，零外部依赖）**

```rust
pub trait BehaviorHost: Send {
    /// 脚本实例与实体绑定；返回是否成功（失败则实体用内置规则）。
    fn attach(&mut self, script: ScriptId, entity: EntityRef, init: &WorldView<'_>) -> Result<(), FaultCode>;
    /// 阶段 4b：按稳定 ID 顺序调用；view 已按 H2 感知过滤；返回的 Intent 由引擎再校验。
    fn think(&mut self, entity: EntityRef, view: &WorldView<'_>, budget: &mut FuelBudget) -> HookOutput;
    /// 定向事件（受击、听到、目击、关系变化）；无订阅则直接跳过，零调用。
    fn on_event(&mut self, entity: EntityRef, ev: &EventView<'_>, budget: &mut FuelBudget) -> HookOutput;
    /// 阶段 7 的派系级提案（可选）。
    fn on_cycle(&mut self, polity: PolityId, view: &FactionView<'_>, budget: &mut FuelBudget) -> SmallVec<[Proposal; 2]>;
    /// 存档/读档：返回脚本状态字节（host 拥有的 guest 内存副本或 KV）。
    fn save_state(&self, entity: EntityRef, out: &mut Vec<u8>);
    fn load_state(&mut self, entity: EntityRef, bytes: &[u8]) -> Result<(), FaultCode>;
}

pub struct FuelBudget { pub remaining_global: u64, pub remaining_entity: u64, pub host_calls: u16 }
pub struct HookOutput { pub intents: SmallVec<[Intent; 4]>, pub fault: Option<FaultCode>, pub used_fuel: u64 }
```

**B. Manifest（RON，随 Mod/脚本包提供，参与内容校验与热重载门禁）**

```ron
ScriptDef(
  id: "mymod:dragon_tactician",
  version: "0.3.0",
  runtime: Rhai,                          // Rhai | Luau | Wasm(abi=1)
  source: File("scripts/dragon_tactician.rhai"),
  content_hash: "sha256:…",
  abi: 1,
  hooks: [OnSpawn, Think, OnEvent],
  apply_to: Tags(["species:dragon", "myth:dragon"]),   // 选择器：物种/标签/派系/具体实体 ID
  priority: 100,                           // 同实体多脚本时的确定性顺序
  think_rate: 5,                           // 每 5 刻一次（哈希错峰）
  budget: ScriptBudget(
    fuel_per_tick: 20_000, memory_bytes: 1_048_576, max_intents: 4,
    max_host_calls: 256, max_stack: 64, max_string_bytes: 4_096
  ),
  capabilities: [ReadVisible, EmitIntent, HostRng, Log],
  replaces_builtin: false                  // true=替代该实体内置 think；false=只在内置结果之后追加/否决（需明确规则）
)
```

**C. WASM ABI 草案（若选 `runtime: Wasm`，用于竞技场/长期第三方 bot）**

```text
exports（guest 提供）:
  wb_abi_version() -> i32                         // 必须等于 host 支持的 ABI 主版本
  wb_alloc(size: i32) -> i32                      // 线性内存分配（bump/空闲表均可）
  wb_free(ptr: i32, size: i32)
  wb_init(cfg_ptr: i32, cfg_len: i32) -> i32      // 传入 ScriptDef（不含源码）与实体初值；返回 0 成功
  wb_tick(hook: i32, view_ptr: i32, view_len: i32, out_ptr: i32, out_cap: i32) -> i32
                                                   // hook: 0=spawn,1=think,2=event,3=cycle；返回写入字节数或负错误码
  wb_state_export(ptr: i32, cap: i32) -> i32      // 导出跨刻状态（≤ memory_bytes）
  wb_state_import(ptr: i32, len: i32) -> i32
imports（host 白名单，仅这些）:
  wb_rng_next(salt: i64) -> i64                   // = hash(seed, Script, entity, tick, salt)
  wb_log(level: i32, ptr: i32, len: i32)          // 限长、限频
  wb_emit_intent(ptr: i32, len: i32) -> i32       // 可选：直接写入 host 的 out 缓冲（也可用 out_ptr 返回）
  无 WASI、无 clock、无 random、无 fs/net/thread
编码：view/out 用固定小端二进制（schema 版本随 ABI），调试模式可切 JSON；禁止 guest 传指针回 host 直接解引用
```

运行时约束：wasmi 用 `Config::consume_fuel(true)` + `floats(false)`（或 wasmtime + `consume_fuel` + `cranelift_nan_canonicalization`）；`StoreLimitsBuilder.memory_size(memory_bytes)`；每 tick 设置 `remaining_entity` 燃料，全局燃料随 `FuelBudget.remaining_global` 递减；`wb_rng_next` 也扣少量燃料/计入 `host_calls`，防止脚本用无限随机调用刷预算。

**D. Rhai / Luau 绑定草案（若选 C-lite）**

- Rhai：`Engine::new()` 关闭不需要的特性；注册 `host::view_*`、`host::rng(salt)`、`host::log(msg)`、`host::intent(kind, target, score)`；每个脚本实例一个 `Scope`（存放 `me` 与用户变量，跨刻保留需显式导出/导入为 `Dynamic` 序列化并进 `world_hash`）；`engine.set_max_operations(fuel_per_tick)`、`set_max_call_levels(64)`、`set_max_string_size(4096)`、`set_max_array_size(256)`、`set_max_map_size(64)`、`set_max_variables(64)`；`on_progress` 检查全局预算并返回 `Dynamic::UNIT` 以中止（或依赖 `max_operations` 触发 `EvalAltResult::ErrorTooManyOperations`）。
- Luau（mlua `features=["luau","vendored"]`）：`lua.sandbox(true)`；`lua.set_memory_limit(memory_bytes)`；`lua.set_interrupt(|_| if global_budget_exhausted() { Ok(VmState::Interrupt) } else { Ok(VmState::Continue) })`（仅 Luau）；只注册白名单函数；不暴露 `os`/`io`/`debug`/`package`/`load`；`math.random` 替换为 `host.rng(salt)`；每脚本实例一个独立 `Lua` 状态（隔离 `_G` 与全局变量），跨刻状态通过 host 回调在 `lua.set_app_data` 中保存并序列化；[待验证] Luau 的 `pairs` 顺序与 GC 对确定性的影响，需在实验中用固定表内容测试。

**E. 存档与版本化**

- 在存档头新增 `script_section`：`{abi_version, scripts: [{id, version, content_hash, runtime}], states: [{entity, bytes}]}`，作为独立分区写入并参与 `world_hash`（只哈希 `id/content_hash/state_bytes`，不哈希指针/槽位）。
- 读档：先校验 `abi_version` 与 `content_hash`；脚本缺失或哈希不符 → 默认拒绝载入该存档的脚本分区并在 UI 提示（可选择"禁用脚本继续"但标记世界为非原样）；迁移：ABI 1→2 提供显式迁移函数，不做 `serde(default)` 式静默兼容（术语表 T47 禁令）。
- 内容热重载：与 RON 原型一致——只对新世界或显式"应用"生效；进行中世界记录 `script_hash`，不一致时提示（《02》§7）。

**F. 调试 UI**

- 观察器新增"脚本"页签：脚本名/版本/hash、当前钩子、上次燃料与 host 调用数、最近 N 条 intent 与 reason code、回退内置规则次数、错误列表（带源码位置/字节偏移）。
- 时间线：脚本决策与 `EventLog`/`LifeEvent` 对齐，支持"从该决策回放 200 刻"。
- 竞技场观看器（方案 D）：回放文件包含双方脚本 hash、种子、每刻视图摘要与动作；支持分步、加速、跳转。

### 4.5 玩家"编程对抗 / 无上帝玩法"的形态

1. **AI 竞技场（独立模式，方案 D 的核心）**：在 `wb_headless` 增加 `arena` 子命令：`--scenario duel --seed 42 --ticks 2000 --script a.wasm --script b.wasm --out replay.json`；规则固定、双方预算相同、无神力/无上帝干预；`wb_app` 提供观看器（回放/直播均可，因为确定性，直播也可离线重算）；ELO/OpenSkill 由本地档案记录；可选"幽灵异步"（保存对手脚本包与种子，离线对战计分）。
2. **无上帝观战/脚本领主**：主世界开局选项"不持神力，只写脚本"——玩家为一个聚落/派系/英雄挂载脚本，世界照常确定性演化；适合内容创作者做"AI 观察日志"。
3. **脚本竞赛/种子挑战**：固定种子 + 固定初始世界 + 统一预算，比较 1000 刻后的存活/繁荣/事件分数；可直接复用《12》的回放与 `world_hash`；类似 Gladiabots 幽灵 + Kaggle 提交自检（先与自身跑一局）。
4. **AI 模组分享（Mod 生态）**：脚本包与 RON 数据一起作为 Mod 发布，沿用 `31-neomodloader` 的治理结论：清单声明 `id/version/abi/hooks/apply_to/budget/capabilities/content_hash`；新下载默认禁用、显式启用、失败回滚；AI 生成内容打标披露；不在会话中卸载（`InstalledMod.cs:80-84` 的教训）；选项可配上限。
5. **LLM 辅助创作（可选、离线）**：玩家用 LLM 生成 Rhai/Luau/WASM 源码或 RON 规则，经编译器/校验器/沙箱试跑后保存为本地内容；主世界逻辑刻内永不调用 LLM（术语表 T153 决策边界、T157 设定重写的同类原则）。

### 4.6 与铁律的冲突点及消解

| 冲突点 | 风险 | 消解 |
|---|---|---|
| H2 感知受限（`01:36`、`05:75-129`） | 脚本通过视图读到未感知实体/全局世界 | `WorldView` 只含 `canSense` 命中的 `EntityObs`；不提供"按 ID 查任意实体"；视野/派系摘要延迟到阶段 7 快照；单测含"隔山不可见"脚本用例 |
| H3 决策可解释（`01:37`） | 脚本行为变成黑箱 | 强制 `reason code` 与 intent 列表进入观测/事件；调试 UI 可追溯到脚本行/哈希；无 reason 的 intent 记 `Unknown` 并告警 |
| 确定性（`02:187-194`、`12:119-155`） | 墙钟超时、浮点、RNG、GC、遍历顺序 | §3.4 十条；脚本作为 `phase=Planning(Script)` 子阶段进入 `OrderKey`；`world_hash` 纳入脚本状态 |
| 性能（`13:30-60`） | 4 ms 预算被脚本拖垮 | 默认关闭；只给少量实体；`think_rate` 错峰；单实体+全局燃料双上限；超限按 ID 截断回退 |
| 内核零依赖（`02:42-47`） | 把 mlua/wasmi 拖进 `wb_sim` | port trait + `wb_script` 独立 crate + feature 默认关；`cargo tree -p wb_core` 保持仅 std |
| 不防御性编程（`01:104`） | 脚本错误被静默吞掉 | 区分"非法状态 panic"与"外部输入错误返回 FaultCode + Fact"；脚本错误是数据，不是静默 `unwrap_or_default` |
| 不做假数量/直接改世界（`01:102-103`） | 脚本绕过工人/材料直接生成 | 脚本只发 Intent/Proposal，全部经既有可行性与账本检查；禁止 host 写世界函数 |

---

## 5. 性能与复杂度评估

### 5.1 内核解耦与构建成本

- 默认（无脚本 feature）构建：`wb_core/wb_sim` 零新增依赖，性能与体积不变（仅阶段 4b 一个空 trait 判断，< 1 µs/tick [推断]）；`wb_script` 不参与编译，也不进入产物。
- 启用脚本：`mlua`（vendored）或 `wasmi`/`wasmtime`/`rhai` 进入二进制，启动/冷启动成本与内存增加（wasmtime 因 Cranelift 体积与编译时间最大；wasmi/rhai 轻；mlua 需要 C 编译工具链或用 vendored Lua 源码）。`31-neomodloader` 的经验提醒：运行时编译（如 Roslyn）会带来环境/缓存/兼容负担；脚本层应优先"预编译产物（WASM/字节码/AST 缓存）+ 加载校验"，不在游戏启动时现场编译重型代码。
- 复杂度上限：脚本层的复杂度集中在 `wb_script` 与 manifest/校验/调试 UI；内核只增加一个 trait、一个只读视图构造器与一个阶段。若后续不做 D，`wb_script` 可以保持 < 2–3k 行 [推断] 的可维护规模。

### 5.2 Rust 生态三方案对比（2026-12-17 数据）

| 维度 | **mlua 0.12.3（Lua 5.4/Luau/LuaJIT）** | **wasmtime 51.0.1 / wasmi 2.0.6（WASM）** | **Rhai 1.27.0** |
|---|---|---|---|
| 形态 | C Lua 绑定；可用 vendored；Luau 支持 sandbox | 独立 Wasm 运行时；wasmtime=JIT/AOT（Cranelift），wasmi=纯 Rust 解释器 | 纯 Rust 嵌入式脚本引擎（AST/可选 grain 字节码） |
| 依赖/构建 | 需 C 编译器或 vendored；`send` feature 使 `Lua: Send+Sync`；no_std 不可（除 wasm32 目标） | wasmi 纯 Rust、可 `no_std`、无 C 依赖；wasmtime 体积/编译开销大 | 纯 Rust、依赖少（smallvec/thin-vec/num-traits/once_cell/ahash/bitflags/smartstring）、可 `no_std`、可裁剪 |
| 沙箱 | Luau：`sandbox()` 只读库/元表/全局 + safeenv + 仅 count 模式 GC；裸 Lua 5.x 必须删库 + hook | 最强：线性内存隔离、显式导入、无 WASI 默认无系统调用；wasmi 两次审计 | 默认无宿主 I/O；不可变 Engine；可禁循环/关键字/运算符；"Don't Panic"、Miri |
| 资源计量 | `set_memory_limit`；Luau `set_interrupt`（必达）；Lua `set_hook(HookTriggers)`（按指令，开销高） | wasmtime：`consume_fuel` + `epoch_interruption` + `StoreLimitsBuilder`；wasmi：`consume_fuel`、`fuel_cost`、`enforced_limits`、`StoreLimitsBuilder`、可 `floats(false)` | `set_max_operations`、`set_max_call_levels`、`set_max_expr_depths`、`set_max_string/array/map/modules/variables/functions`、`on_progress`；默认不限，须显式设置 |
| 确定性 | 中：受控 RNG/删 `os.clock` 后可用；浮点、`pairs` 顺序、GC 终结器需处理[待验证 Luau] | 高：wasmi 解释器 + 禁浮点/定点最稳；wasmtime 需 `cranelift_nan_canonicalization` 且 JIT 跨平台差异需测试 | 高（若 API 只暴露整数）：纯 Rust 解释器，无时钟/随机内置；外部函数按 1 op 计需另行限额 |
| 性能（自述/文档） | PUC-Lua 中等；LuaJIT 很快（但 JIT 与确定性/跨平台需评估）；调用开销低 | wasmtime JIT 最快；wasmi 自述"解释器中顶级"[自述]；跨边界需序列化视图 | README：1M 次简单循环 0.14 s（约 7M iter/s，2.6 GHz Linux VM）；grain 1.8–2×[自述]；相对 LuaJIT 约慢一个数量级[推断] |
| Mod 作者友好度 | ★★★★★（Lua/Luau 受众广；Widelands/DFHack/Porcupine 等已有先例） | ★★（需工具链与 ABI 文档；语言无关是优势） | ★★（新语言；但语法接近 JS/Rust，Rust 开发者易上手） |
| 调试 | 行号错误、REPL、hook；生态工具多 | 需 DWARF/source map/`wasm-backtrace`；调试较难 | 行号错误、`on_debug`、AST 优化可读；生态小 |
| 适用场景 | C-lite 的首选（若重视 Lua 生态） | D（语言无关竞技场）+ 长期第三方 Mod ABI | C-lite 的首选（若重视零 C 依赖、轻量与确定性） |

**选型建议**：
- 若做 **C-lite**：在两周原型内并行验证 **Rhai** 与 **mlua+Luau** 各一个最小钩子（`think` 返回 1–2 个 `Intent`，含燃料/内存/非法输入/死循环/读档用例），用数据决定。**先验倾向**：`wb_core` 的零依赖原则与"禁止防御性编程/确定性优先"更贴近 **Rhai**（纯 Rust、无 C 工具链、操作数上限与整数 API 自然）；但若 Mod 作者生态（Lua 熟悉度、现成教程、`13-widelands`/`35-dfhack` 经验）权重更高，则 **mlua+Luau** 更现实，且必须启用 `sandbox(true)`、`set_memory_limit`、`set_interrupt` 并以 Luau（而非裸 Lua/LuaJIT）为默认。
- 若做 **D**：bot 运行时首选 **wasmi**（确定性解释器 + 燃料 + 可禁浮点 + 无 C 依赖），把 wasmtime 作为可选加速后端；ABI 以"小端二进制视图 + 白名单导入"为准，不用 WASI。**不要**把子进程/WebSocket 作为主世界运行时（延迟/确定性），但可作为"任意语言竞技场"的附加模式。

### 5.3 预算算术与容量估算（`[推断]`，需 experiment.md 实测）

依据《13》默认档：整步 P95 目标 4.00 ms；阶段 4 planning 0.80 ms（`13-性能工程与基准.md:51`）。若新增阶段 4b，建议预算 0.20–0.40 ms（整步 5–10%），并把"脚本关闭时"预算归零：

| 场景 | 挂脚本实体 | think_rate | 每刻实际调用 | 每调用可用燃料/指令 | 粗估总耗时（假设 2–10 µs/调用） |
|---|---:|---:|---:|---:|---|
| 默认档·点缀 | 40（英雄+神话+领袖） | 5（错峰） | 8 | 20k fuel / 5k ops | 16–80 µs |
| 默认档·较多 | 200 | 10（错峰） | 20 | 20k fuel / 5k ops | 40–200 µs |
| 大档（8 ms 预算） | 800 | 10 | 80 | 20k fuel / 5k ops | 160–800 µs |
| 竞技场（独立模式，无 4 ms 主世界约束） | 100–1000 单位 | 1（每刻） | 100–1000 | 1k–20k fuel | 取决于运行时与序列化；高预算 |

- 关键成本可能不在解释器本身，而在**视图构造与跨边界编码**（尤其 WASM）以及 Lua 的分配/GC [推断]；应优先测：视图大小（可见实体数 10–100、格 5×5–15×15）序列化 µs、空钩子调用 µs、50 条简单脚本指令 µs、内存上限下实例创建/恢复 µs。
- 全局燃料截断：当 `remaining_global` 耗尽时，按实体稳定 ID 停止调用并回退内置规则——同一 tick 状态相同则截断点相同，可回放。
- 存档/回放成本：每脚本实例状态上限 1–16 KiB（可配），默认档 40 实例 ≤ 640 KiB；需计入存档上限与 `world_hash` 耗时（BLAKE3 很快，[推断] 可忽略）。
- 若性能不达标，降级顺序：减少挂脚本实体 → 增大 `think_rate` → 降低单实体燃料 → 关闭脚本 feature（不改内核）。

### 5.4 复杂度与维护成本

- **API 稳定性**：ABI 主版本 + 视图 schema 版本 + manifest `abi` 字段；每次不兼容变更必须升主版本并提供迁移/拒绝策略；为脚本作者提供"能力声明"（哪些钩子/字段/版本可用）。
- **测试矩阵**：确定性（跨线程/跨批次/带脚本 replay）、沙箱（越权读、死循环、递归、内存炸弹、非法 UTF-8/超长字符串、随机调用风暴、panic 于 host 回调）、存档（缺脚本/哈希不符/ABI 旧版/状态截断）、性能（默认 feature 关闭不变；开启后 P95 不超预算）。
- **安全审计**：WASM 依赖 wasmi/wasmtime 的审计记录（wasmi 0.36–0.38 与 0.31 已审计）；Luau 的 C++ 实现无形式化证明（官方自述）；Rhai 的 Rust 宿主回调若使用 `unsafe`/FFI 需单独审查。**宿主要把"第三方脚本"视作不可信输入**，无论哪种运行时都做最小权限白名单。
- **人力/时间**：B 方案（数据层完善 + 预留端口）≈ 在既有里程碑内吸收；C-lite 原型 ≈ 1–2 人周（单运行时 + 钩子 + 确定性测试 + 调试面板最小版）[推断]；完整 D（竞技场 + 回放 + ELO + ModHub 集成 + WASM ABI + 文档）≈ 数周到数月，需单独立项。

---

## 6. 风险与不做什么

**风险与缓解**

1. **破坏核心确定性**：墙钟超时、浮点、RNG、GC、遍历顺序、并行合并。→ §3.4 十条 + 脚本作为 `OrderKey` 子阶段 + CI 带脚本 replay；墙钟只做熔断并记 Fact。
2. **拖垮 tick 预算**：每实体每刻调用、大图视图、WASM 序列化、全局燃料失控。→ 默认关闭、仅少量实体、`think_rate` 错峰、单实体+全局燃料双上限、按 ID 截断回退、预算常量进《13》基准。
3. **安全**：恶意 Mod 读文件/联网/挖矿/内存炸弹/逃逸。→ 无 I/O 白名单、内存/栈/字符串/数组/映射上限、燃料/操作数、Luau sandbox 或 wasmi、下载默认禁用与人工/自动审核、AI 生成内容披露。
4. **API 稳定性与迁移**：脚本 ABI 变更导致旧 Mod 全崩。→ 主版本号 + manifest 声明 + 存档拒绝/提示 + 迁移函数；内容即数据（`content_hash`），与原型/存档版本分离。
5. **信息泄露破坏 H2**：脚本读到全知状态。→ `WorldView` 按感知过滤、无任意 ID 查询、测试用例"隔山脚本"；派系摘要延迟到阶段 7。
6. **可解释性/调试门槛**：脚本变成黑箱、玩家不会写。→ 默认数据 DSL/可视化编辑器；脚本必须有 reason code 与调试面板；提供模板与教学关（WarriorJS 式递进）。
7. **Mod 生态治理**：脚本包供应链、盗版/恶意脚本、版本碎片。→ 沿用 `31-neomodloader` 的事务启用计划、新下载默认禁用、兼容矩阵、哈希固定；`32-worldbox-mcp` 的多智能体权限/迷雾/回合门思想（若做 AI 代理接入）。
8. **范围膨胀**：为 I-01 提前做竞技场/天梯导致主线延期。→ 严格分阶段：B→C-lite→D；D 必须由玩法验证（原型或玩家调查）触发，且作为独立 `wb_headless arena` 模块，不进入主线默认构建。

**明确不做（WON'T）**

- 不让脚本直接写 `World`/实体数组；不提供 `set_*` 式写 API，只提供 Intent/Proposal。
- 不在主世界逻辑刻内调用 LLM、网络、文件系统、墙钟或未计量宿主函数。
- 不把 `node:vm`/动态 `eval`/裸 Lua 作为不可信脚本的安全边界。
- 不为"新奇"把全部 2000+ 具名个体/2 万抽象乡民交给脚本执行。
- 不引入会改变默认构建依赖图与 4 ms P95 的强制脚本运行时；不因脚本破坏 `wb_core` 仅依赖 `std` 的约束。
- 不在首版就做节点图编辑器/可视化编程 IDE；不在未有玩法验证前做在线天梯/账号系统。
- 不静默忽略脚本错误或哈希不符；不做 `serde(default)` 式假迁移（术语表 T47 禁令）。
- 不照搬 Halite/Screeps 的"每玩家 fork/墙钟超时"到主世界。

---

## 7. 备选方案 A/B/C/D 对比与推荐（供 `debate.md`）

| 方案 | 内容 | 收益 | 成本 | 风险 | 确定性/性能影响 | 建议阶段 |
|---|---|---|---|---|---|---|
| **A：无** | 不做任何新东西，维持现状（仅 RON 规则 + 内置效用/FSM） | 零成本零风险 | 0 | 失去 UGC/竞技外延；Mod 只能改数据不能改策略 | 无 | 基线对照 |
| **B：仅内置规则 DSL/行为树 + Mod 数据** | 完善现有 RON 规则 DSL（关系/`when`/状态表/可配效用参数），做校验器、可视化编辑器与 Mod 覆盖（叠加/禁用/覆盖字段），不执行代码 | 安全、确定、可回放；覆盖大多数生物与 Mod 数值需求；可与现有校验/热重载体系无缝 | 中低（编辑器 + 校验 + 文档） | 表达力上限：无法做跨刻策略/学习/竞技 bot；选项面板复杂后难维护 | 无额外运行时；仅数据编译/校验 | **现在（M1–M3）** |
| **C：数据 DSL + 可选沙箱脚本钩子** | 在 B 基础上新增 `wb_script`（feature 关闭），仅英雄/神话生物/派系领袖/Mod 可挂脚本；`on_spawn/think/on_event/on_cycle`；只读 `WorldView` + Intent；燃料/操作数/内存/调用上限；Rhai 或 mlua+Luau 单方案；确定性回放与调试面板；无竞技场 | 打开表达力上限：跨刻记忆、策略、Mod 改写决策；为 D 打地基；不影响默认构建/性能 | 中（1–2 人周原型 + 测试 + UI；维护一个运行时 + ABI 文档） | 沙箱/确定性细节多；API 稳定性需要治理；作者门槛高于数据 DSL；可能被滥用为"万能绕过"（需 Intent 校验） | 默认关闭时无影响；开启时仅少量实体，0.2–0.4 ms/4 ms 预算内 | **核心稳定后（约 M4+）**，先原型验证 |
| **D：开放编程对抗玩法平台** | 在 C 基础上：WASM ABI（语言无关）+ `wb_headless arena` 无头对局/锦标赛 + 回放/观看器 + ELO/OpenSkill/赛季/幽灵 + 种子挑战 + ModHub 脚本包治理 + 教学与模板 | 形成"无上帝/AI 对抗"玩法与创作者生态；可复用全部确定性/回放基础设施；潜在长尾内容 | 高（数月；跨 App/UI/协议/安全/社区运营） | 需求不确定（玩家是否愿意写代码）；安全与审核成本；维护多语言 ABI/工具链；分散主线资源 | 独立模式可放宽预算；主世界仍按 C 限制 | **验证需求后（后置，独立里程碑）** |

**推荐（供辩论）**：
1. **立即采纳 B 的"端口预留"部分**：在《02》/《05》中显式写清"脚本层为可选扩展，阶段 4b 预留、内核零依赖、只读视图 + Intent 输出"，并把钩子/预算/内容哈希写进设计约束——即使最终不做 C，这组约束也能让数据规则层更清晰（例如把 RON 的 `when`/状态表收敛为可被脚本复用的视图类型）。
2. **C 作为条件性后续**：仅当"数据 DSL 无法满足的英雄/派系/Mod 策略需求"出现（例如创作者要求"会记仇、会谈判、会设伏"的 AI，或 Mod 作者要求改写行为），以 `exploration.md` §4.4 的接口草案做 2 周原型（Rhai 与 Luau 各一版），用实验数据（性能、确定性、调试体验、作者上手时间）在 `debate.md`/`verdict.md` 裁决具体运行时。原型不进入主线默认构建。
3. **D 严格后置**：先以"种子挑战/脚本分享"这类零平台成本的形式验证需求（例如允许加载本地脚本包并回放），若确实有玩家群，再立项做 WASM 竞技场与 ELO/幽灵；不要先建平台后找玩家。
4. **反方最强论据（辩论时须正面回应）**：① 脚本层会稀释"每个生物都有自己的理由、可点开查一生"的核心卖点——黑箱脚本人物反而破坏可解释性；② 现有 9 阶段 + 确定性 + 可回放是《新世界盒》的核心资产，任何脚本运行时都会引入跨平台浮点/GC/版本漂移的长尾 bug；③ 《01》把 Mod 脚本列为 MAY，主线资源应优先"可玩闭环"；④ 脚本玩家是极小众，Gladiabots/Screeps 的成功不能直接外推到上帝沙盒玩家。对应回应：默认关闭 + 只读视图/Intent 约束 + 少量实体 + 数据 DSL 优先 + D 独立模式后置；若这些回应不能说服，则只做 B。

---

## 8. 关键待验证问题（供 experiment.md / debate.md）

1. **运行时基准**：在目标机器（Windows 11）上测 Rhai 1.27、mlua 0.12（Luau 与 Lua 5.4）、wasmi 2.0.6、wasmtime 51 的：空钩子调用、50 条指令的 `think`、视图编码/解码（10/50/100 个 `EntityObs`）、实例创建/恢复、每实例内存；给出 µs/调用与 MiB/实例。
2. **跨平台确定性**：同脚本在 wasmi（`floats(false)` + 定点）与 wasmtime（`cranelift_nan_canonicalization`）下是否逐位一致；Rhai 的整数/浮点/Map 遍历顺序；Luau 的 `pairs`、`math.random`、GC 终结器与 `table` 迭代顺序。
3. **墙钟熔断策略**：若主世界使用墙钟熔断，如何保证回放一致（记 Fact + 标记不可保证 / 重放时放宽阈值 / 仅禁用不改变本 tick 输出）？需要产品裁决。
4. **脚本状态大小与存档**：不同运行时每实例状态导出大小（全量内存 vs 显式 KV）；对 `world_hash` 与存档峰值的影响；ABI 迁移用例。
5. **视图构造与信息泄露审计**：按 H2 构造 `WorldView` 的耗时；脚本能否通过 `host` 导入或序列化边界读到未感知实体；编写"隔山""黑暗""听而不见"三类越权测试。
6. **阶段 4b 的并行化**：单线程 0.2–0.4 ms 预算在默认档/大档是否够用；若不够，按 `entity_id % PARTS` 分区（每分区独立 guest 实例/状态）是否保持 `intent_reverse_invariant`。
7. **作者上手成本**：找 2–3 名非核心开发者分别用 RON 规则、Rhai、Luau 实现"狼群包抄+首领撤退"或"派系领袖议和"要多久、在哪卡住；验证是否值得做节点图编辑器。
8. **LLM 离线生成脚本**：用 LLM 生成 Rhai/Luau/RON 并由编译+沙箱试跑的成功率/错误类型/成本；确认绝不进入 tick；评估提示注入与审核流程。
9. **Mod 治理与安全**：脚本包下载默认禁用、哈希/签名、AI 披露、版本兼容矩阵的流程能否复用 `31-neomodloader` 的结论；沙箱逃逸评审清单（含 Rust host 回调 unwind、panic、内存耗尽）。
10. **需求验证（针对 D）**：上帝沙盒玩家对"写 AI 对抗/无上帝观战"的兴趣强度；是否先用"种子挑战 + 本地脚本回放"轻量验证，再决定是否做竞技场/天梯。
11. **存档与内容哈希**：脚本 `content_hash`、`abi_version`、`runtime` 字段在存档头/Mod manifest 中的最小集；哈希不符/缺失的默认行为（拒绝 vs 禁用并提示）。
12. **与 I-02/I-03 的边界**：若 I-02（极小决策模型）落地，其推理与脚本输出同一 `Intent` 类型时的优先级/预算归属；若 I-03（完备内容 API）落地，manifest/校验/热重载/版本化应由 I-03 统一提供（I-01 只定义脚本专属字段）。

---

## 9. 参考来源与证据锚点

### 9.1 外部网页（均 2026-12-17 抓取；快照在 `web_refs/idea-01/`）

- Screeps 文档：`https://docs.screeps.com/cpu-limit.html`（页面标注 Last updated Dec 16, 2026；快照 `screeps-docs-cpu-limit.html`）——CPU 20 ms 基准/100 ms 例、bucket 10,000、单 tick 透支 ≤500、`Game.cpu.tickLimit`。
- Screeps 文档：`https://docs.screeps.com/game-loop.html`（`screeps-docs-game-loop.html`）——tick 三段、命令下一 tick 生效、冲突优先级、全局作用域每刻清空。
- Screeps 文档：`https://docs.screeps.com/global-objects.html`（`screeps-docs-global-objects.html`）——`Memory` JSON ≤2 MB、`RawMemory`、存 ID 不存活对象。
- Screeps 文档：`https://docs.screeps.com/api/`（`screeps-docs-api.html`，666 个 `id` 条目）——`Creep.move/moveTo/say/harvest/attack`、`StructureSpawn.spawnCreep`、`StructureTower.attack`、`Room.find`、`Game.getObjectById`、`Game.cpu`。
- Screeps 文档：`https://docs.screeps.com/simultaneous-actions.html`、`creeps.html`、`scripting-basics.html`（`screeps-docs-simultaneous-actions.html` 等）——同管线最右优先、同方法末次优先；50 部件、1500 tick 寿命；疲劳。
- Screeps 文档：`https://docs.screeps.com/architecture.html`（`screeps-docs-architecture.html`）——Node.js `vm.runInContext`、独立 fork、超时杀 fork 重建上下文。
- Screeps 商店页：`https://screeps.com/arena/`（`screeps-arena.html`）——World（持久 MMO、20 CPU 起步、独立限 CPU 分片）vs Arena（1v1、赛季/评分、异步 PvP、快节奏）；"Other languages are supported via WebAssembly: C/C++, Rust, TypeScript, Go, C#, F#, Kotlin, Swift, D, Pascal, Zig"。
- Robocode：`https://robocode.sourceforge.io/docs/robocode/robocode/Robot.html`（`robocode-api-robot.html`）——`ahead/turnRight/fire` 阻塞语义、`onScannedRobot`、`scan`、`setAdjustGunForRobotTurn`/`setAdjustRadarForGunTurn`/`setAdjustRadarForRobotTurn`、`getTime`。
- Robocode：`https://robowiki.net/wiki/Robocode/FAQ`（`robocode-faq.html`）——每回合 10,000 次 `getXXX()` 禁用、异常禁用、阻塞 vs setter+`execute()`。
- Book of Robocode：`https://book.robocode.dev/appendices/quick-reference.html`（`robocode-book-quick-reference.html/.txt`）——速度/转向/枪温/子弹速度/伤害公式；`.../radar/radar-basics.html`（45° 弧、1200 长度）；`.../energy-and-scoring/energy-as-a-resource.html`（0.1 power 速度 19.7、0 能量禁用）。
- Robocode 1.10.1 说明：`https://robocode.sourceforge.io/docs/ReadMe.html`（`robocode-readme.html`）——Robocode 专属安全层、Java 24 后重构。
- Robocode Tank Royale：`https://github.com/robocode-dev/tank-royale` README（`robocode-tank-royale-readme.html`）——WebSocket 协议、四种官方 Bot API、Battle Runner、Rumble、Apache-2.0。
- Gladiabots Wiki：`https://wiki.gladiabots.com/index.php?title=BotProgramming_Basics`（`gladiabots-wiki-BotProgramming_Basics.html`）——节点类型、逆时针 DFS、每 tick 一动作、求值瞬时、调试窗口、AI 命名。
- Gladiabots Wiki：`...?title=Conditions_and_actions`（`gladiabots-wiki-Conditions_and_actions.html`）——目标四步评估、`any/all` 选择器、invert。
- Gladiabots Wiki：`...?title=Matchmaking_rules`、`...?title=Leagues_and_league_score`（`gladiabots-wiki-Matchmaking_rules.html` 等）——ghost 异步、最近 200 幽灵 ±100/±200…、Elo 起始 3000、K 50→20。
- Gladiabots 官网：`https://gladiabots.com/`（`gladiabots-home.html`）——JSON-LD 定位。
- WarriorJS：仓库 `https://github.com/olistic/warriorjs`（commit `db6c17c…`，`repos/idea-01/warriorjs`）——`libs/core/src/loadPlayer.ts:10-72`（`vm.createContext`、`timeout: 3000`、`new Player()`、`playTurn`）；`docs/player/gameplay.md`、`abilities.md`、`turn-api.md`、`space-api.md`、`scoring.md`；README（JS/TS、towers、`@warriorjs/cli`）。
- Halite III：仓库 `https://github.com/HaliteChallenge/Halite-III`（commit `e1050ee…`，`repos/idea-01/halite3/game_engine/`）——`config/Constants.hpp:19-52`（16 玩家、48×48、MAX_TURNS 400–500、能量常数）、`config/NetworkingConfig.hpp:12-14`（2000 ms、名字 30 字符）、`networking/common/Networking.cpp:70-166`（初始化/回合协议、30 s 初始化超时）、`core/command/Command.hpp:19-23`（m/g/c）、`core/HaliteImpl.cpp:20-22,141`（回合数插值、主循环）、`core/Halite.hpp`（`std::mt19937 rng`）；README（Two Sigma、多语言 bot）。
- Lux AI S2：`https://github.com/Lux-AI-Challenge/Lux-Design-S2` README（`lux-s2-readme.md`）与 `kits/README.md`（`lux-s2-kits-readme.md`）、`kits/python/README.md`（`lux-s2-kits_python_README.md`）——`early_setup`/`act`、1000 步、64×64、动作队列与耗电、`remainingOverageTime`、Kaggle 提交自检、NeurIPS 2023。
- microRTS：仓库 `https://github.com/santiontanon/microrts`（commit `72f2fd9…`，`repos/idea-01/microrts`）——`README.md`（确定性/实时/同时行动/时长动作/部分可观测/年度竞赛/2025-08-11 弃更）、`src/ai/core/AI.java`、`src/ai/core/AIWithComputationBudget.java:16-31`（TIME_BUDGET 100 ms、ITERATIONS_BUDGET 100）、`src/rts/UnitAction.java:29-59`（6 类动作/方向/duration）、`src/rts/Game.java:126-140`（主循环）、`src/rts/GameSettings.java:46`（maxCycles=5000）、`src/rts/PartiallyObservableGameState.java`。
- Neural MMO 2.0：`https://neuralmmo.github.io/_build/html/rst/api.html`（`neuralmmo-docs-api.html/.txt`）——PettingZoo 接口、`nmmo.Agent.__call__(obs)`、动作字典、`state()`、默认 1024×1024/2048 agents/1024 NPC/8192+ 步（v1.5）；`.../rst/landing.html`（`neuralmmo-docs-landing.html`）——8 职业、市场、战斗、OpenSkill；仓库 `https://github.com/NeuralMMO/environment` README（`neuralmmo-readme.md`）。
- CodeCombat：`https://codecombat.com/`（`codecombat-home.html`）——530 关卡、AI League、CodeCombat Worlds（Roblox Lua）、AI HackStack；仓库 `https://github.com/codecombat/codecombat` README（`codecombat-readme.md`）；Aether README `https://github.com/codecombat/aether`（`codecombat-aether-readme.md`）——lint/transformation/sandboxing/instrumentation/time-travel debugging、解释器。
- CheckiO：`https://checkio.org/`（`checkio-home.html`）——Python/TypeScript 任务、分析他人解法、Empire of Code、100+ 学校。
- Voyager：`https://arxiv.org/abs/2305.16291`（`voyager-arxiv.html`；arXiv:2305.16291v2）——自动课程、可执行代码技能库、迭代提示（环境反馈/执行错误/自验证）、GPT-4 黑盒。
- Node.js：`https://nodejs.org/api/vm.html`（`nodejs-vm.html`）——"The node:vm module is not a security mechanism. Do not use it to run untrusted code."；`https://nodejs.org/api/permissions.html`（`nodejs-permissions.html`）。

### 9.2 Rust 运行时文档与版本（crates.io API 2026-12-17 查询；官方文档站/docs.rs 同日抓取）

- `wasmtime 51.0.1`（发布 2026-12-05；`wasmtime-config.html`、`wasmtime-store.html`、`wasmtime-limiter.html`、`wasmtime-README.md`）：`Config::consume_fuel`、`cranelift_nan_canonicalization`、`epoch_interruption`、`Store::set_fuel`、`StoreLimitsBuilder::memory_size/table_elements/instances/trap_on_grow_failure`。
- `wasmi 2.0.6`（发布 2026-12-11；`wasmi-README.md`、`wasmi-config.html`、`wasmi-limits.html`）：确定性、燃料计量、`no_std`、两次审计、`Config::floats/fuel_cost/enforced_limits`、`StoreLimitsBuilder`。
- `mlua 0.12.3`（发布 2026-11-22；`mlua-README.md`、`mlua-lua.html`）：Lua 5.1–5.5/LuaJIT/Luau；`sandbox`（Luau）、`set_memory_limit`、`set_interrupt`（Luau）、`set_hook`、`new_with`/`unsafe_new` 标准库控制；`luau-sandbox.html`（Luau 官方沙箱页）。
- `rhai 1.27.0`（发布 2026-10-21；`rhai-README.md`、`rhai-engine-docs.html`、`rhai-book-safety-max-operations.html`、`rhai-book-safety-limits.html`）：1M 次迭代 0.14 s（自述）、grain 1.8–2×、`set_max_operations`（默认 0 不限）、`set_max_call_levels/expr_depths/string_size/array_size/map_size/modules/variables/functions`、`on_progress`、禁用循环/关键字、不可变 Engine、不 panic/Miri。

### 9.3 蓝图与既有报告锚点

- `synthesis/ideas/IDEAS_REGISTRY.md:5` — I-01 登记（设想、价值、风险、关联章节 02/05/20/23、状态 open）。
- `synthesis/ideas/README.md:7-13` — 流程与字数要求（探索报告 ≥6000 字、真实来源锚点、原则"不为新奇而采纳"）。
- `synthesis/blueprint/SHARED_CONTEXT.md:12-21` — 已锁定方向（Rust 内核独立 crate、Bevy 视图、数据驱动、蓝图 19 份 v0 文档与新增章节 20/23）。
- `从零开始的全新worldbox文档大全（也是最初的草案）/01-需求与约束.md:36-37`（H2 感知受限、H3 决策可解释）、`:98-113`（WON'T 与 MAY：Mod 脚本接口（Lua/RON 回调））。
- `.../02-技术栈与架构.md:27-60`（workspace 与依赖方向、`wb_core` 仅 `std`、`wb_sim` 允许依赖）、`:62-160`（SoA/Generational index、名册/地图/保管）、`:165-185`（模拟线程九阶段）、`:187-194`（确定性六条）、`:214-237`（RON 内容与 `validate`/`data_hash`）。
- `.../05-生物与神话生物AI.md:21-72`（九阶段统一循环与记录生命周期）、`:143-194`（效用公式、迟滞、硬约束抢占、稳定排序与冷却）、`:196-206`（FSM/BT/GOAP 取舍：行为树不用、GOAP 不用）、`:208-247`（关系 RON 与 `when`、对称性校验）、`:310-419`（六种神话生物状态表）。
- `.../12-确定性存档与重放.md:29-60`（八阶段与截止点）、`:119-155`（`OrderKey`、合并与三条不变性测试）、`:212-256`（Command 与 `seq` 去重/作废）、`:420-447`（replay 命令、`world_hash`）。
- `.../13-性能工程与基准.md:30-60`（预算表与阶段预算分解：默认档 4 ms、planning 0.80 ms 等）。
- `reports/12-mindustry/SUMMARY.md`（逻辑块 `LExecutor` 单步 VM、`ipt=1`/`maxInstructionScale=5`、revision JSON 迁移、`content header` 重映射）。
- `reports/15-ss14-docs/SUMMARY.md`（ECS 硬边界、定向事件、YAML 多父继承 + partial 覆盖、Toolshed/VV、EntityTable 可种子化随机选择器、HTN 时间切片）。
- `reports/14-space-station-14/SUMMARY.md`（定向事件分发表、系统拓扑排序、3 ms 大气预算跨帧状态机、HTN 4 ms/128 NPC 配额、PVS）。
- `reports/31-neomodloader/SUMMARY.md`（事务式启用计划、两段加载、Roslyn 运行时编译、资源 VFS、新下载默认禁用、`SerializedCustomData`、无法卸载已加载 Mod）。
- `reports/32-worldbox-mcp/SUMMARY.md`（主线程有界调度器、三原语+发现先行、多智能体会话 4 角色 10 权限位/迷雾/回合门、反射缓存、阻塞 I/O 离帧）。
- `reports/08-dwarfcorp/SUMMARY.md`（`Task`+协程行为树 `Act`、能力表驱动加权 A*、可解释心情链、预算事件导演）。
- `reports/27-neighborly/SUMMARY.md`（概率考虑式人生事件、`EventConsiderations` 外部追加、可逆特质效果束、数据驱动定义编译器、无 Story Sifting）。

---

## 10. 术语对齐

| 本报告用法 | 统一术语（TERMINOLOGY_GLOSSARY） | 说明 |
|---|---|---|
| 逻辑刻 / tick | T02 逻辑刻（tick） | 不把渲染帧叫 tick；"帧"只指渲染 |
| 每刻预算、燃料/操作数 | T13 帧预算（FrameBudget） | 脚本预算归属单步预算的一部分；WASM fuel/Rhai ops 是确定性工作量预算 |
| 意图 Intent | T33 命令（Command）/ 意图（Intent） | 脚本输出的是 Intent；外部输入/网络叫 Intent（网络侧）与 Command（内核入队） |
| 只读视图 WorldView | T28 定向事件 / 查询（Query） | 本报告新词，指按 H2 过滤的只读快照，不取代术语表条目 |
| 脚本绑定 / 钩子 / 脚本层 | T123 脚本绑定、T122 钩子（Hook） | 脚本层为可选 `wb_script`；钩子如 `on_spawn/think/on_event` |
| 规则 DSL | T124 规则 DSL（RuleDSL） | 现有 RON 关系/`when`/状态表属数据规则层 |
| 行为树 / 节点图 | T88 行为树（BehaviorTree） | 《05》明确自研默认不采用为宏观代理范式 |
| 回放 / 校验和 / 内容指纹 | T45 回放、T46 状态校验和、T48 内容指纹 | 脚本包用 `content_hash`；状态用 `world_hash` |
| 模组 / 模组商店 | T121 模组、T131 模组商店（ModHub） | 脚本包随 Mod 分发时遵循 `31-neomodloader` 治理 |
| 费用/燃料 | （新增建议）脚本燃料（ScriptFuel） | 建议主进程在术语表增补，避免与"帧预算"混用 |
