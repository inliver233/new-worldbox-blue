# I-09 探索报告：生物编程竞技场——规则积木、数据 DSL 编译式竞技场、WASM 脚本与 LLM 代理人格

> - 议题：I-09（天马行空实验室）｜阶段：exploration（中断恢复后完成）｜日期：2026-12-17
> - 范围：在 I-01（行为脚本/可编程 API）裁决 B（数据 DSL，C-lite 与 D deferred；`synthesis/ideas/I-01-scriptable-creature-api/verdict.md:9-23`）的边界内，探索“把生物/单位编程做成**独立竞技场玩法**”的四条路线（A 可视规则积木、B 数据 DSL 编译式竞技场、C WASM 脚本竞技场、D 外部 LLM 代理人格）及其 16 个概念、与蓝图契约的整合点、性能/成本模型、原型验证计划、风险与辩论题。本报告**不推翻** I-01 裁决，也不解禁 `SCRIPT`（`0x0004`）或不创建 `wb_script`。
> - 本地锚点：`synthesis/blueprint/CONTRACTS-R0.md` v0.3.1（下称 R0：`C-02/SYS-0004` 行 198、`C-03/CRATE-06` 行 475、`C-03/TYPE-13` 行 541、`C-03/TYPE-14` 行 542、`C-03/TYPE-19` 行 547、`C-04/BUD-SCRIPT` 行 707、`C-04/GATE-13` 行 757、§3.1 行 514–517、§3.1.1 行 519–521、`C-04/GATE-02` 行 746）；`synthesis/blueprint/SHARED_CONTEXT.md` §7（行 67 脚本五条硬约束）、§8（行 79 D-09、行 88 M-05、行 102 M-08-2、行 104 M-08-5）、§12（行 140 T-28 许可红线、行 132 T-20、行 142 T-30）、§13–§14（M-10/M-11）；草案 `23-多人联机与Mod架构.md` §4（行 665–767）、§5.2（行 785–787）；`prototype/script-bench/`（`results/summary.txt`、`results/probe.txt`、`README.md`）；`prototype/ai-bench/README.md`（行 61–79）；`synthesis/blueprint/evidence-ledger.md`（EV-P25–EV-P28 行 445–454、行 555）；实现仓库 `E:/新worldbox项目调查/game`：`crates/wb_api/src/command.rs:101`（`IntentKind` 9 个白名单变体）、`crates/wb_headless/src/cli.rs:1`（子命令仅 `scenario|bench|version|list`）、`crates/` 下 13 个 active crate（无 `wb_script`）；既有裁决 `I-01/verdict.md`、`I-02/verdict.md`、`I-03/verdict.md`、`I-04/verdict.md`、`I-05/verdict.md`、`I-06/verdict.md`。
> - 外部资料：`web_refs/idea-09/SOURCES.md`（2026-12-17 经代理只读抓取，11 项新快照 W09-01…W09-11：Blockly、CodinGame、Colobot、Terraria Wiring、Autonauts、The Farmer Was Replaced、Screeps: Arena Steam、Minecraft Code Builder、Bot Bowl、GitHub 检索、Veloren GitLab；失败/未采用 6 条如实记录）；并复用 `web_refs/idea-01/` 的 Screeps、Gladiabots、Robocode、WarriorJS、Halite III、Lux AI S2、microRTS、Neural MMO、CodeCombat/Aether、CheckiO 及 wasmi/wasmtime/Rhai/mlua 文档快照。未运行任何被调研项目。
> - 证据口径：蓝图/原型锚点写 `文件:行号` 或行内编号；网页写 URL＋抓取日期＋快照文件；推断与归纳分别标 `[推断]`/`[归纳]`，项目自述标 `[自述]`，未核验处标 `[待验证]`，成本/外推数字标 `[估算]`/`[推算]`。全文采用《新世界盒》统一术语（逻辑刻 tick、意图 Intent、命令 Command、帧预算、回放、原型、规则 DSL、竞技场 Arena、幽灵 ghost、燃料 Fuel 等）。

---

## 0. 结论速览（先给判断，后文给证据）

### 0.1 四条路线选项

- **路线 A「可视规则积木」——可视化/卡牌化编程前端（Block Builder / Card Deck）**：不做代码执行，把编程做成**互锁积木**或**条件卡+动作卡牌组**（参考 Blockly 自述"interlocking, graphical blocks to represent code concepts"、`web_refs/idea-09/blockly-github.html`；Autonauts 自述"teaching them via Scratch-style programming"、`autonauts-steam.html`；Gladiabots 的"条件/动作节点图 + 每 tick 只执行一个动作 + 逆时针 DFS 取首个有效动作"`web_refs/idea-01/gladiabots-wiki-BotProgramming_Basics.html`、`Conditions_and_actions.html`）。前端只产出**结构化数据**（闭集积木/卡牌 AST），编译到统一 Arena IR（见 B），天然无代码安全风险、无砂箱开销、天然确定性。代价是编辑 UI 成本（4–8 人周 `[估算]`）与表达力上限（单步反应式为主）。它最适合**面向普通玩家的首发入口**与课程教学（Colobot、Code Builder、The Farmer Was Replaced 均以"可编程载具/代理"降低门槛，`colobot-github.html`、`minecraft-wiki-codebuilder.html`、`farmer-was-replaced-steam.html`）。
- **路线 B「数据 DSL 编译式竞技场」——独立 Arena 模式（Data-DSL Arena）**：新增一个**与主线隔离的独立玩法模式**：双方/多方提交 `ArenaPack`（闭集规则 DSL/牌组/积木 AST + 元数据，RON），加载期经 I-03 阶段 0–5 校验并编译为 Arena IR；在独立种子、独立存档、独立预算（不计入主线 4 ms）的竞技场模拟中运行（固定 10 Hz 或回合制），每刻/每步按"只读 Observation → 闭集动作/Intent → 刻末 `OrderKey` 裁决 → 下一 tick 生效"求值，产出可逐字节重放的回放与 `StateHash`；配课程/关卡、本地 ELO 与幽灵对战、观战器与共享包 `content_hash`。它**完全落在数据层**：不建 `wb_script`、不解禁 `SCRIPT`、不执行任意代码，把编程对抗品类已收敛的骨架（Screeps/Robocode/Halite/Lux/microRTS 的"只读视图→意图→刻末裁决→硬预算→确定性回放"；I-01 exploration §0 第 1 条）用本项目已有的数据契约承接。成本最低（3–5 人周起 `[估算]`）、风险最小，是**首发主路线**。
- **路线 C「WASM 脚本竞技场」——wasmi 默认可选后端（WASM Arena）**：在 B 的 Arena IR 之外，允许 `ArenaPack` 里携带**WASM 模块**作为单位/队伍决策程序；按 M-05（`SHARED_CONTEXT.md:88`）与 R0 §3.1.1（行 521）、`BUD-SCRIPT`（行 707）口径：**wasmi 为确定性默认后端（`consume_fuel(true)` + `floats(false)`），wasmtime 仅离线/竞技场加速，Rhai 仅点缀（≤~20 次/tick）**。它提供真正的"任意语言写 AI"生态（Screeps 商店页自述通过 WebAssembly 支持 C/C++、Rust、Go、C# 等十余种语言，`web_refs/idea-01/screeps-arena.html`；CodinGame 首页 2026 版定位已改为"the arena for engineering agents"，`codingame-home.html`），但带来工具链、沙箱、确定性与内存成本：`script-bench` 实测 wasmi 单次 think 0.42 µs、1000 单位/刻 0.445 ms、4000 单位/刻 1.474 ms，而**每实体一 wasm 实例需 69.6–79.2 KiB**（4000 实例 ≈272/309 MiB 不可行）、实例创建 32.4 µs（不可进热路径）、默认 `LazyTranslation` 首调额外 +2905 fuel（`prototype/script-bench/results/summary.txt:106-116`、`probe.txt:13-15`）。因此 C 只作为**独立竞技场里的可选 feature（默认关）**，**不进入主线**、**不创建 `wb_script`**；作为 `wb_arena` 的 `wasm` feature 或 `wb_headless` 的可选后端延后评估（4–8 人周 `[估算]`）。
- **路线 D「外部 LLM 代理人格」——离线可选（LLM Agent / Caster）**：让外部 LLM（或自动化 agent）作为**选手/教练/解说**参与竞技场。依据 24 章与 I-05 裁决（LLM 仅作可选的叙述/声音层、`effects_enabled` 默认关、`NarrativeRecord` 录制回放、Narrative 不入 `world_hash`、`SHARED_CONTEXT.md:104-105`；`I-05/verdict.md:10`），以及 CodinGame 2026 首页的"engineering agents"定位与 Bot Bowl 提供 Web 服务器/Docker 镜像供 bot 对抗（`botbowl-readme.md`）的外部趋势：D 只能以"**离线的、录制的、默认关闭的**"形态存在——① 解说员（把回放事件→模板叙述，可选 LLM 润色）；② 赛后教练（读 trace 给建议，不写世界）；③ 外部代理（把 Observation JSON 喂给外部进程/LLM 拿回动作，全程录制，只作娱乐/研究，不进排名、不进主线、不参与裁决）。成本 1–2 人周原型 `[估算]`；**驳回**其进入主线、进入排名或直接写世界。

### 0.2 推荐路线

**推荐：A + B 首发（共享同一 Arena IR：积木/卡牌/文本三种前端编译到同一闭集 IR）→ C 作为可选 wasmi 后端（独立 `wb_arena` 的 feature，默认关，条件重访）→ D 仅离线可选（解说/教练/代理，默认关、全程录制）。**

- **该做（P0，建议 adopted，进入独立排期/后置里程碑，不挤占主线 M 里程碑）**：
  1. **B-核心**：`ArenaPack`/`ArenaScenario`/`RulesetDef` 数据 schema + `Arena IR` 编译器 + `ContentDiagnostic` + `content_hash`（复用 `wb_core::blake3`，M-14 ①）→ 独立 arena 模拟（精简闭集原语、10 Hz/回合制、派生 RNG `derive_seed(world_seed, ARENA, ...)`）→ 确定性回放与 `StateHash`/`world_hash` 校准 → 无头入口 `wb_headless arena`（`crates/wb_headless/src/cli.rs:1` 目前仅 `scenario|bench|version|list`）；
  2. **A-lite（前端首发）**：**卡牌/牌组规则编辑器**（表单/文本牌组码）与**积木 JSON 导出/编译后端**（先做 schema + 编译 + 往返测试，编辑器 UI 视需求后置）；模板库（10–20 套 starter 包）；
  3. **课程/关卡/挑战**（AR-07）：10–20 关数据化关卡 + 隐藏测试种子 + 无头判分；
  4. **观战/回放最小版**（AR-05）：复用 I-06 P0 时间轴与 12 章回放思路，`wb_app` 只读观看器；
  5. **本地 ELO 与幽灵**（AR-14）：纯 Rust 公式 + 本地档案文件，不入档、不入 `world_hash`；
  6. **燃料/预算与共享包校验**（AR-09/AR-06）：确定性工作量计数（不是墙钟），共享包默认禁用/先试跑后启用。
- **延后（P1/P2，deferred，附 go/no-go 条件）**：
  - **C（WASM 脚本竞技场，wasmi 默认 / wasmtime 离线加速）**：需满足——A/B 已上线并有真实创作需求（≥5 个数据 IR 无法表达的竞技场程序）、独立 `wb_arena` crate 排期（4–8 人周）、R0 v0.4 变更登记、**跨平台逐位一致**与"分区单实例 + 每实体固定状态区"原型通过、`floats(false)`/燃料策略版本入档；否则不做。
  - **完整积木编辑器 UI**（Blockly 类 WebView 或自研节点图，4–8 人周）：等 A-lite 的牌组/模板使用数据证明低门槛入口不足再评估。
  - **社区赛季/在线天梯/分享平台**：只做本地锦标赛与导出排行榜（`wb_headless arena --tournament`），在线账号/服务器/运营不做。
  - **Arena→World 导出**（AR-15）与 **WASM 包**：等 I-03 P1 Mod overlay 稳定后评估。
  - **观战解说/教练的 LLM 版本**（AR-12）：先模板解说，LLM 仅离线原型。
- **驳回（not doing）**：
  - 解禁 `SCRIPT`（`SYS-0004`）或创建 `wb_script` crate、公开脚本 ABI（与 R0 `C-03/CRATE-06` 行 475、`C-04/GATE-13` 行 757 冲突；I-01 裁决不变）；
  - 每实体一个 wasm 实例（`script-bench` 实测 69.6–79.2 KiB/实例，4000 实例 ≈272/309 MiB，不可行；`EV-P27`）；
  - Rhai 进竞技场/高频调用（16.2 µs/次，1000 单位 16.78 ms/tick，仅点缀 ≤~20 次/tick；`EV-P25`/`EV-P26`）；
  - LLM/外部代理直接写世界、参与胜负裁决、进入排名或 `world_hash`（违反 24 章与 M-08-2/M-08-5 边界）；
  - 用墙钟超时（Halite 式 2000 ms）或外部子进程 stdin/stdout 作为排名依据（不可确定复现；仅可作"娱乐非确定性分支"且不入回放/排名）；
  - 把竞技场预算计入主线 4 ms 帧预算（`BUD-SCRIPT` 当前恒 0，`BUD-ARENA` 须独立键、不进 13/23 主线预算）；
  - 首发即做在线账号/天梯服务器/赛季运营。

### 0.3 关键判断（十条）

1. **独立模式是红线，不是建议**。`R0` 把主线冻结为 1024²/2048² 默认档、4 ms 步内预算（CA 1.79 ms + 规则 0.35–0.7 ms；I-01 verdict 行 28、`EV-P01`）、`world_hash`/`StateHash` 节奏（M-08-2，`SHARED_CONTEXT.md:102`）与 13 个 active crate + 1 保留 `wb_script`（R0 行 466、514）。竞技场必须有自己的**种子、存档容器、回放容器、预算键与 tick 循环**，不写主线世界、不进主线 `world_hash`、不改主线 `freq.ron` 与 `content_hash` 语义；"关 = 零调用、零内存、零依赖"（`wb_sim`/`wb_app`/`wb_headless` 默认不依赖 `wb_arena`，沿用 `GATE-02`/`GATE-13` 的依赖方向断言思路）。
2. **A/B 共享一个 Arena IR 是成本与生态的关键**。三种前端（积木 AST、卡牌/牌组、RON/文本规则）与 WASM（C）都只是"IO 适配层"，执行语义唯一：闭集条件/选择器/动作/记忆槽位 + 只读快照 + 刻末 `OrderKey` 裁决。这避免"积木一套语义、卡牌一套语义、脚本一套语义"的三倍维护；也让 I-01 探索中反复提到的"每刻 API = 查询（只读）+ 意图（声明式命令）"（`I-01/exploration.md:12`）与蓝图"并行阶段只产 Intent、串行阶段唯一写入"（`I-01/exploration.md:60`、R0 `C-02/STAGE-03/04/05` 行 179–181）在竞技场里原样成立。
3. **复用而不是重建**：`wb_api` 纯类型（`Observation`/`Intent`/`IntentKind` 9 白名单、`HookHost`；R0 行 541–547）、`IntentKind` 现有 9 变体（Move/Attack/Follow/Interact/Build/Produce/Trade/SetGoal/EmitSignal，`game/crates/wb_api/src/command.rs:101-120`）、`wb_data` 内容管线（I-03 P0：强类型 SSOT + `ContentDiagnostic` + `content_hash` + 阶段 0–5）、`wb_core::blake3`（M-14 ①，`SHARED_CONTEXT.md:170`）、派生种子 `derive_seed`（R0 行 455）、12 章回放/关键帧思路、I-06 P0 时间轴、I-05/24 的只读 Narrator 边界、I-04 "派生层不入档、不入哈希"原则。不新建同名类型（R0 行 552 禁止各章另起同名类型）。
4. **不解禁 `SCRIPT`、不建 `wb_script`，但把端口当接口契约来用**。`SYS-0004` 保持"保留未启用"（R0 行 198），`CRATE-06` 保持"保留名，不创建"（R0 行 475），`BUD-SCRIPT` 恒为 0（R0 行 707），`GATE-13` 保持"保留门禁部分已激活"（R0 行 757）。竞技场若落地，是 `wb_arena`（保留名提案）或 `wb_headless arena` 子命令，**不是** `wb_script`；其"只读视图 + Intent 白名单 + 派生 RNG + 失败回退"与 D-09（`SHARED_CONTEXT.md:79`）及 C-04 五条硬约束（`SHARED_CONTEXT.md:67`）同向。
5. **安全按信任分级**：数据 IR（积木/卡牌/RON）无代码执行，是首发与共享包的安全底座；WASM 才需要沙箱五件套（只读视图、白名单 host imports、fuel 计量、内存上限、epoch 硬超时；23 章 §4.4 行 704–728）；外部 LLM/进程只走录制代理，不直连对局。下载/导入的共享包默认禁用或需"先无头试跑 1000 tick"再启用（对应 NeoModloader"新下载一律禁用 + 首次安全确认"的教训，`I-01/exploration.md:250`、`I-01/debate-SUMMARY.md` 硬约束 9）。
6. **性能账已经算清：竞技场按规模选介质**。同一段最小 think 逻辑（96 B 视图、744 ops 路径）实测（`prototype/script-bench/results/summary.txt`、EV-P25–P28）：Rhai 16.2 µs/次（0.4 ms 子预算内仅 ≈22–25 次/tick）；wasmi 0.42 µs/次（≈810–1,085 次/0.4 ms；1000 单位/刻 0.445 ms、4000 单位/刻 1.474 ms）；wasmtime 0.13–0.15 µs/次（≈2,800–3,400 次/0.4 ms；4000 单位/刻 0.573 ms，但模块编译 2.58 ms、二进制约 17 MB、冷构建约 4 分钟）。而原生数据规则/效用 AI 只有 23.3–35.8 ns/决策（`ai-bench`：2000 实体效用 AI 45.1 µs/tick@think=1、规则查询 35.8 ns/query、2000 次/tick 70.3 µs，`prototype/ai-bench/README.md:65-70`）——**数据 IR 竞技场比 wasmi 便宜约 1–2 个数量级**，wasm 只在"真需要任意逻辑/语言无关"时才值得付 fuel 与实例内存的钱。
7. **每实体一 wasm 实例不可行，状态必须用固定状态区**：wasm 实例最小 1 页 64 KiB（wasmi 69.6 KiB、wasmtime 79.2 KiB/实例，`EV-P27`），实例创建 32.4 µs/10.3 µs 不可进热路径；可行方案是"每 worker/分区 1 个 `Store+Instance` + 每实体固定状态区（本逻辑 ≤64 B，4000 实体 = 256 KiB）按偏移传入"，或只为少量英雄/高手单位各建实例（40–200 个 ≈2.8–15.8 MiB）[原型口径·原型未迁移]。跨刻记忆因此是**每单位固定长度的 i32/i64 槽位**（如 8–16 槽），而非任意对象图——这同时让回放、序列化、状态比较都很便宜。
8. **确定性不是"用了脚本语言/数据包就自动有"**：必须同时满足固定步长、无墙钟、无外部 I/O、受控 RNG（`derive_seed(world_seed, ARENA, ruleset_id, tick, entity_id, salt)`，参照 R0 行 455 的用途标签模式）、**确定的中止条件**（燃料/操作数/规则求值计数，而不是毫秒）、稳定排序（输入按稳定 ID 排序、`OrderKey(tick, phase, priority, id)` 全序）、整数/定点（wasmi 已 `floats(false)`；Rhai 整数溢出默认报错；wasmtime 需 `cranelift_nan_canonicalization` 若用浮点——竞技场直接禁浮点）；运行时名 + 版本 + 配置（`CompilationMode`、fuel 单价、燃料上限）**必须写进回放元数据**（`script-bench` 结论 5/6，`EV-P28`）。
9. **留存靠"看得懂 + 改得动 + 有反馈"**：Gladiabots 幽灵异步 + Elo、Screeps: Arena 每赛季新场地"迫使你改写新代码"（`screeps-arena-steam.html`）、CodinGame league（Bronze→Silver）、CodeCombat 530 关与 Aether 的 time-travel debugging（`codecombat-aether-readme.md`）、WarriorJS 能力随关卡解锁（`repos/idea-01/warriorjs/docs/player/gameplay.md`）、The Farmer Was Replaced "Unlike most programming games the game isn't divided into distinct levels"（`farmer-was-replaced-steam.html`）——这些案例说明：**教学递进 + 可解释的失败（回放/调试/理由）+ 可分享的创作（哈希/幽灵/牌组码）** 比"开放一个 WASM 虚拟机"更能让普通玩家留下来。因此 P0 的首发列表里观战/回放/关卡/理由 trace 不能省。
10. **与 I-01 的关系要说清**：I-09 探索的是 I-01 裁决第 3 条所说的"后置（D：开放编程竞技场）"的**数据化、无脚本版**——即 I-01 辩论摘要里提到的"先以种子挑战/脚本分享这类零平台成本的形式验证需求"（`I-01/debate-SUMMARY.md`）；它**不**触发 I-01 C-lite 的四项重访条件（核心闭环稳定、DSL v1 冻结、≥5 真实用例、script-bench 达标与 6–9 人周排期），因为 B 路线不新增脚本 VM；只有当竞技场用数据 IR 验证了真实需求、并出现"数据 IR 表达不了的 ≥5 个用例"时，才回到 I-01 C-lite 或 I-09 C 的重访流程。

### 0.4 与既有裁决/方向的一致性核对

| 既有裁决/方向 | 关键口径 | I-09 推荐（A+B 首发，C/D 可选延后）如何遵守 |
|---|---|---|
| I-01 verdict（`I-01/verdict.md`） | B adopted；C-lite/D deferred；不建 `wb_script`、不公开 ABI；四类扩展 + 五条硬约束 | 首发全部是数据 IR（无 VM、无脚本）；不解禁 `SCRIPT`；C 仅在独立竞技场 feature 内延后评估，不进主线 |
| I-02 verdict（`I-02/verdict.md`） | B0：离线调参→可读 RON 权重表→纯 Rust 确定性求值；不引推理框架 | 竞技场数据 IR 可复用权重表机制；LLM 代理（D）不进决策/排名 |
| I-03 verdict（`I-03/verdict.md`） | P0 强类型 SSOT + RON + `ContentDiagnostic` + `content_hash` + 闭集 Patch；运行期不执行任意代码；P3 才评估可视化编辑器 | `ArenaPack` 走同一内容管线；积木只是前端 AST；完整积木编辑器视需求后置（对应 P3 条件） |
| I-04 verdict（`I-04/verdict.md`） | 派生摘要层不入档、不入 `world_hash`；不翻 R0 冻结档 | 竞技场回放/trace/排行/解说全是独立容器与派生层；不进主线存档 |
| I-05 verdict（`I-05/verdict.md`） | LLM 仅说书人声音，默认关；Director 只读；Narrative 不入 `world_hash` | 解说/教练（AR-12）沿用同一"只读事件 → 模板/LLM 润色 → 录制回放"边界 |
| I-06 verdict（`I-06/verdict.md`） | P0 只读回放观看+时间轴；P1 If-分支需 R0 v0.4 | 竞技场回放观看复用时间轴组件；不借用主线分支/存档段 |
| R0 v0.3.1 `C-04/GATE-13` | `wb_script` 保留；核心每 tick 循环脚本调用==0；0.4 ms 是 P3 条件预留 | `wb_arena` 不在主线依赖图；主线每 tick 调用==0 不变；`BUD-ARENA` 独立、不改 `BUD-SCRIPT=0` |
| M-05（`SHARED_CONTEXT.md:88`） | wasmi 确定性默认；wasmtime 仅离线/竞技场加速；Rhai ≤~20 次/tick；0.4 ms 仅 P3 条件预留 | C 路线按 M-05 选型（wasmi 默认，wasmtime 仅离线基准）；竞技场用独立预算键，不占主线 0.4 ms |
| D-03/D-09（`SHARED_CONTEXT.md:73,79`） | 内核显式 SoA + 8 阶段；纯类型契约 `wb_api`；`wb_script` 只依赖 `wb_core+wb_api`；只读 Observation → 白名单 Intent；失败回退 | `wb_arena` 同样只依赖纯类型（+ `wb_data` 纯数据定义 + optional wasmi）；Intent 白名单；超限/错误回退默认行为并记事件 |
| 23 章 §4.2 五条硬约束（草案行 685–693） | 只扩展四类；不进每 tick 核心循环；不改世界不持引用；只读快照+派生 RNG+沙箱+降级；VM 只离线评估 | 数据 IR 属"闭集动作/条件 + 权重数据 + 元数据注册"（前四类内）；竞技场是独立模式（其自身循环不在主线核心循环内）；WASM 仍 deferred（仅离线评估，本次不承诺） |

---

## 1. 奇思妙想概念（16 个：AR-01…AR-16）

> 统一约定：`AR-xx` 为 I-09 概念编号（Arena）；成本为粗估人周（含测试与文档）；蓝图字段名沿用 R0/草案原文；新提议的名字标「提议」；`[估算]`/`[推算]` 为推断值。所有概念默认**不进主线**，只在 `Mode::Arena`/`wb_headless arena` 的独立入口生效。

### AR-01 可视化积木编辑器（Visual Block Editor）

- **想法**：仿 Blockly/Scratch 的互锁积木：把"当[每刻/事件]… 如果[条件]… 则[动作]… 否则… 重复[N]… 记住[槽位]"拼成程序；积木形状/颜色即语法（Blockly 自述 "interlocking, graphical blocks to represent code concepts like variables, logical expressions, loops… without having to worry about syntax"，`web_refs/idea-09/blockly-github.html`）。前端只输出结构化 JSON（积木 AST），后端与 AR-02/AR-03 共用同一 Arena IR 编译器，**不执行任意代码**。
- **酷点**：零代码门槛（Autonauts 用 Scratch 式编程教机器人、`autonauts-steam.html`；Colobot 让玩家给载具写程序并称其为教育向编程游戏、`colobot-github.html`）；积木可"一键展开为 RON/IR 文本"，成为从积木到文本的学习阶梯；积木程序可打包、分享码导入、进关卡/幽灵对战。
- **玩法价值**：吸引不写代码的玩家进入"给生物编程序"的核心乐趣；课程关卡用积木解锁新块；社区分享"积木套路"。
- **最小实现**：先做"积木 JSON schema + 编译到 Arena IR + 往返/诊断测试"（≤1 人周），编辑器可用简化树/表单（egui）或静态 HTML（Blockly 方案，WebView）两种；闭集块 12–20 种（事件 2、条件 6、动作 8、控制 2、记忆槽 2）。AST 版本号 `blocks_version` 入 `content_hash`。
- **接口**：`arena/blocks.schema.json` → `wb_arena::ir::compile_blocks()` → `Program`；错误统一 `ContentDiagnostic`（I-03 P0）；编辑器在 `wb_app` 仅客户端，不碰模拟。
- **成本**：数据前端 1–2 人周；完整编辑器 UI 4–8 人周 `[估算]`（WebView 依赖与跨平台打包另计）。
- **风险**：编辑器 UI 成本高、维护贵；表达力有上限（跨刻多步规划难，需靠记忆槽+状态机块补）；WebView 引入 JS 运行时与安全/更新面（建议只作为纯本地静态前端，不联网）。
- **可测试性**：高。单测：JSON 往返、编译快照（积木→IR→回放）、非法块/悬空槽诊断、同积木不同顺序的 hash 稳定性；UI 冒烟 `--screenshot`。

### AR-02 卡牌规则编辑器（Card / Deck Rule Builder）

- **想法**：参考 Gladiabots 的节点图语义（条件/动作共用"目标类型→过滤器→选择器→判定"四步；每 tick 只执行首个有效动作；`web_refs/idea-01/gladiabots-wiki-Conditions_and_actions.html`、`BotProgramming_Basics.html`）与 Screeps 的命令式 Action，把单位 AI 做成**条件卡 + 动作卡 + 选择器卡 + 连接/优先级卡**的"牌组"：每张卡有费用/复杂度（即 Fuel 配额），一套 6–12 张卡 = 一个单位的完整程序；顺序求值、取首个可执行卡；可配子牌组（复用块）。
- **酷点**：像卡牌构筑游戏一样"配 AI"——抽卡/解锁卡做关卡奖励；牌组天然有界、平衡可控（卡有 cost、卡池可裁剪）；牌组可用短码分享（如 `WBAR1-<base32>`）；观战时可直接显示"本步由第 3 张卡 触发"。
- **玩法价值**：比积木更轻量的首发入口（点击选卡+拖拽排序即可）；关卡给固定卡池（"用这 8 张卡守住 5 波"）；PvP 同卡池公平对战。
- **最小实现**：`CardDef`/`DeckDef` RON（条件/动作原子复用 `wb_data::dsl::atoms` 单一真源，M-04 口径）；先做**文本牌组码 + 表单（egui 列表）**，不做拖拽画布；编译为 Arena IR 的规则序列 + `Selector`；牌组和卡池都计 `content_hash`。
- **接口**：`wb_data::arena::{CardDef, DeckDef, CardPoolDef}`；`ArenaPack` 内嵌 `deck` 或 `cards`；`wb_headless arena --pack` 直接加载。
- **成本**：1–3 人周 `[估算]`（不含卡面美术；卡面可先用 20 章图标/占位）。
- **风险**：与 AR-01 功能重叠（必须共用 IR 与编译器、明确"卡=预置块组合"的关系）；卡池平衡需数据调参；表达力弱于 WASM（跨刻长程策略有限，用记忆槽条件卡缓解）。
- **可测试性**：高。单测：牌组码编解码、牌组→IR 编译、首个可执行卡语义（对照 Gladiabots 式 DFS 顺序）、非法牌组诊断、预算超限卡组拒绝；平衡回归用无头锦标赛。

### AR-03 Arena IR 与"驯化算法循环"（Arena IR & Fixed-Step Loop）

- **想法**：定义**闭集 Arena IR**：程序 = 有序规则列表（`on: Always/TickPhase/Signal/Event`、`when: Cond`、`select: Selector`（self/nearest enemy/weakest ally/any in radius/line…）、`then: [ArenaOp]`）+ 每单位固定 `mem: [i32; 16]` 记忆槽 + 优先级；执行循环固定：`Observation（只读快照）→ 每单位求值（规则或 WASM think 或代理动作）→ 产出动作/Intent 到队列 → 刻末按 OrderKey 裁决 → 应用/事件 → StateHash/关键帧`。这是把 I-01 总结的品类公共骨架（`I-01/exploration.md:12`）落成可复用的 IR。
- **酷点**：同一骨架承载积木、卡牌、RON 文本、WASM、外部代理五种介质，任意两种前端产物可同场对战；每个动作都能追溯到"哪条规则/哪张卡/哪块积木命中"，天然可解释（"每个生物都有理由"卖点在竞技场的延伸）；`mem` 槽位固定长度使回放/序列化/状态比较都廉价。
- **玩法价值**：这是整个竞技场"公平对打、可回放、可排行、可解说"的地基；玩家不需要理解 IR，只要知道"我的程序和对手的程序吃同一套裁判"。
- **最小实现**：Rust 枚举 `ArenaOp`（Move/Attack/Interact/Build/Produce/Collect/EmitSignal/SetGoal/Wait/EmitEvent… 映射到 `IntentKind` 9 白名单或竞技场原语）、`Cond`、`Selector` 全部 `#[derive(Serialize, Deserialize)]` RON；执行器纯函数、无浮点（Q12 定点）；每 tick 上限 `fuel_per_unit`、`ops_per_unit`；派生 RNG 用 `derive_seed(world_seed, ARENA, ruleset_id, tick, unit_id, salt)`。
- **接口**：`wb_arena::ir::{Program, Rule, Cond, Selector, ArenaOp}`；复用 `wb_api` 纯类型 `Observation`/`Intent`（R0 行 541–542）；回放格式 `replay.jsonl`（帧、动作、事件、hash）。
- **成本**：2–4 人周 `[估算]`（核心 + 131k 输入对拍式单测 + 回放 + 文档）。
- **风险**：闭集原语一旦发布只追加不改义（需 `ir_version` 与迁移）；IR 过小则玩法浅、过大则像发明一门语言（保持 ≤20 个动作、≤20 个条件为目标）；记忆槽仅 16×i32 可能不够，可升级为 32 槽（版本化）。
- **可测试性**：高。双实例同种子逐 tick `StateHash` 一致；131,072 条固定输入对拍（沿用 script-bench 方法）；回放逐字节一致；确定性禁止表（浮点/墙钟/HashMap/未排序遍历）CI 检查。

### AR-04 独立 Arena 模式（Standalone Arena Mode）

- **想法**：`Mode::Arena`（`wb_app` 入口"竞技场/试炼场"）与 `wb_headless arena` 子命令（提议）：独立种子（默认对照种子 135/136/3271 或用户指定）、独立存档 `.wbarena`（场景+包+进度+ELO）、独立回放容器、独立预算键 `BUD-ARENA`（不计入主线 4 ms 与 `BUD-SCRIPT`）、独立 tick 循环（默认 10 Hz 同主线步长，或回合制由场景声明）；**不读写主线世界存档、不影响主线 `world_hash` 与主线内容 `content_hash`**。
- **酷点**：主线 100% 零风险；可放心跑 1000 单位/4000 tick 的快进与批量锦标赛；玩家"进入竞技场"像进入一个独立小游戏；卸载/删除竞技场存档不会伤到世界。
- **玩法价值**：给"编程对抗"一个名正言顺的产品位置：主菜单 → 竞技场 → 战役/自由对局/挑战/排位（本地）/观战回放；与主线沙盒互不打扰。
- **最小实现**：先落地 `wb_headless arena --scenario <ron> --seed --ticks --pack a.ron --pack b.ron --out replay.json`（纯 CLI，不依赖 `wb_sim`）；竞技场自带**精简确定性模拟**（如 32×32 或 64×64 网格、若干单位、4–6 机制原语，约 500–1500 行 Rust）；`wb_app` 后加面板与观看器。先例：microRTS 自带独立 `Game/GameState` 与 `getAction(player, gs)`（`web_refs/idea-01/microrts-readme.md`、`repos/idea-01/microrts/.../AI.java`）；Halite 的 `game_engine` 独立于任何游戏客户端（`repos/idea-01/halite3/game_engine/`）。
- **接口**：提议 `wb_arena` crate（仅依赖 `wb_core`、`wb_api`、`wb_data` 纯数据 + optional `wasmi`，feature 默认关）；`wb_sim`/`wb_app` 不默认依赖；`wb_headless` 以 feature `arena` 挂接（与 `wb_mod`/`wb_net`/`wb_narrative` 同为可选 L4 依赖，R0 行 483、514）；主线 `cargo tree -p wb_sim` 出现 `wb_arena` 即 FAIL（扩展 `GATE-02`）。
- **成本**：3–5 人周 `[估算]`（子命令 + IR + 精简模拟 + 回放 + 测试），不含 UI 与美术。
- **风险**：与 `wb_sim` 形成"两套规则/两套平衡"——回答：竞技场定位为**抽象单位与原语的独立玩法**，不承诺复刻主线生态数值（避免双维护）；竞技场若要做"主线生物对战"，只通过 AR-15 的单向数据映射；测试面增加（用独立测试族 `R-26` 收敛）。
- **可测试性**：高。GATE 断言：主线 crate 不依赖 `wb_arena`；主线每 tick 调用计数 == 0；arena 双实例逐 tick 哈希一致；`wb_headless arena` 金样回放字节一致；不触碰主线存档文件。

### AR-05 观战 / 回放 / 排行（Spectate, Replay & Ladder Board）

- **想法**：竞技场观看器：直播（实时模拟或从回放流式重算均可，因确定性可离线复算）+ 回放（暂停、单步、0.25×–8× 倍速、跳关键帧、书签）+ 意图/动作可视化（移动箭头、攻击目标线、信号线、血条/燃料条/记忆槽）+ 排行面板（本地 ELO、胜率、关卡星数、名局回放列表）。复用 I-06 P0 的时间轴/书签/K 帧思路（`I-06/verdict.md:7`）与 12 章回放契约；不发明新的主线存档格式。
- **酷点**：确定性回放能逐 tick 回退看"当时它为什么选这一步"（与 AR-16 调试器合体）；"名局回放"可绑定幽灵/赛季；可导出 JSONL 给外部工具做集锦/GIF（导出器离线，不进游戏内）。
- **玩法价值**：看自己的 AI 输在哪 → 改程序 → 再战 是编程对抗的核心循环；观战也是社区传播入口（CodinGame/Screeps 的观战与排行榜文化）。
- **最小实现**：回放 = `seed + ruleset + packs(content_hash) + 输入日志/动作日志`，`wb_headless arena` 输出 `replay.json`/`trace.jsonl`；`wb_app` 用现有 2D 渲染管线把竞技场格/单位画成简化像素图（先用占位图标）；排行只存本地 `arena_profile.ron`（派生、不入任何主线档）。
- **接口**：`wb_arena::replay::{ReplayHeader, ReplayFrame}`；`StateHash`@50 与 `world_hash`@400 的竞技场等价节奏（校验节奏可配）；`wb_app::arena_view` 只读回放。
- **成本**：2–4 人周 `[估算]`（在 I-06 P0 时间轴/回放组件之后，可复用其 60%）。
- **风险**：回放格式与主线回放分叉（必须文档化两套容器，禁止互相写入）；大回放体积（动作日志压缩/关键帧 delta/上限截断）；观看器 UI 工作量。
- **可测试性**：高。回放重放哈希一致；任意跳转到关键帧与连续播放逐 tick 一致；不同帧率下观看不影响逻辑；回放头 hash 校验失败即拒播。

### AR-06 共享程序包与 `content_hash`（ArenaPack & Content Hash）

- **想法**：一个可分享、可校验的 `ArenaPack` 数据包（RON/JSON）：`pack_id`、`schema_version`、`ir_version`、`ruleset_id`、程序主体（IR 文本/积木 AST/牌组码/可选 wasm 模块引用）、元数据（作者、许可、描述、来源）、可选依赖（引用的内容包 ID/哈希）；加载期走 I-03 阶段 0–5（读入→解析→校验→覆盖/补丁→索引→冻结），计算 `content_hash = blake3(canonical(...))`（复用 `wb_core::blake3`，M-14 ①），分享码带校验位；回放头记录 `ruleset_id + pack hashes + runtime 元数据`，任一不匹配即拒载/标红。
- **酷点**："哈希一致 = 对局公平、回放可复现"；改一个字节即新哈希（像 Git commit 的"可验证 AI"）；WASM 模块字节码同样进 `content_hash`/`rule_hash`（23 章 §4.4 行 726）；赛季更新规则集后旧包因 `ruleset_id` 不匹配被自动隔离为"旧赛季"。
- **玩法价值**：分享码/文件导入导出是零服务器生态的基石；幽灵/排位记录绑定哈希，杜绝"回放与提交不符"；社区可自行校验排行榜真伪。
- **最小实现**：`ArenaPack` schema + canonical 序列化（复用 `wb_data` 现有 canonical 规则）+ `ContentDiagnostic` + 短码（base32 + CRC/校验位）；`ArenaPack::validate()` 不信任外部哈希，本地重算。
- **接口**：`wb_data::hash::content_hash` 角色扩展（`arena_pack`/`arena_ruleset`）；`wb_core::blake3`；`wb_app` 导入对话框（校验→预览→试跑）。
- **成本**：1–2 人周 `[估算]`。
- **风险**：canonical 序列化细节导致跨版本哈希漂移（必须冻结 canonical 规则并版本化）；包内引用的外部文件（wasm/图标）需一并哈希；元数据（描述/作者）是否入哈希需明确（建议：进入"行为哈希"仅程序+ruleset+ir_version，元数据单列"元哈希"）。
- **可测试性**：高。同包同哈希、改字段变哈希、跨平台 canonical 一致（至少同平台+金样文件）、损坏包/版本不匹配/哈希不符的拒绝用例。

### AR-07 课程 / 关卡 / 挑战（Campaign, Levels & Challenges）

- **想法**：WarriorJS 式递进教学关（每关解锁新能力：感知→单动作→条件→循环→记忆槽→信号/电力→多单位协同，`repos/idea-01/warriorjs/docs/player/gameplay.md`、`abilities.md`）与 The Farmer Was Replaced 式"程序驱动沙盒"开放挑战（自述"game isn't divided into distinct levels"、`farmer-was-replaced-steam.html`）；CodeCombat 的 530 关规模只作远期参照（`codecombat-home.html`）；每关是 `LevelDef` 数据：固定种子/地图/初始单位/胜利条件/允许的块与卡池/燃料上限/**隐藏测试种子集**（防背答案，考"通用策略"）。
- **酷点**：不写代码也能通关；关卡解锁积木块/卡牌/原语；每关三榜（最短步/最省燃料/最简程序体积）；隐藏种子让"写死答案"失效。
- **玩法价值**：把"学习曲线"变成内容：10–20 关战役 → 无尽挑战/每日种子（联动 I-07 WS-08）→ 自由对局；关卡也是 PvP 前的练习场（PvE 为主，PvP 为辅）。
- **最小实现**：关卡=Ron 数据（`ArenaScenario.ron` 风格）；判定用断言（`VictoryCondition`：存活/击杀数/资源/到达/在 N tick 内）；`wb_headless arena --scenario level_03 --pack p.ron` 可无头判分并出 JSON 分数；分数存本地档案。
- **接口**：`wb_data::arena::LevelDef`；复用 14/26 的场景与断言格式思路；隐藏种子由关卡数据声明（`hidden_seeds: [u64]`，对玩家不可见，对判分器可见）。
- **成本**：引擎 0.5–1 人周 + 每关 0.2–0.5 人周内容 `[估算]`（10–20 关 ≈ 3–8 人周内容量）。
- **风险**：内容制作量是主要成本；"唯一解"式设计扼杀创造力（每关应多解+隐藏种子+允许自由卡池的"星数"评价）；难度曲线需要实测。
- **可测试性**：高。每关有金样回放/断言；隐藏种子集回归；非法/无解关卡在加载期报诊断（用搜索/参考程序验证可解）。

### AR-08 PvP / PvE 与赛季变体（Modes & Seasonal Variants）

- **想法**：PvE（关卡/Boss/潮汐/生存波）、PvP（1v1/2v2 本地热座或幽灵异步；可 2–4 方混战）、赛季变体（Screeps: Arena 自述"we introduce new arenas every season, forcing you to adapt and write new code for different challenges"、`screeps-arena-steam.html`；Bot Bowl 以同一框架提供多赛制与 Web/Docker 对抗环境、`botbowl-readme.md`）：赛季=新的 `RulesetDef`（地图生成参数、启用的原语子集、单位数值、预算、卡池/块池），旧赛季包归档但不再进新赛季榜。
- **酷点**：赛季像"新资料片"，靠规则新鲜感而非数值膨胀；PvE 是 PvP 的练习场；"同一套积木/卡组在不同规则集下要重新调"提供持续目标。
- **玩法价值**：本地双周/双月赛季（离线可玩）；赛季榜单只存本地/可导出 CSV/JSON 分享；不做服务器与账号。
- **最小实现**：`RulesetDef`（RON：`primitive_set`、`unit_stats`、`fuel_policy`、`map_params`、`card_pool/allowed_blocks`）+ 赛季目录文件 `seasons.ron`；PvP 本地同包镜像（自己打自己）或幽灵快照；`ArenaScenario` 声明 `mode: PvE|PvP|Sandbox`。
- **接口**：`wb_data::arena::{RulesetDef, SeasonDef}`；回放头记录 `ruleset_id/version/content_hash`；规则集哈希进 `ArenaPack` 校验。
- **成本**：0.5–1.5 人周 `[估算]`（引擎侧）；赛季内容由内容作者产出。
- **风险**：赛季内容供给不足；规则集版本爆炸（每赛季冻结、只保留 2–3 个活跃）；平衡回归需要无头锦标赛工具（AR-13/AR-14）。
- **可测试性**：中高。规则集加载校验（未知原语/越界数值诊断）；旧包在新规则集下给出明确"不兼容"诊断；同规则集双实例一致。

### AR-09 性能配额：Fuel / 每 tick 预算（Deterministic Fuel & Budget）

- **想法**：竞技场独立的**确定性预算体系**：① 数据 IR 用"规则求值计数 + 动作点数"（每单位每 tick 上限 `ops_per_unit`，全局每 tick 预算 `ops_per_tick`，按稳定 ID 排序累加，超限则截断该单位后续规则并回退默认行为 `Wait`，记事件）；② WASM 用 `consume_fuel`（wasmi 默认，wasmtime 离线对照）；③ 预算策略（每调用上限、每 tick 全局上限、超限行为、是否允许"透支/仓库"）写入回放元数据；**墙钟时间只作离线验收与调试看门狗，绝不作为裁决依据**。
- **酷点**：回放 100% 不受机器快慢影响；"燃料"可游戏化（Lux 自述更新动作队列耗电 Light 1 / Heavy 10、`web_refs/idea-01/lux-s2-kits-readme.md`；Screeps CPU bucket 上限 10,000、单 tick 最多透支 500、`screeps-docs-cpu-limit.html` 的"可攒可透支"可借为体验层，但中止必须由确定性计数触发，I-01 exploration §2.1 的结论）；观战可显示燃料条与"本 tick 用尽"提示。
- **玩法价值**：让"省燃料的写法"成为可优化维度（多单位场景下"给谁多一点预算"也是策略）；课程教"燃料意识"；社区挑战比"最省燃料通关"。
- **最小实现**：`ArenaCtx` 提供 `fuel_remaining()`/`ops_used()`；数据 IR 每条规则求值计 1+条件数；WASM 调用前 `store.set_fuel(limit)`，`OutOfFuel` trap → 截断并回退；参照 `script-bench`：本逻辑 think 稳态 745–883 fuel（wasmi 2.0.6、`floats(false)`、`consume_fuel(true)`）、Rhai 最小通过 743 ops、wasmtime 658–784 fuel（单价不可互比，`EV-P28`）；**wasmi 默认 `LazyTranslation` 首次调用额外 +2905 fuel** → 必须 `CompilationMode::Eager`（加载 45–57 µs）或预热一次调用，否则紧预算会误杀首调（`probe.txt:13-15`，`script-bench` 结论 5）。
- **接口**：`wb_arena::budget::{BudgetPolicy, FuelMeter}`；`ReplayHeader.fuel_policy`（运行时时名+版本+compilation_mode+floats+上限）；`Fact` 风格事件 `ArenaEvent::BudgetExceeded`。
- **成本**：数据 IR 侧 0.5–1 人周；WASM 集成计入 C 路线（4–8 人周内）。
- **风险**：燃料值随运行时版本/配置/源码变化而漂移 → 必须版本入档、升级后重标定，不得静默沿用（23 章 §4.4 行 727）；预算设太紧限制创作、太松失去约束；"透支池"若引入必须仅作体验层且不影响确定性截断。
- **可测试性**：高。忙循环 `spin` 在 10k/50k 上限下微秒级中止（wasmi 3.9–5.2 µs / 19.1–26.6 µs；wasmtime 1.3–3.4 µs / 3.2–11.1 µs；Rhai 0.21–0.32 ms / 1.06–1.48 ms，`EV-P28`）；正常 think 全量 131,072 输入 0 失败；超预算截断后状态与回放一致；Eager 后首调=稳态。

### AR-10 安全沙箱与信任分级（Sandbox & Trust Tiers）

- **想法**：三级信任：**Tier 0 数据包**（积木/卡牌/RON：闭集、无代码执行，静态校验即可，最安全）；**Tier 1 WASM 包**（wasmi、禁 WASI fs/net/env、仅白名单 host imports：只读视图查询/`emit_intent`/`rng_stream`/限频 `log`；`floats(false)`；内存上限 16 MiB/实例 `[本稿推断，待验证]`；fuel 上限；epoch 硬超时；模块大小上限；字节码进 `content_hash`；`api_version` 不匹配拒载，23 章 §4.4 行 726）；**Tier 2 外部代理**（LLM/进程：只通过录制代理离线参与，绝不直连对局/排名/世界写入）。本地创建=可信，导入/下载=默认禁用或需"无头试跑 1000 tick + 人工确认"。
- **酷点**：玩家不必担心"AI 包=病毒"；数据包可静态审计（就是 RON）；WASM 包附带权限清单（只申请需要的 host 导入）；导入流程友好（校验→预览→试跑→启用）。
- **玩法价值**：共享包生态敢开放；官方/社区可做"安全包"标识；与 Mod 的"新下载一律禁用 + 首次安全确认"（NeoModloader 先例，`I-01/exploration.md:250`）同构。
- **最小实现**：加载期：schema 校验 + 闭集枚举 + 包大小/嵌套深度上限；WASM：`Module::new` 校验 + 导入白名单比对 + `floats(false)` + 内存/fuel 上限 + 每调用 trap 捕获；数据包永不接触文件系统/网络/环境变量；沙箱错误统一为 `ContentDiagnostic`/`ArenaEvent::SandboxViolation`。
- **接口**：`wb_arena::sandbox::validate_pack()`；类比 `wb_api::HookHost` 端口（只读视图+出箱+rng，R0 行 547）但不暴露可写世界句柄；`wb_headless arena --check pack.ron` 纯静态检查。
- **成本**：数据包侧 0.5 人周；WASM 侧计入 C 路线（隔离/WASM 测试用例 1–2 人周）。
- **风险**：沙箱逃逸（wasm 内存隔离强但 host 函数需防重入/信息泄露/超长输出）；DoS（超长循环/巨包/深嵌套）→ 上限；用户误启恶意包 → 默认禁用+试跑；`unsafe` 在 VM 依赖里（wasmi 为纯 Rust，仍按 `cargo deny`/`cargo vet` 态度审视）。
- **可测试性**：高。恶意包用例集：无限循环、超大内存申请、未知导入、未导出 `think`、超长 RON、深嵌套、非法 IR 指令、类型混淆、重复 `pack_id`；每个用例必须有预期拒绝或截断结果。

### AR-11 行为原语：燃烧 / 电力 / 信号（Behavior Primitives）

- **想法**：竞技场内的可组合机制原语，参考 Terraria 布线（Wires、Junction Box、Logic Gates、Logic Gate Lamps、Announcement Box、Actuator、Teleporter、Pumps、Traps、Timers 的"布线+逻辑门+传感器+执行器"组合，`web_refs/idea-09/terraria-wiki-wiring.html`）、Screeps 命令（`move/attack/harvest/transfer/build` 等，`screeps-docs-api.html`）与主线 `IntentKind` 9 白名单（Move/Attack/Follow/Interact/Build/Produce/Trade/SetGoal/EmitSignal，`game/crates/wb_api/src/command.rs:101-120`）；首发原语建议：**信号**（EmitSignal 已有 + 竞技场"线/传感器/逻辑门/执行器"简化版）、**电力**（节点电量/消耗/断电，抽象电网而非电子学）、**燃烧**（火势传播，用概率门与确定性派生 RNG，强度参数独立于主线 `Burns`/`ElemChunkRec`）、以及移动/攻击/建造/采集/生产/交易。
- **酷点**：能搭出"陷阱—传感器—闸门—火焰喷射"装置；机器人因"断电/着火"改变策略而涌现战术；观战画面有"线、电、火"的视觉记忆点；关卡可以"布线解谜"。
- **玩法价值**：给竞技场不只是"单位互砍"的玩法维度：PvE 有"守住闸门"类关卡，PvP 有"断你电/烧你仓"的策略；课程可教"信号触发"。
- **最小实现**：精简竞技场网格（32×32 或 64×64）+ 4–6 原语：`EmitSignal/ReadSignal`（复用 IntentKind::EmitSignal 语义，线用邻接或固定通道）、`PowerNode`（电量整数、每 tick 再生/消耗）、`Fire`（稀疏活跃格集合 + 概率门，类似 A-02 稀疏元素覆盖层思路但竞技场自管）、`Actuator/LogicGate`（简化 2–3 种）；固定 10 Hz；全部整数/定点。
- **接口**：`wb_data::arena::PrimitiveDef`（id/参数/成本/是否启用）；`ArenaOp` 映射到 `IntentKind` 或竞技场专用动作（只在 `wb_arena` 内，不改 `wb_api` 的 9 白名单，除非 R0 v0.4 批准扩展）；与主线 `Burns`/`ElemChunkRec`/`HeatSources` 完全解耦。
- **成本**：2–4 人周 `[估算]`（原语实现 + 确定性传播 + 测试 + 数值）。
- **风险**：机制复杂度膨胀（每赛季只启用子集；原语集合版本化）；确定性（火/电传播用 `derive_seed(arena_seed, PRIM, tick, cell, salt)`，禁用顺序敏感遍历）；平衡与可读性；"看起来像主线但数值不同"造成玩家混淆（UI 明确标注"竞技场规则"）。
- **可测试性**：高。原语单测（信号传播、断电、火势概率门在固定种子下逐 tick 可复现）；双实例一致；性能（64×64 火/电活跃集 ≤ 0.05 ms/tick `[待实测]`）。

### AR-12 观战解说（可选 LLM 声音 / Caster & Coach，24 章边界）

- **想法**：借用 I-05 的 C（LLM 仅"说书人"声音、默认关、模板 fallback、`I-05/verdict.md:10`）与 24 章 `NarrativeCmd`/`NarrativeRecord` 边界（`SHARED_CONTEXT.md:104-105`、M-08-5）：观战时默认用**模板解说**（关键事件→JSON 模板，20–40 条：首杀、信号触发、燃料耗尽、翻盘、波次开始、胜者）；可选启用 LLM 润色/多风格（解说员/教练/史官），**离线或明确开启**、全程录制、可回放；LLM 只读事件流与 trace，**不参与胜负裁决、不写状态、不入 `world_hash`**；另可作"赛后教练"：读 trace 给出"哪一 tick 燃料浪费/目标选择次优"的建议。
- **酷点**：把"看不懂 AI 在干嘛"变成"解说告诉我它在等信号"；社区名局可配不同风格解说；教练报告让新手知道下一步改什么；LLM 输出可回放校验。
- **玩法价值**：观战体验与学习闭环；配合 AR-05/AR-16 让回放成为教学材料；不联网也能用模板解说。
- **最小实现**：事件→模板渲染器（纯 Rust，零依赖）；可选 LLM 适配器作为 `wb_narrative` 的同类边界（feature 默认关），输入只含回放事件 JSON（不含玩家隐私），输出写 `NarrativeRecord`；录制后回放不调用网络。
- **接口**：`ArenaNarrativeRecord`（或复用 `NarrativeRecord` 的只读派生字段）；回放可选段；`wb_narrative` 不进 `wb_sim`；模板文件 `arena_caster.ron`。
- **成本**：模板解说 0.5 人周；LLM 原型（含录制/回放/fallback）1–2 人周 `[估算]`。
- **风险**：LLM 幻觉/成本/联网/内容合规；不得影响裁决（类型上隔离：解说器只接收只读事件流，无 emit 接口）；隐私（外部调用只发事件摘要）；默认关闭。
- **可测试性**：中。模板快照测试；回放中"无 LLM 也能完整解说"；LLM 适配器的录制/回放一致性；关闭时零网络调用（CI 断言）。

### AR-13 社区赛季与治理（Community Seasons & Governance）

- **想法**：**不做在线平台/账号系统**；以"赛季包 = 数据文件（`RulesetDef` + 推荐地图/种子集 + 榜单模板 JSON/CSV）+ `ArenaPack` 分享"的形式由社区自行交换与办赛；官方只提供工具：`wb_headless arena --tournament <dir> --n 3 --out table.json`（本地循环赛 + ELO 更新 + 排名表导出）；内容包须过 I-03 校验与许可红线（T-28：GPL/CC-BY-SA 只学设计不入主线、无 LICENSE 只读引用不拷贝，`SHARED_CONTEXT.md:140`）；作者署名/版本/变更日志字段。
- **酷点**：零服务器成本、离线/LAN/分享码即可办赛；契合单机沙盒定位；治理规则先用"数据与工具"表达，不靠运营团队。
- **玩法价值**：给活跃创作者"赛季/锦标赛"的仪式感；本地锦标赛结果可截图分享；与 Mod 生态共用 `ContentDiagnostic`/`content_hash`/`ArenaPack`。
- **最小实现**：`ArenaTournament`（读目录下所有包+规则集+种子集→循环赛→ELO 更新→导出表）；纯 Rust 无依赖；榜单文件是派生的，不入任何存档/哈希。
- **接口**：`wb_headless arena --tournament`；`wb_arena::tournament::{run_tournament, TournamentTable}`；ELO 库（AR-14 共用）。
- **成本**：0.5–1.5 人周 `[估算]`。
- **风险**：治理负担（谁审核包）、作弊包（用隐藏信息/超预算——由沙箱/闭集/预算拒绝）、不承诺长期运营；社区规模不确定。
- **可测试性**：中高。锦标赛结果确定（同目录同种子同排序→同表）；ELO 公式单测（K 分段、期望分、零和性质）；非法包被拒并列入报告。

### AR-14 天梯 / ELO 最小（Local Elo & Ghost Ladder）

- **想法**：本地 ELO/OpenSkill 最小版：参考 Gladiabots（Elo 起始 3000、K 因子从 ≤1000 分的 50 递减到 >2000 分的 20；匹配取最近 200 个幽灵中 ±100 分、幽灵不低于初始分 −50、过滤最近 30 分钟已交手玩家，不足则放宽 ±200/±300/±400；每次多人对局把队伍部署为幽灵、按 Elo 同时结算、幽灵出战越多评分越准，`web_refs/idea-01/gladiabots-wiki-Matchmaking_rules.html`、`Leagues_and_league_score.html`）与 Neural MMO 用 OpenSkill（`neuralmmo-docs-api.html`）；本机存储 `arena_profile.ron`（每个模式的分数/战绩/幽灵列表）；**幽灵 = 保存的 `ArenaPack` 哈希 + 种子 + 分数 + 最近战绩**（每个玩家每个模式只留最新幽灵）；新对局从最近 N 个幽灵挑分差最小者，离线批量跑。
- **酷点**：单机也有"天梯感"；幽灵离线自动对打、分数越打越准；可把朋友的包导入为幽灵；匹配规则可解释（±100 放宽、去重、防刷）。
- **玩法价值**：给单人玩家持续目标与"排名上升"的反馈；幽灵战报带回放（AR-05）；不依赖在线服务。
- **最小实现**：纯函数 ELO（`expected(a,b)`、`k_factor(rating)`、`update`），起始分与 K 分段可配（照搬 Gladiabots 3000/50→20 或简化 1000/32 `[待裁决]`）；幽灵存储上限（如 256 个）与淘汰策略；`wb_headless arena --ladder` 批量结算。
- **接口**：`wb_arena::ladder::{Elo, GhostEntry, match_ghost}`；`wb_app::arena_profile` 本地文件（派生、不入主线档、不入 `world_hash`）。
- **成本**：0.5–1.5 人周 `[估算]`。
- **风险**：单人本地天梯"自娱自乐"（明确定位为本地激励而非竞技公信力）；刷分（同包重复对打需降权/去重）；分数通胀（K 分段与场次衰减）；幽灵膨胀（只留最新/上限）。
- **可测试性**：高。ELO 公式向量测试（同分 K/期望 0.5、零和）；匹配规则测试（分差放宽顺序、排除近期对手、只留最新幽灵）；同种子批量结算确定。

### AR-15 Arena→World 导出（Graduation Export）

- **想法**：把竞技场里验证过的程序/策略"毕业"进主体世界的数据内容：将 `ArenaPack` 中**可映射的规则子集**导出为 `RuleDef`（`wb_data::dsl`）与物种/建筑参数，走 I-03 P0/P1 的加载阶段 0–5、`ContentDiagnostic`、`content_hash` 与 Mod overlay（`New/PatchOp`），由玩家确认后放入 `mods/` 目录；**默认关闭、单向（Arena→World）、只导出数据不导出代码**；不可映射的原语/机制给出诊断并跳过。
- **酷点**：玩家的"实验"能变成世界里的新变体/新建筑行为；形成"竞技场实验室 → 主体世界"的创作闭环；与 I-08 物种铸造器共享内容管线与审核流程。
- **玩法价值**：竞技场不只是小游戏，而是"内容孵化器"；社区可分享经竞技场检验的规则包（以 Mod 数据形式）。
- **最小实现**：映射表 `ArenaOp→Action/Cond` 子集（仅实际等价原子）；导出器输出 RON 内容包 + 元数据 + `ArenaPack` 来源哈希；加载校验不通过则拒绝；`wb_headless arena export --pack p.ron --out mod/`。
- **接口**：`wb_data` 加载 0–5；Mod overlay `PatchOp`（23 章）；`ArenaPack::export_world()`（纯数据转换）；导出内容 `source: Mod("arena:<pack_id>")`。
- **成本**：1.5–3 人周 `[估算]`。
- **风险**：语义不等价（竞技场抽象单位 vs 主线生物/生态数值）造成误导；平衡/审核（导出内容不能绕过 I-03 校验与平衡评审）；"变相脚本"风险（必须只映射闭集数据原子，禁止导出代码/VM）。
- **可测试性**：中高。往返测试（导出→加载→诊断 0 错）；不可映射原语被拒；导出后世界 `content_hash` 可复现；越权字段（如试图改系统表）被 schema 拒绝。

### AR-16 回放调试器与场景/规则集数据化（Replay Debugger & Data-Driven Scenarios）

- **想法**：竞技场调试器：回放中单步/断点（某单位某条件触发/某 tick 某事件）、查看 `Observation` 快照、记忆槽、燃料消耗、每步决策理由（`ReasonCode`：哪条规则/哪张卡/哪块积木命中哪些条件）；`ArenaScenario.ron` 与 `RulesetDef.ron` 全数据化（地图、初始单位、胜利条件、预算、允许的块/卡/原语、隐藏测试种子）；`--trace` 导出 JSONL 供外部脚本分析；参照 CodeCombat Aether 自述的"time-travel debugging"（`codecombat-aether-readme.md`）做轻量版。
- **酷点**：断在失败前一刻；调试器即教学工具；"理由"数据让观战解说/教练报告都能引用同一事实源。
- **玩法价值**：降低"我的 AI 为什么不听话"的挫败感；关卡复盘；社区可以贴 trace 求助。
- **最小实现**：IR 求值时可选记录 `DecisionTrace{unit, rule_id, cond_hits, selected, fuel_used, mem}`（默认关，开启才分配）；回放附带关键帧；先做 headless 文本/JSON trace，`wb_app` 面板后置（复用 AR-05）。
- **接口**：`wb_arena::trace::DecisionTrace`（纯类型，仿 `wb_api` 风格）；`ReplayHeader.trace_enabled`；诊断字段统一 `ContentDiagnostic`。
- **成本**：trace 1–2 人周；UI 2–3 人周 `[估算]`（与 AR-05 共享）。
- **风险**：trace 体积/性能（采样、上限、默认关）；闭集下"理由"有限但足够（条件命中 ID）；UI 工作量。
- **可测试性**：高。trace 字段完整/一致；trace 开关关闭时零额外分配与零性能回归；trace 与回放动作逐条对应；确定性不受 trace 影响。

---

## 2. 与现行蓝图整合

### 2.1 边界铁律（先说不做什么）

1. **不改写 I-01 裁决**：`wb_script` 保持"保留名、不创建"（R0 行 475）；`SCRIPT` 保持保留未启用（R0 行 198）；`BUD-SCRIPT` 恒 0（R0 行 707）；`GATE-13` 保留门禁部分继续激活（R0 行 757）。
2. **不进主线依赖图**：`wb_sim`/`wb_app`/`wb_headless` 默认不依赖 `wb_arena`/`wasmi`；若建 `wb_arena`，它只依赖 `wb_core` + `wb_api` + `wb_data`（纯数据定义）+ 可选 `wasmi`（feature 默认关）；`cargo tree -p wb_sim` 出现 `wb_arena`/`wasmi` 即 FAIL（扩展 R0 `C-04/GATE-02` 行 746 与 `CRATE-15` 行 517 的断言思路）。
3. **不占主线预算**：`BUD-SCRIPT=0` 不变；竞技场用独立预算键 `BUD-ARENA`（提议，只在 `wb_arena` 内生效），不进 13/23 主线预算表；不把 `0.4 ms`（M-05 的 P3 条件预留）当作竞技场预算。
4. **不写主线世界、不进主线哈希**：竞技场有自己的 `ArenaState` 与 `StateHash`（可按 50 tick 节奏）；不触碰主线存档段 0–22（R0 §6 / 23 章 §6.2）；不写 `world_hash`；若需要与主线互通只走 AR-15 的单向数据导出（经 I-03 校验）。
5. **不执行任意代码（P0）**：首发全部是闭集数据 IR；WASM 是延后的独立 feature；外部 LLM/进程只离线录制。
6. **不引用未冻结主线类型**：`IntentKind` 9 白名单（`wb_api/src/command.rs:101`）不改；竞技场自己的动作枚举在 `wb_arena` 内定义并可映射到 `IntentKind` 的子集；如需扩展 `IntentKind` 或新增 `Issuer` 变体，必须走 R0 v0.4 变更流程（并说明为何竞技场需要）。
7. **不新增主线 `SystemId`**：`SCRIPT` 与其他 `SystemId` 一律不动；竞技场不使用主线 8 阶段系统表（它是独立 tick 循环）；若未来有主线联动（如"竞技场冠军生物放入世界"），走单次命令/内容数据而非新系统。

### 2.2 与 R0 v0.3.1 契约逐条对照

| R0 条目 | 现行口径 | I-09 落地方式 |
|---|---|---|
| `C-02/SYS-0004` `SCRIPT`（行 198） | `0x0004` 保留未启用；仅 `wb_api` 端口预留；重访通过前不得调用 | 保持不动；竞技场不叫 `SCRIPT`，不进 `freq.ron`；若需新条目走 v0.4 |
| `C-03/CRATE-06` `wb_script`（行 475） | 保留名不创建；仅依赖 `wb_core+wb_api`；不公开 ABI | 保持不动；`wb_arena` 为**新保留名提案**（v0.4），与 `wb_script` 分离，定位"独立竞技场数据模拟"，不是脚本层 |
| `C-03/TYPE-13` `Observation`（行 541） | `self_view/cues/settlement/events/tick`；脚本/AI 决策输入只读快照（D-09） | 竞技场 `Observation` 可为其子集/并行类型 `ArenaObservation`（若复用 `wb_api` 类型，需 v0.4 说明字段语义；否则留在 `wb_arena` crate 内，不污染 `wb_api`） |
| `C-03/TYPE-14` `Intent`（行 542） | 白名单 `IntentKind::{Move, Attack, Follow, Interact, Build, Produce, Trade, SetGoal, EmitSignal}`；与原生 AI 同一 `can_*` 与 `OrderKey` 裁决 | 竞技场动作映射到该白名单子集（Move/Attack/Interact/Build/Produce/SetGoal/EmitSignal）；竞技场专用原语（信号线/电网/火）在 `wb_arena` 内扩展；若需扩白名单 → v0.4 |
| `C-03/TYPE-19` `HookHost/HookId`（行 547） | `emit_intent/emit_command/rng`；H01–H19；不持实体引用 | 竞技场不注册主线钩子；WASM host imports 照此思路裁剪（只读视图 + `emit_intent` + `rng_stream` + 限频 log，23 章 §4.4 WIT 草案行 710–724） |
| `C-04/BUD-SCRIPT`（行 707） | 保留键；当前 0；P3 条件预留 ≤0.4 ms；不进 13/23 主线预算 | 不改；新增独立键 `BUD-ARENA`（提议，`wb_arena` 内）；竞技场预算不计入 4 ms 主线 |
| `C-04/GATE-13`（行 757） | 保留门禁部分已激活：无脚本依赖、核心每 tick 脚本调用==0、`wb_api` 仅端口 | 保持；新增竞技场门禁 `GATE-ARENA`（提议：主线 crate 不依赖 `wb_arena`；arena 双实例逐 tick 哈希一致；超限中止确定；恶意包用例全过） |
| §3.1.1（行 519–521） | I-01/I-02/I-03 约定；`wb_script` 保留不建；`OnThink` 等超出 C-04 四类，重访需新裁决 | 竞技场数据 IR 属"四类扩展"内（闭集条件/动作/权重/元数据）；若 C 路线启用 WASM `OnThink` 式每刻调用——它是**独立竞技场模式**而非主线扩展，仍建议作为**新裁决**（不自动生效，需主进程 v0.4 决定） |
| §3.1 依赖图（行 514–517） | 保留名 `wb_script` 不在依赖图内；`wb_mod`/`wb_net`/`wb_narrative` 由 `wb_app`/`wb_headless` 以 feature 注入 | `wb_arena` 同样以 feature 注入 `wb_headless`（`arena`）与 `wb_app`（`arena`），默认关 |
| `C-03/CRATE-14` `wb_headless`（行 483） | 子命令 scenario/bench/version/list（`game/crates/wb_headless/src/cli.rs:1`）；可选 `wb_net/wb_narrative/wb_mod`，不含 `wb_script` | `wb_headless arena` 作为新子命令，feature `arena` 可选依赖 `wb_arena`（v0.4 登记；不新增主线 crate 数：若 `wb_arena` 是第 14 个 active 或"可选扩展"需裁决口径） |
| `C-03/CRATE-02` `wb_api`（行 471） | 稳定纯类型契约；只做加法 | 竞技场纯类型若需进 `wb_api`（`ArenaObservation`/`ArenaReplayHeader` 等），走 v0.4 增补；否则留在 `wb_arena::types` 并注明不是跨 crate 契约 |

### 2.3 Arena 模拟的两种落地形态（建议先轻后重）

- **形态 1（最先落地，零新 crate）**：`wb_headless arena` 在 `wb_headless` 内以子模块实现（feature `arena`，默认关）：数据 IR + 精简竞技场模拟 + 回放 JSON；不依赖 `wb_sim`；规模约 1500–2500 行；适合 2–3 人周内出可玩验证（对应原型计划 P1/P2）。风险：`wb_headless` 代码膨胀（用独立模块/文件与 feature 隔离；超 3000 行或需被 `wb_app` 复用时再拆 crate）。
- **形态 2（需求验证后，新 crate `wb_arena`）**：`crates/wb_arena`（纯 Rust，`#![forbid(unsafe_code)]`，依赖 `wb_core`+`wb_api`+`wb_data`，optional `wasmi` feature 默认关）；`wb_app`/`wb_headless` 以 feature 注入；`wb_sim` 不依赖；测试族 `R-26`。需 R0 v0.4 登记 crate 编号与 `GATE-02` 更新。
- **为何不直接复用 `wb_sim`**：`wb_sim` 是主线 8 阶段、显式 SoA、16 B/格热层、1024²/2048² 世界与 4 ms 预算的模拟内核；竞技场是"抽象单位 + 小网格 + 独立预算 + 独立规则集"，塞进 `wb_sim` 会带来"两套规则共用一个循环"的耦合与预算污染。但两者**共享方法论与纯类型思路**（SoA/显式状态/派生 RNG/`OrderKey`/回放/`StateHash`），不共享实现。

### 2.4 各章落点（R2 / 后续，仅为可选扩展标注，不改主线正文口径）

- **05 章（AI 分层）**：加一句"脚本不作为核心机制；独立竞技场是可选的编程对抗外围模式（I-09），不影响本分层"；不新增 AI 层。
- **12 章（确定性存档与重放）**：明确"竞技场回放是独立容器（`ReplayHeader`：seed/ruleset/content_hash/runtime 元数据/燃料策略）；不写入主线存档段 0–22；主轴 `StateHash@50`/`world_hash@400` 口径不适用于竞技场（用其独立节奏）"。
- **13 章（数据驱动/扩展 API）**：登记 `Arena IR`/`ArenaPack`/`RulesetDef`/`LevelDef` schema 的 owner（建议 13 或 20，见开放问题 Q5）；`ContentDiagnostic`、`content_hash` 角色扩展；`BUD-ARENA` 独立键；端口/门禁。
- **14/26 章（测试族）**：新增 `R-26`（Arena：IR 编译/双实例一致/回放一致/预算中止/恶意包/ELO 公式/关卡金样）；用例 ID `AR-T01…`。
- **16 章（里程碑）**：仅列为"后置可选里程碑 M+ / 独立排期"，不进入 V0–V4 强制门；不阻塞主线。
- **20 章（内容数据）**：若卡牌/原语 schema 归内容侧，给出字段/校验/示例（与 `wb_data::dsl::atoms` 对齐）；否则归 13。
- **23 章（Mod 架构）**：`ArenaPack` 视为"闭集数据包"的特例（`wb_mod` 的 overlay 加载器可复用但独立容器）；§4 脚本五条硬约束表加注"竞技场数据 IR 不触发脚本重访；WASM 竞技场若启用需新裁决 + R0 v0.4"；`wb_arena` 不替代 `wb_script`。
- **24 章（LLM 叙述层）**：解说/教练作为 24 章边界的又一消费者：只读事件流、`effects_enabled` 默认关、`NarrativeRecord` 录制回放、不进 `world_hash`；不允许 LLM 代理直连对局。
- **27 章（术语/决策索引）**：登记 `Arena IR/ArenaPack/RulesetDef/幽灵/Fuel/预算` 等新术语与 I-09 裁决记录。

### 2.5 23 章脚本五条硬约束逐条核对（对 A/B/C/D）

| # | 约束（`23-多人联机与Mod架构.md` 行 685–693；`SHARED_CONTEXT.md:67`） | A/B（首发） | C（延后，独立竞技场） | D（离线可选） |
|---:|---|---|---|---|
| ① | 只扩展四类：条件纯函数/权重数据/事务 Effect 回调/元数据注册 | 符合：闭集条件/动作/权重/元数据；无新回调 | 竞技场 `on_think` 式每刻调用**超出**四类（主线 `OnThink` 亦超，R0 §3.1.1 已注）→ 必须作为**独立模式的新裁决**，不进主线 | 不符合四类（外部 LLM）→ 仅离线解说/教练，不入主线、不参与裁决 |
| ② | 每 tick 核心循环不调脚本；脚本只在决策边界/事件/任务完成调用 | 符合：竞技场有自己的循环（不在主线核心循环） | 竞技场自身循环每刻调 wasm——发生在独立模式内，不占主线预算；`GATE-13` 主线"每 tick 脚本调用==0"仍成立 | 符合：离线异步，不进入任何 tick |
| ③ | 不得直接改世界或持有实体引用 | 符合：只产动作/Intent，刻末裁决；不含世界引用 | 符合：只读视图 + `emit_intent` + `rng_stream`；无 WASI；`wb_arena` 不依赖 `wb_sim` | 符合：只读回放事件流；无写接口 |
| ④ | 只读快照、派生 RNG、限时/限调用沙箱、错误告警与降级 | 符合：`derive_seed(arena_seed, ARENA, ...)`；规则/预算上限；失败→默认 `Wait`+事件 | 符合：wasmi fuel/floats(false)/Eager/内存上限/epoch；跨平台确定性 `[待验证]`；版本入档 | 符合：录制回放、模板 fallback、默认关 |
| ⑤ | 脚本 VM 蓝图阶段只做离线评估不承诺 | 无 VM | 仅作为**独立竞技场 feature 的离线评估**（延后）；不建 `wb_script`、不公开主线 ABI、不改 `BUD-SCRIPT=0` | 无 VM |

### 2.6 I-01 C-lite / D 重访条件与 I-09 的关系

- I-01 C-lite 重访条件（`I-01/verdict.md:13-17`；草案行 695–700）：核心玩法闭环 P1 稳定、数据 DSL schema v1 冻结、≥5 个 DSL 无法表达的真实用例、`script-bench` 显示可控制在 ≤0.4 ms/4 ms 且确定性/回放可验证、6–9 人周独立排期。**I-09 的 B 路线不依赖也不触发这些条件**（它没有 VM）；它反而是 I-01 辩论摘要所说"零成本验证需求"的数据化实现。
- **C（WASM 竞技场）的重访条件**（在 I-01 条件之外补充，全部满足才评估）：① A/B 已上线并产生真实创作需求（例如 ≥5 个"数据 IR 表达不了/玩家明确要求真实语言"的用例，记录在案）；② 独立排期 4–8 人周、不挤占主线；③ R0 v0.4 通过（`wb_arena` 登记、`GATE-ARENA`、WASM 相关预算与门禁）；④ 原型证明"每分区 1 Store+Instance + 每实体固定状态区（≤64 B）"成本与确定性（含跨平台逐位一致 `[待验证]`）；⑤ 燃料/配置版本入档与升级重标定流程就绪；⑥ 非 `wb_script`（不复活 `wb_script`，WASM 仅在 `wb_arena` 内以 feature 提供）。
- **D（外部 LLM 代理）**：只在离线解说/教练原型后评估；永不允许直接参与胜负裁决/排名/世界写入；若未来有"Agent 参赛"需求，只作为"录制代理"输出动作日志后由确定性引擎重放校验（同 CodinGame 的"submit bot→replay"模式），且不入正式榜。

### 2.7 是否需要 R0 v0.4

**是（若采纳 A+B 并希望进入实现阶段）**。R0 v0.4 需求清单（提议，供主进程裁决）：

1. `C-03/CRATE-06` 旁新增可选扩展 crate 条目 `wb_arena`（保留/可选，非 `wb_script`；依赖仅 `wb_core`+`wb_api`+`wb_data`+optional `wasmi`；feature 默认关；`wb_sim` 不依赖；`wb_app`/`wb_headless` feature 注入）；
2. `GATE-02`/`CRATE-15` 增补：`cargo tree -p wb_sim` 出现 `wb_arena`/`wasmi` 即 FAIL；`wb_arena` 出现 `wb_sim`/`wb_render`/`wb_save`/`wb_net` 即 FAIL；
3. `C-04` 新增独立预算键 `BUD-ARENA`（不进主线总和；说明"独立模式独立预算"）；`BUD-SCRIPT=0` 不变；
4. `C-04/GATE-13` 旁新增 `GATE-ARENA`（保留门禁：无主线依赖、双实例确定、预算中止确定、沙箱用例、恶意包拒绝）；若启用 WASM feature，则新增"完整门禁"（fuel/floats(false)/Eager/内存/无 WASI/版本入档）；
5. 存档/回放：声明竞技场使用**独立容器**（`.wbarena`/`replay.json`），**不占主线段 0–22**；若 `wb_api` 需增纯类型（`ArenaReplayHeader` 等），按"只做加法"登记 `TYPE-xx`；
6. `SYS-0004 SCRIPT` 保持保留；若主进程希望把"竞技场系统"正式登记为 `SystemId`（`0x0095` 提议）——**非必需**（独立循环不参与主线系统表），建议**不登记**，避免污染主线 74 行系统总表；
7. 测试族 `R-26` 与 26 章用例 `AR-T01…` 登记；27 章术语登记（Arena IR、ArenaPack、RulesetDef、幽灵、Fuel、`BUD-ARENA`、`GATE-ARENA`）。

---

## 3. 性能与成本模型

### 3.1 已知实测锚点（全部为 `【原型实测·开发机】[原型未迁移]`；来源 `evidence-ledger.md:445-454`、`prototype/script-bench/results/summary.txt`、`prototype/ai-bench/README.md:61-79`）

| 指标 | Rhai 1.27 | wasmi 2.0.6 | wasmtime 51.0.1 | 数据 IR / 原生 Rust（参照） |
|---|---|---|---|---|
| 单次 think 均值（n=1000 中位） | 16.2 µs（ops=0；≈21 ns/op，最大 ≈744 ops） | 0.42 µs（fuel reset 20k/次；稳态 745–883 fuel） | 0.13–0.15 µs（658–784 fuel） | 规则/效用 ≈23.3–35.8 ns/决策（`ai-bench`） |
| 每 tick N=100 | 1.66 ms（4 ms 的 42%） | 0.049 ms（1.2%） | 0.0118 ms（0.3%） | 2000 实体效用 AI 45.1 µs@think=1；9.7/4.7 µs@think=5/10 |
| 每 tick N=1000 | 16.78 ms（419%） | 0.445 ms（11%） | 0.123 ms（3.1%） | 规则查询 2000 次/tick 70.3 µs（128 条）；4096 条 367 µs |
| 每 tick N=4000 | 73.50 ms（1837%） | 1.474 ms（37%） | 0.573 ms（14%） | — |
| 0.4 ms 子预算容量 | ≈22–25 次/tick | ≈810–1,085 次/tick | ≈2,800–3,400 次/tick | 不适用（数据 IR 无 VM，成本随规则数） |
| 每实例内存 | ≈0.5 KiB（Scope+4×i64） | 69.6 KiB（1 页 64 KiB+≈5.5 KiB） | 79.2 KiB（1 页+≈15 KiB） | 每单位固定状态区 ≤64 B（`[原型口径]`） |
| 实例创建 | Scope 200 ns | Store+Instance 32.4 µs | 10.3 µs | — |
| 模块加载/编译 | Engine 0.18 ms；compile 74 µs（2378 B） | Engine 0.1 µs；Module 6.75 µs（首次 106–207 µs；Eager 45–57 µs） | Engine 4.3 µs；Module 2.58 ms（首次 4.42 ms） | — |
| 忙循环中止（spin 10k/50k） | `ErrorTooManyOperations` 0.21–0.32 / 1.06–1.48 ms | `OutOfFuel` 3.9–5.2 / 19.1–26.6 µs | `Trap::OutOfFuel` 1.3–3.4 / 3.2–11.1 µs | 数据 IR：计数截断（确定） |
| 正确性 | 131,072 输入 0 不一致；跨刻状态 PASS | 0 不一致；**首调 +2905 fuel 坑** | 0 不一致；无首调坑 | ai-bench 10,000 tick 逐 tick 哈希一致 |

**同时要记住的旁证（ai-bench）**：确定性集成世界 10,000 tick × 2 实例逐 tick 哈希一致、257.1 µs/tick（含哈希 154.6 µs → 步进 ≈102.5 µs，`ai-bench/README.md:79`）；宏观 LifeEvent 100/tick 7.9 µs、JobClaim 小档 16.6 µs/tick、时间轮空转 2.8 ns/tick、路径等见 EV-P36–P40。这些数字说明：**一个精简竞技场若走数据 IR，每 tick 的模拟本体应在几十 µs 量级**（单位数 100–500、网格 32×32–64×64），预算绰绰有余；真正的成本在 WASM（若启用）与内容/UI。

### 3.2 场景换算（`[推算]`，基于上表；仅作预算归属参考，不作验收阈值）

- **小对局（1v1 各 10–20 单位，每方每刻 10–40 次 think → 20–80 次/tick）**：数据 IR 可忽略（<10 µs `[估算]`）；wasmi 8–34 µs/tick；wasmtime 3–11 µs；Rhai 0.33–1.33 ms（勉强但浪费）。→ 小对局用数据 IR；若要支持"真实语言"，wasmi 也绰绰有余。
- **中/大对局（1000 单位/刻）**：wasmi 0.445 ms/tick（11% of 4 ms）；wasmtime 0.123 ms；若走 wasmi 且 10 Hz，整 tick 本体（模拟+哈希+纪律）估 0.2–0.5 ms `[估算]`，总计 <1 ms/tick。
- **压力档（4000 单位/刻）**：wasmi 1.474 ms（37% of 4 ms）；wasmtime 0.573 ms；内存：若用"每分区单 Store+Instance + 64 B/实体状态区"→ 4000×64 B=256 KiB `[原型口径]`，可接受；若误用每实体一实例 → 272–309 MiB `【推算】`，不可行。
- **数据 IR 的 4000 单位档**：按"每单位每刻 1–8 条规则求值、每条 50–200 ns"估 0.2–6.4 ms `[估算]`（取决于规则数/选择器复杂度，需 P1 原型实测）；首次发布把竞技场规模默认定为 ≤500 单位/方、≤2000 单位总计，压力档另测 `[待裁决]`。
- **快速验证**：`wasmtime` 的编译 2.58 ms/模块、二进制约 17 MB、冷构建约 4 分钟（`script-bench` README：wasmtime+Cranelift 构建 4 分 57 秒–5 分 09 秒，`prototype/script-bench/README.md:20`）→ 说明为何**不把 wasmtime 作为游戏默认后端**（M-05：只离线/竞技场加速）；wasmi 是纯 Rust、~0.1 µs 引擎创建、6.75 µs 模块编译、Eager 45–57 µs，适合作为挑战者包加载（每包一次编译/预热，不在 tick 热路径）。
- **燃料口径**：本原型逻辑稳态 745–883 fuel（wasmi）；若默认每调用上限 20,000 fuel（script-bench 的 reset 口径），余量约 20×；若沿用 23 章草案 `100_000/tick/模块` `[本稿推断，待验证]`，1000 单位×~800 fuel ≈ 800k fuel/tick，远超 100k——**说明草案的 100k 需按竞技场规模重标定**（或按"每单位每 tick 上限"而非"每模块每 tick 上限"）；建议：每单位每 tick `fuel_per_unit=4,000`、全局 `fuel_per_tick = min(units×4000, 4_000_000)` 的起点，需 P1 原型校准 `[待裁决]`。

### 3.3 人力成本模型（`[估算]`，1 人周=1 人×5 天，含测试与文档；不含美术）

| 模块 | 估算 | 说明 |
|---|---|---|
| B-核心：IR + 精简模拟 + `wb_headless arena` + 回放/哈希 + 单测 | 3–5 人周 | 形态 1（子模块）约 2–3 人周；形态 2（独立 crate）再加 1–2 人周 |
| A-lite：卡牌/牌组数据编辑器（表单/文本牌组码）+ 积木 JSON 编译后端 + 模板库 10–20 套 | 2–4 人周 | 积木编辑器完整 UI 另计 4–8 人周 |
| 课程/关卡 10–20 关（引擎侧 0.5–1 人周 + 内容每关 0.2–0.5 人周） | 3–8 人周 | 内容量为主 |
| 观战/回放观看器最小版（复用 I-06 P0/fx） | 2–4 人周 | 不含美术与动画 |
| 本地 ELO + 幽灵 + 本地锦标赛（AR-13/14） | 1–2 人周 | 纯 Rust、无依赖 |
| Fuel/预算与共享包校验（AR-06/09/10 数据侧） | 1–2 人周 | WASM 侧另计 |
| Arena→World 导出（AR-15） | 1.5–3 人周 | 依赖 I-03 P1 Mod overlay |
| 解说模板 + LLM 教练原型（AR-12） | 0.5–2 人周 | LLM 默认关 |
| **A+B 首发合计（不含关卡内容与积木 UI）** | **约 10–18 人周** | 可拆为 2–3 个独立小里程碑；不挤占主线时按独立排期 |
| **C（WASM 竞技场，wasmi + 状态区 + 工具链 + 确定性测试）** | **4–8 人周** | 对应 I-01 对 D 的 8–16 人周估算下限（不含平台） |
| **完整积木编辑器 UI（Blockly 类 WebView 或 egui 自绘）** | **4–8 人周** | 视 A-lite 数据决定 |
| **在线天梯/账号/服务器/运营** | **不估（驳回）** | 数月级 + 持续运营，与单机沙盒定位冲突 |

### 3.4 预算归属与运行期目标（建议值，非冻结）

- `BUD-ARENA`（独立，不进 4 ms 主线总和）：中档竞技场（≤500 单位、网格 ≤64²、数据 IR）目标 **≤0.5 ms/tick** `[待实测]`；压力档（≤4000 单位、wasmi）**≤2 ms/tick** `[待实测]`；WASM 启用时 `fuel_per_unit=4,000`、`fuel_per_tick≤4,000,000`、`module_size≤2 MiB`、`memory≤16 MiB/实例`、`instances≤max(1, units/256)+16` `[待裁决]`。
- 回放体积：动作日志每帧 ≤ units×16 B + 事件；关键帧每 50 tick 一个 `StateHash`（8–16 B）；>10 分钟回放可分段/压缩；上限 64 MiB/回放 `[待实测]`。
- 首次运行/加载：包编译（数据 IR ≤1 ms/包；wasm 模块 wasmi Eager 45–57 µs/703 B 量级 `[原型]`，大模块线性增长）+ 实例池创建 ≤ 32.4 µs/实例，加载期完成，不进 tick 热路径。

---

## 4. 原型验证计划（最小可跑，1–3 个原型）

### P1（优先）：`arena-spike`——最小 1v1 竞技场 + 数据 IR + 确定性回放（2–3 人周 `[估算]`）

- **目标**：验证"闭集 Arena IR 竞技场在数据层可玩、可确定、可回放、比 WASM 便宜且足够表达".
- **最小范围**：32×32 网格；每方 20 单位（2 类：采集者/战士）；闭集动作 8 个（Move/Attack/Collect/Build/EmitSignal/SetGoal/Wait/Produce）；条件 8 个（hp/资源/距离/信号/时间/邻居数/自身状态/记忆槽）；选择器 4 个（最近敌人/最弱友军/最近资源/自身）；`mem[8]`；`ArenaPack` RON + 编译 + `ContentDiagnostic`；`wb_headless arena --scenario duel --seed 42 --ticks 2000 --pack a.ron --pack b.ron --out replay.json` 等价 CLI（独立原型二进制，不必进 game 仓库）；回放 + 50 tick `StateHash`；预算计数器。
- **验收指标**：① 双实例同种子 2000 tick 逐 tick `StateHash` 一致（100%）；② 回放逐字节一致；③ 非法包（未知原语/超预算/深嵌套）拒绝并给出 `ContentDiagnostic`；④ 每 tick 时间在 500 单位档 ≤0.5 ms（开发机 `[待实测]`）；⑤ 同场景下与"手写 Rust 同样逻辑"对照输出一致（对拍，借鉴 script-bench 131,072 输入方法）。
- **产物**：`prototype/arena-spike/`（Cargo 项目，零第三方依赖或仅 `serde`/`ron` 视环境）+ `synthesis/blueprint/prototype-results-arena.md` 节 + EV 编号申请。

### P2：`arena-wasm-spike`——wasmi 分区单实例 + 固定状态区 + 燃料（4–6 人周 `[估算]`，条件：P1 通过且主进程批准 C 的 spike）

- **目标**：验证 C 路线的工程可行性（不承诺上线）：每分区 1 `Store+Instance`（wasmi 2.0.6，`consume_fuel(true)`、`floats(false)`、`CompilationMode::Eager`），每实体 64 B 固定状态区按偏移传入 `think(ptr)`；100/500/1000/4000 单位/刻批量；燃料上限/截断/回退；跨刻状态持久（状态区 + 导出/导入）；与 P1 数据 IR 同场混合对战（一方 IR，一方 wasm）。
- **验收指标**：① 1000 单位/刻 ≤0.5 ms（wasmi 分区单实例，参照 script-bench 0.445 ms 基线 `[待实测]`）；② 4000 单位/刻 ≤2 ms 且内存 ≤1 MiB/分区状态区 + 实例池；③ 双实例 2000 tick `StateHash` 一致、回放一致；④ `OutOfFuel`/超内存/非法导入/无导出函数 → 截断回退默认行为并记事件，不 panic；⑤ 首次调用燃料=稳态（Eager）；⑥ 燃料值/版本入回放头；⑦ 跨平台逐位一致 `[待验证]`（至少同机 + 记录差异说明）。
- **产物**：`prototype/arena-wasm-spike/`（依赖 `wasmi 2.0.6`，按 `prototype/script-bench/Cargo.toml` 的代理与构建方式复现）+ 结果节。

### P3（可选）：`arena-ladder-spike`——本地 ELO + 幽灵 + 锦标赛（0.5–1 人周 `[估算]`）

- **目标**：验证本地激励闭环（无 UI）：读目录下 N 个包 + 规则集 + 种子集 → 循环赛 → ELO 更新 → 导出 `table.json`；幽灵匹配（±分差放宽/去重/只留最新）；同目录同种子结果确定。
- **验收指标**：ELO 公式向量测试全过；两次运行结果逐字节一致；非法包不进入赛程并列入报告；256 幽灵规模匹配 ≤1 ms `[估算]`。
- **产物**：可并入 P1 的 `--tournament` 模式 + 结果节。

### P4（可选，依赖 I-06 P0）：`arena-replay-view`——观看器最小版

- **目标**：`wb_app` 读 `replay.json` 在 2D 网格上渲染单位/信号/火/动作箭头（占位像素图），支持暂停/单步/倍速/跳关键帧；`--screenshot` 出评审帧。
- **验收指标**：回放跳转与连续播放逐帧一致；观看不影响逻辑；1000 帧回放加载 ≤200 ms `[估算]`；截图门禁通过。

---

## 5. 风险与开放问题

### 5.1 风险清单（按严重度）

1. **【高】范围蔓延、分散主线资源**：I-01 已警告 D 类竞技场"8–16 人周起 + 平台/治理成本"；I-09 的 A+B 也需 10–18 人周。缓解：只做 A+B-lite、独立小里程碑、不进 V0–V4 强制门、不建服务器、不做账号；每个原型都有 kill criteria（P1 若 500 单位档 >1 ms 或双实例不一致，先修再谈）。
2. **【高】两套模拟/两套规则导致分叉与维护**：竞技场自带精简模拟，可能被期望"复刻主线生物/生态"。缓解：产品文案明确"竞技场是抽象单位与独立规则集"；主线与竞技场只通过 AR-15 单向数据转换；`wb_arena` 不依赖 `wb_sim`、`wb_sim` 不依赖 `wb_arena`（GATE 断言）。
3. **【高】WASM 确定性与跨平台风险**（若做 C）：wasmi 首调 +2905 fuel 坑、燃料单价随版本漂移、wasmtime JIT 跨 CPU 不一致、浮点 NaN 规范化、host imports 的隐性不确定性（时间/内存/哈希序）。缓解：wasmi 默认 + Eager + `floats(false)` + 整数/定点 + 状态区 + 版本/配置入回放头 + 跨平台金样回归；wasmtime 仅离线加速。
4. **【中高】编辑器 UI 成本**：积木编辑器 4–8 人周且有 WebView/打包风险。缓解：先卡牌/牌组表单 + 积木 JSON 后端；等数据再决定是否做 Blockly 类 UI；encoder 只做本地静态前端不联网。
5. **【中高】玩家创作门槛与留存不确定**：编程对抗是小众品类；I-01 辩论已质疑"玩家是否愿意写代码"。缓解：关卡递进（WarriorJS 式）、模板/卡牌、一键试跑、观战/解说/理由 trace、名局回放；用"关卡通关率/分享率"作为 kill criteria。
6. **【中】内容审核/版权/安全**：共享包治理、许可红线（T-28）、恶意包、LLM 内容合规。缓解：闭集数据包 + 静态校验 + 默认禁用/试跑 + 元数据许可字段 + 只读录制代理；不做开放脚本上传（C 延后）。
7. **【中】性能被误接回主线**：若后续有人把 `wb_arena` 引入 `wb_sim`/`wb_app` 默认依赖，会破坏 4 ms 预算与 GATE-13。缓解：GATE-02/GATE-13 扩展断言 + `cargo tree` CI + 默认 feature 关。
8. **【中】平衡与激励**：PvP 强度失衡、赛季内容供给、刷分。缓解：PvE 关卡 + 固定种子分数挑战为主，PvP 为辅；同卡池/同预算；本地 ELO 去重；赛季内容由内容作者按模板产出。
9. **【中】与 I-01/I-03/I-06/I-08 的边界重叠与命名冲突**：`ArenaPack` vs `RuleDef`/`Mod overlay`、回放容器 vs 12 章、物种铸造器 vs ArenaPack 导出。缓解：统一在 R0 v0.4 与 27 章术语表登记；竞技场不另起与主线同名的类型；复用 `ContentDiagnostic`/`content_hash`/`blake3`。
10. **【低中】“看起来像主线内容但其实不是”的用户混淆**：主线有 201 物种/图鉴，竞技场只有抽象单位 → UI 分流、命名区分（"试炼场/竞技场"）。
11. **【低】`unsafe`/第三方依赖审计**：wasmi 纯 Rust 但仍引入依赖面；WASM feature 默认关；`cargo deny`/锁版本。

### 5.2 开放问题（供主进程裁决 / 后续 R2）

- **Q1** 形态：先做 `wb_headless arena` 子模块（零新 crate，2–3 人周），还是直接立 `wb_arena` crate（需 R0 v0.4）？
- **Q2** Arena 模拟是"独立精简模拟"（推荐）还是"复用 `wb_sim` 的单场景驱动"？两者的确定性/预算/维护成本如何取舍？
- **Q3** 竞技场存档/回放容器：独立 `.wbarena`/`replay.json`（推荐）还是复用 12 章回放格式（需扩展容器字段）？
- **Q4** `IntentKind` 9 白名单是否够用？竞技场原语（信号线/电网/火）是留在 `wb_arena` 内部动作枚举，还是扩展 `wb_api` 白名单（需 v0.4）？
- **Q5** `ArenaPack`/`CardDef`/`RulesetDef`/`LevelDef` schema 的 owner 归 13 章（扩展 API）还是 20 章（内容数据）？建议 13 为 owner、20 登记内容侧示例。
- **Q6** 积木前端选型：Blockly（WebView，快但引入 JS 栈）vs egui 自绘节点/块（原生但成本高）vs 仅卡牌表单 + JSON 导出？
- **Q7** C（WASM）是否作为首发可选 feature（wasmi 默认）还是完全延后到 A/B 需求验证之后（本报告推荐后者）？
- **Q8** ELO 参数：照搬 Gladiabots（起始 3000、K 50→20、匹配 ±100 放宽）还是本地简化（起始 1000、K=32）？幽灵上限与淘汰策略？
- **Q9** 观战解说/教练（LLM）与 24 章 `NarrativeRecord` 是同一类型/同一段还是竞技场独立 `ArenaNarrativeRecord`？录制格式与隐私边界？
- **Q10** 是否进 R0 v0.4、`wb_arena` 是否登记为第 14 个 crate（或"可选扩展"）、是否需要 `SystemId 0x0095`（本报告建议不登记主线 `SystemId`）？
- **Q11** 默认竞技场规模/预算：每方 ≤500 单位、网格 ≤64²、`fuel_per_unit=4,000` 等起点是否需要先由 P1 实测再定？
- **Q12** 多人联机（D-04 锁步 P2）下竞技场是否要跨机同步？建议 v1 仅本地/幽灵离线；在线跨机不在本轮。
- **Q13** Arena→World 导出（AR-15）是否需要主进程内容评审门（类似 Mod 审核）？建议需要：导出包走 I-03 校验 + 人工/社区评审。

---

## 6. 辩论题清单（13 题；供 `debate.md` 正反方与裁判使用）

1. **独立模式 vs 主线融合**：竞技场应作为完全独立的 `Mode::Arena`（独立种子/存档/预算/tick 循环、不进 `world_hash`），还是把"可编程单位"直接放进主线世界？——独立模式的代价是"两套模拟"，融合的代价是预算/确定性/范围蔓延；哪一害更小？
2. **A/B 共享 Arena IR**：积木 AST、卡牌/牌组、RON 文本、WASM 是否都应编译到同一闭集 IR？还是首发只做一种前端（卡牌或积木）？共享 IR 的抽象成本 vs 多套语义的维护成本？
3. **首发形态**：本轮应先以 `wb_headless arena` 子模块（零新 crate）落地，还是直接立 `wb_arena` crate 并走 R0 v0.4？"子模块先验证"会不会导致返工/代码膨胀？
4. **C（WASM）的时机与选型**：WASM 脚本竞技场是否应作为首发可选 feature？在 M-05（wasmi 默认/wasmtime 仅离线/Rhai 点缀）下，wasmi 的 0.42 µs/think 与"分区单实例 + 64 B 状态区"是否足以支撑"任意语言写 AI"的卖点？每实体一实例不可行后，状态区模型是否限制创作？
5. **"数据 IR 是否够玩"**：闭集 8–20 个动作/条件、8–16 个 i32 记忆槽的规则系统，能否支撑"有趣、可长期竞技"的玩法，还是必须在首发就上 WASM？请用 P1 原型数据与案例（Gladiabots 的节点图、WarriorJS 的每回合一个动作、Screeps 的完整 API）正面交锋。
6. **预算与中止**：竞技场采用确定性"燃料/操作数/规则计数"中止（并写入回放元数据）是否足够？是否需要墙钟看门狗作兜底（仅离线验收）？"透支/仓库"（Screeps bucket 式）是否应作为体验层引入？燃料上限起点（`fuel_per_unit=4,000`）是否合理？
7. **共享包安全与信任**：数据包"本地创建=可信、导入=默认禁用+试跑 1000 tick"是否足够？是否需要对共享包做签名/作者体系（不建在线账号的前提下）？WASM 包的权限清单/导入白名单如何呈现给普通玩家？
8. **行为原语范围**：首发是否应包含燃烧/电力/信号（Terraria 布线式）原语，还是先用移动/攻击/采集/建造/交易 + EmitSignal 做"纯单位对战"？原语越多越有趣还是越难平衡/越难学（"合理最优"）？
9. **留存与内容**：没有关卡/课程/观战/解说，单靠"编程对打"能否留住玩家？10–20 关课程 + 隐藏种子 + 三榜 + 本地 ELO/幽灵 是否是 P0 就应做的"最小留存包"？内容制作量是否被低估？
10. **本地天梯 vs 在线平台**：本地 ELO/幽灵/本地锦标赛是否足够，社区赛季与在线天梯是否应明确驳回或延后？"零服务器"的代价（公信力、跨玩家匹配、赛季运营）是否可接受？
11. **LLM 代理（D）边界**：外部 LLM/agent 作为选手（录制代理、不入正式榜）是否值得做？作为解说/教练（模板 fallback、默认关、只读事件流）是否能提升留存？如何防止 LLM 幻觉/成本/合规/隐私问题？是否应与 CodinGame 2026 "engineering agents" 趋势对齐，还是坚持"LLM 不参与模拟/排名"边界？
12. **Arena→World 导出**：把竞技场验证过的规则包导出为 `RuleDef`/Mod 数据包是否值得做？如何防止"变相脚本"（导出代码）与破坏主线平衡/图鉴稳定性？是否需要内容评审门？
13. **Kill criteria 与止损**：若首发后 N 周内关卡通关率/分享率/幽灵对局数低于阈值，是否应止损并移除竞技场入口？哪些指标算"需求被验证"（例如 ≥5 个真实创作用例、非作者玩家提交包数量、P1 原型 500 单位档 ≤0.5 ms/tick、双实例一致）？谁来决定下一步是 C（WASM）、还是收回到 I-01 的 deferred？

---

## 7. 参考来源

**本地锚点**

- `synthesis/blueprint/CONTRACTS-R0.md` v0.3.1：`C-02/SYS-0004`（行 198）、`C-03/CRATE-06`（行 475）、`C-03/TYPE-13/14/19`（行 541–547）、`C-04/BUD-SCRIPT`（行 707）、`C-04/GATE-13`（行 757）、`C-04/GATE-02`（行 746）、§3.1（行 514–517）、§3.1.1（行 519–521）、§6/变更记录（行 843–844、878–896）、crate 口径（行 466）。
- `synthesis/blueprint/SHARED_CONTEXT.md`：§7（行 67）、§8（行 73、79、88）、§9（行 102–105）、§12（行 132、140、142）、§13–§14（M-10/M-11）、§15（M-14 ①，行 170）。
- `从零开始的全新worldbox文档大全（也是最初的草案）/23-多人联机与Mod架构.md`：§4（行 665–767：§4.2 五条硬约束行 685–693、§4.3 重访条件行 695–702、§4.4 WASM 草案行 704–728、§4.5 script-bench 证据归档行 730–745、§4.6 数据行为 DSL 行 747–767）、§5.2（行 785–787）。
- `prototype/script-bench/`：`results/summary.txt`（行 1–158）、`results/probe.txt`（行 1–20）、`README.md`（行 1–95）、`src/logic.rs`/`logic.rhai`/`logic.wat`、`src/bin/probe.rs`。
- `prototype/ai-bench/README.md`（行 61–79）、`results/summary.txt`；`synthesis/blueprint/evidence-ledger.md`：EV-P25–EV-P28（行 445–454）、05 章对应行（行 555）、编号分配/迁移门（行 394–401）。
- 既有探索/裁决：`synthesis/ideas/I-01-scriptable-creature-api/{exploration.md,debate-SUMMARY.md,verdict.md}`、`I-02/verdict.md`、`I-03/verdict.md`、`I-04/verdict.md`、`I-05/verdict.md`、`I-06/verdict.md`、`I-07/exploration.md`、`I-08/exploration.md`。
- 实现仓库 `E:/新worldbox项目调查/game`：`crates/wb_api/src/command.rs:101-120`（`IntentKind` 9 白名单）、`crates/wb_headless/src/cli.rs:1`（子命令 `scenario|bench|version|list`）、`crates/`（13 个 active crate：`wb_api/wb_app/wb_core/wb_data/wb_headless/wb_mod/wb_narrative/wb_net/wb_path/wb_render/wb_save/wb_sim/wb_world`，无 `wb_script`）。

**外部快照（`web_refs/idea-09/`，2026-12-17 经代理只读抓取；清单与失败记录见 `web_refs/idea-09/SOURCES.md`）**

- W09-01 Blockly：`https://github.com/google/blockly` → `blockly-github.html`（README："interlocking, graphical blocks to represent code concepts… without having to worry about syntax"；Apache-2.0）。
- W09-02 CodinGame：`https://www.codingame.com/start/` → `codingame-home.html`（2026 首页 "the arena for engineering agents"；Bot programming、league、排行榜）。
- W09-03 Colobot: Gold Edition：`https://github.com/colobot/colobot` → `colobot-github.html`（GPL-3.0；1.3k stars；教育向编程游戏）。
- W09-04 Terraria Wiki · Wiring：`https://terraria.wiki.gg/wiki/Wiring` → `terraria-wiki-wiring.html`（Wires/Junction Box/Logic Gates/Actuator/Teleporter/Pumps/Traps/Timers）。
- W09-05 Autonauts：`https://store.steampowered.com/app/979120/Autonauts/` → `autonauts-steam.html`（"teaching them via Scratch-style programming"）。
- W09-06 The Farmer Was Replaced：`https://store.steampowered.com/app/2060160/The_Farmer_Was_Replaced/` → `farmer-was-replaced-steam.html`（"simple python-like language… isn't divided into distinct levels"）。
- W09-07 Screeps: Arena：`https://store.steampowered.com/app/1137320/Screeps_Arena/` → `screeps-arena-steam.html`（"new arenas every season, forcing you to adapt and write new code"；1v1 异步 PvP）。
- W09-08 Minecraft Wiki · Code Builder：`https://minecraft.wiki/w/Code_Builder` → `minecraft-wiki-codebuilder.html`（MakeCode；游戏内 agent）。
- W09-09 Bot Bowl：`https://raw.githubusercontent.com/njustesen/botbowl/master/README.md` → `botbowl-readme.md`（Blood Bowl AI 框架；Web 服务器/Docker；Justesen et al. 2019 IEEE CoG）。
- W09-10 GitHub API 检索：`gh-search-botbowl.json`、`gh-search-screeps-arena.json`（Bot Bowl 140 stars；Screeps Arena 生态 starter 70 stars、ScreepsDotNet 52 stars）。
- W09-11 Veloren（GitLab）：`https://gitlab.com/veloren/veloren` → `veloren-gitlab.html`（Rust 多人体素 RPG；插件/WIT 参考见 23 章）。
- 失败/未采用（如实记录）：`github.com/Bot-Bowl/botbowl` 404、`veloren/.../plugin` 404、`education.minecraft.net` 连接失败、`github.com/screeps/arena` 404、`blog.botbowl.io` 连接失败、`docs.screeps.com/arena/` 404（详见 `SOURCES.md` §二）。

**复用 `web_refs/idea-01/` 快照（2026-12-17 抓取）**

- Screeps：`screeps-arena.html`、`screeps-docs-game-loop.html`、`screeps-docs-cpu-limit.html`、`screeps-docs-global-objects.html`、`screeps-docs-simultaneous-actions.html`、`screeps-docs-architecture.html`、`screeps-docs-api.html`、`screeps-docs-creeps.html`。
- Gladiabots：`gladiabots-wiki-BotProgramming_Basics.html`、`gladiabots-wiki-Conditions_and_actions.html`、`gladiabots-wiki-Matchmaking_rules.html`、`gladiabots-wiki-Leagues_and_league_score.html`、`gladiabots-wiki-Game_modes.html`、`gladiabots-home.html`。
- Robocode：`robocode-api-robot.html`、`robocode-faq.html`、`robocode-book-quick-reference.html`、`robocode-tank-royale-readme.html`；WarriorJS：`warriorjs-readme.md`、`warriorjs-gameplay.html`、`warriorjs-space-api.html`、`repos/idea-01/warriorjs/docs/player/{gameplay.md,abilities.md,space-api.md,scoring.md}`。
- Halite III：`halite-iii-readme.md`、`halite-iii-Constants.hpp`、`halite-iii-Halite.hpp`、`repos/idea-01/halite3/game_engine/`；Lux AI S2：`lux-s2-readme.md`、`lux-s2-kits-readme.md`、`lux-s2-kits_python_README.md`、`lux-s2-kits_python_main.py`；microRTS：`microrts-readme.md`、`repos/idea-01/microrts`；Neural MMO：`neuralmmo-docs-api.html`、`neuralmmo-readme.md`；CodeCombat/Aether/CheckiO：`codecombat-home.html`、`codecombat-aether-readme.md`、`codecombat-readme.md`、`checkio-home.html`。
- 运行时文档：`wasmi-README.md`、`wasmi-config.html`、`wasmtime-config.html`、`wasmtime-limiter.html`、`rhai-book-safety-max-operations.html`、`nodejs-vm.html`、`luau-sandbox.html`、`mlua-README.md`。
