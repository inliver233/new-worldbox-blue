# Agent Note: 避坑红宝书、43 项目矩阵与停止规则

Status: implemented

## Problem

调研材料分散在 43 份 `SUMMARY.md`、20 个专题、蓝图研究与前作复盘中：同一类坑（热路径分配、空 catch、预留先删后判、DefId 存下标、LLM 直接写状态、字符串类型名补丁空枪）在不同项目反复出现；评审者没有一份带锚点与门禁的负向清单，容易“看过就忘”。同时，选型与学习缺少统一评价：哪些项目可直接作蓝本、哪些只是机制库、哪些是反面教材、先读谁、按技术栈/目标怎么排；前作 18 条根因（`L-01…L-18`）与 16 条有效做法（`K-01…K-16`）没有和项目证据、里程碑门禁一一挂钩。另一个现实约束是：没有一份“何时停止/回退”的规则，项目容易在广度与换栈之间反复摆动（JS→Go→Rust、Porcupine 分叉未清旧债、Citybound 停在空壳决策链）。

## Decision

把上述材料收敛为一份可持续维护的工程工具，写入 `synthesis/volumes/07-engineering-pitfalls-project-matrix.md`，包含四件东西：

1. **66 条避坑红宝书（RB 编号）**：在专题 20 的 48 条 + 附录 12 条基础上，合并各专题避坑清单与前作 `L/K`，重组为 8 类 66 条——性能 `P-01…P-10`、正确性 `C-01…C-10`、架构 `A-01…A-09`、数据 `D-01…D-09`、多人 `M-01…M-06`、LLM `LLM-01…LLM-07`、工程 `ENG-01…ENG-09`、美术/表现 `ART-01…ART-06`。每条都必须有“坑 → 后果 — 证据锚点 `project_id:path:line` — 规避做法 — 对应裁决/章节”；只有报告来源的锚点标 `[报告]`，不得作为裁决依据。跨文档、Note、PR 引用一律加 `RB-` 前缀（如 `RB-P-01`、`RB-D-03`、`RB-ENG-06`），避免与裁决/基线的 `A-01…A-03`/`C-01…C-27`/`D-01…D-10`、里程碑 `M0–M6` 混淆。
2. **43 行项目评测矩阵**：37 个 git 仓库 + 6 个网页/文档目标，每行含 `id / 项目 | 语言/引擎 | 规模 | 架构范式 | 精华 Top3 | 避坑 Top3 | 学习价值 | 难度 | 精读指数 | 对本项目用途`；另附扩展项目简表（Sandboxels、OpenFront.io、The Bibites、Songs of Syx、Dwarf Fortress、Noita、Sovereign、Aevum、sim-rs、WorldBox 拆解、PoliticalWorld、sandengine 等）与“直接蓝本 / 机制库 / 反面教材 / 内容量产与数据 / 工具链 / 仅线索”六桶聚类；并声明三条阅读警告（SUMMARY 不等于源码、闭源内部不可见、全部未运行）。
3. **映射与学习路径**：`L-01…L-18 → RB 条目 → 门禁`、`K-01…K-16 → 在《新世界盒》的继承方式` 两张表；按技术栈（Rust+Bevy、C#+Unity/Godot、C++、TS/JS、Java、Python、Lua/Zig/文档）与按目标（网格物理、AI 调度、宏观历史、数据/Mod、渲染美术、测试治理）的学习顺序；六周“从 0 到 M0”最小计划；阅读深度 `L0–L3` 与记录模板。
4. **复盘、未解问题与停止规则**：Citybound、Porcupine 原版/分叉、Worlds、LLM 原型群（30/29/28/27）、前作《万象群岛》复盘与“五条共性死因 → 反死法”；20 条未解问题 `Q-01…Q-20`（Story Sifting 零实现、影响图低置信、HPA*/JPS 稀少、LLM 规模化未测、GPU 权威 CA 无案例、L2 跨平台、2048²×100×、1000 年长跑、GAP-P15/P18 实测缺口等；GAP-P17 预算冲突已按 R0 §4.2.1 关闭）；停止/回退规则：连续两个里程碑未过 V0 或规模基线时先缩范围/砍内容，不换技术栈；确需换栈必须提交性能/美术成本/迁移代价对照的证据笔记。

**不在本决定中改变的既有裁决**（全部保持）：内核显式 SoA + 世代槽位 + 固定阶段，不用 ECS 当数据库（D-03）；Bevy 0.20.1（或锁 `=0.18.1`）仅视图层；`DetL1`（旧称 L1）确定性首版门禁（D-02）；16 B/格热层与稀疏元素覆盖层（A-01/A-02）；`p=v/40` 尺度换算（A-03）；T0–T3 经济（D-05）；8×8 空间桶 + A* 384/2048 + 共享流场（D-06）；三层生态/默认不跑 Auto-Evo（D-07）；轻物理 + 数据表群系（D-08）；脚本只读观察/只发意图（D-09）；性能数字唯一来源 `PERF_BUDGET.md` / `evidence-ledger.md`（D-10）；P2 主机排序确定性锁步、不做 P2P/预测回滚（D-04）；LLM 只提案/规则裁决（专题 17 与 C-04）；自有引擎不采用反射/补丁作长期契约（G09 裁决）。

**决策要点**（供主进程晋升/引用）：① 红宝书是评审负向清单，新增坑必须带“锚点 + 规避 + 门禁”，否则不收；② 43 矩阵是“选型证据库”不是“读完清单”，按桶/矩阵/路径读，不要求通读 43 份 REPORT；③ 前作根因必须一一映射到 RB 条目与门禁（`PL-01`）；④ “能编译/冒烟/勾选”不是完成，门禁二值；⑤ 停止规则优先缩范围，换栈必须有证据笔记（`PL-14`）；契约/字段/阶段/crate/存档段/预算一律引 `CONTRACTS-R0.md` v0.3.1（`〔R0:…〕`），旧 PB 九行与旧段 23–28 已 deprecated；⑥ LLM 只做叙事/提案，Story Sifting 自建、不得把扩写当筛选；⑦ GPU 只做视觉层；⑧ 所有未解问题以 `Q-01…Q-20` 跟踪并注明重访触发。

**对应草稿文件**：[分层 verify 门禁与证据纪律](./2026-12-17-vol-07-layered-verify-gate.md)（同目录相对链接）。

## Alternatives considered

- **照抄 WorldBox 的反射/Harmony 补丁 Mod 路线** — 最强论据：`31-neomodloader` 用 Roslyn 运行时编译 + Harmony + 特征 DAG + 资源覆盖支撑了 WorldBox 的 Mod 生态；`33-zhulu-rebuild` 在闭源宿主上用 Harmony 做出 6 万行文明系统；`35-dfhack`/`36-df-structures` 用结构 IDL + 插件支撑了 DF 社区几十年。被否原因：反射/补丁是“宿主不可改”时的唯一解，代价是无 ABI、版本升级即碎、不可卸载（`31-neomodloader:services/InstalledMod.cs:80-84`）与字符串类型名静默空枪（`33-zhulu-rebuild:Scripts/Adapters/DegenerateCityGuardPatch.cs:9-16`）；《新世界盒》是自有引擎，采用公开稳定 API + 版本号 + 受控钩子注册表 + 启动回查，反射只限移植期。
- **Actor 模型作为内核默认（Citybound 路线）** — 最强论据：单实体/单车道为 Actor 的并发模型直观、易分布式，`kay` 运行时与 `KnownState` 增量/WASM 同构 UI 很有吸引力。被否原因：Citybound 自身停在空壳决策链（`Bakery/CowFarm/GrainFarm/Mill/VegetableFarm` 的 `EvaluationRequester` 全空）、`static mut`、`thread_rng`、无测试；`10-project-porcupine`/`19-citybound` 证明“每实体 Actor/每瓦片对象”在规模与确定性上代价高。仅保留其“纯函数规划差分/内容哈希”的思想（`T32`），Actor 只作未来联机/跨进程外围服务（D-03）。
- **ECS 作为模拟数据库（SS14/Thrive 式）** — 最强论据：`14-space-station-14` 的 ECS + 定向事件 + 数据原型支撑了数百系统与上万原型；`23-thrive` 的纯模拟 ECS 与系统时间表很适合微生物阶段。被否原因：ECS 查询仍可能退化为组件字典枚举、迭代顺序受存储实现影响、难以跨实体排序裁决；`14` 自身的 `EntityQueryEnumerator` TODO 与 2,233 个 `[Dependency]` 互调也说明 ECS 不是解耦银弹。内核改用显式 SoA + 固定阶段 + 定向事件（D-03），ECS 只在 `wb_app` 视图层。
- **事件驱动/跳日期作为运行时主循环（Worlds 路线）** — 最强论据：`03-worlds` 的无事件跳日期 + 局部 RNG + `PolityProminence` 向量让宏观 1000 年成为可能，且内存省。被否原因：`03` 没有持久历史（事件 10 秒淡出）、文化 Merge/Unmerge 不守恒、`PolityProminenceCluster.RunCensus` 赋值覆盖、无真正语言演化；其“1000 年/秒”未实测。按 D-05/INBOX theme-08，运行时不跳日期，用 40/120/400 tick 周期 + `ScheduledEvent` + 事件账本；跳日期只作离线/宏观对照。
- **不建红宝书/不评矩阵，靠逐案判断** — 最强论据：避免清单僵化、避免评分主观。被否原因：前作 `L-11/L-12` 与 43 项目反复出现同款失败，说明“逐案判断”会重复踩坑；矩阵与红宝书是“可引用的记忆”，评分仅用于排序且每季度可刷新。
- **只读 SUMMARY 即可，不必回源码** — 最强论据：省时，43 份 SUMMARY 已覆盖要点。被否原因：`17` 文档写 zlib 实际 Zstd、`35` 性能文档 256 实际 16384、`26` README 宣称雨影未实现；矩阵中“参数/公式/边界条件”必须回 `REPORT.md` 或源码；闭源项目只能写“公开声称/第三方观察”。因此只把 SUMMARY 当 L0 导航。

## Consequences

- **收益**：评审有 66 条可引用的负向清单，每条带锚点与门禁；43 项目按六桶与矩阵组织，新人可按 6 周计划从 0 到 M0；前作 18 条根因与 16 条有效做法全部有落点；失败项目与未解问题有复盘与重访触发；停止规则把“缩范围/换栈”从情绪决策变成有证据的流程；LLM/GPU/Mod 边界与既有裁决一致。
- **代价与已知上限**：矩阵的“学习价值/难度/精读指数”是人工判读，仅用于排序；43 个项目全部静态阅读、未运行，闭源项目（WorldBox 本体、w01/w02、w06）只有二手证据；红宝书 66 条仍有少量 `[报告]` 锚点未回源码；表格随材料增长会继续膨胀（`RB-` 编号需主进程统一）；Story Sifting、影响图、HPA*/JPS、LLM 规模化、GPU 权威 CA 等 20 条未解问题仍是 `[设计]`/`[待验证]`；本决定不替代 `DEMO_VALIDATION_PLAN.md` 的逐条用例，只做索引与门禁映射。
- **重访信号**：新增证据推翻某条 RB 条目或某个矩阵结论；43 项目中有关键报告更新（重新抓取/新 DEEP_DIVE）；门禁实测表明某条红宝书无对应可执行检查（需补测试或降级为提示）；外部 Mod/LLM/GPU 技术路线出现成熟方案；`Q-01…Q-20` 的任一问题有实验结果；主进程决定把红宝书收编进 15 章或改用其他编号。

## Verification

- 本决定的产物为 `synthesis/volumes/07-engineering-pitfalls-project-matrix.md`：§2 完整 43 行矩阵（表内 43 行数据 + 扩展表）、§3 学习路径与六周计划、§4 八类 66 条红宝书（10+10+9+9+6+7+9+6）、§4.9 `L-xx` 映射表、§4.10 `K-01…K-16` 表、§5 复盘、§6 `Q-01…Q-20`、§7 M0–M6 门禁、§8 开放冲突 7 条与参考来源索引。
- 与 `synthesis/CONFLICT_ADJUDICATION.md`（A-01…D-10、I-01）及 `synthesis/blueprint/PERF_BUDGET.md` / `evidence-ledger.md` / `DEMO_VALIDATION_PLAN.md` 对读；本册开放冲突不自行改写其他文档。
- 草稿笔记树校验：`AGENT_NOTE_ROOT=synthesis/volumes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` 与 `.../verify-agent-note-format.ts` 均返回 `ok`。
