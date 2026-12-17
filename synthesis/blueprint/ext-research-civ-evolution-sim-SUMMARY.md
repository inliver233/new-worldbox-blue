# 扩展来源调研：人类文明演进 / 文明兴衰模拟（SUMMARY）

> 对应主稿：`synthesis/blueprint/ext-research-civ-evolution-sim.md`（约 2.0 万中文字；2026-12-18）。资料：`web_refs/ext-civ/SOURCES.md` + `pages/` + `readmes/`；只读克隆：`repos/ext-civ/{thehumanbox,minerva,world-engine,sugarscape,worldbranch,clashvergence}`（共 6 个，均 ≤30 MB；未运行/构建）。供 08/16/22/23 与 I-05/I-07/I-08 参考；不改蓝图正文与 R0。

## 一句话结论

文明演进类开源项目分四条互补路线、**没有单一可照搬者**：**thehumanbox**（Rust/MIT）是完整可运行的文明沙盒工程样板（周期错峰 40+ 子系统、9 政体/19 法律、7 类 CasusBelli + 理由×胜方结局矩阵、15 类记忆衰减、环形展示编年史、基尼→请愿→起义、Q 表 + 部落共享 `Customs`、LOD + 256 tick 步幅、确定性 headless）；**world-engine**（Python/GPL-3）是学术校准的宏观历史引擎（合法性/asabiyyah/制度库存、精英过度生产、能力 DAG + 实践者阈值、Deffuant 文化 v2、Lanchester 战争、校准表带置信度）；**worldbranch**（Python/MIT）给“史实条件句/改道/分支 fork/因果链/精度档位/功高震主”；**Minerva**（Python/BSD-3）给王朝继承、权谋 Scheme、Proclivity 效用 AI 与 top-3 加权选择；**Clashvergence**（Python，**无许可，仅读思路**）给守恒账本不变量、进程隔离确定性评测与文明七阶段；**sugarscape**（Unlicense）给经典社会 ABM 规则清单（文化标签汉明距离、MRS 交易、借贷、继承、疾病）。Unciv/Freeciv 体量超限仅网页级对照。

## 核心发现与建议（CE-01…CE-36，P0 八条）

1. **周期错峰 + 区间折叠计数**（thehumanbox `beat.rs`）：与 08 `FREQ_TABLE` 同构；可作 catch-up/40 tick 折叠“不漏不重”的实现参照，并须登记“大步幅 ≠ 精确逐步”。
2. **战争理由评分 → 议案证据**（`wars.rs:160-193`）：每条 CasusBelli 从可查询状态算分，映射 08 I5“议案起因指向真实 EventId”。
3. **税收两段式**：税基先汇总再按 Q12 税率一次取整（禁逐人取整放大税率）、pending→Treasury、按法律开关支出，全走 custody/账本。
4. **守恒账本不变量**（Clashvergence `invariants.py`）：人口/粮食/商品/国库/领土/贸易配对按开闭快照整数对账，delta 带原因码，作 L1 之外的守恒门禁。
5. **展示型编年史缓冲 vs 权威账本**：每族 40 条/64 族的纯派生缓冲不入档不入 `world_hash`；22 权威账本边界不变。
6. **合法性/凝聚力/制度三库存 + 精英过度生产 + 基尼→请愿→起义**：作为 08 §5.5 稳定度目标函数与阈值出口（P1）。
7. **过程隔离确定性评测 + 中途续跑等价**（Clashvergence）：补 14/16 的确定性测试族。
8. **史实条件句/改道 + fork 因果链**（worldbranch）：用于 22 §7 Genesis、I-05 决策卡、I-06 分支对比与 I-07 世界包形态。

## 关键锚点

- thehumanbox：`crates/sim-core/src/sim/civ/civ_tick/mod.rs:59-297`（调度）、`civ/society/government.rs:5-235`、`civ/society/warfare/wars.rs:30-193,683-780`、`civ/society/economy_tick.rs:60-200,712-749`、`civ/society/unrest.rs:1-75`、`simulation/tribe_chronicle.rs:1-140`、`sim/beat.rs:26-45`。
- world-engine：`simulation/tick.py:34-90`、`models/polity.py:32-150`、`simulation/polity.py:1-45,78`、`capabilities.py:31-318`、`simulation/culture_v2.py:1-90`。
- worldbranch：`engine/rules.py:1-207,90`、`engine/history.py:41-80`、`engine/loyalty.py:1-90`、`services.py:153-250`；clashvergence：`evaluation/determinism.py:1-60`、`evaluation/invariants.py:35-120`、`reporting/chronicle.py:24-120`；minerva：`actions/base_types.py:34-420`、`actions/selection_strategies.py:13-80`。

## 开放问题与局限

- `Q-CE-01…12`：法律/政策位图是否首版、CasusBelli 子集、单标量稳定度 vs 三库存、基尼/精英计算频率成本、抽象终局 vs 逐场战斗、展示缓冲是否重建、叙事失真落层、史实条件句定位、文化模型三选、Clashvergence 无许可风险边界、可观赏兴衰周期、联机回合顺序。
- 局限：未运行任何克隆项目；所有性能/规模为文档或代码结构推断；`thehumanbox` 克隆后移除了 `.git` 与 docs 美术资源以满足 ≤30 MB（commit 已记录）；`clashvergence` 无 LICENSE 仅读思想、不得复制代码/常量/文本；不重复 `ext-research-worldsim-projects.md` 与生态/演化调研。

## 回填映射（2026-12-18，backfill-ext-civ-evolution）

- 已回填章节：08（§15 调研依据 + §15.1）、14（§12 调研依据 + §5.7 候选用例族）、12（§11）、13（§11）、22（§12）、16（§7）、23（§10）、26（§2.2 + §11）、27（§6 采纳台账 `文明演进（CE/Q-CE）` 行）、17（§2.3 `E-CE` 行）、06/07/15/21（各章调研依据行）；参考级/候选级，不改各章既有契约与 R0 冻结行。
- `CONTRACTS-R0.md` §8.1 新增 8 条 **R0 v0.4 候选增量**（`V04-CE-01…V04-CE-08`，标注「待主进程裁决」，不改版本号）。
- 状态：`workspace/state/ext_sources.json` `items` 已登记 `ext-research-civ-evolution-sim`（status=done）；日志 `synthesis/qa/backfill-ext-civ-evolution-log.md`。
