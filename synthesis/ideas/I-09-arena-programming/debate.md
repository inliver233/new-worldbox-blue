# I-09 议题辩论记录：「生物编程竞技场」——可视化积木、数据 DSL 编译式竞技场、WASM 脚本与外部 LLM 代理

> - 议题：I-09（天马行空实验室）｜阶段：debate（结构化正反辩论 + 裁判结论建议，供主进程裁决）
> - 日期：2026-12-17｜主持与裁判：I-09 辩论子进程（中立）
> - 主要依据：`synthesis/ideas/I-09-arena-programming/exploration.md`（下称“探索”，16 概念 AR-01…AR-16、13 道辩题、推荐 A+B 首发 / C 延后 / D 离线可选）；`synthesis/ideas/I-01-scriptable-creature-api/{verdict.md,debate-SUMMARY.md}`；`I-02`、`I-05`、`I-06`、`I-07`、`I-08` 的 `verdict.md` 与 `I-07/I-08/debate.md`（结构与文风先例）；`synthesis/blueprint/CONTRACTS-R0.md`（下称 R0；现行 v0.3.2，编号与 v0.3.1 一致，按编号引用 `〔R0:编号〕`，行号取自 v0.3.1）；`synthesis/blueprint/SHARED_CONTEXT.md` §7–§15（M-05、M-08-2、M-08-5、M-10、M-11、M-14 ①）；`synthesis/blueprint/GAME_DEV_REQUIREMENTS.md`（U37/U38/U40、D40 铁律、NFR/ARCH §8）；`prototype/script-bench/`（EV-P25–EV-P28；`results/summary.txt`、`results/probe.txt`、`README.md`）；`prototype/ai-bench/README.md`；草案 `23-多人联机与Mod架构.md` §4（行 665–767）、§5.2（行 785–787）；实现仓库 `E:/新worldbox项目调查/game`（`crates/wb_api/src/command.rs:101`、`crates/wb_headless/src/cli.rs:1`、13 个 active crate、无 `wb_script`）；`web_refs/idea-09/`（W09-01…W09-11）与 `web_refs/idea-01/`（Screeps、Gladiabots、WarriorJS、Halite III、Lux AI S2、microRTS、Neural MMO、CodeCombat/Aether 等）。
> - 口径：只使用有来源锚点的论据；推断标 `[推断]`、归纳标 `[归纳]`、设计建议标 `[设计]`、待验证标 `[待验证]`、本机原型实测标 `[原型实测·开发机]`（`[原型未迁移]`，不是验收阈值）、目标值标 `[目标]`；探索报告中的成本数字均为 `[估算]`，不得当作验收阈值；外部网页均以 `web_refs/idea-09/`、`web_refs/idea-01/` 的 2026-12-17 快照为准，仅作先例，不拷贝其代码/美术/专有名词/数值（T-28 许可红线）。
> - 立场安排：正反两方均为“最强论据”陈述，不代表裁判结论；裁判结论见 §0、§3、§4、§5、§6。子进程只写本文件，不改 `verdict.md`、不改任何代码与状态文件。

---

## 0. 裁判速览

### 0.1 一句话建议裁决

**建议主进程裁决：I-09「部分采纳、条件性延后」——承认 A+B（数据 IR 竞技场）在架构与成本上可行，但 不排进 V0/V1；定为 V2 候选。** 只批准 **P0 = 离线原型 spike（`prototype/arena-spike`，不进 game 仓库、零 R0 改动、零主线预算）** 作为去风险研究，且开工时机须在 V0 垂直切片走通、I1–I4 合并后；**P1 = A+B-lite 生产落地**（独立 `wb_arena` / `wb_headless arena --arena`、Arena IR、`ArenaPack`+哈希、最小关卡、最小观战/回放、本地 ELO/幽灵、确定性预算）须在 **V1 demo 稳定 ≥1 个里程碑 + P0 全部断言通过 + 明确的创作需求证据 + 主进程就“非 wb_script 的数据竞技场”作出新的正面裁决 + R0 v0.4 获批**之后才立项；**C（WASM 竞技场）延后**，沿用 M-05 的 wasmi 默认 / wasmtime 仅离线、Eager、`floats(false)`、分区单实例 + 每实体固定状态区，须全部重访条件满足才评估；**A 完整积木编辑器 UI 延后**（P2 门控）；**D 只允许离线模板解说与默认关的 LLM 润色/教练**，外部 LLM 代理只可“录制代理”娱乐展示、**驳回**其参与裁决、排名、回放与 `world_hash`。**明确驳回**：解禁 `SCRIPT`、创建 `wb_script`、每实体一 wasm 实例、墙钟裁决、在线账号/天梯服务器/赛季运营、把竞技场预算计入主线 4 ms。R0 v0.4 变更仅在 P1 立项时登记（见 §5）。

### 0.2 三方立场与最锋利论据

**正方（Pro：值得做，A+B 首发）**

1. **零新系统、零主线预算的 UGC 玩法线**：竞技场不需要新的模拟内核或脚本 VM——把 I-01 已冻结的「只读快照 → 闭集 Intent → 刻末 `OrderKey` → 派生 RNG → 失败回退」原样搬进独立命名空间，复用 `wb_data` 同一条内容管线（`ContentDiagnostic`/`content_hash` 角色扩展）、`wb_core::blake3`（M-14 ①）与 `wb_api` 纯类型，就是一条「0 新 `SystemId`、0 主线预算、0 脚本层」的玩法线。对「可编程生物 / 每个生物都有理由」这一卖点，它是唯一不碰 4 ms 预算的验证路径。
2. **品类骨架成熟且与本项目同构**：Screeps、Robocode、Gladiabots、CodinGame、Halite III、Lux AI S2、microRTS 已收敛出同一骨架（只读视图→意图→刻末裁决→硬预算→确定性回放；探索 §0.3 第 1 条）；Gladiabots 的节点图「条件/动作四步 + 每 tick 只执行首个有效动作」、Screeps: Arena「每赛季新场地迫使你改写新代码」、CodeCombat 530 关 + Aether 时间旅行调试、WarriorJS 关卡解锁能力、The Farmer Was Replaced 的「程序驱动沙盒」都证明「教学递进 + 可解释失败 + 可分享创作」有真实受众（`web_refs/idea-09/`、`web_refs/idea-01/`）。
3. **成本已算清、介质可选**：同一段最小 think 逻辑实测 Rhai 16.2 µs、wasmi 0.42 µs、wasmtime 0.13–0.15 µs，批量 1000 单位/刻 wasmi 0.445 ms、wasmtime 0.123 ms（`script-bench/results/summary.txt`）；而原生规则/效用 AI 仅 23.3–35.8 ns/决策、2000 实体效用 AI 45.1 µs/tick（`ai-bench/README.md`）。数据 IR 竞技场比 wasmi 便宜约 1–2 个数量级（探索 §0.3 第 6 条），首发只需数据层。
4. **不冲突、可回退**：不解禁 `SCRIPT`、不建 `wb_script`、不公开 ABI；`wb_arena` 以 feature 默认关注入 `wb_headless`/`wb_app`，`wb_sim` 不依赖；独立种子/存档/回放容器/预算键 `BUD-ARENA`；关掉就是零调用零内存。I-01 辩论摘要里「先以种子挑战/脚本分享这类零平台成本的形式验证需求」与 I-09 的数据化竞技场同向。
5. **与 U37/U40 的长线目标一致**：游戏要成为像 WorldBox/Dwarf Fortress 那样有生命力的整体，UGC 与外延玩法是长期留存来源；竞技场作为主菜单里的独立「试炼场」，不打扰主线沙盒。

**反方（Con / 红队：现在不该做，架构可行≠现在该做）**

1. **I-01 刚把同类东西推后，换掉 VM 不等于换掉成本**：I-01 裁决第 3 条把 D（开放编程竞技场，WASM ABI + ELO + 幽灵回放）明确写成「仅在 C-lite 落地并验证后作为独立外围模式」；不到一天用「数据版竞技场」把它请回来，等于绕过自己的重访条件。就算砍掉 VM，第二套模拟、第二套规则/平衡、第二套回放格式、关卡的长期内容供给、编辑器 UI、前端 schema 迁移与编译器版本化一个都不少：探索自估 A+B 首发 10–18 人周、完整积木 UI 另计 4–8 人周、关卡内容 3–8 人周——这是「一个独立小游戏」的体量。
2. **U40/D40 的可玩性铁律与优先级**：用户原话是「一个游戏要真的能玩……而不是各种技术 demo 测试大拼接」。`GAME_DEV_REQUIREMENTS.md` §6 明说 UI-SCR-01…20 尚未编码、真实资产/字体/图集未接入、完整内容加载是缺口，§7 的 P0/P1 清单里没有任何竞技场项。V0 垂直切片（新游戏→生成世界→看到画面→时间流动→生物活动→玩家干预→存读档→连续游玩）还没走通时，竞技场就是最像「玩具拼图」的那块。
3. **需求未验证，且品类小众**：I-01 辩论已质疑「玩家是否愿意写代码」；所有外部先例是作品自述与百科二手（`SOURCES.md` 已如实记录 6 条抓取失败），没有任何本作玩家测试。编程对抗是硬核小众品类；本作的卖点是上帝沙盒与「看世界自己演化」，玩家画像未必重合。探索把「留存」压在教学递进 + 观战 + 解说上，但这三样的成本恰恰被低估。
4. **可解释性/荣誉不可保证**：单机离线意味着本地 ELO/幽灵「自娱自乐」、可被改文件；没有服务器就没有公信力、跨玩家匹配与赛季运营；而一旦要做在线，就与单机沙盒定位（T-30 联机/Mod/LLM 为 SHOULD/可选）冲突。
5. **隐性维护账**：两套回放容器、两套规则集、两个内容校验入口、一份永远要供给的关卡内容、一个永远可能漂移的 IR 编译器（`ir_version` 迁移）、一条新增测试族 `R-26`、9 个章节的回填；每改一次主线原语都会引诱「让竞技场同步主线」的耦合。37 个槽位里最稀缺的是审校/合并带宽，不是点子。

**中立裁判（最锋利的一句）**

> 两方其实不在同一个问题上交锋：正方证明了「竞技场在数据层可行、不违 I-01、很便宜」（**能力问题**），反方证明了「现在不该把资源投给它」（**时机与优先级问题**）。所以结论不是「采纳/驳回」二选一，而是**「承认可行性、拒绝现在排期」**——把 I-09 定为 **V2 候选**，只放行一个离线原型 spike 作为去风险研究；生产落地须走新裁决 + 需求证据 + R0 v0.4 三道门。

**最锋利的正方论据（一行）**：数据 IR 竞技场不新增系统、不进主线预算、不碰脚本层，是「可编程生物」卖点唯一不触碰 4 ms 预算的验证路径。

**最锋利的反方论据（一行）**：在 V0 垂直切片都还没闭环时把 10–18 人周投进一个自带模拟、平衡、回放、关卡与编辑器的小游戏，正撞 U40「真可玩、不是 demo 拼接」的红线。

### 0.3 13 题裁决倾向速览

| # | 辩题 | 裁决倾向（建议） | 一句话理由 |
|---:|---|---|---|
| 1 | 是否值得为游戏做编程竞技场 | **有条件值得：V2 候选，不进 V0/V1** | 架构可行、成本中低；需求未验证、时机在后 |
| 2 | 与 I-01 驳回 wb_script 的关系 | **不冲突但须新裁决 + 硬约束 8 条** | 数据 IR 属四类扩展内；只读/Intent/派生 RNG 同源；不得命名 `wb_script`、不得带出 ABI |
| 3 | A 积木 vs B 数据 DSL vs C wasm vs D LLM | **A-lite + B 首发；A 完整 UI、C 延后；D 仅离线解说/教练** | C 的卖点（任意语言）被每实例 69.6 KiB 与跨平台确定性拖住；D 不可确定复现 |
| 4 | 沙箱与性能配额 | **确定性计数为唯一裁决；墙钟仅诊断；数字待 P1 标定** | 燃料随运行时版本/配置漂移，必须入回放头；`fuel_per_unit=4,000` 只是候选初值 |
| 5 | 确定性回放与共享包内容哈希 | **采纳；独立哈希角色 `arena_pack_hash`/`arena_meta_hash`，复用规范序列化与 blake3** | 不得另起第四套哈希家族；行为哈希与元哈希分离；编译前后双记录 |
| 6 | 独立 arena 命名空间/不动主线 | **采纳为铁律；生产形态直接用 `wb_arena` crate** | 子模块形态只用于原型；`cargo tree` 门禁断言 + feature 默认关 |
| 7 | 观战/排行/赛季 | **最小观战/回放 P1；本地排行 P1；赛季仅数据级 `RulesetDef`（P2 可选）；在线驳回** | 复用 I-06 P0 时间轴，不另造回放/时间轴；不做运营 |
| 8 | 课程/关卡/教程 | **最小战役 8–12 关（P1 内容作者产出）；隐藏种子 + 本地三榜；在主教程之后** | 留存的必要条件，但内容量被低估；必须在 V1 主线引导完成之后 |
| 9 | 天梯 ELO 最小版 | **采纳为本地激励（P1）；参数数据化；不是公信力** | 照搬 Gladiabots 分段 K 或简化 1000/32 均可；幽灵上限 256；可篡改，不防作弊 |
| 10 | 解说与 LLM 可选 | **模板解说 P2 可选；LLM 润色/教练仅默认关离线形态；LLM 当选手只可录制娱乐** | 24 章边界：`effects_enabled` 默认关、`NarrativeRecord` 录制、不入 `world_hash` |
| 11 | 社区内容审核/恶意脚本 | **Tier 0 静态上限 + 导入默认禁用 + 无头试跑；C 延后则无真正恶意脚本；不建签名体系** | 数据包无代码执行；哈希即身份；许可元数据 + T-28 |
| 12 | 维护成本与优先级 | **排在 V1/内容/美术/音频/UI 之后；两套模拟/回放/内容供给是硬成本** | 10–18 人周 + 持续内容；37 槽位的最稀缺资源是审校与合并带宽 |
| 13 | 是否该进 V1 还是 V2 | **不进 V1；V2 可选附加里程碑（M+）；P0 spike 不占 V1 门禁** | 16 章 V0–V4 门禁不变；V1 是主线 demo 剧本 |

### 0.4 核心冲突与关键判断（数字口径先对齐）

1. **探索报告的「P0 首发」与 U40 的冲突**：探索把「B-核心 + A-lite + 关卡 + 观战 + ELO」合成一个 10–18 人周的 P0，并建议「进入独立排期/后置里程碑」。裁判认为这实际上是一个**完整的 V2 小游戏**，不是 P0；真正的 P0 只能是**离线 spike**（2–3 人周 `[估算]`，不进 game 仓库）。
2. **I-01 裁决第 3 条的文本约束**：I-01 verdict 第 3 条写「后置（D：开放编程竞技场，WASM ABI + ELO + 幽灵回放）：仅在 C-lite 落地并验证后作为独立外围模式」。I-09 的 A+B 是「无 WASM ABI、但有 ELO + 幽灵回放」的新对象——**「ELO + 幽灵回放」部分落在 I-01 D 的字面范围内**，因此**不能**由本辩论或探索报告自动生效，必须由主进程作出**新的正面裁决**（建议在裁决中写明「I-09 数据 IR 竞技场 ≠ I-01 D 的 WASM 竞技场；D 项中 WASM ABI 部分仍 deferred」）。
3. **数字依据（均为 `[原型实测·开发机]` `[原型未迁移]`）**：
   - `script-bench`：think 均值 Rhai 16.2 µs / wasmi 0.42 µs / wasmtime 0.13–0.15 µs；每 tick 批量 N=1000 为 16.78 / 0.445 / 0.123 ms；N=4000 为 73.50 / 1.474 / 0.573 ms；每实例内存 Rhai ≈0.5 KiB / wasmi **69.6 KiB** / wasmtime **79.2 KiB**；实例创建 200 ns / **32.4 µs**（probe 中位 43.95 µs）/ 10.3 µs；wasmi 稳态 fuel 745–883（`summary.txt`：min 745 / avg 823.46；含 LazyTranslation 首调 3699）、wasmtime 658–784（avg 722.83）；**wasmi 默认 `LazyTranslation` 首调额外 +2905 fuel**（`probe.txt`：「engine2 first-call fuel=3699 second-call fuel=794」「fuel=1000 → required_fuel 2905」；改用 Eager 编译 45.2 µs 后首调=稳态 794）；wasmi `spin` 10k/50k fuel 在 3.9–5.2 / 19.1–26.6 µs 内 `OutOfFuel`；Rhai `max_operations` 最小通过值 743，spin 10k/50k 在 0.21–0.32 / 1.06–1.48 ms 内中止；wasmtime 模块编译 2.58 ms、二进制 16.99 MB、冷构建约 4–5 分钟；三引擎 131,072 固定输入对拍 0 不一致。
   - `ai-bench`：效用 AI 23.3 ns/decision，2000 实体 think=1 45.1 µs/tick；规则查询 35.8 ns/query（128 条索引），2000 次/tick 70.3 µs，4096 条 367 µs；确定性集成世界 10,000 tick 双实例逐 tick 哈希一致，257.1 µs/tick（含哈希 154.6 µs → 步进 ≈102.5 µs）；0 浮点 / 0 `HashMap` / 0 `unsafe`。
   - 主线预算（`SHARED_CONTEXT.md` §7/§8、R0 C-04）：1024² 常规 2.32 ms / 峰值 4.00 ms；CA 1024² 1.79 ms、2048² 7.74 ms；规则求值 0.35–0.7 ms；`BUD-SCRIPT` 当前恒 0，0.4 ms 仅 M-05 的 P3 条件预留；`GATE-13` 仅保留门禁部分激活。
   - 实现仓库：`crates/` 13 个 active crate（`wb_api/wb_app/wb_core/wb_data/wb_headless/wb_mod/wb_narrative/wb_net/wb_path/wb_render/wb_save/wb_sim/wb_world`），无 `wb_script`；`wb_headless` 子命令仅 `scenario|bench|version|list`（`cli.rs:1`）；`IntentKind` 9 白名单 `Move, Attack, Follow, Interact, Build, Produce, Trade, SetGoal, EmitSignal`（`wb_api/src/command.rs:101-120`）。
4. **探索报告中的五处需要收紧的口径**（详见 §3 与 §5）：
   - ① 探索「P0 首发」应拆为「P0 离线 spike / P1 生产落地 / P2 扩展」，且 V1 之后才排期；
   - ② 探索把 `ArenaPack`「行为哈希（程序+ruleset+ir_version）」与「元哈希」分开是对的，但**不得**直接复用 `data_hash`/`rule_hash`/`content_hash` 三个既有名字（I-03 的 `content_hash` 分层归 `wb_data` owner）——应新增 `arena_pack_hash`/`arena_meta_hash`/`arena_ruleset_hash` 角色并登记进 R0 v0.4；
   - ③ 探索「先形态 1（`wb_headless` 子模块）→ 形态 2（`wb_arena` crate）」：裁判改为**原型 spike 独立在 `prototype/`，生产落地直接 `wb_arena` crate**，避免 2000+ 行子模块返工与 `wb_headless` 膨胀；
   - ④ 探索的 `fuel_per_unit=4,000`、`instances ≤ max(1, units/256)+16`、`memory ≤ 16 MiB/实例` 为 **未标定候选值**，P1 之前只作为 `[待裁决]` 记录，不进契约；数据 IR 成本必须**把选择器复杂度计入**（不能只按「每条规则 1 次求值」计），建议编译期给每条规则估算成本（`rule_cost`），点击即算；
   - ⑤ 探索说「Issue I-09 不触发 I-01 C-lite 四项重访条件」——成立；但「ELO + 幽灵回放」落在 I-01 D 的字面范围内，须新裁决（见 0.4 第 2 条）。

---

## 1. 逐概念正反评述（AR-01…AR-16）

> 口径：每个概念给「价值 / 风险 / 最小可行形态 / 裁决倾向」四项；「裁决倾向」为辩论子进程建议，主进程裁决为准；成本沿用探索 `[估算]` 并注明本辩论的加减。所有概念默认只在独立命名空间生效，不写主线世界、不进主线 `world_hash`、不改 `BUD-SCRIPT=0`。

### 1.1 路线 A：可视化前端（AR-01 积木、AR-02 卡牌）

#### AR-01 可视化积木编辑器（Visual Block Editor）

- **价值**：零代码门槛是竞技场能否触达「不写代码的沙盒玩家」的关键。Blockly 自述用互锁图块表示代码概念、让用户「无需担心语法」（`web_refs/idea-09/blockly-github.html`）；Autonauts 用 Scratch 式编程教机器人（`autonauts-steam.html`）；Colobot 把「给载具写程序」做成教育向编程游戏（`colobot-github.html`）；Minecraft Code Builder 用 MakeCode 在游戏内驱动 agent（`minecraft-wiki-codebuilder.html`）。积木 AST 是纯结构化数据，编译到 Arena IR 后天然无代码执行、无沙箱开销、天然确定。积木还能「一键展开为文本/RON」，构成从积木到文本的学习阶梯；课程关卡可按进度解锁新积木块。
- **风险**：① 编辑器 UI 是实打实的成本（探索估 4–8 人周 `[估算]`，外加 WebView 依赖与跨平台打包）；② 表达力有限，跨刻多步规划只能靠记忆槽与状态机块硬拼；③ 维护面：积木种类、schema、翻译、图标、无障碍都要长期跟进；④ WebView 方案引入 JS 运行时与安全/更新面，自绘（egui）方案成本更高；⑤ 与 AR-02 卡牌语义重叠，若不同步设计会出现「积木一套语义、卡牌一套语义」。
- **最小可行形态**：**只做「积木 JSON schema + `compile_blocks()` 编译到 Arena IR + 往返/诊断测试 + 闭集 12–20 种块」**（探索估 1–2 人周 `[估算]` 的数据前端），编辑器 UI 先不做或只做只读树视图；块集合与卡牌共用同一组原子（`wb_data::dsl::atoms` 单一真源，M-04）。`blocks_version` 写入行为哈希。
- **裁决倾向**：**A-lite（schema + 编译后端）随 P1 一并采纳；完整积木编辑器 UI 延后（P2 门控）**——触发条件：A-lite 的卡牌/模板数据证明「低门槛入口不足」且有 ≥N 名玩家反馈看不懂牌组码。驳回「首发即做 Blockly 类 WebView 编辑器」。

#### AR-02 卡牌规则编辑器（Card / Deck Rule Builder）

- **价值**：比积木更轻的首发入口。Gladiabots 的节点图语义（条件/动作共用「目标类型→过滤器→选择器→判定」四步，每 tick 只执行首个有效动作；`web_refs/idea-01/gladiabots-wiki-Conditions_and_actions.html`、`BotProgramming_Basics.html`）证明「配一套规则而不是写代码」可以撑起一个长寿命竞技游戏。卡牌化带来三个独特好处：① 牌组天然有界（每张卡有费用/复杂度，即预算），平衡可控；② 牌组码可短码分享（`WBAR1-<base32>`）；③ 观战时可直接显示「本步由第 3 张卡触发」，与「每个生物都有理由」卖点天然契合。关卡可给固定卡池（「用这 8 张卡守住 5 波」），PvP 可做同卡池公平对战。
- **风险**：① 与 AR-01 功能重叠，必须共用 IR 与编译器；② 表达力上限低于 WASM，长程策略有限，需靠记忆槽条件卡缓解；③ 卡池平衡需要数据调参与锦标赛回归；④ 卡面美术是内容成本（可先用 20 章图标或占位）；⑤ 「卡牌构筑」的抽卡/解锁若做成收集机制，会滑向付费/肝度设计，与单机沙盒定位不符。
- **最小可行形态**：`CardDef`/`DeckDef`/`CardPoolDef` RON + **文本牌组码 + 表单（egui 列表，不做拖拽画布）**；条件/动作原子复用 `wb_data::dsl::atoms`；牌组与卡池都进 `arena_pack_hash`；`wb_headless arena --pack` 直接加载；合法性诊断给出规则 id 与字段路径。探索估 1–3 人周 `[估算]`，**裁判认为此估算偏紧**：牌组码编解码、首个可执行卡语义、非法牌组诊断、超预算卡组拒绝、平衡回归合计 2–4 人周 `[估算]` 更现实。
- **裁决倾向**：**采纳为 P1 首发前端（与 A-lite 积木后端共享 Arena IR）**；「卡牌收集/抽卡」驳回；卡面美术归 25 章预算统一评估。

### 1.2 路线 B：数据 IR 竞技场（AR-03、AR-04、AR-06、AR-07、AR-09、AR-10、AR-11、AR-16）

#### AR-03 Arena IR 与固定步长循环（Arena IR & Fixed-Step Loop）

- **价值**：这是整个竞技场的地基，也是成本与生态的关键。它把品类公共骨架（只读 `Observation` → 每单位求值 → 产出动作/Intent 到队列 → 刻末按 `OrderKey` 裁决 → 应用/事件 → `StateHash`）落成**闭集** IR：程序 = 有序规则列表（`on`/`when`/`select`/`then`）+ 每单位固定 `mem: [i32; N]` 记忆槽 + 优先级。同一骨架承载积木、卡牌、RON 文本、WASM、外部代理五种介质，任意两种前端产物可同场对战；每个动作都能追溯到「哪条规则/哪张卡/哪块积木命中」，天然可解释；`mem` 固定长度让回放、序列化、状态比较都廉价（探索 §0.3 第 2、7 条）。它与 I-01 B 的 `RuleDef(trigger → when → then)` 同构，复用 `wb_api` 的只读 `Observation`/白名单 `Intent` 思路（`〔R0:C-03/TYPE-13/14〕`）与 `derive_seed` 派生 RNG（`〔R0:C-02/SYS-0001〕` 同款五参数用途标签模式）。
- **风险**：① 闭集原语一旦发布只追加不改义，需要 `ir_version` 与迁移策略；② IR 过小玩法浅、过大就成了发明新语言（目标 ≤20 个动作、≤20 个条件）；③ 记忆槽 16×i32 可能不够，可升级 32 槽但必须版本化；④ **选择器复杂度**是最容易被低估的成本——「最近敌人」是 O(units) 或依赖空间桶，若每条规则都带选择器，4000 单位 × 4 规则 × 扫描全场的代价远超「每条规则 1 次求值」；⑤ 与主线 `RuleDef` 的关系要写清：竞技场 IR 是独立类型还是 `RuleDef` 子集？裁判建议**独立类型留在 `wb_arena`**，只共享 `atoms` 语义，避免 `wb_data` 被竞技场语义污染。
- **最小可行形态**：Rust 枚举 `ArenaOp`/`Cond`/`Selector`（`#[derive(Serialize, Deserialize)]` RON）；执行器纯函数、无浮点（Q12 定点）、无 `HashMap` 迭代、无墙钟；每 tick 上限 `ops_per_unit`/`ops_per_tick`；**编译期为每条规则估算静态成本 `rule_cost`**（规则数 + 条件数 + 选择器基数档），超预算在加载期报 `ContentDiagnostic` 或截断；派生 RNG `derive_seed(arena_seed, ARENA, ruleset_id, tick, unit_id, salt)`。探索估 2–4 人周 `[估算]`；裁判认为含 131k 输入对拍式单测 + 回放 + 文档 + 选择器空间索引，3–5 人周更现实。
- **裁决倾向**：**采纳（P1 核心，全项目最高优先级的概念之一）**；但必须与 AR-04/AR-06/AR-09 作为一个整体设计，不允许先做「无预算、无哈希、无回放」的阉割版进入主线。

#### AR-04 独立 Arena 模式（Standalone Arena Mode）

- **价值**：独立模式是红线而不是可选项。主线 1024² 常规 2.32 ms / 峰值 4.00 ms、CA 已占 1.79 ms、`world_hash`/`StateHash` 节奏（M-08-2）、13 个 active crate + 1 保留 `wb_script`（`〔R0:C-03/CRATE-15/GATE-02〕`）——竞技场必须有自己的**种子、存档容器、回放容器、预算键与 tick 循环**，不写主线世界、不进主线 `world_hash`、不改主线 `freq.ron`。独立后「关 = 零调用、零内存、零依赖」；可以放心跑批量锦标赛与快进；玩家「进入竞技场」像进入一个独立小游戏；卸载竞技场不会伤到世界。先例：microRTS 自带独立 `GameState` 与 `getAction(player, gs)`（`web_refs/idea-01/microrts-readme.md`）、Halite 的 `game_engine` 独立于任何客户端（`repos/idea-01/halite3/game_engine/`）。
- **风险**：① **两套规则/两套平衡**，玩家会问「为什么我的竞技场战士和主线的战士不一样」；② 两套模拟即两套 bug/两套测试面；③ 若做「主线生物对战」就必须耦合，必须一开始就明确「竞技场是抽象单位与独立规则集」；④ 存档/回放/配置多了 `.wbarena`、`replay.json`、`arena_profile.ron` 等独立容器，需要所有者与清理策略；⑤ 实现形态：探索提出「先 `wb_headless` 子模块，再拆 `wb_arena` crate」——裁判认为子模块形态 1500–2500 行必然撑不住（IR + 精简模拟 + 回放 + 预算 + 校验），拆 crate 只是时间问题，**直接用独立 `wb_arena` crate 更干净**，但 crate 的立项本身是 R0 v0.4 变更，须新裁决。
- **最小可行形态**：独立原型 `prototype/arena-spike`（32×32 网格、每方 20 单位、8 动作/8 条件/4 选择器、`mem[8]`、`ArenaPack` RON、回放 + 50 tick `StateHash`、预算计数器、双实例一致性测试）先在 `prototype/` 做，**不碰 game 仓库**；生产形态 `crates/wb_arena`（仅依赖 `wb_core`+`wb_api`+`wb_data` 纯数据 + optional `wasmi`，feature 默认关），`wb_headless` 以 feature `arena` 挂 `arena` 子命令，`wb_app` 以 feature `arena` 挂 `arena_view`；`cargo tree -p wb_sim` 出现 `wb_arena`/`wasmi` 即 FAIL（扩展 `〔R0:C-04/GATE-02〕`）。探索估 3–5 人周 `[估算]`；裁判认为若含回放/哈希/预算/测试/文档，**4–7 人周 `[估算]`** 更现实。
- **裁决倾向**：**采纳为 P1 落地形态（独立 `wb_arena` crate + 独立命名空间铁律）**；驳回「塞进 `wb_sim`」「塞进 `wb_headless` 子模块做生产实现」「主线生物直接进竞技场」。

#### AR-06 共享程序包与 `content_hash`（ArenaPack & Pack Hash）

- **价值**：分享、校验、复现是零服务器生态的基石。`ArenaPack`（RON/JSON）：`pack_id`、`schema_version`、`ir_version`、`ruleset_id`、程序主体（IR 文本/积木 AST/牌组码/可选 wasm 模块引用）、元数据（作者、许可、描述、来源）、可选依赖（引用的内容包 ID/哈希）；加载期走 I-03 阶段 0–5 与 `ContentDiagnostic`；任何一字节改动即新哈希，「哈希一致 = 对局公平、回放可复现」；回放头记录 `ruleset_id + pack hashes + runtime 元数据`，任一不匹配即拒载/标红；赛季换规则集后旧包因 `ruleset_id` 不匹配被自动隔离为「旧赛季」。
- **风险**：① **哈希命名冲突**：I-03 的 `content_hash` 有分层（source/data/rule，`〔R0:C-03/CRATE-03〕`），`world_hash` 归 `wb_world::hash`（M-14 ②），I-07 已为 `WorldHeader.content_hash` 改名问题留了 Q-07-01——竞技场**不得**再定义第四套「content_hash」语义；② canonical 序列化细节导致跨版本哈希漂移（必须冻结 canonical 规则并版本化）；③ 元数据（作者/描述）入哈希还是单列要明确——元数据改一个错别字就换哈希会让分享码失效；④ `ir_version` 升级时旧包是否可加载/如何迁移，没写清会变成「一升级全社区包作废」；⑤ 短码（base32 + 校验位）容量有限，大牌组/大 IR 装不进去，只能做「引用 + 指纹」。
- **最小可行形态**：`ArenaPack` schema + canonical 序列化（复用 `wb_data` 现有 canonical 规则）+ **两个哈希角色**：`arena_pack_hash`（行为哈希：程序 + `ruleset_id` + `ir_version` + `schema_version` + `atoms_version`）与 `arena_meta_hash`（元哈希：作者/描述/许可/图标引用）；`arena_ruleset_hash` 单列给 `RulesetDef`。`ArenaPack::validate()` 不信任外部哈希，本地重算；短码只做「`pack_id` + `arena_pack_hash` 前 16 字节 + CRC」。探索估 1–2 人周 `[估算]`，裁判认可（2 人周内）。
- **裁决倾向**：**采纳（P1，与 AR-03 同步）**；哈希角色命名与 canonical 规则须在 R0 v0.4 与 27 章登记；**驳回**「复用 `content_hash`/`data_hash`/`rule_hash` 名字」；**驳回**「把 `world_hash` 当竞技场校验」。

#### AR-07 课程 / 关卡 / 挑战（Campaign, Levels & Challenges）

- **价值**：教学递进是留存的核心。WarriorJS 每关解锁新能力（`repos/idea-01/warriorjs/docs/player/{gameplay.md,abilities.md}`）；CodeCombat 530 关 + Aether 时间旅行调试（`codecombat-aether-readme.md`）；The Farmer Was Replaced 自述「游戏不划分为不同关卡」（`farmer-was-replaced-steam.html`）说明「程序驱动沙盒」也有受众；Gladiabots 以成就解锁 bot 部件。`LevelDef` 数据化：固定种子/地图/初始单位/胜利条件/允许的块与卡池/燃料上限/**隐藏测试种子集**（防背答案，考「通用策略」）。三榜（最短步/最省燃料/最简程序体积）与隐藏种子是「可重复游玩」的燃料。
- **风险**：① **内容制作量是主要成本**：探索估「引擎 0.5–1 人周 + 每关 0.2–0.5 人周」，10–20 关合计 3–8 人周 `[估算]`，且每关都要可解性验证与金样回放，实际单关 0.5–1 人周 `[估算]` 更可信；② 「唯一解」式设计扼杀创造力，需要多解 + 隐藏种子 + 星数评价；③ 难度曲线需要实测，没实测就是拍脑袋；④ 关卡一旦做成「关卡池」就要有人长期供给，否则「做完 12 关就没了」；⑤ 教程层级归属：归 11 章 UI-SCR-14 教学 Overlay 还是竞技场自有？需要 owner 会签。
- **最小可行形态**：`LevelDef.ron`（复用 `ArenaScenario.ron` 格式 + `hidden_seeds` + `allowed_blocks`/`card_pool` + `victory` 断言）；`wb_headless arena --level level_03 --pack p.ron` 可无头判分输出 JSON 分数；第一批 **8–12 关**（感知→单动作→条件→循环→记忆槽→信号→多单位协同），由内容作者产出；分数存本地 `arena_profile.ron`（派生、不入任何主线档）。
- **裁决倾向**：**采纳为 P1 的「最小留存包」之一，但减量**：8–12 关起步而非 10–20 关；关卡必须带金样回放与隐藏种子；**驳回**「首发 20 关」「在线每日挑战榜单」。

#### AR-08 PvP / PvE 与赛季变体（Modes & Seasonal Variants）

- **价值**：PvE（关卡/Boss/潮汐/生存波）是 PvP 的练习场；PvP 本地热座或**幽灵异步**（Gladiabots 模式）零服务器即可玩；赛季变体（Screeps: Arena 自述「每赛季引入新场地，迫使你改写新代码」、`screeps-arena-steam.html`；Bot Bowl 以同一框架提供多赛制与 Web/Docker 对抗、`botbowl-readme.md`）提供持续目标而不靠数值膨胀。`RulesetDef`（`primitive_set`、`unit_stats`、`fuel_policy`、`map_params`、`card_pool`/`allowed_blocks`）是赛季的载体，旧赛季包归档但不再进新赛季榜。
- **风险**：① 赛季内容供给不足就会变成「换汤不换药」；② 规则集版本爆炸（每赛季冻结、只保留 2–3 个活跃，否则就是 N 套平衡）；③ 平衡回归需要无头锦标赛工具（AR-13/AR-14）；④ 「赛季」一词天然让玩家期待赛季奖励/通行证/运营——单机离线做不到也不该做，命名最好叫「规则集/场地轮换」以免误导；⑤ 本地 PvP 热座需要两人共享同一屏幕与同一份规则集，体验有限。
- **最小可行形态**：`RulesetDef.ron` + `seasons.ron`（离线规则集目录，2–3 个）；`ArenaScenario` 声明 `mode: PvE|PvP|Sandbox`；PvP 本地=同包镜像（自己打自己）或幽灵快照；回放头记录 `ruleset_id/version/hash`；旧包在新规则集下给出明确「不兼容」诊断。探索估 0.5–1.5 人周 `[估算]`。
- **裁决倾向**：**采纳为 P1 数据层，赛季内容延后 P2（可选）**；**驳回**「赛季运营/通行证/在线排位赛季」；命名改为「场地/规则集」避免运营预期。

#### AR-09 性能配额：Fuel / 每 tick 预算（Deterministic Fuel & Budget）

- **价值**：确定性预算是公平与可复现的前提。① 数据 IR 用「规则求值计数 + 选择器基数 + 动作点数」：每单位每 tick 上限 `ops_per_unit`、全局 `ops_per_tick`，按稳定 ID 排序累加，超限截断该单位后续规则并回退默认行为 `Wait`，记事件；② WASM 用 `consume_fuel`；③ 预算策略写入回放元数据；**墙钟只作离线验收与调试看门狗，绝不作为裁决依据**。燃料还能游戏化：Lux AI S2 更新动作队列耗电（Light 1 / Heavy 10，`lux-s2-kits-readme.md`）；Screeps CPU bucket 上限 10,000、单 tick 最多透支 500（`screeps-docs-cpu-limit.html`）的「可攒可透支」可借为体验层，但中止必须由确定性计数触发。`script-bench` 的这条教训极其具体：wasmi 默认 `LazyTranslation` 首调 3699 fuel 对稳态 794 fuel（`probe.txt`），紧预算会**误杀首调**——必须 `CompilationMode::Eager`（加载 45–57 µs）或预热一次。
- **风险**：① 燃料值随运行时版本/配置/源码变化漂移 → 必须版本入档、升级后重标定，不得静默沿用（草案 23 章 §4.4 行 727）；② 预算太紧限制创作、太松失去约束；③ 「透支池」若引入必须仅作体验层且不影响确定性截断；④ 数据 IR 的「每条规则计 1」会低估选择器成本，导致实际耗时与预算脱节；⑤ 探索给的 `fuel_per_unit=4,000` 只是候选起点（依据：本逻辑稳态 745–883 fuel × ~4–5 倍余量），未经过竞技场真实程序标定。
- **最小可行形态**：数据 IR 侧 `ArenaCtx::{fuel_remaining(), ops_used()}` + 编译期 `rule_cost` 静态估算 + 运行期确定性计数；WASM 侧 `store.set_fuel(limit)` + `OutOfFuel` trap → 截断回退默认行为并记 `ArenaEvent::BudgetExceeded`；`ReplayHeader.fuel_policy` 记录运行时名+版本+`compilation_mode`+`floats`+上限；起点建议 `ops_per_unit=64`（等价「≤16 条规则 × 平均 ≤4 条件/选择器档位」）、`ops_per_tick = min(units × ops_per_unit, 4×10^6)`——**全部 `[待 P1 标定]`**。探索估数据 IR 侧 0.5–1 人周 `[估算]`。
- **裁决倾向**：**采纳（P1 必做）**；数值一律 `[待裁决]`，不得在 P1 原型实测前写入 R0 冻结预算表；**驳回**「墙钟超时作裁决」「把 `fuel_per_unit=4,000` 直接写进契约」。

#### AR-10 安全沙箱与信任分级（Sandbox & Trust Tiers）

- **价值**：三级信任：**Tier 0 数据包**（积木/卡牌/RON：闭集、无代码执行，静态校验即可，最安全）；**Tier 1 WASM 包**（wasmi、禁 WASI fs/net/env、仅白名单 host imports：只读视图查询/`emit_intent`/`rng_stream`/限频 `log`；`floats(false)`；内存上限；fuel 上限；epoch 硬超时；模块大小上限；字节码进 `arena_pack_hash`；`api_version` 不匹配拒载，草案 23 章 §4.4 行 726）；**Tier 2 外部代理**（LLM/进程：只通过录制代理离线参与，绝不直连对局/排名/世界写入）。本地创建=可信，导入/下载=默认禁用或需「无头试跑 1000 tick + 人工确认」（对应 NeoModloader「新下载一律禁用 + 首次安全确认」的教训，I-01 探索行 250）。数据包侧无「沙箱逃逸」概念，只有**资源耗尽**（超长 RON、深嵌套、超大选择器基数）与**逻辑滥用**（用闭集规则拼出无限循环/信息泄露）。
- **风险**：① 闭集数据包也有 DoS：深嵌套 `All([...])`、超大 `mem`、超大牌组、循环选择器引用 → 需要上限（字段数、嵌套深度、规则数、选择器扇出）；② WASM 侧（若开启）沙箱逃逸、host 函数重入/信息泄露/超长输出；③ 用户误启恶意包 → 默认禁用+试跑；④ 第三方依赖 `unsafe` 审计（wasmi 纯 Rust 但仍引入依赖面，`cargo deny`/锁版本）；⑤ 「试跑 1000 tick」需要确定不会卡死——试跑本身也要有确定性预算上限。
- **最小可行形态**：加载期 `schema 校验 + 闭集枚举 + 包大小/嵌套深度/规则数上限 + ContentDiagnostic`；`wb_headless arena --check pack.ron` 纯静态检查；导入流程「校验→预览→无头试跑 1000 tick（确定性预算上限）→启用」；沙箱/校验错误统一 `ContentDiagnostic`/`ArenaEvent::SandboxViolation`；数据包永不接触文件系统/网络/环境变量。探索估数据包侧 0.5 人周 `[估算]`。
- **裁决倾向**：**采纳（P1，数据包侧）；WASM 侧计入 C 延后**；**驳回**「P1 就做包签名/作者 PKI 体系」（无在线账号前提下签名只能表示「我认识这个公钥」，对单机玩家意义有限；元数据里写 `source/author/license` 即可）；**驳回**「允许导入包直接启用」。

#### AR-11 行为原语：燃烧 / 电力 / 信号（Behavior Primitives）

- **价值**：给竞技场不只是「单位互砍」的玩法维度。Terraria 布线（Wires、Junction Box、Logic Gates、Logic Gate Lamps、Announcement Box、Actuator、Teleporter、Pumps、Traps、Timers；`terraria-wiki-wiring.html`）证明「线+逻辑门+传感器+执行器」的组合能撑起一个独立解谜系统；Screeps 的 `move/attack/harvest/transfer/build` 等命令是单位动作基线（`screeps-docs-api.html`）；主线 `IntentKind` 9 白名单（`game/crates/wb_api/src/command.rs:101-120`）已有 `EmitSignal`。首发可做 4–6 原语：**信号**（线/传感器/逻辑门/执行器简化版）、**电力**（节点电量/消耗/断电，抽象电网）、**燃烧**（稀疏活跃格 + 概率门，强度参数独立于主线 `Burns`/`ElemChunkRec`），以及移动/攻击/建造/采集/生产/交易。关卡可做「布线解谜」，PvP 可做「断你电/烧你仓」。
- **风险**：① 机制复杂度膨胀：每个原语都是一套规则、一套平衡、一套视觉、一套 bug；② 确定性：火/电传播必须用 `derive_seed(arena_seed, PRIM, tick, cell, salt)`，禁顺序敏感遍历；③ 性能：稀疏活跃集 + 概率门要实测（目标 ≤0.05 ms/tick `[待实测]`）；④ 「看起来像主线但数值不同」造成玩家混淆；⑤ 与主线 `wb_world::elem` 的 19 元素层重名/重概念，必须完全解耦、UI 明确标注「竞技场规则」。
- **最小可行形态**：**P1 只做「移动/攻击/采集/建造/生产/交易/`EmitSignal`/`Wait`」8 个动作 + `EmitSignal` 信号通道（无实体线缆）**；「电力/燃烧/逻辑门/执行器」放 **P2 可选**，由 `RulesetDef.primitive_set` 按场地启用；全部整数/定点，32×32 或 64×64 网格。探索估原语 2–4 人周 `[估算]`（仅信号+电力+火）。
- **裁决倾向**：**P1 只做信号（复用 `EmitSignal` 语义）+ 单位基础动作；电力/燃烧/逻辑门延后 P2**——原语越多越难平衡、越难学，「合理最优」是先让纯单位对战好玩再加机制。

#### AR-16 回放调试器与场景/规则集数据化（Replay Debugger & Data-Driven Scenarios）

- **价值**：降低「我的 AI 为什么不听话」的挫败感。`ArenaScenario.ron` 与 `RulesetDef.ron` 全数据化（地图、初始单位、胜利条件、预算、允许的块/卡/原语、隐藏测试种子）；回放中单步/断点（某单位某条件触发/某 tick 某事件）、查看 `Observation` 快照、记忆槽、燃料消耗、每步决策理由（`ReasonCode`：哪条规则/哪张卡/哪块积木命中哪些条件）；`--trace` 导出 JSONL 供外部脚本分析；参照 CodeCombat Aether 自述的 time-travel debugging（`codecombat-aether-readme.md`）做轻量版。调试器即教学工具；「理由」数据让观战解说/教练报告引用同一事实源（与主线的「理由」输出同构，I-02 B0）。
- **风险**：① trace 体积/性能（采样、上限、默认关）；② UI 工作量 2–3 人周 `[估算]` 与 AR-05 高度共享；③ 闭集下「理由」有限但足够（条件命中 ID + 选择器结果）；④ trace 若默认开启会拖慢批量锦标赛与改变分配行为（探索已要求默认关、开启才分配）。
- **最小可行形态**：先做 **headless 文本/JSON trace**（`DecisionTrace{unit, rule_id, cond_hits, selected, fuel_used, mem}`，纯类型，仿 `wb_api` 风格）+ `ReplayHeader.trace_enabled`；`wb_app` 面板后置（复用 AR-05 观看器）。探索估 trace 1–2 人周；裁判认为 **0.5–1 人周**（纯数据 + 导出）即可达成 MVP，UI 计在 AR-05 里。
- **裁决倾向**：**采纳（P1 做 headless trace + JSON 导出；P2 做调试器 UI 面板）**；**驳回**「trace 默认开启」。

### 1.3 路线 B 的社区/元层（AR-05、AR-13、AR-14）

#### AR-05 观战 / 回放 / 排行（Spectate, Replay & Ladder Board）

- **价值**：看自己的 AI 输在哪 → 改程序 → 再战，是编程对抗的核心循环；观战也是传播入口。确定性回放能逐 tick 回退看「当时它为什么选这一步」（与 AR-16 合体）；「名局回放」可绑定幽灵/规则集；可导出 JSONL 给外部工具做集锦/GIF（导出器离线，不进游戏内）。复用 I-06 P0 的时间轴/书签/关键帧思路（`I-06/verdict.md`）与 12 章回放契约思路；不发明新的主线存档格式。
- **风险**：① 回放格式与主线回放分叉（必须文档化两套容器，禁止互相写入——探索 Q3）；② 大回放体积（动作日志压缩/关键帧 delta/上限截断）；③ 观看器 UI 工作量（探索估 2–4 人周 `[估算]`，在 I-06 P0 时间轴/回放组件之后可复用其 60%）；④ I-06 P0 本身仍在 `[已实现-最小]` 阶段（`GAME_DEV_REQUIREMENTS.md` §1 UI-SCR-08 标 `[已实现-最小] wb_save/timeline（在飞）`），竞技场观看器不能早于它。
- **最小可行形态**：回放 = `seed + ruleset + packs(arena_pack_hash) + 输入日志/动作日志 + 关键帧`；`wb_headless arena` 输出 `replay.json`/`trace.jsonl`；`wb_app::arena_view` 用现有 2D 渲染管线画简化像素图（先用占位图标/20 章图标），支持暂停/单步/倍速/跳关键帧；排行只存本地 `arena_profile.ron`。裁判认为 **3–5 人周 `[估算]`**（含 UI 接入与截图门禁）。
- **裁决倾向**：**采纳（P1 最小回放观看 + 本地排行；名局/集锦导出 P2）**；**驳回**「在主线回放里嵌入竞技场段」「独立一套时间轴组件」。

#### AR-13 社区赛季与治理（Community Seasons & Governance）

- **价值**：**不做在线平台/账号系统**；赛季包 = 数据文件（`RulesetDef` + 推荐地图/种子集 + 榜单模板 JSON/CSV）+ `ArenaPack` 分享，由社区自行交换与办赛；官方只提供工具 `wb_headless arena --tournament <dir> --n 3 --out table.json`（本地循环赛 + ELO 更新 + 排名表导出）；内容包须过 I-03 校验与许可红线（T-28：GPL/CC-BY-SA 只学设计不入主线、无 LICENSE 只读引用不拷贝，`SHARED_CONTEXT.md:140`）；作者署名/版本/变更日志字段。零服务器成本、离线/LAN/分享码即可办赛；与 Mod 生态共用 `ContentDiagnostic`/哈希角色/`ArenaPack`。
- **风险**：① 治理负担（谁审核包）——答案是没有审核者，靠「本地导入默认禁用 + 试跑 + 元数据自证」；② 作弊包（用隐藏信息/超预算）由闭集/预算拒绝；③ 社区规模不确定，官方不承诺长期运营；④ 「锦标赛工具」容易被误读为电竞平台起点 → 文案要写清是离线脚本工具；⑤ 榜单文件是派生的，需明确不入任何存档/哈希。
- **最小可行形态**：`arena_tournament` 纯 Rust 工具（读目录下所有包含 `arena_pack_hash` 与 `ruleset_id` 的包 → 循环赛 → ELO 更新 → 导出 `table.json`）；无依赖；可并进 AR-14 梯子工具。探索估 0.5–1.5 人周 `[估算]`；裁判认可 **1–2 人周 `[估算]`**（含测试）。
- **裁决倾向**：**采纳为 P1 的 CLI 工具（并入 AR-14），不单列「概念」**；**驳回**「在线社区赛季/官方榜单服务器/账号体系」（探索已驳回，本辩论确认）。

#### AR-14 天梯 / ELO 最小（Local Elo & Ghost Ladder）

- **价值**：单机也有「天梯感」。Gladiabots 的公开规则：Elo，**全模式起始 3000 分（每模式 1000）**；K 因子分段——≤1000 分 K=50、1001–1200 → 45、1201–1400 → 40、1401–1600 → 35、1601–1800 → 30、1801–2000 → 25、>2000 → 20；跨分档取平均 K；幽灵匹配取最近 200 个幽灵（每个玩家只留最新一个），分数区间 ±100 匹配、幽灵分数不低于初始分 −50 否则禁用、排除 30 分钟内已交手玩家、空列表按 ±200/±300/±400 放宽；每次多人对局把队伍部署为幽灵、按 Elo 同时结算（`web_refs/idea-01/gladiabots-wiki-Leagues_and_league_score.html`、`Matchmaking_rules.html`）。Neural MMO 用 OpenSkill（`neuralmmo-docs-api.html`）。本机存储 `arena_profile.ron`（每模式分数/战绩/幽灵列表，上限如 256 个）；幽灵 = 保存的 `ArenaPack` 哈希 + 种子 + 分数 + 最近战绩；新对局从最近 N 个幽灵里挑分差最小者，离线批量跑。
- **风险**：① 单人本地天梯的**公信力为零**——文件可改、幽灵可伪造，必须明确定位为本地激励而非竞技排名；② 刷分（同包重复对打需降权/去重）；③ 分数通胀（K 分段与场次衰减）；④ 幽灵膨胀（只留最新/上限 + 淘汰策略）；⑤ 照搬 Gladiabots 的 K 分段够不够直观？对单机玩家而言「起始 1000、K=32」更简单，但 Gladiabots 的分段有成熟先例；⑥ 幽灵对局是异步批量，若一次匹配跑 100 场会吃掉 CPU，需要预算与取消机制。
- **最小可行形态**：纯函数 ELO（`expected(a,b,scale)`、`k_factor(rating)`、`update`），起始分与 K 分段**数据化到 `ruleset`/`arena_profile`**（默认建议：起始 1000、K 分段 ≤1000→50 … >2000→20 按 Gladiabots，或最简 `1000/32`——两者作为数据二选一，P1 前主进程定）；幽灵存储上限 256 + 淘汰最旧；匹配规则测试（分差放宽顺序、排除近期对手、只留最新幽灵）；`wb_headless arena --ladder` 批量结算。探索估 0.5–1.5 人周 `[估算]`；裁判认可 **1–2 人周 `[估算]`**。
- **裁决倾向**：**采纳为 P1 本地激励（并入 AR-13 的 CLI 工具，`arena_profile.ron` 派生不入档）**；**驳回**「在线 Elo 服务器/跨玩家匹配/公开排行榜（Steam 排行榜等）」。

### 1.4 路线 C 与 D（AR-12 解说、AR-15 导出）

#### AR-12 观战解说（可选 LLM 声音 / Caster & Coach，24 章边界）

- **价值**：把「看不懂 AI 在干嘛」变成「解说告诉我它在等信号」。借用 I-05 的 C（LLM 仅「说书人」声音、默认关、模板 fallback、`I-05/verdict.md:10`）与 24 章 `NarrativeCmd`/`NarrativeRecord` 边界（`SHARED_CONTEXT.md` M-08-4/M-08-5）：观战时默认用**模板解说**（关键事件→JSON 模板，20–40 条：首杀、信号触发、燃料耗尽、翻盘、波次开始、胜者）；可选启用 LLM 润色/多风格（解说员/教练/史官），**离线或明确开启**、全程录制、可回放；「赛后教练」读 trace 给出「哪一 tick 燃料浪费/目标选择次优」的建议。事件→模板渲染器纯 Rust 零依赖；可选 LLM 适配器作为 `wb_narrative` 的同类边界（feature 默认关），输入只含回放事件 JSON。
- **风险**：① LLM 幻觉/成本/联网/内容合规；② 不得影响裁决（类型上隔离：解说器只接收只读事件流，无 emit 接口）；③ 隐私（外部调用只发事件摘要）；④ 默认关闭的开关纪律不能破（`effects_enabled=false`）；⑤ 「解说员」若做成实时语音/多风格，成本会翻倍——只做文本模板 + 可选润色；⑥ 教练若给出「优化建议」而模型并不理解规则，会误导新手。
- **最小可行形态**：模板解说 0.5 人周（数据驱动 `arena_caster.ron` + 快照测试）；LLM 润色/教练原型 1–2 人周 `[估算]`（`ArenaNarrativeRecord` 录制/回放/fallback/默认关/关闭时零网络调用 CI 断言）；**LLM 当选手仅「录制代理」**：把 Observation JSON 喂给外部进程/LLM 拿回动作，全程录制、只作娱乐展示、**不入排名、不进回放头哈希、不参与裁决**。
- **裁决倾向**：**模板解说采纳为 P2 可选（观战器之后）；LLM 润色/教练仅默认关离线形态、P2 延后；LLM 代理参赛仅「录制娱乐」不可入榜**；**驳回**「LLM 直接参与对局/排名/`world_hash`」。

#### AR-15 Arena→World 导出（Graduation Export）

- **价值**：把竞技场里验证过的程序/策略「毕业」进主体世界的数据内容：将 `ArenaPack` 中**可映射的规则子集**导出为 `RuleDef`（`wb_data::dsl`）与物种/建筑参数，走 I-03 P0/P1 的加载阶段 0–5、`ContentDiagnostic`、`content_hash` 与 Mod overlay（`PatchOp`），由玩家确认后放入 `mods/` 目录；**默认关闭、单向（Arena→World）、只导出数据不导出代码**；不可映射的原语/机制给出诊断并跳过。玩家的「实验」能变成世界里的新变体/新建筑行为，形成「竞技场实验室 → 主体世界」的创作闭环，与 I-08 物种铸造器共享内容管线与审核流程。
- **风险**：① 语义不等价（竞技场抽象单位 vs 主线生物/生态数值）造成误导；② 平衡/审核（导出内容不能绕过 I-03 校验与平衡评审）；③ 「变相脚本」风险（必须只映射闭集数据原子，禁止导出代码/VM）；④ 依赖 I-03 P1 Mod overlay 与 I-08 P2 铸造器（两者均延后）——依赖链风险；⑤ 导出包的 `source: Mod("arena:<pack_id>")` 需要 23 章 owner 会签。
- **最小可行形态**：映射表 `ArenaOp→Action/Cond` 子集（仅实际等价原子）；`wb_headless arena export --pack p.ron --out mod/` 输出 RON 内容包 + 元数据 + `arena_pack_hash` 来源；加载校验不通过则拒绝；往返测试（导出→加载→诊断 0 错；不可映射原语被拒）。探索估 1.5–3 人周 `[估算]`。
- **裁决倾向**：**延后 P2（门控：I-03 P1 Mod overlay 稳定 + 有真实「想导出」需求）**；**驳回**「P1 就做」「导出可执行逻辑/脚本」。

### 1.5 §1 汇总表

| 概念 | 裁决倾向 | 归期 | 一句话理由 |
|---|---|---|---|
| AR-01 积木编辑器 | A-lite 采纳 / 完整 UI 延后 | P1 / P2 | schema+编译便宜；UI 4–8 人周且表达力有限 |
| AR-02 卡牌规则编辑器 | **采纳**（首发前端） | P1 | 最轻入口、天然有界、契合理由可解释 |
| AR-03 Arena IR | **采纳**（核心） | P1 | 地基；需计选择器成本与 `ir_version` |
| AR-04 独立 Arena 模式 | **采纳**（独立 crate + 命名空间铁律） | P1 | 独立是红线；直接用 `wb_arena`，不做子模块 |
| AR-05 观战/回放/排行 | **采纳**（最小版） | P1 | 复用 I-06 P0 时间轴；名局/导出 P2 |
| AR-06 共享包与哈希 | **采纳**（新哈希角色） | P1 | 不得复用既有 `content_hash` 名字 |
| AR-07 课程/关卡 | **采纳**（8–12 关，减量） | P1 | 留存必需但内容量被低估 |
| AR-08 PvP/PvE 与赛季变体 | 数据层采纳 / 赛季内容延后 | P1 / P2 | 命名为「规则集/场地」，不做运营 |
| AR-09 性能配额 | **采纳**（数值待标定） | P1 | 确定性计数唯一裁决；`fuel_per_unit` 只作候选 |
| AR-10 沙箱与信任分级 | **采纳**（数据包侧） | P1 | 无代码执行；导入默认禁用+试跑 |
| AR-11 行为原语 | P1 仅信号 + 基础动作 / 电力·燃烧 P2 | P1 / P2 | 原语越多越难平衡；先纯单位对战 |
| AR-12 解说/LLM | 模板 P2；LLM 默认关离线；代理仅录制娱乐 | P2 | 24 章边界不变；无 emit 接口 |
| AR-13 社区赛季治理 | 并入 AR-14 CLI；在线驳回 | P1 | 零服务器；不做治理机构 |
| AR-14 本地 ELO/幽灵 | **采纳**（本地激励） | P1 | 参数数据化；无公信力；上限 256 |
| AR-15 Arena→World 导出 | **延后**（P2 门控） | P2 | 依赖 I-03 P1 / I-08 P2；防变相脚本 |
| AR-16 回放调试器 | headless trace 采纳 / UI 后置 | P1 / P2 | 理由数据即教学与解说的同一事实源 |

---

## 2. 逐题辩论（13 题；覆盖探索 §6 全部辩题）

> 口径：每题给「正方论点 → 反方反驳 → 交叉质询 → 裁决倾向与理由」；「裁决倾向」为辩论子进程建议。题号与探索 §6 的 13 题一一对应，标题括注本题的短名，便于检索。

### 辩题 1：独立模式 vs 主线融合——是否值得为游戏做编程竞技场？应作为完全独立的 `Mode::Arena`，还是把「可编程单位」直接放进主线世界？

- **正方论点**：值得做，而且必须独立。① 独立竞技场是「零主线预算的 UGC 玩法线」：主线 1024² 常规 2.32 ms / 峰值 4.00 ms、CA 已占 1.79 ms、`world_hash`/`StateHash` 节奏冻结、13 个 active crate + 1 保留——任何把「每单位每刻跑玩家逻辑」塞进主线的方案都会立刻撞上预算、确定性与 `GATE-13`（主线每 tick 脚本调用==0）；独立模式让这些约束全部不成立。② 独立模式让「关 = 零调用、零内存、零依赖」可断言：`cargo tree -p wb_sim` 出现 `wb_arena` 即 FAIL；`wb_headless`/`wb_app` 只在 feature `arena` 下依赖。③ 玩法上它是「主菜单里的独立小游戏」：战役/自由对局/挑战/本地排位/观战回放，和主线沙盒互不打扰，卸载竞技场存档不伤世界。④ 需求侧有真实空白：主线沙盒的乐趣是「看世界自己演化 + 神之手干预」，而「把一套策略写下来、和新策略对决、看它为什么赢/输」是另一条独立乐趣曲线；Gladiabots、Screeps: Arena、CodinGame 等作品证明这条曲线可以独立成立。⑤ 「融合」的替代方案（把可编程单位放进主线）已被 I-01 裁决 B 否掉。
- **反方反驳**：① 「值得做」与「现在做」是两回事。U40/D40 铁律写明「游戏必须真正可玩……严禁技术 demo/测试大拼接」，`GAME_DEV_REQUIREMENTS.md` §6 列出 UI-SCR-01…20 尚未编码、真实资产/字体/图集未接入、完整内容加载是缺口，§7 P0/P1 清单里没有竞技场——V0 垂直切片都没闭环时，一个自带模拟、平衡、回放、关卡、编辑器的小游戏就是最典型的「拼图」。② 独立模式并没有消灭成本，只是转移了成本：第二套模拟（约 500–1500 行 Rust `[估算]`）、第二套规则/平衡、第二套回放容器与会话、第二套测试族 `R-26`、关卡内容的长期供给、9 个章节的回填——探索自估 A+B 首发 10–18 人周 `[估算]`，加上关卡内容 3–8 人周与完整积木 UI 4–8 人周，实际是 15–30 人周的小游戏体量。③ 独立模式还要回答「两套规则的认知混乱」：玩家看到竞技场里的「战士」和主线的「战士」数值/行为不同，第一反应是「我的游戏坏了？」——需要 UI 文案、命名、图标、教程全程区分。④ 「融合」确实不该做（I-01 已否），但这只说明「独立」是唯一可行形态，**不构成「现在就该做」的理由**。
- **交叉质询**：
  - 反方问正方：如果 V1 demo 稳定后有空闲槽位，你们愿意等到那时吗？正方答：愿意——探索已写「进入独立排期/后置里程碑，不挤占主线 M 里程碑」，本辩论不主张抢 V0/V1 的门禁，只主张保留为「V2 候选」并在 V1 后评估。
  - 正方问反方：若用户 V1 走通后主动问「有没有编程竞技场」，项目是否已经准备？反方答：这正是 P0 离线 spike 的价值——用 2–3 人周把「可行/不可行」的答案先拿在手里（原型不叫 product，不叫游戏功能），比到时候从零开始更稳；但 spike 的排期同样不能挤占 V0/V1 的关键路径。
  - 反方追问：spike 也要 2–3 人周，值吗？裁判答：spike 的价值是把探索里的 `[估算]`/`[待实测]`（数据 IR 500 单位档 ≤0.5 ms/tick、双实例逐 tick `StateHash` 一致、回放逐字节一致、非法包拒绝）变成 `[原型实测]`——没有这四组数，P1 的立项评审就是拍脑袋。
- **裁决倾向与理由**：**值得做，但定位为 V2 候选、不进 V0/V1**；**独立模式（独立种子/存档/预算键 `BUD-ARENA`/tick 循环/回放容器/不进 `world_hash`）采纳为不可谈判的铁律**；驳回主线融合。理由：架构上独立是唯一不违 I-01/`GATE-13`/4 ms 预算的形态；时机上必须让位于 U40 的可玩闭环与 `GAME_DEV_REQUIREMENTS` §7 的 P0/P1；探索的「P0 首发」应改写为「P0 = 离线 spike（V1 后）」。

### 辩题 2：与 I-01 驳回 `wb_script` 的关系——数据 IR 竞技场是否绕过 I-01 裁决？「ELO + 幽灵回放」是否落在 I-01 D 项范围内？

- **正方论点**：① 不冲突、不绕过。I-01 裁决 B 的内容是「数据 DSL（RON `RuleDef`：trigger → when → then）+ Mod overlay + `wb_api` 端口预留」；I-09 的 A+B 竞技场全部是闭集数据（积木 AST / 卡牌 RON / 文本规则 RON ↗ 同一 Arena IR），**没有 VM、没有脚本执行、没有公开 ABI、不解禁 `SCRIPT`（0x0004 保持保留未启用，`〔R0:C-02/SYS-0004〕`）、不创建 `wb_script`（`〔R0:C-03/CRATE-06〕`）**。② 五条硬约束逐条满足（探索 §2.5）：只扩展四类以内的闭集条件/动作/权重/元数据；竞技场有自己的循环不在主线核心循环；只产动作/Intent 刻末裁决不持引用；只读快照 + 派生 RNG + 计数上限 + 失败回退 `Wait` + 事件；无 VM。③ I-01 裁决第 3 条说的是「后置（D：开放编程竞技场，WASM ABI + ELO + 幽灵回放）：仅在 C-lite 落地并验证后作为独立外围模式」——数据 IR 竞技场不含 WASM ABI，属于「后置」里的零平台成本形式；I-01 辩论摘要已说「先以种子挑战/脚本分享这类零平台成本的形式验证需求」。④ 不触碰「每 entity 一个 wasm 实例」这条被 `script-bench` 实测否掉的路（69.6 KiB/实例 × 4000 ≈272 MiB）。
- **反方反驳**：① 文本上「ELO + 幽灵回放」与 WASM ABI 是同一个 D 项的三个组件；I-09 保留了其中两个，只是把「WASM ABI」换成了「数据 IR」——**这仍然是「开放编程竞技场」**，I-01 verdict 写的是「仅在 C-lite 落地并验证后」才做，而 C-lite 没有落地，四个重访条件（核心闭环 P1 稳定、DSL v1 冻结、≥5 真实用例、script-bench 达标与 6–9 人周排期）没有一条被逐条核对成立。② 探索说「B 路线不依赖也不触发这些重访条件（它没有 VM）」——这是让自己选定的形式逃脱自己设定的门槛，属于程序性绕过。③ 「数据 IR 属四类扩展内」只说明它**不违反五条硬约束**，不说明它**获得了执行授权**：五条硬约束是「命中任一条即否决」的负面清单，不是「不在清单内即可自动采用」的正面许可。④ 命名风险：一旦落地，社区/后续子进程会自然把 `wb_arena` 当「竞技场脚本层」，进而推出「那能不能用 WASM 写？」——这正是 C 路线要重访的入口，I-01 好不容易关上的门会被重新推开。
- **交叉质询**：
  - 正方问：如果数据 IR 竞技场用到了 D 项的两个组件（ELO、幽灵回放），那新裁决时能否把 D 项拆分——WASM ABI 部分仍 deferred，数据 IR 部分按本辩论建议走？反方答：可以拆分，但**必须由主进程作出新的正面裁决**并在 texts 里写明「I-09 数据 IR 竞技场 ≠ I-01 D 的 WASM 竞技场；D 的 WASM ABI 部分仍 deferred，C-lite 重访条件不变；ELO/幽灵回放仅限数据 IR 竞技场内部」。
  - 反方问正方：数据 IR 有没有「变成脚本语言」的滑坡？正方答：有风险，所以要有硬约束——IR 只追加不改义、`ir_version` 入哈希、总原语数 ≤20 动作/≤20 条件的目标、每期评审「新增原语是否只是为表达力而加」、不得有可变状态引用/指针/函数递归/动态类型。
  - 裁判追问：新的硬约束要写哪？答：写进 23 章 §4 的「五条硬约束」旁作为**竞技场数据 IR 附加规则（建议 8 条）**，并在 R0 v0.4 登记；见 §5.4。
- **裁决倾向与理由**：**不冲突但需要主进程「新的正面裁决」**——I-01 B 不变、C-lite/D 的 WASM 部分仍 deferred、`SCRIPT`/`wb_script` 不动；I-09 的 A+B 是一个**新对象**（独立竞技场模式 + 数据 IR + 本地 ELO/幽灵），必须由主进程明文裁定采纳/延后，不能由探索报告或本辩论自动生效。附加 **8 条竞技场硬约束**：(1) 不名为 `wb_script`、不建 `wb_script`；(2) 不得公开跨 crate 脚本 ABI；(3) IR 在原语上只追加不改义、`ir_version` 入 `arena_pack_hash`；(4) 不新增主线 `SystemId`（若需登记走 R0 变更）；(5) 不进主线依赖图（`GATE-ARENA` 断言）；(6) 不进主线预算（`BUD-ARENA` 独立）；(7) 不进主线 `world_hash`；(8) 每期评审复核「IR 未变成脚本语言」（动作/条件/选择器数量上限、无递归/指针/动态类型）。

### 辩题 3：A 可视化积木 vs B 数据 DSL 竞技场 vs C wasm 脚本 vs D 外部 LLM 代理——四条路线选型；A/B 是否应共享同一 Arena IR？首发只做一种前端（卡牌或积木）行不行？

- **正方论点**：① A+B 共享同一 Arena IR 是成本与生态的关键：三种前端（积木 AST、卡牌/牌组、RON 文本）与 WASM（C）都只是「IO 适配层」，执行语义唯一（闭集条件/选择器/动作/记忆槽 + 只读快照 + 刻末 `OrderKey` 裁决）；否则会出现「积木一套语义、卡牌一套语义、脚本一套语义」的三倍维护（探索 §0.3 第 2 条）。② 前端首发选**卡牌/牌组 + 文本牌组码 + 表单**而不是完整积木编辑器：点击选卡 + 排序即可上手，牌组有界、可分享、观战可显示「本步由第 3 张卡触发」；积木只做 JSON schema + 编译后端（A-lite）。③ C（WASM）延后：`script-bench` 证明 wasmi 公开面可行（0.42 µs/think、1000 单位/刻 0.445 ms、Eager 45–57 µs）但每实例 69.6 KiB、实例创建 32.4 µs、`LazyTranslation` 首调 +2905 fuel 的坑，跨平台逐位一致 `[待验证]`；M-05 的 wasmi 默认/wasmtime 仅离线/Rhai 点缀的口径不变。④ D（LLM）只能离线：解说/教练走 24 章边界，选手只可「录制代理」娱乐、不入榜。
- **反方反驳**：① 「三种前端共享 IR」在工程上意味着 IR 必须同时迁就积木的块粒度、卡牌的卡粒度、文本的规则粒度——最坏情况是 IR 变成一个谁都不好用的「中间语言」，三种前端各写一层翻译，维护面反而更大。② 首发应**只做一种前端**：探索自己都承认卡牌与积木功能重叠（AR-02 风险）——两边都做就是「同一功能的两个 UI」，用户会问「我该用哪个」。③ 「WASM 延后」是对的，但反方要指出：如果真按「数据 IR 足够表达」的乐观估计，那 C 永远不会需要；如果数据 IR 不够（编队、包抄、佯攻、诱敌、连续技等跨刻策略），那玩家迟早要 WASM——**要么用数据 IR 证明够玩，要么别假装它在路线图上**。④ D 作为选手「不入榜」那做它干什么？娱乐展示需要直播/观战平台才有人看，单机里「看 LLM 代理打一场」是一次性猎奇。
- **交叉质询**：
  - 正方问：如果只做卡牌前端，文本/积木玩家怎么办？反方答：文本牌组码同时存在即可（卡牌 = 预置块组合），积木 schema 延后到有需求；裁判意见：**卡牌 + 文本牌组码 + 积木编译后端三者其实共享同一份 AST schema**，A-lite 的额外成本只有 1–2 人周 `[估算]`，保留。
  - 反方问：IR 的「记忆槽」16×i32 够吗？正方答：先用 8–16 槽，版本化可升 32；跨刻策略靠条件卡/状态机块；够不够由 P1 spike 的「双人对战可玩性」评审回答，而不是先上 WASM。
  - 裁判追问：四条路线各自「最早可接受形态」是什么？答：A = 积木 JSON schema + 编译后端；B = `wb_arena` crate + Arena IR + 精简模拟 + 回放/哈希 + 预算；C = `wb_arena` 的 `wasm` feature（默认关，wasmi 默认，Eager，floats(false)，分区单实例 + 每实体 64 B 状态区）；D = 模板解说 + 默认关 LLM 润色 + 录制代理。
- **裁决倾向与理由**：**A-lite + B 首发（共享同一 Arena IR）；A 完整 UI 延后；C 延后（附重访条件，见辩题 13/§3）；D 仅离线解说/教练、选手仅录制娱乐**。理由：数据 IR 与 wasmi 的实测差距（23–36 ns/决策 vs 420 ns/think，且每实例 69.6 KiB）决定了首发应走数据层；共享 IR 是避免三倍语义维护的唯一办法；C 的「任意语言写 AI」卖点被每实例内存/状态区模型/跨平台确定性拖住，且 I-01 已将其列为 deferred。

### 辩题 4：沙箱与性能配额——确定性「燃料/操作数/规则计数」中止是否足够？墙钟看门狗要不要？「透支/仓库」（Screeps bucket 式）是否应作体验层？燃料上限起点（`fuel_per_unit=4,000`）是否合理？

- **正方论点**：① 确定性计数是唯一能写进回放、跨机器复现的中止依据；墙钟在快/慢机器上中止点不同，会直接破坏「同种子同回放」；`script-bench` 的 `spin` 测试证明计数中止足够快（wasmi `OutOfFuel` 10k/50k 在 3.9–5.2 / 19.1–26.6 µs；wasmtime 1.3–3.4 / 3.2–11.1 µs；Rhai 0.21–0.32 / 1.06–1.48 ms），根本不会卡死 tick。② 墙钟只作离线验收与调试看门狗（`[诊断]` 字段，不参与裁决）——例如「一局超过 60 s 是否继续」是 UI 体验问题，不是规则问题。③ 透支/仓库（Screeps bucket 上限 10,000、单 tick 最多透支 500，`screeps-docs-cpu-limit.html`）是很好的**体验层**：允许「攒燃料放大招」，但结算仍由确定性计数器做——bucket 本身是确定性状态（入回放/入存档），透支只改变「本 tick 可用上限」。④ `fuel_per_unit=4,000` 作为起点有依据：本逻辑稳态 745–883 fuel（`summary.txt`：wasmi min 745 / avg 823.46），×4–5 余量；且必须 `CompilationMode::Eager` 或预热，否则 `LazyTranslation` 首调 3699 fuel 会误杀（`probe.txt`）。
- **反方反驳**：① 「计数中止足够快」的前提是**运行时正确计量**——wasmi 的 fuel 单价随版本变化、wasmtime JIT 的 fuel 语义不同、Rhai 的 `max_operations` 计数粒度粗（一条 `Array` 构造 132.8 ns 的 16 元素操作算 1 op？`probe.txt`：`rhai array16_build_ns=132.8 full_call_ns=15965.4`），且「燃料值随运行时版本/配置/源码变化而漂移，必须版本入档、升级后重标定」（草案 23 章 §4.4 行 727）。② 对数据 IR 而言，「每条规则 1 次求值」的计数会**严重低估选择器成本**：`nearest enemy` 是 O(units) 或依赖空间桶，4000 单位 × 每条规则一个选择器 = 指数级放大；仅靠「规则计数」不能代替时间预算的验收——必须有**墙钟看门狗作离线验收**（单步 P99 超过阈值即降级/告警），只是在回放裁决里不读它。③ `fuel_per_unit=4,000` 没经过竞技场真实程序标定——本逻辑只是 96 B 视图 + 8 邻域 + 5 路分支的最小 think；真实程序可能有 10–30 条规则、多个选择器；按 4,000 定死不是太紧就是太松。④ 「透支/仓库」增加状态（bucket 值、上限、恢复速率、上限行为）→ 又一套需要存档/回放/哈希/测试的状态；没有它照样能玩，Screeps 是多人网游需要削峰填谷，单机竞技场未必需要。⑤ 上限分层的「每单位上限 + 全局上限」若全局上限按「稳定 ID 排序累加、超限截断后续单位」，会造成**排在后面的单位被饿死**——这是与「公平对 AI」直接冲突的隐性缺陷。
- **交叉质询**：
  - 正方问：那全局超限怎么办才公平？反方答：两个选项——(a) 只设「每单位上限」不设全局截断（预算总量 = units × ops_per_unit，由场景/关卡规模事先约束）；(b) 若必须全局上限，用「按单位配额比例预热分配（每个单位先拿保底份额，余量按 ID 顺序或轮转分配）」而不是「先到先得直到截断」；裁判建议 (a) 为 P1 默认，(b) 为 P2 可选。规则反方与正方均同意：**「按稳定 ID 排序截断」在公平性上不可接受**——探索原文「按稳定 ID 排序累加，超限则截断该单位后续规则」应改为「每单位配额 + 全局总量前置约束」。
  - 反方问：透支池若不进 P1，留不留口子？正方答：`BudgetPolicy` 里留 `bucket: Option<BucketPolicy>` 字段（默认 `None`），P2 再评估；不影响 P1 的任何结构。
  - 裁判追问：`fuel_per_unit` 何时能定？答：P1 spike 中跑 20 个真实风格程序（规则数 4–30）实测 ops/think 分布后，由 `BudgetPolicy` 缺省值给出；不得在 R0 冻结预算表写死数字。
- **裁决倾向与理由**：**确定性计数（单位配额制）为唯一裁决依据；墙钟仅作离线验收/调试看门狗与诊断字段**；**驳回「按稳定 ID 排序累加到全局上限再截断」**（改为「每单位配额 + 场景规模前置约束的全局总量」）；`fuel_per_unit=4,000`/`ops_per_unit=64` 为**候选初值 `[待 P1 标定]`**，不入契约；透支/仓库 `BucketPolicy` **留字段默认关、P2 可选**；数据 IR 编译期 `rule_cost` 必须把选择器基数计入；wasmi 若启用必须 `Eager` 或预热并在 `ReplayHeader` 记录燃料策略版本。

### 辩题 5：确定性回放与共享包内容哈希——回放头记什么？`ArenaPack` 的哈希怎么定？与 `content_hash`/`data_hash`/`rule_hash`/`world_hash` 的关系？

- **正方论点**：① 回放头必须是「可复现的最小充分集」：`replay_schema_version`、`arena_seed`、`ruleset_id`、`arena_ruleset_hash`、各方 `arena_pack_hash`（按顺序）、`ir_version`、`atoms_version`、`engine_version`（构建号）、`fuel_policy`（运行时名+版本+`compilation_mode`+`floats`+上限）、`trace_enabled`；任一不匹配即拒播/标红。② `ArenaPack` 的哈希应分两层：**行为哈希** `arena_pack_hash = blake3(canonical(program + ruleset_id + ir_version + schema_version + atoms_version))` 与**元哈希** `arena_meta_hash = blake3(canonical(author + desc + license + source + icon_ref))`——改错别字不换行为哈希，改一个操作数必换行为哈希。③ 复用 `wb_core::blake3`（M-14 ①）与 `wb_data` 现有 canonical 规则、`ContentDiagnostic`，不建新哈希算法。④ 赛季隔离：`ruleset_id`/`arena_ruleset_hash` 不匹配即标「旧赛季包」，不拒绝加载但禁止进当前榜。⑤ 回放重放语义：同 `seed + ruleset + packs + fuel_policy` 重跑必须逐 tick `StateHash` 一致、逐字节一致（探索 P1 验收）；`StateHash` 节奏可配置（建议每 50 tick 与主线同频以便复用工具链，但走独立容器）。
- **反方反驳**：① 「新建两个哈希角色」看似干净，但在 R0 里已经有 `content_hash`（分层 source/data/rule）、`data_hash`、`rule_hash`、`world_hash`、`gen_content_hash`（I-07 已提改名 Q-07-01）——再加 `arena_pack_hash`/`arena_meta_hash`/`arena_ruleset_hash` 就是**第七、第八、第九个哈希名字**，术语表会爆炸；应尽量复用 `rule_hash` 角色或至少收拢到「竞技场命名空间」下一次性登记。② canonical 序列化细节（字段顺序、整数编码、字符串归一化、ROM/JSON 数字格式）任何一处不稳定就会导致跨版本哈希漂移——「冻结 canonical 规则并版本化」说起来容易，`ir_version` 升级时旧包哈希必然变，回放里的旧 `arena_pack_hash` 要能匹配「同一 `ir_version` 下的旧包」，跨 `ir_version` 怎么对齐没写。③ 回放头若把 `engine_version` 也写进去，游戏每次打补丁旧回放就失效——但回放本来就不承诺跨构建（主线 `DetL1` 只承诺「同构建×同平台×同种子」），竞技场也应照此写清「同构建同平台」而不是假装跨版本可复现。④ `trace_enabled` 进回放头意味着「开 trace 的回放」与「不开 trace 的回放」是两个不同的哈希/容器——trace 是派生数据，不该进行为哈希；观战器的调试 trace 应是可选附件。
- **交叉质询**：
  - 正方回应：接受「命名空间收拢」——建议在 R0 v0.4 只登记**一个**新哈希角色 `arena_hash`（带 `role` 枚举：`pack`/`meta`/`ruleset`），或按 27 章术语表统一叫 `arena_pack_hash` 等 3 个并列条目；哈希算法与 canonical 规则统一引用 `wb_core::blake3`/`wb_data` canonical（不另起）。
  - 反方问：`ir_version` 升级旧包怎么办？正方答：`ReplayHeader` 记录 `ir_version`，加载时若 `ir_version` 与当前引擎不一致——(a) 若引擎保留旧 IR 编译器（维护窗口 = 最近 2 个 `ir_version`）则迁移后重算哈希并提示「旧版回放，已迁移」；(b) 否则拒载并给 `ContentDiagnostic::ArenaIrVersionUnsupported`。不可静默重算。
  - 裁判裁定：`engine_version` 只用于「同构建可复现」判定与提示，不作为跨构建承诺；`trace_enabled` 不进行为哈希，只作回放容器可选附件；`arena_meta_hash` 仅用于 UI 展示与去重/防冒充，**不用于拒载**（元数据改了不该让回放失效）。
- **裁决倾向与理由**：**采纳确定性回放 + 分层哈希**；哈希角色命名请 R0 v0.4/27 章 owner 定为 `arena_pack_hash`（行为）/`arena_meta_hash`（元）/`arena_ruleset_hash`（规则集），算法与 canonical 复用 `wb_core::blake3` 与 `wb_data` 规则；**行为哈希与元哈希分离；`trace_enabled` 不进哈希；回放仅承诺「同构建×同平台」逐字节一致（DetL1 语义），跨构建走「最近 2 个 `ir_version` 迁移或拒载」**；`ir_version`/`atoms_version`/`fuel_policy` 必须入回放头；`ruleset_id`/`arena_ruleset_hash` 不匹配标「旧赛季」而非拒播。

### 辩题 6：独立 arena 命名空间/不动主线——先做 `wb_headless arena` 子模块（零新 crate）还是直接立 `wb_arena` crate 并走 R0 v0.4？子模块先验证会不会导致返工/代码膨胀？

- **正方论点（探索形态 1）**：先零新 crate：`wb_headless arena` 在 `wb_headless` 内以子模块实现（feature `arena`，默认关），不依赖 `wb_sim`，约 1500–2500 行，2–3 人周内出可玩验证；不触发 R0 v0.4 的 crate 编号变更，先把「可行/好玩/确定」跑出来再拆 crate。
- **反方反驳**：① 1500–2500 行是一个**严重低估**——IR 编译器（枚举 + RON + 校验 + `ContentDiagnostic`）+ 精简模拟（网格/单位/动作/裁决/事件）+ 预算 + 回放 + 哈希 + 校验器（包/关卡/规则集）+ `--check`/`--tournament` 子命令至少 3500–5000 行 `[估算]`，`wb_headless` 本身已有 `cli.rs`/`scenario_file.rs`/`runner.rs`/`driver.rs`/`report.rs`/`bench.rs`/`toy.rs` 七个文件，再塞一个同级子系统会直接破坏它的内聚；② `wb_app` 的观战器还要复用 `ArenaState`/`ReplayFrame`——放在 `wb_headless` 里 `wb_app` 根本用不了（依赖方向不允许 `wb_app` 依赖 `wb_headless`）；③ 「先子模块再拆 crate」= 先写一遍 `mod`、再拆成 crate 改所有路径、再走一遍 R0 v0.4——**返工一次 + 契约变更一次**，不如一开始就按最终形态；④ 独立 crate 的立项不是洪水猛兽：R0 v0.4 本来就因为 I-07（WorldSeedDoc）/I-08（实验档）/I-06（分支）要做，`wb_arena` 只是其中一行。
- **交叉质询**：
  - 正方问：直接立 crate 会不会「没验证就先上架构」？反方答：**验证放 `prototype/arena-spike`**（独立 Cargo 项目，不进 game 仓库、不改 R0），原型通过后再在 game 仓库建 `crates/wb_arena`——这正是 I-01 时代 `prototype/script-bench` 的做法；探索的「形态 1」改成「原型 spike」即可，不需要子模块形态。
  - 反方问：`wb_arena` 依赖什么？答：仅 `wb_core` + `wb_api` + `wb_data`（纯数据定义/`ContentDiagnostic`）+ optional `wasmi`（feature 默认关）；不得依赖 `wb_sim`/`wb_world`/`wb_save`/`wb_render`/`wb_net`；`wb_app`/`wb_headless` 以 feature `arena` 注入；`GATE-02` 扩展断言。
  - 裁判追问：`wb_headless arena` 子命令要不要加进 R0 的 `CRATE-14` 描述？答：需要，在 v0.4 里把 `wb_headless` 的可选依赖从「`wb_net`、`wb_narrative`、`wb_mod`」扩为「+ `wb_arena`（feature `arena`，默认关）」；`CRATE-15` 的 `cargo tree -p wb_sim` 断言加 `wb_arena`/`wasmi`。
- **裁决倾向与理由**：**驳回「`wb_headless` 子模块形态」；改为「P0 独立原型 `prototype/arena-spike`（不进 game 仓库、零 R0 改动）→ P1 直接 `crates/wb_arena` + R0 v0.4 登记」**；`wb_arena` 依赖仅 `wb_core`+`wb_api`+`wb_data`+optional `wasmi`；`wb_sim` 不依赖；`wb_app`/`wb_headless` 以 feature `arena` 注入（默认关）；新增 `GATE-ARENA` 与 `GATE-02` 扩展；**不新增 `SystemId`**（竞技场不是主线系统表成员，若主进程坚持登记可提议 `0x0095`，但本辩论建议不登记，避免污染主线 74 行系统总表）。

### 辩题 7：观战/排行/赛季——最小观战怎么复用？本地排行够不够？赛季要不要做？在线平台是否驳回？

- **正方论点**：① 观战是编程对抗的核心反馈环：确定性回放允许逐 tick 回退看「当时它为什么选这一步」（与 AR-16 合体）；「名局回放」可绑定幽灵/规则集；导出 JSONL 给外部工具做集锦/GIF。② 复用 I-06 P0 的时间轴/书签/关键帧组件与 12 章回放契约思路（`I-06/verdict.md`：P0 用 `wb_save/timeline` 做 scrub/keyframe/事件书签/`StateHash`@50 校验），竞技场只是换个容器：`ReplayHeader{seed, ruleset_id, arena_ruleset_hash, arena_pack_hashes, ir_version, fuel_policy}` + 帧/动作/事件/hash。③ 排行只存本地 `arena_profile.ron`（派生、不入主线档）；④ 赛季 = 新的 `RulesetDef`（`primitive_set`/`unit_stats`/`fuel_policy`/`map_params`/`card_pool`/`allowed_blocks`）+ 推荐种子集，离线可玩，官方只提供数据文件与本地锦标赛工具；⑤ 在线账号/天梯服务器/赛季运营明确驳回（与单机沙盒定位冲突；T-30 联机/Mod/LLM 为 SHOULD/可选）。
- **反方反驳**：① 「复用 I-06 P0 时间轴」有一个时间依赖陷阱：`GAME_DEV_REQUIREMENTS.md` §1 把 UI-SCR-08 标为 `[已实现-最小] wb_save/timeline（在飞）`，I-06 P0 本身还没完成合并；竞技场观看器不能比主线时间轴更早——否则又出现「竞技场先行、主线欠债」。② 观看器还有个隐藏成本：竞技场单位/信号/火/箭头的像素美术没有现成资产（`GAME_DEV_REQUIREMENTS.md` §3 的 ART 预算全给了主线 201 物种、T0–T3 帧表与 128+ 图标）——要么占位图标（观感差，违反 U40「画面要求高」），要么从主线美术预算里抢 20–40 个图标/特效帧 → 需要 25 章 owner 会签。③ 赛季是内容供给黑洞：Screeps: Arena 的赛季靠持续运营团队；单机离线做「赛季」最后只会变成「数据表改几个数值」，玩家很快失去新鲜感；叫「赛季」还会诱导玩家期待赛季奖励。④ 本地排行对单机玩家是「自娱自乐」，排名的意义来自对比——没有在线对比，ELO 只是一个数字。
- **交叉质询**：
  - 正方问：那本地 ELO/幽灵也不要了？反方答：要——但定位为「本地激励/练习反馈」，不是竞技公信力；幽灵对战满足「离线对手感」，ELO 给进度反馈，成本 1–2 人周 `[估算]`，值得。裁判采纳。
  - 反方问：观战/回放最小版到底多小？裁判答：只做 **headless 回放导出（`replay.json`/`trace.jsonl`）+ `wb_app::arena_view` 只读观看（暂停/单步/0.25×–8× 倍速/跳关键帧）+ 理由悬浮提示**；不做「名局收藏馆」「集锦编辑器」「解说回放」「叙事回放」；观看器美术先用 20 章图标/占位，等主线 25 章 T2 资产稳定后再统一换皮（UI 明确标「开发中素材」）。
  - 裁判追问：赛季叫什么？答：不叫赛季——叫**「规则集 / 场地（Ruleset / Field）」**，`seasons.ron` 改名 `rulesets.ron`（或保留目录名但 UI 文案为「场地轮换」）；每个规则集冻结、只保留 2–3 个活跃。
- **裁决倾向与理由**：**最小观战/回放 P1（复用 I-06 P0 时间轴组件，不早于它）；本地排行 P1；赛季仅作数据级 `RulesetDef`/场地轮换（P2 可选，不叫赛季、不做运营）；在线账号/天梯服务器/官方赛季驳回**。**「名局回放/集锦导出」P2**；观看器美术走主线图标预算、需 25 章会签。

### 辩题 8：课程/关卡/教程——没有关卡/课程/观战/解说，单靠「编程对打」能否留住玩家？10–20 关 + 隐藏种子 + 三榜 + 本地 ELO/幽灵 是否是 P0 就应做的「最小留存包」？内容制作量是否被低估？

- **正方论点**：① 不能。编程对抗对新手是「高墙」：不会写=不会玩。WarriorJS 每关解锁新能力、CodeCombat 530 关 + Aether 时间旅行调试、Gladiabots 成就解锁 bot 部件、Colobot/Code Builder/Autonauts 的「可编程代理」先例都说明**教学递进 + 可解释的失败（回放/调试/理由）+ 可分享的创作（哈希/幽灵/牌组码）** 比「开放一个虚拟机」更能让普通玩家留下来（探索 §0.3 第 9 条）。② 关卡 = `LevelDef` 数据：固定种子/地图/初始单位/胜利条件/允许的块与卡池/燃料上限/**隐藏测试种子集**；`wb_headless arena --level` 可无头判分；三榜（最短步/最省燃料/最简程序体积）与隐藏种子防「背答案」；PvE 是 PvP 的练习场。③ 「最小留存包」= 8–12 关战役（感知→单动作→条件→循环→记忆槽→信号→多单位协同）+ 隐藏种子 + 三榜 + 本地 ELO/幽灵 + 最小观战——缺一个都会让「第一次通关后没有下一步」。
- **反方反驳**：① 同意「需要关卡」，但反方要指出**内容制作量被严重低估**：探索估「每关 0.2–0.5 人周」是在「关卡=一份 RON」的假设下——实际每关还要：可解性验证（参考程序 + 搜索/穷举证明有解）、金样回放、隐藏种子集回归、难度曲线实测（多少玩家在几分钟内通过）、教学文案/提示/图标、反作弊（写死答案的检测）——单关 0.5–1 人周 `[估算]` 是更现实的数字；12 关就是 6–12 人周内容量，而且这是**一次性消耗品**：玩家打完就没了，需要持续供给（谁供给？）。② 「三榜」对单机而言是伪竞争：玩家可以改本地文件；隐藏种子只防君子不防小人（本地文件可读）；三榜的价值只在于**自我挑战**，不是排行榜。③ 教程层级撞车：`GAME_DEV_REQUIREMENTS.md` §1 已有 UI-SCR-14 教学 Overlay（ONB-01…12，归 11 章/CONTENT_ONBOARDING）；竞技场关卡是「另一套教学」，需要 11 章 owner 会签并明确「主线教学先行，竞技场教学自成体系」。④ 「最小留存包」不应放进 P0——P0 应是离线 spike（不面向玩家），留存包属于 P1 的「是否值得做」评审；探索把 P0 写得像一个可发布的游戏，正是 U40 最警惕的「小游戏拼图」。
- **交叉质询**：
  - 正方问：那你承认关卡是「必须」的，只是什么时候做的问题？反方答：是——**关卡是 P1 的准入条件而非 P0**；且第一批应减到 8–10 关、每关必须有参考解 + 金样回放 + ≥3 个隐藏种子，先证明「教学曲线成立」再扩到 20 关。
  - 反方问：「写死答案」怎么防？裁判答：隐藏种子只对判分器可见（不进玩家可见的 `LevelDef`，放进单独的 `level_goldens.ron` 或哈希钉选文件）；每个隐藏种子跑一次判分；三榜只显示「是否达成」与「本地最好成绩」。
  - 裁判追问：谁来做关卡？答：由内容作者（内容侧任务）做，不是引擎交付的一部分；引擎只交付 `LevelDef` 格式 + 判分器 + 2 个示例关卡 + 金样测试；关卡内容量与质量验收写进内容任务。
- **裁决倾向与理由**：**关卡/课程是 P1 的「最小留存包」必要条件，不是 P0**；采纳 **8–10 关**起步（不是 10–20 关），每关必须带参考解 + 金样回放 + ≥3 隐藏种子；隐藏种子与金样数据**不进玩家可见包**；三榜仅本地成绩；本地 ELO/幽灵 P1；最小观战 P1；**解说（模板）P2**；**驳回**「P0 就做 20 关」「在线三榜」「把关卡放进主线教程 Overlay」（另立入口，需 11 章会签）；确认内容量低估（单关 0.5–1 人周 `[估算]`，12 关 6–12 人周）。

### 辩题 9：本地天梯 vs 在线平台——本地 ELO/幽灵/本地锦标赛是否足够？社区赛季与在线天梯应明确驳回还是延后？「零服务器」的代价（公信力、跨玩家匹配、赛季运营）是否可接受？

- **正方论点**：① 足够。Gladiabots 的核心体验是**幽灵异步 + Elo**：起始 3000 分（每模式 1000），K 因子 ≤1000→50、1001–1200→45、1201–1400→40、1401–1600→35、1601–1800→30、1801–2000→25、>2000→20，跨档取平均；匹配取最近 200 个幽灵（每个玩家只留最新一个），±100 分差、幽灵不低于初始分 −50、排除 30 分钟内已交手、空则按 ±200/±300/±400 放宽（`Matchmaking_rules.html`）。这些规则**全部是本地可实现的纯函数**，不依赖服务器。② 本地锦标赛 `wb_headless arena --tournament <dir>` 可导出 `table.json`/CSV 让社区自己分享；ELO 公式与匹配规则有单测即可（零和、期望 0.5、K 分段、分差放宽顺序）。③ 零服务器的代价是公信力（文件可改、可伪造）——但对单机沙盒游戏而言，「朋友间互传包」不需要公信力，社区自己会用哈希/回放自证；在线账号/服务器/运营是月级成本 + 持续人力，与单机定位（T-30）冲突。④ 明确的**驳回**比「延后」更好：延后会让后续子进程反复重提「要不要做在线天梯」；驳回 + 写清重访条件（如「若游戏上线并具备服务器基础设施 + 玩家明确需求，另行立项」）才能止住范围蔓延。
- **反方反驳**：① 「本地 Elo 没有公信力」不是小事——没有公信力的排行榜对玩家就是自欺欺人；反方认为**不如不做 ELO**，只做「幽灵练习/胜率」；或者做了也必须在 UI 上写「本地练习分数，非真实排名」。② K 分段照搬 Gladiabots 的 7 档对单机玩家不透明——玩家更想要「赢一场 +25、输一场 −25」的简单反馈；简化 `1000/32` 或 `1500/32` 更可解释。③ 「本地 256 幽灵」的匹配若一次批量跑 100 场，CPU 预算与耗时是多少？没有实测。④ 本地锦标赛在社区规模 < 100 人时基本没人用，投入 1–2 人周做一个没人用的工具——是否值？⑤ 对「驳回 vs 延后」：反方同意驳回在线平台，但建议把「社区交换包/本地锦标赛」留在 P2 而不是 P1。
- **交叉质询**：
  - 正方问：ELO 参数到底用哪套？反方答：参数数据化——`arena_profile.ron` 或 `ruleset` 里存 `elo_config{start, k_table, match_radius, ghost_cap}`；默认建议 **简化版 `start=1000, K=32`**（直观）或照搬 Gladiabots 分段（成熟先例），由主进程裁；裁判意见：**默认用 Gladiabots 分段（有公开先例、可对照）但 UI 显示「本地练习分」**，若玩家测试反馈太复杂再切简化版——反正参数是数据。
  - 裁判追问：幽灵匹配要跑多少场？答：`--ladder` 默认按 `pairs_per_tick`/每局 `max_ticks` 有上限；匹配一次只跑 1 局（或 N 局由用户选），不做自动后台批量 100 场；幽灵上限 256、淘汰最旧；同包重复对打降权（最近对手排除）。
  - 反方问：本地锦标赛放 P1 还是 P2？裁判答：`--ladder`（幽灵匹配 + ELO 更新）在 P1；`--tournament`（目录循环赛 + 导出表）**并入同一 CLI，CLI 能力 P1 交付，社区使用指引/模板 P2**。
- **裁决倾向与理由**：**本地 ELO + 幽灵 + `--ladder`/`--tournament` CLI 采纳为 P1（定位「本地练习分，非真实排名」）**；ELO 参数数据化（默认 Gladiabots 分段，备选简化 1000/32）；幽灵上限 256、只留最新、旧幽灵淘汰；同包重复对打降权；**在线账号/天梯服务器/官方赛季/Steam 排行榜明确驳回**（附重访条件：具备服务器基础设施 + 玩家明确需求 + 新裁决）。

### 辩题 10：LLM 代理（D）边界——外部 LLM/agent 作为选手（录制代理、不入正式榜）是否值得做？作为解说/教练（模板 fallback、默认关、只读事件流）能否提升留存？如何防幻觉/成本/合规/隐私？是否应与 CodinGame 2026「engineering agents」趋势对齐，还是坚持「LLM 不参与模拟/排名」边界？

- **正方论点**：① 解说提升观战体验与学习闭环：关键事件→模板（20–40 条）纯 Rust 零依赖，能解释「它在等信号」「它燃料耗尽了」「这步是翻盘点」；LLM 润色仅作可选、默认关、录制回放、有模板 fallback（24 章边界：`effects_enabled=false` 默认、`NarrativeRecord` 录制、不入 `world_hash`、`--no-llm` 默认）。② 教练（读 trace 给「哪一 tick 燃料浪费/目标选择次优」建议）是降低新手挫败的利器——但可以是模板规则版（检测：燃料 > 80% 未用完、规则从未命中、目标被覆盖、单位闲置 tick 数），LLM 只做措辞润色。③ 「LLM/agent 当选手」：CodinGame 2026 首页已把定位改成「the arena for engineering agents」（`codingame-home.html`）、Bot Bowl 提供 Web 服务器/Docker 供 bot 对抗（`botbowl-readme.md`）——趋势是真的，但它是**在线平台 + 外部进程**模式；本项目单机离线，最接近的形态是「录制代理」：外部程序/LLM 离线读取 Observation JSON、产出动作日志，再由确定性引擎重放校验——只作娱乐展示，不入正式榜。④ 边界：LLM 输出永远不直接进模拟的「事实」通道——解说/教练只读事件流与 trace，类型上不给 emit 接口；隐私上外部调用只发事件摘要（无玩家个人信息/文件路径）；默认关闭、关闭时零网络调用（CI 断言）。
- **反方反驳**：① 解说/教练是**锦上添花**：在核心玩法（IR/关卡/观战/ELO）还没做出来时就讨论 LLM 解说，是典型的过早优化；而且模板解说在观战器之前没有载体，归 P2 或 P3 更合适。② 「录制代理」本质是「把 LLM 当选手」的一个噱头——单机里没有观众、没有直播，谁看？如果做，成本（外部进程接口、动作日志格式、校验器、UI 入口）不低而收益极低 → **驳回「LLM 当选手」包括录制形态**，或至少放到「如果未来有在线观战/社区赛事」之后。③ 隐私/合规：即便只发事件摘要，也可能包含玩家自定义的包名/作者名；LLM 输出的内容需要审核（脏话、政治、色情）→ 默认关 + 模板 fallback 已足够，但「可选启用 LLM」的开关本身要加免责声明与内容提示。④ 「与 CodinGame 趋势对齐」是外部压力不是内部需求——本项目不是在线编程竞技平台，不应为追趋势引入外部 LLM 调用面。
- **交叉质询**：
  - 正方问：那「录制代理」到底做不做？反方答：不做——如果未来要接 agent 生态，先有在线或本地赛事需求再说。裁判意见：**驳回「LLM/外部代理当选手」（含录制形态）**，把重访条件写清：仅在「竞技场已上线 + 有真实的外部 agent 对抗需求 + 具备离线动作日志校验器」后重评；把「玩家自制 AI」的诉求引导到 **数据 IR 的 `ArenaPack`**（这是本项目自己的「agent 接口」）。
  - 反方问：模板解说值不值得？正方答：0.5 人周 + 数据驱动模板，值；且它和 trace/理由数据同源——先有 `DecisionTrace`，模板解说几乎免费。裁判同意：**模板解说 P2 随观战器之后**。
  - 裁判追问：LLM 润色/教练要不要留口子？答：保留为 `wb_narrative` 边界的一个可选消费者（`ArenaNarrativeRecord` 或复用 `NarrativeRecord` 只读派生字段），默认关，**列入 P2 末/P3 观察项，不排期**；不做 LLM 调用成本/合规的承诺，只在文档写清边界。
- **裁决倾向与理由**：**模板解说 P2（随观战器）；LLM 润色/教练仅作默认关离线「观察项」（不排期、须走 24 章边界与 `wb_narrative`）；驳回「LLM/外部代理当选手」（含录制代理）**，重访条件：竞技场已上线 + 真实外部 agent 对抗需求 + 离线动作日志校验器就绪 + 新裁决；坚持「LLM 不参与模拟/裁决/排名/`world_hash`」边界；不与 CodinGame 趋势对齐做在线平台。

### 辩题 11：共享包安全与信任——数据包「本地创建=可信、导入=默认禁用+试跑 1000 tick」是否足够？是否需要签名/作者体系（不建在线账号的前提下）？WASM 包的权限清单/导入白名单如何呈现给普通玩家？

- **正方论点**：① 数据包（积木/卡牌/RON）无代码执行，攻击面只有**资源耗尽**与**逻辑滥用**：超长 RON、深嵌套 `All([...])`、超大 `mem`、超大牌组、选择器扇出、规则数爆炸 → 加载期上限（文件大小 ≤1 MiB、嵌套深度 ≤16、规则 ≤256/包、牌组 ≤32 张、选择器扇出 ≤64、`mem` 槽数 = 16 固定）即可挡住；② 导入流程「校验 → 预览（作者/描述/许可/哈希/规则数/预算估算）→ 无头试跑 1000 tick（确定性预算上限）→ 人工确认启用」与 NeoModloader 的「新下载一律禁用 + 首次安全确认」同构（I-01 探索行 250）；③ 内容哈希即身份：`arena_pack_hash` 不匹配 = 不是同一包，分享码带 CRC；④ 元数据含 `author`/`license`/`source` 字段并遵守 T-28 许可红线；⑤ 不建签名/PKI 体系：无在线账号时签名只能证明「我持有某私钥」，没有可信第三方背书，反而给玩家虚假安全感；⑥ WASM 属 C 路线延后——P1 不做 WASM 包，自然没有「恶意 WASM 脚本」，WASM 权限清单（只申请需要的 host imports）留到 C 重访时设计，呈现方式为「导入时列出该模块申请的能力：只读视图/发意图/RNG/日志（限频）」。
- **反方反驳**：① 「无代码执行」不等于「无恶意」：闭集数据包也能做出**骚扰性/恶意行为**——例如一个只写 `Wait` 的「拖时间包」（每局拖满 10,000 tick 让人等）、一个故意写海量规则让加载期变慢的包、一个在元数据里塞长文本/链接/不当内容的包（作者名/描述/图标路径穿越）。② 「试跑 1000 tick」本身可能很慢（最坏情况 1000 tick × 单位数 × 预算上限），试跑也需要墙钟看门狗（诊断用途）。③ 「不建签名体系」是对的，但「本地创建=可信」需要**来源标记**：导入包、从他人处复制包、自己编辑包三者要在包元数据里区分 `origin: LocalAuthored|Imported|Edited`，UI 上显示来源徽标；否则「我改过的包」与「原包」在哈希上无区别（`arena_meta_hash` 区分了元数据但行为哈希会变）。④ WASM 权限清单在 C 延后期间不用设计，但 `ArenaPack` schema 要预留 `wasm` 字段的**拒绝位**（若出现 `wasm` 字段且 feature 关 → 拒绝加载并给明确诊断），避免未来字段冲突。
- **交叉质询**：
  - 正方回应：接受「来源标记」——`ArenaPack.origin` 三值 + 元数据长度上限 + 禁止元数据中出现路径分隔符/URL（或仅允许 `source` 字段为纯文本 ≤256 字符）；「拖时间包」用 `max_ticks` 场景硬上限（对局超时=平局/判负，确定性规则而非墙钟）；试跑加墙钟看门狗仅用于诊断/中止试跑。裁判采纳。
  - 反方问：要不要「内容审核」？裁判答：单机离线无审核者；官方只对**自己分发的 starter 包**负责（走 17 章内容评审 + T-28 许可）；社区包靠来源徽标 + 试跑 + 用户自担，UI 免责声明一句话。
  - 裁判追问：导入包默认禁用要写到哪？答：`arena_profile.ron` 里记录 `enabled_packs: [arena_pack_hash]`，新导入默认不在列表；`wb_headless arena --check` 输出校验摘要。
- **裁决倾向与理由**：**数据包侧「静态上限 + 来源标记 + 导入默认禁用 + 无头试跑 1000 tick（带墙钟看门狗仅诊断）+ 元数据字段上限/禁路径 + T-28 许可字段」采纳为 P1**；**不建签名/PKI 体系**；**WASM 权限清单留到 C 重访**，`ArenaPack` schema 预留 `wasm` 字段并在 feature 关时拒绝并给出明确诊断；**驳回**「导入包直接启用」「把试跑结果当安全保证」。

### 辩题 12：行为原语范围——首发是否应包含燃烧/电力/信号（Terraria 布线式）原语，还是先用移动/攻击/采集/建造/交易 + `EmitSignal` 做「纯单位对战」？原语越多越有趣还是越难平衡/越难学（「合理最优」）？

- **正方论点**：① 只做「单位互砍」太单薄：Screeps/Robocode/Halite/Lux 都是**资源+建造+战斗**的组合；Terraria 布线（Wires/Junction Box/Logic Gates/Lamps/Actuators/Timers/Traps/Pumps）证明「线+逻辑门+传感器+执行器」有独立的解谜与建造乐趣；关卡可做「布线解谜」，PvP 可做「断你电/烧你仓」。② 首发原语建议 4–6 个：`EmitSignal/ReadSignal`（复用 `IntentKind::EmitSignal` 语义，线用邻接或固定通道）、`PowerNode`（电量整数、每 tick 再生/消耗）、`Fire`（稀疏活跃格 + 概率门，`derive_seed(arena_seed, PRIM, tick, cell, salt)`）、`Actuator/LogicGate`（2–3 种）、移动/攻击/建造/采集/生产/交易。③ 全部整数/定点、确定性传播、性能目标 ≤0.05 ms/tick `[待实测]`。
- **反方反驳**：① **原语 = 规则 = 平衡 = 视觉 = bug = 教程**：每加一个原语，你要写：它的确定性语义、它的数值平衡、它的像素图标/动画（占 25 章预算）、它在关卡与 PvP 中的反制、它在 IR 中的动作/条件/选择器（吃掉 ≤20 动作/≤20 条件预算）、它的测试；电力+燃烧+逻辑门至少 3–6 人周 `[估算]`，且是「上线后还要持续平衡」的长期负债。② 「信号」已经有 `EmitSignal` 白名单——首发**只做信号**是最自然的：单位可发信号，同伴读信号（「When(SignalReceived)」），这就是「协同」维度的最小集；「线缆/逻辑门/执行器」是**建筑/装置**，需要另一套实体类型（`Device`/`Wire`/`Gate`）与渲染，不是 P1 该碰的。③ 电力/燃烧与主线 `wb_world::elem`（19 元素层、`Burns`、`HeatSources`、`ElemChunkRec`）重名重概念——会制造「竞技场火 vs 主线火」两套语义，玩家混淆；探索自己也承认「与主线完全解耦、UI 明确标注『竞技场规则』」，但越像主线越容易被问「为什么不一样」。④ 玩法深度不靠原语数量，靠**规则组合与选择器空间**——Gladiabots 只有 4 个模块类别（条件/动作/目标/选择器）与少量内置，照样是长寿命竞技游戏。
- **交叉质询**：
  - 正方问：那纯单位对战够玩多久？反方答：P1 的 8 个动作 + 信号 + 记忆槽 + 选择器 + 隐藏种子关卡，前 10 小时的深度够；不够再加 P2 的电力/火——**先让纯单位对战被验证好玩**（关卡通过率、幽灵对局数、社区包数），再加原语。裁判同意。
  - 反方问：`PowerNode`/`Fire` 放哪？答：P2 可选，由 `RulesetDef.primitive_set` 按场地启用；`ArenaOp` 枚举预留扩展位（只追加不改义）；`ArenaScenario` 可带 `primitives` 子集。规则集版本化。
  - 裁判追问：`EmitSignal` 的语义够吗？答：够——`EmitSignal` 是白名单 9 意图之一（`wb_api/src/command.rs:101-120`）；竞技场里信号规则 = 单位可在本 tick 发出一个信号（通道 0–7 + 目标半径），同 tick 其他单位可在 `when` 条件中读取「收到的信号」。无需新实体类型；「线缆」若做必须等 P2。
- **裁决倾向与理由**：**P1 只做 8 个基础动作（Move/Attack/Collect/Build/Produce/Trade/EmitSignal/Wait）+ 信号通道；电力/燃烧/逻辑门/执行器延后 P2（按 `RulesetDef.primitive_set` 启用）**；**驳回**「P1 就上 Terraria 式布线」；原语数量与 IR 动作/条件上限（目标 ≤20/≤20）写进 27 章术语表与 §5 的硬约束 (8)。

### 辩题 13：Kill criteria 与止损——是否该进 V1 还是 V2？若首发后 N 周内关卡通关率/分享率/幽灵对局数低于阈值，是否止损并移除竞技场入口？哪些指标算「需求被验证」？

- **正方论点**：① 应当在 **V2（V1 稳定之后）** 作为可选附加里程碑（M+）评估，不进 V0–V4 必经门；V1 是主线 demo 剧本（16 章 V0–V4 编号唯一，M-08-1），V0 垂直切片走通（新游戏→生成世界→看到画面→时间流动→生物活动→玩家干预→存读档→连续游玩）后，V1 的 demo 剧本 + 内容 + UI 页面（UI-SCR-01…20）仍是主线欠债——**V1 期间任何竞技场生产代码都是抢资源**。② P0 离线 spike 不占 V1 门禁、不进 game 仓库、不改 R0，只需 2–3 人周 `[估算]`，可以在 V1 之后的空档或与主线并行的空闲槽位做。③ 止损指标（Kill criteria）：P1 落地后 N 周（N=8 `[设计初值]`）内，若「关卡通关率 < 30%」「非作者玩家提交的 `ArenaPack` < 5 个」「幽灵对局（本地）周均 < 20 局」「观战回放导出 < 10 次」「玩家测试中 ≥30% 表示『不会用/不需要』」任一满足 → 冻结竞技场新增投入（不再做 P2 的 C/WASM、原语、导出），保留已有代码但不再扩；若「≥ 60% 测试玩家认为不值得」→ 移除主菜单入口（代码可留 feature 默认关）。④ 需求被验证的定义：**≥5 个独立作者的非作者 `ArenaPack` + ≥1 个社区自组织的本地锦标赛 + 关卡通过率 ≥50% + 至少 10 条社区反馈要求继续**——这些数据只能来自玩家测试或（若未来有遥测）真实数据；没有数据之前 P1 之后的任何阶段不应自动推进。
- **反方反驳**：① 止损指标在单机离线游戏里**根本收不到数据**——没有遥测（隐私/单机）、没有服务器、没有社区平台，「非作者玩家提交的包」只能靠论坛/Steam 创意工坊，而本项目还没有这些基础设施；所以「用数据验证需求」在可预见未来是做不到的——这意味着**「需求未验证」这个前提会长期成立**，P1 立项时要么承认这一点按「赌一个小游戏」评估，要么干脆不做。② 「≥5 个独立作者包」与 I-01 C-lite 的「≥5 个真实用例」门槛同构——玩家包数在离线单机游戏里极少能达到 5 个（除非有 Mod 社区/Steam Workshop）；用它当门槛等于「默认不做」。③ 反方建议更诚实的止损：**按投入/产出评审**——每个阶段结束由主进程对照「U40 可玩闭环贡献」与「玩家测试反馈」决定是否继续，而不是用不可采集的遥测定阈值；P0 spike 的 kill criteria 是硬的技术指标（双实例不一致、500 单位档 >1 ms 或回放不一致），这可以测。④ 「移除主菜单入口」代价是内容/测试/文档的沉没成本与玩家负面反馈（「为什么我的竞技场没了」）——单机游戏移除已发布功能会伤信任；所以「不发布未验证功能」比「发布后移除」更稳妥。
- **交叉质询**：
  - 正方问：那你们主张完全不进入 P1？反方答：不——主张把「是否立项 P1」的决定点放在：**V1 稳定 + V2 规划评审 + P0 spike 通过 + 主进程新裁决 + R0 v0.4 获批**；届时用「玩家测试（哪怕 10–20 人内部走查）」「U40 可玩闭环贡献」「槽位余量」三条做 Go/No-Go，而不是靠不存在的遥测。
  - 反方问：P0 spike 的 kill criteria 你同意吗？正方答：同意——① 双实例 2000 tick 逐 tick `StateHash` 不一致 → 停，修确定性前不谈；② 500 单位档 >1 ms/tick（数据 IR）→ 先修，修不好砍单位上限；③ 回放不逐字节一致 → 停；④ 非法包用例 <10 条全过 → 停。
  - 裁判追问：V1 与 V2 的边界？答：**不进 V1（V0–V4 门禁不包含竞技场）**；**V2 作为可选附加里程碑（M+，不阻塞主线）**，在 16 章「后置可选里程碑」一节登记；是否成为 V2 的正式交付项由主进程在 V2 规划时裁。
- **裁决倾向与理由**：**不进 V1；定为 V2 可选附加里程碑（M+，不阻塞主线）；P0 = 离线 spike（不占 V1 门禁，V1 后可排期）；P1 立项须「V1 稳定 ≥1 里程碑 + P0 全部断言通过 + 主进程新裁决 + R0 v0.4 获批 + 玩家测试/走查非否定的需求证据」**；止损采用「**阶段评审 + 可测的技术 kill criteria**」，不以不可采集的遥测数字为门槛；若 P1 上线后 2 个月内（`[设计初值]`）评审显示「无控制台/观战使用/包分享」，**冻结 P2 投入**，**不删除已发布入口**（避免伤害信任），只将其保留为 feature 默认开的最小形态。

---

## 3. 推荐路线（分阶段 P0/P1/P2 + 门控 + 明确不做）

> 总原则：**承认可行性但不现在排期**；所有阶段都不得挤占 V0/V1 主线门禁；原型结果迁移前后不得写成蓝图承诺（DR-06/证据台账）。

### 3.1 分期总表

| 期 | 内容 | 归期/触发 | 成本 `[估算]` | 前置门控（全满足才开工/继续） |
|---|---|---|---|---|
| **P0 离线 spike** | `prototype/arena-spike`：32×32 网格、每方 20 单位、8 动作/8 条件/4 选择器、`mem[8]`、`ArenaPack` RON + 编译 + `ContentDiagnostic`、回放 + 50 tick `StateHash`、确定性预算计数、双实例一致性、非法包拒绝 | **V1 稳定之后**（V0 垂直切片走通 + I1–I4 合并）；不进 game 仓库、不改 R0、不占 V1 门禁 | 2–3 人周 | ① 有独立排期（不与 V1 关键路径冲突）；② 主进程批准「开始 spike」（本辩论建议的默认动作） |
| **P1 A+B-lite 生产落地** | `crates/wb_arena`：Arena IR + 精简模拟 + `ArenaPack`/`RulesetDef`/`LevelDef` + 哈希角色 + 预算 + 校验器；`wb_headless arena` 子命令（feature `arena` 默认关）；A-lite 积木编译后端 + 卡牌/牌组 + 文本牌组码；8–10 关关卡（内容作者）；最小观战/回放（复用 I-06 P0 时间轴）；本地 ELO/幽灵/`--ladder`/`--tournament`；headless `DecisionTrace`；`GATE-ARENA` + `R-26` 测试族 | **V2 候选**；须「V1 稳定 ≥1 里程碑 + P0 全部断言通过 + 明确的创作需求证据（玩家测试/走查/社区反馈）+ 主进程新裁决 + R0 v0.4 获批」 | 8–15 人周（不含关卡内容 4–8 人周） | ① P0 原型全部断言通过（见 3.2）；② 主进程**新的正面裁决**（明文：I-09 数据 IR 竞技场 ≠ I-01 D 的 WASM 竞技场；D 的 WASM ABI 部分仍 deferred）；③ R0 v0.4 获批（`wb_arena`/`BUD-ARENA`/`GATE-ARENA`/哈希角色/`R-26`）；④ `GATE-ARENA` 断言可执行（`cargo tree` 零依赖）；⑤ 关卡内容排期到位（内容作者）；⑥ 玩家测试/走查非否定（≥10 人走查，≥60% 认为值得） |
| **P2 扩展（逐项 go/no-go）** | C：WASM 竞技场（`wb_arena` 的 `wasm` feature，wasmi 默认、Eager、floats(false)、分区单实例 + 每实体 64 B 状态区）；A 完整积木编辑器 UI；行为原语电力/燃烧/逻辑门；解说模板 + 可选 LLM 润色/教练；Arena→World 导出；名局回放/集锦导出；赛季规则集内容 | P1 上线并产生真实需求后逐项评估 | 各项 1–8 人周 | 逐项独立门控（见 3.3） |
| **不做（明确驳回）** | 解禁 `SCRIPT`/建 `wb_script`/公开跨 crate 脚本 ABI；每实体一个 wasm 实例；Rhai 进竞技场/高频调用；LLM/外部代理直接写世界/参与裁决/进排名/入 `world_hash`；LLM 当选手（含录制代理形态，P1–P2 驳回）；墙钟超时作裁决；按稳定 ID 排序截断的全局预算；把竞技场预算计入主线 4 ms；在线账号/天梯服务器/官方赛季运营/Steam 排行榜；导入包直接启用；对数据包做签名/PKI 体系；`wb_headless` 子模块形态；P1 就上 Terraria 式布线；P0 就做 20 关；首发即做 Blockly 类 WebView 编辑器 | — | — | 任一出现 → 主进程否决并写回 INBOX |

### 3.2 P0 离线 spike 的验收（go / kill）——可测、可复现

**go（全部满足）**：
1. 双实例同种子 2000 tick 逐 tick `StateHash` 一致（100%）；回放逐字节一致；
2. 500 单位档数据 IR 每 tick ≤0.5 ms `[目标，开发机实测为准]`；若 >1 ms → kill（先修，修不好砍单位上限）；
3. 非法包（未知原语/超预算/深嵌套/超大牌组/未知 `ir_version`/哈希不符）≥10 条用例全部被拒并给出 `ContentDiagnostic`（含字段路径）；
4. 同场景与「手写 Rust 同样逻辑」对拍输出一致（沿用 `script-bench` 131,072 输入方法）；
5. 预算超限 → 截断回退 `Wait` + `ArenaEvent::BudgetExceeded`，状态与回放仍一致；
6. 「关 = 零写入」：`ArenaState` 不在主线类型/存档/哈希里出现（spike 层面证明命名空间隔离）；
7. 产物：`prototype/arena-spike/`（独立 Cargo 项目）+ `synthesis/blueprint/prototype-results-arena.md` 节 + EV 编号申请。

**kill / 降级**：
- 确定性不一致（双实例或回放）→ 停止，先修确定性；修不好 → 终止 I-09 后续阶段（回到 I-01 deferred）；
- 500 单位档 >1 ms 且优化无果 → 单位上限砍到 ≤200 或终止；
- 数据 IR 在 8 动作/8 条件下「纯单位对战」被评审认为「不好玩/无策略深度」→ P1 不立项（这是对辩题 12/13 的正面回答：先证明好玩再谈扩展）。

### 3.3 P2 各扩展项的独立门控

| 扩展项 | 门控（全满足才评估） |
|---|---|
| **C：WASM 竞技场** | ① A/B 已上线并记录到 **≥5 个「数据 IR 表达不了」的真实用例**（写明是什么策略、为什么 IR 不行，记录在案）；② 独立排期 4–8 人周 `[估算]`；③ R0 v0.4 已含 `wb_arena` 且 feature `wasm` 默认关；④ 原型证明「每分区 1 `Store+Instance` + 每实体 ≤64 B 固定状态区」成本与确定性（1000 单位/刻 ≤0.5 ms、4000 单位/刻 ≤2 ms `[目标]`、双实例 2000 tick `StateHash` 一致、**跨平台逐位一致 `[待验证]`**）；⑤ 燃料/配置版本入回放头、升级重标定流程就绪；⑥ 非 `wb_script`（不复活 `wb_script`，WASM 仅在 `wb_arena` 内以 feature 提供）；⑦ 主进程新裁决。 |
| **A 完整积木编辑器 UI** | ① A-lite 卡牌/模板数据证明低门槛入口不足（例如 ≥30% 走查玩家反馈牌组码看不懂/不易改）；② 有 UI 预算（4–8 人周 `[估算]` + WebView 或自绘方案评审）；③ 11 章 UI owner 会签；④ 先做只读树视图原型再评。 |
| **行为原语 电力/燃烧/逻辑门** | ① 纯单位对战 + 信号已验证好玩（关卡通过率/幽灵对局数达标）；② `RulesetDef.primitive_set` 数据层已就绪；③ 25 章图标/特效预算有余额；④ P2 spike 证明确定性传播与 ≤0.05 ms/tick `[目标]`；⑤ 无与主线 `elem` 语义混淆的命名冲突（UI 明标「竞技场规则」）。 |
| **模板解说 / LLM 润色·教练** | ① 观战器（P1）已上线；② `DecisionTrace` 稳定；③ 模板解说 20–40 条 + 快照测试；④ LLM 仅默认关、录制回放、fallback、关闭时零网络调用 CI 断言；⑤ 24 章 owner 会签（复用 `wb_narrative` 边界）。 |
| **Arena→World 导出** | ① I-03 P1 Mod overlay 稳定；② 有真实「想导出到世界」的需求；③ 映射表仅等价原子、无代码导出；④ 导出包走 I-03 校验 + 内容评审门；⑤ 23 章 owner 会签。 |
| **名局回放 / 集锦导出** | ① 回放/观战稳定；② 导出器离线、不进游戏内；③ 不新增回放容器字段。 |
| **赛季规则集内容** | ① 2 个以上规则集有玩家在玩；② 内容作者排期；③ 不叫「赛季」、不做运营、不承诺长期供给。 |

### 3.4 相对探索报告推荐路线的六处修正

1. **期次拆分**：探索的「P0（A+B 首发全量，10–18 人周）」→ 本辩论「P0 = 离线 spike（2–3 人周，V1 后）；P1 = A+B-lite 生产落地（8–15 人周，V2 候选，五道门控）；P2 = 扩展逐项」。
2. **落地形态**：探索的「形态 1 `wb_headless` 子模块 → 形态 2 `wb_arena` crate」→ 本辩论「**原型放 `prototype/arena-spike`，生产直接 `wb_arena` crate**」（驳回子模块形态，避免返工与 `wb_headless` 膨胀）。
3. **哈希命名**：探索的「复用 `content_hash` 角色扩展 `arena_pack`/`arena_ruleset`」→ 本辩论「**新增 `arena_pack_hash`（行为）/`arena_meta_hash`（元）/`arena_ruleset_hash`（规则集）三个独立命名**；算法与 canonical 复用 `wb_core::blake3` 与 `wb_data` canonical 规则；不复用既有 `content_hash`/`data_hash`/`rule_hash` 名字」。
4. **预算公平性**：探索的「按稳定 ID 排序累加，超限则截断该单位后续规则」→ 本辩论「**每单位配额制**（每单位独立上限，全局总量由场景规模前置约束）；驳回按 ID 顺序截断；透支池 `BucketPolicy` 留字段默认关」；数据 IR 成本必须计入**选择器基数**（编译期 `rule_cost`）。
5. **关数量**：探索的「10–20 关」→ 本辩论「**8–10 关起步**，每关带参考解 + 金样回放 + ≥3 隐藏种子；隐藏种子不进玩家可见包」；单关成本按 0.5–1 人周 `[估算]`（探索 0.2–0.5 偏低）。
6. **D 路线边界**：探索的「外部 LLM 代理可作录制代理娱乐展示」→ 本辩论「**驳回 LLM/外部代理当选手（含录制形态）**；只保留模板解说（P2）与默认关的 LLM 润色/教练观察项」；把玩家「写 AI」的诉求全部引导到数据 IR 的 `ArenaPack`。

### 3.5 明确不做（本辩论重申并新增）

- 探索已列并确认：解禁 `SCRIPT`、建 `wb_script`、每实体一 wasm 实例、Rhai 进竞技场高频调用、LLM 直接写世界/参与裁决/进排名/入 `world_hash`、墙钟超时作排名依据、把竞技场预算计入主线 4 ms、首发即在线账号/天梯服务器/赛季运营。
- 本辩论新增：LLM/外部代理当选手（录制形态也驳回）；「按稳定 ID 排序截断」的全局预算；`wb_headless` 子模块形态；P1 就上 Terraria 式布线原语；P0 就做 20 关；首发即 Blockly 类 WebView 编辑器；数据包签名/PKI 体系；导入包直接启用；在主线回放里嵌竞技场段。

---

## 4. 与已有决议/契约的冲突核查

### 4.1 逐项核对表

| 已有决议/契约 | 关键口径 | I-09 推荐如何遵守 | 冲突？ |
|---|---|---|---|
| **I-01 verdict（B adopted）** | 数据 DSL `RuleDef`；`wb_api` 端口预留；不建 `wb_script`、不公开 ABI、不实现脚本 VM | 首发全部数据 IR（无 VM）；不建 `wb_script`；数据 IR 独立类型留在 `wb_arena`，只共享 `atoms` 语义 | **不冲突**（但须新裁决，见 4.2） |
| **I-01 verdict 第 3 条（D：开放编程竞技场，WASM ABI + ELO + 幽灵回放，仅在 C-lite 落地并验证后）** | D 在 C-lite 之后 | I-09 的 A+B 是**新对象**（无 WASM ABI、有本地 ELO/幽灵）；须主进程**新的正面裁决**并明文拆分：WASM ABI 部分仍 deferred，数据 IR 竞技场独立评估 | **需要新裁决**（文本上「ELO+幽灵回放」落在 D 的字面范围内） |
| **I-01 C-lite 四项重访条件** | 核心闭环 P1 稳定、DSL v1 冻结、≥5 真实用例、script-bench 达标 + 6–9 人周排期 | I-09 不新增脚本 VM，**不触发**这四条件；但也不得借此绕过「新裁决」 | 不冲突（不绕过） |
| **I-02 verdict（B0）** | 离线调参 → 可读 RON 权重表 → 纯 Rust 确定性求值，不引推理框架 | 竞技场 IR 可复用权重表机制；LLM 代理不进决策/排名 | 不冲突 |
| **I-03 verdict（B 分阶段）** | 强类型 SSOT + RON + `ContentDiagnostic` + 分层 `content_hash` + 闭集 Patch；P3 才评估可视化编辑器；不实现脚本层 | `ArenaPack` 走同一阶段 0–5 校验与 `ContentDiagnostic`；哈希用**新命名**不复用 `content_hash`；完整积木编辑器后置（对应 P3 条件） | 不冲突（需 v0.4 登记哈希角色） |
| **I-04 verdict / M-10 / M-11** | 派生摘要层不入档不入 `world_hash`；不翻 R0 冻结档；地图 1024²/2048² 默认 | 竞技场回放/trace/排行/解说全是独立容器与派生层，不进主线存档；不碰主线地图档 | 不冲突 |
| **I-05 verdict / 24 章** | LLM 仅说书人声音，默认关；Director 只读；`NarrativeRecord` 录制；`effects_enabled` 默认关；Narrative 不入 `world_hash` | 模板解说 + 可选 LLM 润色/教练沿用同一「只读事件流 → 模板/LLM → 录制」边界；无 emit 接口；默认关 | 不冲突 |
| **I-06 verdict（P0/P1/P2）** | P0 只读回放观看 + 时间轴（`wb_save/timeline` 在飞）；P1 If-分支需 R0 v0.4 | 竞技场观看器**复用 I-06 P0 时间轴组件、不早于它**；不借用主线分支/存档段；不独立造时间轴 | 不冲突（依赖排序） |
| **I-07 verdict（P0 SeedShare v2 / P1 WorldSeedDoc / P2 D-lite）** | `gen_content_hash` 命名问题 Q-07-01；`wb_headless seed` 子命令；P1 需 R0 v0.4 | 竞技场每日种子（若做）纯函数派生同 I-07 P2；隐藏种子不进 `WorldSeedDoc`；哈希命名与 Q-07-01 一并进 27 章术语表 | 不冲突 |
| **I-08 verdict（P0 观察台 / P1 实验档 / P2 铸造器）** | 独立命名空间/实验档；`LabProfile`；P2 铸造器延后 | 竞技场与演化实验室同为「独立命名空间」模式；AR-15 导出依赖 I-08 P2 与 I-03 P1，延后 | 不冲突 |
| **R0 `C-02/SYS-0004` `SCRIPT`** | `0x0004` 保留未启用；重访通过前不得调用 | 保持不动；竞技场不叫 `SCRIPT`、不进 `freq.ron` | 不冲突 |
| **R0 `C-03/CRATE-06` `wb_script`** | 保留名、不创建；仅依赖 `wb_core`+`wb_api`；不公开 ABI | 保持不动；`wb_arena` 是新保留/可选 crate 提案（v0.4），与 `wb_script` 分离 | 不冲突（v0.4 登记 `wb_arena`） |
| **R0 `C-03/CRATE-15/GATE-02`** | `wb_sim` 不依赖 `wb_script`/`wb_mod`/`wb_net`/`wb_narrative`/bevy；13 active + 1 reserved | `GATE-ARENA` + `GATE-02` 扩展：`cargo tree -p wb_sim` 出现 `wb_arena`/`wasmi` 即 FAIL；`wb_arena` 出现 `wb_sim`/`wb_world`/`wb_save`/`wb_render`/`wb_net` 即 FAIL；active crate 数 13 → 14（`wb_arena`）须 v0.4 登记（或明确列为「可选扩展 crate」单独计数） | 不冲突（v0.4 变更） |
| **R0 `C-03/TYPE-13/14` `Observation`/`Intent`** | 只读 `Observation`；`IntentKind` 9 白名单；同 `can_*` 与 `OrderKey` 裁决 | 竞技场 `ArenaObservation` 为 `wb_arena::types` 自有类型（不进 `wb_api`）；8 个基础动作映射 `IntentKind` 子集；不改白名单 | 不冲突（若主进程希望进 `wb_api` 则走 v0.4 加法） |
| **R0 `C-03/TYPE-19` `HookHost`** | `emit_intent`/`emit_command`/`rng`；不持实体引用 | 竞技场不注册主线钩子；若 C 启用，WASM host imports 照此思路裁剪（只读视图/`emit_intent`/`rng_stream`/限频 log） | 不冲突 |
| **R0 `C-04/BUD-SCRIPT`** | 保留键，当前恒 0；0.4 ms 仅 P3 条件预留；不进 13/23 主线预算 | 不改；新增独立键 `BUD-ARENA`（只在 `wb_arena` 内，不进主线总和） | 不冲突（v0.4 新增键） |
| **R0 `C-04/GATE-13`** | 保留门禁部分已激活：无脚本依赖、核心每 tick 脚本调用==0、`wb_api` 仅端口 | 保持；新增 `GATE-ARENA`（无主线依赖、双实例确定、预算中止确定、恶意包拒绝、开关零写入） | 不冲突（v0.4 新增门禁） |
| **R0 §3.1.1（I-01/I-02/I-03 约定）** | `OnThink` 等超出 C-04 四类，重访需新裁决 | 竞技场数据 IR 属四类内；若 C（wasm 每刻调用）启用，是**独立竞技场模式内**而非主线扩展，仍须新裁决（不自动生效） | 不冲突（须新裁决） |
| **R0 §3.1 依赖图** | 保留名 `wb_script` 不在图内；`wb_mod`/`wb_net`/`wb_narrative` 以 feature 注入 `wb_app`/`wb_headless` | `wb_arena` 同样以 feature `arena` 注入 `wb_app`/`wb_headless`，默认关 | 不冲突（v0.4 变更） |
| **R0 `C-03/CRATE-14` `wb_headless`** | 子命令 scenario/bench/version/list；可选 `wb_net`/`wb_narrative`/`wb_mod` | 新增 `wb_headless arena` 子命令（feature `arena` 可选依赖 `wb_arena`，默认关）；v0.4 登记 | 不冲突（v0.4 变更） |
| **五条硬约束（草案 23 章 §4.2 行 685–693；`SHARED_CONTEXT.md:67`）** | ①四类 ②不进核心循环 ③不改世界不持引用 ④只读快照+派生 RNG+沙箱+降级 ⑤VM 只离线评估 | 逐条见 4.3：A/B 全符合；C 仅在独立竞技场模式内、不占主线预算、须新裁决；D 仅离线解说/教练 | 不冲突 |
| **性能预算（R0 C-04 / PERF_BUDGET）** | 1024² 常规 2.32 ms / 峰值 4.00 ms；CA 1.79 ms；规则 0.35–0.7 ms；`BUD-GEN` ≤300 ms；`BUD-SCRIPT=0` | 竞技场不占主线预算 `BUD-ARENA` 独立；不引用 `0.4 ms` 作竞技场预算；P1 目标「500 单位档 ≤0.5 ms/tick `[目标]`」只是竞技场自目标 | 不冲突 |
| **U37/D37 目的导向** | 一切模块/调研/审校/IDEAS 服务于最终做成完整、好玩、高质量的游戏 | 本辩论结论「V2 候选、不进 V0/V1」是对 U37 的服从：不因 IDEAS 抢主线资源 | 不冲突（结论由它推出） |
| **U40/D40 可玩性铁律 + `GAME_DEV_REQUIREMENTS` §6/§7** | 真可玩、严禁技术 demo/测试大拼接；V0 垂直切片走通；UI-SCR-01…20 未编码；缺口派发优先级无竞技场 | 不进 V0/V1；P0 = 离线 spike 不发布、不叫产品；P1 须 V1 稳定后 | **这是本辩论结论的主要依据** |
| **D38/U38 质量与架构（NFR-01…09 / ARCH）** | 游戏性/画面/代码规范/拓展性并重；依赖单向；分层解耦；接口 trait/适配层隔离易变实现；UI 模块/接口可维护可替换 | `wb_arena` 独立 crate + feature 默认关 + `GATE-ARENA` 依赖断言；`wb_arena::ir`/`budget`/`replay`/`ladder`/`trace` 模块边界清晰；`wb_app::arena_view` 只读回放（UI 模块独立、可替换）；不把 UI 逻辑写进模拟内核 | 不冲突（P1 设计按 NFR/ARCH 执行） |
| **D39/U39 架构健康度巡检** | 周期性独立子进程检查架构/分层/可维护性；未关闭 P0/P1 不得进下一里程碑 | P1 开工前须通过一次架构巡检（新 crate 依赖方向、feature 默认关、无 `unsafe`、`#[forbid(unsafe_code)]`）；`wb_arena` 的引入不得触发新的 P0/P1 | 不冲突（门控） |
| **实现仓库现状** | 13 active crate；`wb_headless` 子命令 `scenario|bench|version|list`；`IntentKind` 9 白名单 | P1 才新增 `wb_arena` 与 `arena` 子命令；不改 `IntentKind` | 不冲突（v0.4） |
| **T-20 调试面不入发布面** | 调试控制台/外部控制面为 debug feature 默认关 | 竞技场测试入口（`--check`/`--tournament`）是 CLI 工具不是调试控制台；上传/外部代理接口不入发布面 | 不冲突 |
| **T-28 许可红线** | GPL/CC-BY-SA 只学设计不入主线；无 LICENSE 只读引用不拷贝；AI 像素限制 | 外部先例只学设计不拷代码/美术/数值；starter 包走内容评审与许可字段 | 不冲突 |

### 4.2 I-01 关系：「新裁决」的措辞建议（供主进程写入 `verdict.md`）

> 建议主进程裁决文本：「**I-09 部分采纳（V2 候选）**：认可数据 IR 竞技场（A+B）在架构上可行、与 I-01 裁决 B 及五条硬约束不冲突，但**不排入 V0/V1**；仅批准 P0 离线原型 `prototype/arena-spike`（V1 稳定后、不进 game 仓库）。P1 生产落地须满足五道门控（V1 稳定 ≥1 里程碑、P0 全部断言通过、玩家测试/走查非否定、主进程就『数据 IR 竞技场』作出本项新裁决、R0 v0.4 获批）。I-01 裁决第 3 条的 D 项**拆分**为：D-WASM（开放编程竞技场 WASM ABI）仍 deferred、C-lite 重访条件不变；D-Arena-Local（数据 IR + 本地 ELO/幽灵）按本裁决走 V2 候选。`SCRIPT`（0x0004）保留未启用、`wb_script` 保留名不创建不变。」

### 4.3 五条硬约束逐条核对（A/B 首发；C 延后；D 离线）

| # | 约束（草案 23 行 685–693；`SHARED_CONTEXT.md:67`） | A/B（P0/P1） | C（P2 延后，独立竞技场） | D（离线可选） |
|---:|---|---|---|---|
| ① | 只扩展四类：条件纯函数/权重数据/事务 Effect 回调/元数据注册 | 符合：闭集条件/动作/权重/元数据；无新回调 | 竞技场 `on_think` 式每刻调用**超出**四类 → 必须作为**独立竞技场模式的新裁决**，不进主线 | 不符合四类 → 仅离线解说/教练，不入主线、不参与裁决 |
| ② | 每 tick 核心循环不调脚本；脚本只在决策边界/事件/任务完成调用 | 符合：竞技场有自己的循环（不在主线核心循环）；主线每 tick 脚本调用 == 0 不变 | 竞技场自身循环每刻调 wasm 发生在独立模式内，不占主线预算；`GATE-13` 主线断言仍成立 | 符合：离线异步，不进入任何 tick |
| ③ | 不得直接改世界或持有实体引用 | 符合：只产动作/Intent，刻末裁决；无世界引用 | 符合：只读视图 + `emit_intent` + `rng_stream`；无 WASI；`wb_arena` 不依赖 `wb_sim`/`wb_world` | 符合：只读回放事件流；无写接口 |
| ④ | 只读快照、派生 RNG、限时/限调用沙箱、错误告警与降级 | 符合：`derive_seed(arena_seed, ARENA, ...)`；每单位配额上限；失败 → 默认 `Wait` + 事件 | 符合：wasmi fuel/`floats(false)`/Eager/内存上限/epoch；跨平台确定性 `[待验证]`；版本入回放头 | 符合：录制回放、模板 fallback、默认关 |
| ⑤ | 脚本 VM 蓝图阶段只做离线评估不承诺 | 无 VM | 仅作为独立竞技场 feature 的离线评估（延后）；不建 `wb_script`、不公开主线 ABI、不改 `BUD-SCRIPT=0` | 无 VM |
| 附加（本辩论建议 8 条，写入 23 章 §4 / 13 章 / R0 v0.4） | (1) 不名为 `wb_script`、不建 `wb_script`；(2) 不得公开跨 crate 脚本 ABI；(3) IR 原语只追加不改义、`ir_version` 入 `arena_pack_hash`；(4) 不新增主线 `SystemId`；(5) 不进主线依赖图（`GATE-ARENA`）；(6) 不进主线预算（`BUD-ARENA` 独立）；(7) 不进主线 `world_hash`；(8) 每期评审复核「IR 未变成脚本语言」（动作/条件/选择器 ≤20 上限、无递归/指针/动态类型） | 全部符合 | 符合（feature 默认关、新裁决） | 符合 |

### 4.4 U37/U40 可玩性优先的冲突核查（结论的核心）

- **U40 原文要点**（`GAME_DEV_REQUIREMENTS.md` 第 7 行）：「游戏必须真正可玩，是像 RimWorld / Rain World / WorldBox / Dwarf Fortress 那样完整统一的整体游戏；严禁技术 demo / 测试大拼接」「每个合并必须服务于整体可玩闭环」「画面要求高」「做好各层分离」。
- **核对**：`GAME_DEV_REQUIREMENTS.md` §6「缺口（需派发）」列出 UI-SCR-01…20 尚未编码、真实资产/字体/图集未接入、音频后端 kira 未接入、完整内容加载未接入、经济/生命/政治/天气/故事模块未合并集成；§7「缺口派发优先级」全部 P0/P1 项与竞技场无关。**结论**：在 V0 垂直切片走通、V1 demo 剧本稳定之前，任何竞技场生产代码都是「不服务于整体可玩闭环」的投入 → 不进 V0/V1。
- **与「游戏性/画面」的关系**：竞技场若做，画面必须用 25 章现成资产/图标（占位素材不算成品）；不能用「竞技场有画面」充当主线画面进度；观战器美术预算走 25 章统一评审。
- **与 D38/NFR-05/06/07/08 的关系**：「各层分离、可快速替换」→ `wb_arena` 独立 crate、`wb_arena::ir`/`budget`/`replay`/`ladder`/`trace` 模块边界清晰、`wb_app::arena_view` 只读回放；`wb_render` 不依赖 `wb_arena`（竞技场观看器通过 `wb_app` 适配层接入，不改渲染后端接口）。

---

## 5. R0 v0.4 需求与回填落点

> **结论：P0 离线 spike 不需要 R0 v0.4；P1 立项前需要 R0 v0.4 小幅增量（无 major、无新 `SystemId`、无新存档段号；新增 1 个可选 crate、1 个预算键、1 个门禁、1 个测试族、3 个哈希角色、若干类型登记）。** 以下为提议清单，供主进程裁决；R0 现行 v0.3.2 的口径（13 active + 1 reserved `wb_script`、`BUD-SCRIPT=0`、`GATE-13`、`SYS-0004` 保留）一字不改。

### 5.1 R0 v0.4 变更清单（提议）

| # | 目标 | 变更（提议） | 影响章 | 备注 |
|---:|---|---|---|---|
| A1 | `C-03/CRATE-*` 新增 `wb_arena`（可选扩展 crate） | 编号提议 `C-03/CRATE-16`（或 `CRATE-06b` 随主进程）；L2；职责：独立竞技场数据模拟（Arena IR、精简模拟、回放、预算、`ArenaPack`/`RulesetDef`/`LevelDef`、ELO/梯子工具、`DecisionTrace`）；依赖：`wb_core`、`wb_api`、`wb_data`（纯数据定义）+ 可选 `wasmi`（feature `wasm`，默认关）；不得依赖 `wb_sim`/`wb_world`/`wb_save`/`wb_render`/`wb_net`；`wb_app`/`wb_headless` 以 feature `arena` 注入（默认关）。**`wb_script` 保留名不创建、与 `wb_arena` 无关** | 13/23 | 不改 `wb_script` 行；active crate 计数 13 → 14（或标「可选扩展」） |
| A2 | `C-03/CRATE-14` `wb_headless` | 子命令增 `arena`（`arena --check/--scenario/--level/--ladder/--tournament/--export`，feature `arena` 默认关）；可选依赖增 `wb_arena`（feature `arena`） | 13 | 不改现有子命令 |
| A3 | `C-03/CRATE-15/GATE-02` 扩展 | `cargo tree -p wb_sim` 出现 `wb_arena` 或 `wasmi` 即 FAIL；`cargo tree -p wb_arena` 出现 `wb_sim`/`wb_world`/`wb_save`/`wb_render`/`wb_net` 即 FAIL；`wb_arena` 默认 feature 不含 `wasm` | 13/14/23 | 与既有断言同构 |
| A4 | `C-04` 新预算键 `BUD-ARENA` | 独立键（只在 `wb_arena` 内生效，**不进 13/23 主线预算总和**）：P1 目标「中档 ≤500 单位、网格 ≤64²、数据 IR ≤0.5 ms/tick `[待实测]`」；压力档（≤4000 单位、wasmi）≤2 ms/tick `[待实测]`；`BUD-SCRIPT=0` 不变；`0.4 ms` 不作竞技场预算 | 13/14 | 数字标 `[待实测]`，不写死 |
| A5 | `C-04/GATE-*` 新增 `GATE-ARENA`（保留门禁） | (a) 无主线依赖（A3）；(b) 双实例同种子 2000 tick 逐 tick `StateHash` 一致；(c) 回放逐字节一致；(d) 预算超限 → 截断回退 `Wait` + 事件，状态/回放一致；(e) 非法包用例全过（≥10 条）；(f) 开关零写入（`wb_arena` 关闭时主线 `StateHash`/`world_hash` 不变）；(g) 每 tick 主线脚本/竞技场调用计数 == 0（竞技场不进主线循环）；若 feature `wasm` 启用，另加完整门禁（`Eager`/`floats(false)`/无 WASI/内存上限/fuel 版本入回放头） | 14/26 | 与 `GATE-13` 并列 |
| A6 | 哈希角色（`wb_core::blake3` 单源；M-14 ①） | 新增 3 个命名：`arena_pack_hash`（行为哈希：`canonical(program + ruleset_id + ir_version + schema_version + atoms_version)`）、`arena_meta_hash`（元哈希：作者/描述/许可/来源/图标引用）、`arena_ruleset_hash`（`RulesetDef` canonical）；**不复用** `content_hash`/`data_hash`/`rule_hash`/`world_hash` 名字；canonical 规则引用 `wb_data` 现有 canonical 并冻结版本（`arena_canonical_version`） | 12/13/27 | 与 I-07 Q-07-01（`gen_content_hash` 命名）一并进 27 章术语表 |
| A7 | 类型登记（`wb_api` 仅加法，或留 `wb_arena::types`） | 提议：`ArenaReplayHeader`、`ArenaStateHash`（或复用 `StateHash` 类型仅作容器）、`ArenaScenario`、`ArenaPack`、`RulesetDef`、`LevelDef`、`BudgetPolicy`、`DecisionTrace`、`ArenaEvent` → **优先留在 `wb_arena` 内**（不是跨 crate 契约）；仅当 `wb_app` 需跨 crate 共享（如 `ArenaReplayHeader`）时按 `TYPE-xx` 加法登记 | 12/13 | 不污染 `wb_api` |
| A8 | 独立容器/存档声明 | 竞技场使用独立容器 `.wbarena`（场景+包引用+进度+ELO）与 `replay.json`/`trace.jsonl`；**不占用主线段 0–22**；`arena_profile.ron`（ELO/幽灵/已启用包）为派生、不入主线档、不入 `world_hash`；若主进程希望进 `.wbd` 格式，另议 | 12/23 | 明确「禁止互相写入」 |
| A9 | `EventKind`/诊断 | 不新增主线 `EventKind`；竞技场自有 `ArenaEvent`（`BudgetExceeded`/`SandboxViolation`/`RuleFired`/`RoundEnd` 等）；`ContentDiagnostic` 增 `arena` 命名空间错误码（`ArenaUnknownOp`/`ArenaIrVersionUnsupported`/`ArenaBudgetExceeded`/`ArenaPackHashMismatch`/`ArenaActionLimit` 等） | 13/26 | 诊断变体归 `wb_data`/`wb_arena` owner |
| A10 | `C-02/SYS-0004` 注记 | 加注「I-09 数据 IR 竞技场不属于 `SCRIPT` 系统，不注册主线 `SystemId`；若 P2 启用 WASM 竞技场仍需新裁决」 | 23/13 | 不改 `SYS-0004` 行本身 |
| A11 | 测试族 `R-26`（保留编号） | 新增 `R-26`（Arena：IR 编译/双实例一致/回放一致/预算中止/恶意包/ELO 公式/关卡金样/零写入）；用例 ID `AR-T01…`；26 章索引加一行 | 14/26 | 保留 `R-01…R-25` 不改号（T-31） |
| A12 | 回放数据（观战） | `ArenaReplayHeader` 字段：`replay_schema_version`、`arena_seed`、`ruleset_id`、`arena_ruleset_hash`、`arena_pack_hashes`（按方序）、`ir_version`、`atoms_version`、`engine_version`、`fuel_policy{runtime, version, compilation_mode, floats, ops_per_unit, ops_per_tick}`、`trace_enabled`（**不进行为哈希**）；`ArenaReplayFrame`：tick、动作/事件、`StateHash`@50；`tick_rate` 默认 10 Hz 或场景声明 | 12/26 | 只作竞技场容器 |
| A13 | 失败原因（若进 `wb_api`） | 提议 `RefuseReason` 加 `ArenaBudgetExceeded`/`ArenaNotAllowed`（封闭枚举加法，升 `WB_API_VERSION` 小版本）——**优先留在 `wb_arena::ArenaDiagnostic`，不动 `wb_api`** | 02/13 | 默认不动 |

### 5.2 章节回填落点（R2 后续；仅为可选扩展标注，不改主线正文口径）

| 章 | 回填要点 |
|---|---|
| 02（内核总览/依赖） | 依赖图增 `wb_arena`（L2 可选，feature `arena`）；注明「不进主线 8 阶段、不进 `freq.ron`」 |
| 05（AI 分层） | 加一句「脚本不作为核心机制；独立竞技场（I-09，V2 候选）是可选的编程对抗外围模式，不影响本分层；不新增 AI 层」 |
| 11（UI） | 若 P1 落地：新增入口「竞技场/试炼场」（主菜单→竞技场→战役/自由对局/挑战/本地排位/观战回放）；UI-SCR 编号扩展（提议 `UI-SCR-21 竞技场`，不占 01–20）；图标走 25 章预算 |
| 12（确定性/回放） | 竞技场回放为独立容器（`ArenaReplayHeader`）；不写入主线存档段 0–22；`StateHash@50`/`world_hash@400` 节奏不适用于竞技场（用其独立节奏）；仅承诺「同构建×同平台」逐字节一致（DetL1 语义）；`ir_version` 迁移/拒载规则 |
| 13（数据驱动/扩展 API） | 登记 `Arena IR`/`ArenaPack`/`RulesetDef`/`LevelDef`/`CardDef`/`DeckDef` schema 的 owner（建议 13 为 owner、20 登记内容侧示例）；`ContentDiagnostic` 竞技场错误码；新哈希角色；`BUD-ARENA`；`GATE-ARENA`；`wb_arena` crate 条目 |
| 14/26（测试族） | 新增 `R-26` 与 `AR-T01…` 用例（IR 编译/双实例一致/回放一致/预算中止/恶意包/ELO 公式/关卡金样/零写入/`GATE-ARENA`） |
| 16（里程碑） | 仅列为「后置可选里程碑 M+（V2 候选）」，不进 V0–V4 强制门；V0 垂直切片与 V1 交付清单不变 |
| 20（内容数据） | 卡牌/原语/关卡 schema 的内容侧示例（与 `wb_data::dsl::atoms` 对齐）；starter 包走内容评审与 T-28 许可 |
| 23（Mod 架构） | `ArenaPack` 视为「闭集数据包」特例（与 `wb_mod` overlay 加载器可复用但独立容器）；§4 五条硬约束表加注「竞技场数据 IR 不触发脚本重访；WASM 竞技场若启用需新裁决 + R0 v0.4；`wb_arena` 不替代 `wb_script`」；附加 8 条竞技场硬约束 |
| 24（LLM 叙述层） | 解说/教练作为 24 章边界的又一消费者：只读事件流、`effects_enabled` 默认关、`NarrativeRecord` 录制回放、不进 `world_hash`；不允许 LLM 代理直连对局 |
| 27（术语/决策索引） | 登记新术语：Arena IR、`ArenaPack`、`RulesetDef`、`LevelDef`、`arena_pack_hash`/`arena_meta_hash`/`arena_ruleset_hash`、幽灵（ghost）、Fuel/配额、`BUD-ARENA`、`GATE-ARENA`、`R-26`、`DecisionTrace`、本地 ELO；登记 I-09 裁决台账与 `gen_content_hash`（I-07 Q-07-01）并列处理 |
| `GAME_DEV_REQUIREMENTS.md` | 若 P1 立项：在 §1 UI-SCR 或 §5 玩法循环新增「竞技场（可选外围，V2 候选，不进 V0/V1）」条目，状态 `[蓝图·V2 候选]`；在 §7 缺口清单标注「V1 后评估」 |
| `IDEAS_REGISTRY.md` / `ideas.json` | 状态由主进程改为 `debating` → 裁决后记 `deferred/partial`（本辩论建议「部分采纳、V2 候选」） |

### 5.3 是否解禁/新增类型——直接回答

- **不解禁 `SCRIPT`（`0x0004`）**：保持保留未启用，`freq.ron` 不出现。
- **不建 `wb_script`**：保留名不创建，不公开 ABI。
- **新增（仅 P1 立项时）**：`wb_arena` crate（可选扩展，feature 默认关）；`BUD-ARENA` 预算键；`GATE-ARENA` 门禁；`R-26` 测试族；3 个哈希角色；`ArenaReplayHeader` 等类型（优先留 `wb_arena` 内，跨 crate 才进 `wb_api` 加法）；`wb_headless arena` 子命令。
- **不新增**：主线 `SystemId`、主线存档段号（0–22 不动）、`IntentKind` 白名单（9 个不动）、`LayerId`（12 项冻结不动）、`wb_api` 现有字段语义（不改）。

---

## 6. 开放问题与重访条件

### 6.1 开放问题（供主进程裁决/后续 R2）

| # | 问题 | 辩论建议 |
|---:|---|---|
| Q1 | P0 spike 的排期：V1 稳定后立刻做，还是 V2 规划时再做？ | V1 稳定后、有空闲槽位时做；不占 V1 关键路径 |
| Q2 | P1 立项的「需求证据」标准：≥10 人走查 ≥60% 认可？还是玩家测试数据？ | 走查 + 公开讨论/反馈；不依赖遥测 |
| Q3 | `wb_arena` 是否计入 active crate 数（13 → 14）？ | 计入 active（14）或单列「可选扩展 crate」均可，由 R0 owner 定 |
| Q4 | 哈希角色名：`arena_pack_hash`/`arena_meta_hash`/`arena_ruleset_hash` 是否接受？能否收拢为一个 `arena_hash(role)`？ | 3 个并列条目更直观；命名与 27 章术语表一并定 |
| Q5 | ELO 默认：Gladiabots 分段（3000/50→20）还是简化（1000/32）？ | 参数数据化；默认 Gladiabots 分段、UI 标「本地练习分」；备选简化版 |
| Q6 | 幽灵上限 256 与淘汰策略；匹配是否一次只跑 1 局？ | 256、淘汰最旧；默认 1 局，批量锦标赛走 `--tournament` |
| Q7 | 数据 IR 每单位配额默认 `ops_per_unit=64`？全局总量如何设？ | `[待 P1 spike 标定]`；全局 = 场景声明的 `units × ops_per_unit` 前置约束 |
| Q8 | `ArenaObservation` 是否进 `wb_api`？ | 留 `wb_arena::types`；仅跨 crate 需要时加法登记 |
| Q9 | `DecisionTrace` 与主线「理由」输出（I-02 B0）是否共用字段命名？ | 共用 `ReasonCode` 命名风格但不共用类型；27 章登记 |
| Q10 | 观战器入口放主菜单何处？图标预算多少？ | `UI-SCR-21 竞技场`；图标/特效走 25 章统一预算（P1 评审） |
| Q11 | 关卡内容作者来源：内容侧任务还是引擎侧？ | 内容侧任务；引擎只交付格式 + 判分器 + 2 个示例关 + 金样 |
| Q12 | 联机（D-04 锁步 P2）下竞技场是否跨机同步？ | v1 仅本地/幽灵离线；在线跨机不在本轮、驳回 |
| Q13 | Arena→World 导出是否需要内容评审门？ | 需要：走 I-03 校验 + 内容评审；P2 门控 |
| Q14 | I-09 与 I-08 实验档的「独立命名空间」是否共用模式枚举？ | 各自 `Mode::Arena` 与 `Mode::EvolutionLab`；是否进 11 章模式枚举由 11 章 owner 会签 |
| Q15 | 订阅/无遥测下如何衡量留存？ | 走查/测试反馈 + 社区口碑；不做隐藏遥测（隐私与单机定位） |

### 6.2 重访条件（触发重新评估，不自动立项）

- **P0 → P1**：V1 稳定 ≥1 里程碑 + P0 全部 go 条件通过 + 玩家测试/走查非否定 + 主进程新裁决 + R0 v0.4 获批 → 由主进程在 V2 规划时评估。
- **C（WASM 竞技场）**：见 §3.3 的 7 条门控（尤其「≥5 个数据 IR 表达不了的真实用例」与「跨平台逐位一致 `[待验证]`」）。
- **完整积木编辑器 UI**：A-lite 数据证明低门槛入口不足 + UI 预算 + 11 章会签。
- **行为原语电力/燃烧/逻辑门**：纯单位对战 + 信号被验证好玩（关卡通过率/幽灵对局数）+ P2 spike 确定性/性能达标。
- **模板解说/LLM**：观战器上线 + `DecisionTrace` 稳定 + 24 章会签。
- **Arena→World 导出**：I-03 P1 Mod overlay 稳定 + 真实需求 + 23 章会签。
- **LLM/外部代理当选手**：竞技场已上线 + 真实外部 agent 对抗需求 + 离线动作日志校验器 + 新裁决（当前驳回）。
- **在线平台/天梯服务器**：具备服务器基础设施 + 玩家明确需求 + 新裁决（当前驳回）。

### 6.3 反对意见保留（即使部分采纳也保留，供重访）

1. **「需求未验证」会长期成立**：单机离线无遥测、无服务器、无社区平台，任何「用数据验证」都被结构性地挡住；本辩论用「走查/测试反馈 + 阶段评审」替代，但这弱于真实留存数据——若 P1 上线后 2 个月无使用迹象，应冻结 P2 投入。
2. **第二套模拟/回放/内容供给的长期维护账**：即使独立 crate、feature 默认关，`wb_arena` 仍是一份要长期维护的代码与要持续供给的关卡内容；它的收益（UGC 玩法线）在玩家测试前都是假设。
3. **两套规则的认知混乱**：竞技场抽象单位 vs 主线 201 物种图鉴——需要 UI 文案、命名、图标、教程全程区分；若玩家反馈「看不懂为什么不一样」，应缩回「独立小游戏」定位或减少入口曝光。
4. **I-01 D 项文本的程序性风险**：本辩论坚持「须主进程新裁决」，若主进程裁决表述不够明确（没写「WASM ABI 部分仍 deferred」），后续子进程可能借 I-09 推进 `wb_script`/WASM——必须在裁决文本与 23 章 §4 加注写死。
5. **40 号铁律与资源竞争**：37 槽位的最稀缺资源是审校/合并带宽；P1 的 8–15 人周 + 关卡 4–8 人周若在 V1 前后被排进去，等于从主线可玩闭环与画面/UI 欠债里抢资源——这是本辩论「不进 V0/V1」的根本理由。
6. **C 的「任意语言」卖点若被玩家强烈要求**：数据 IR 的表达力上限是真实的；如果玩家社区明确要「用 Python/Rust 写 AI」，那么「至少 5 个真实用例」的门槛会较快触发，届时应正面评估 C，而不是视而不见。
7. **本地 ELO 的公信力问题**：文件可改、幽灵可伪造；UI 必须写「本地练习分」；不宣传为排行榜。
8. **外部先例证据弱**：所有外部先例来自作品自述与百科二手（`web_refs/idea-09/SOURCES.md` 记录 6 条失败/未采用）；没有任何本作玩家测试；不得把探索数字写成蓝图承诺。

---

## 7. 证据锚点索引（精选）与局限声明

### 7.1 本项目锚点

- `synthesis/ideas/I-09-arena-programming/exploration.md`（探索 §0.1–§0.4、§1 AR-01…AR-16、§2.1–§2.7、§3.1–§3.4、§4 P1–P4、§5、§6 的 13 题）。
- `synthesis/ideas/I-01-scriptable-creature-api/{verdict.md,debate-SUMMARY.md}`（B adopted；C-lite/D deferred；重访条件；12 条硬约束）。
- `synthesis/ideas/{I-02,I-03,I-04,I-05,I-06,I-07,I-08}-*/verdict.md`。
- `synthesis/blueprint/CONTRACTS-R0.md` v0.3.2（`C-02/SYS-0004`；`C-03/CRATE-01…15`；`C-03/TYPE-13/14/19`；`C-04/BUD-SCRIPT`、`GATE-02/13/14/15`；§3.1/§3.1.1；§6 变更记录）。
- `synthesis/blueprint/SHARED_CONTEXT.md` §7–§15（五条硬约束、D-03/D-09、M-05、M-08-2、M-08-4/5、M-10、M-11、M-14 ①、T-28、T-30、T-31）。
- `synthesis/blueprint/GAME_DEV_REQUIREMENTS.md`（U37/U38/U40/D40 铁律、UI-SCR-01…20、§6 当前实现对照、§7 缺口派发优先级、§8 NFR/ARCH）。
- `从零开始的全新worldbox文档大全（也是最初的草案）/23-多人联机与Mod架构.md` §4（行 665–767：§4.2 五条硬约束、§4.3 重访条件、§4.4 WASM 草案、§4.5 script-bench、§4.6 数据行为 DSL）、§5.2（行 785–787）。
- `prototype/script-bench/results/summary.txt`（think 均值、批量、内存、实例创建、fuel 稳态、spin 中止、对拍 131,072 输入 0 不一致）、`results/probe.txt`（`LazyTranslation` 首调 3699 vs 稳态 794；`fuel=1000 → required_fuel 2905`；`eager compile_us=45.2`）、`README.md`（构建/环境口径）。
- `prototype/ai-bench/README.md`（23.3 ns/decision、45.1 µs@N=2000 think=1、35.8 ns/query、2000 次/tick 70.3 µs、4096 条 367 µs、10,000 tick 双实例哈希一致 257.1 µs/tick）。
- `synthesis/blueprint/evidence-ledger.md`（EV-P25–EV-P28，行 445–454）。
- 实现仓库 `E:/新worldbox项目调查/game`：`crates/wb_api/src/command.rs:101-120`（`IntentKind` 9 白名单）、`crates/wb_headless/src/cli.rs:1`（子命令 `scenario|bench|version|list`）、`crates/` 13 个 active crate（无 `wb_script`）。

### 7.2 外部来源（均 2026-12-17 快照，仅作先例，不拷贝代码/美术/数值）

- `web_refs/idea-09/`：W09-01 Blockly（`blockly-github.html`）、W09-02 CodinGame（`codingame-home.html`）、W09-03 Colobot（`colobot-github.html`）、W09-04 Terraria Wiring（`terraria-wiki-wiring.html`）、W09-05 Autonauts（`autonauts-steam.html`）、W09-06 The Farmer Was Replaced（`farmer-was-replaced-steam.html`）、W09-07 Screeps: Arena（`screeps-arena-steam.html`）、W09-08 Minecraft Code Builder（`minecraft-wiki-codebuilder.html`）、W09-09 Bot Bowl（`botbowl-readme.md`）、W09-10 GitHub 检索（`gh-search-*.json`）、W09-11 Veloren GitLab（`veloren-gitlab.html`）；失败/未采用 6 条见 `SOURCES.md` §二。
- `web_refs/idea-01/`：Screeps（`screeps-docs-cpu-limit.html`：bucket 上限 10,000、单 tick 最多透支 500；`screeps-arena.html`；`screeps-docs-api.html`；`screeps-docs-simultaneous-actions.html`）、Gladiabots（`gladiabots-wiki-Leagues_and_league_score.html`：起始 3000、K 分段 50/45/40/35/30/25/20；`Matchmaking_rules.html`：200 幽灵、±100→±200/300/400、−50 禁用、30 分钟去重；`BotProgramming_Basics.html`；`Conditions_and_actions.html`）、WarriorJS（`repos/idea-01/warriorjs/docs/player/{gameplay.md,abilities.md}`）、Halite III（`repos/idea-01/halite3/game_engine/`）、Lux AI S2（`lux-s2-kits-readme.md`）、microRTS（`microrts-readme.md`）、Neural MMO（`neuralmmo-docs-api.html`）、CodeCombat/Aether（`codecombat-aether-readme.md`）。

### 7.3 局限声明

1. 本辩论未运行任何被调研项目，未编写/运行新代码；P1 的成本与性能目标均为 `[估算]/[目标]`，须由 P0 spike 与后续原型实测替代。
2. 探索报告的 `fuel_per_unit=4,000`、`ops_per_unit`、`instances ≤ max(1, units/256)+16`、`memory ≤ 16 MiB/实例`、`module_size ≤ 2 MiB` 等均为 `[待裁决]` 候选值，本辩论未标定、不得写入契约。
3. 所有先例自述（Blockly/Autonauts/Colobot/Code Builder/The Farmer Was Replaced/Screeps: Arena/Bot Bowl/CodinGame）只说明「存在这类玩法」，不代表其受众规模/留存/收入与本项目匹配。
4. 玩家需求证据为零：本辩论只能给出「走查/测试反馈」的最低门槛建议，无法替代真实留存数据。
5. 本辩论为子进程建议，主进程裁决为准；本文件不改 `verdict.md`、不改任何代码/状态文件；`IDEAS_REGISTRY.md`/`ideas.json` 的状态更新由主进程完成。

---

*（本辩论记录完。字数统计见回执；建议主进程裁决关键词：**I-09 部分采纳、V2 候选；P0 离线 spike 放行；P1 五道门控；C 延后；D 仅离线解说/教练；驳回项见 §3.5**。）*



