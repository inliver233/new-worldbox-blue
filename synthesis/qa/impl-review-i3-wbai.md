# I3 `wb_sim::ai` 实现审校报告（task `i3-wbai`，commit `49e7f87`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i3-wbai`，分支 `feat/i3-wbai`，commit `49e7f87`（`49e7f87d71168717819f2f4218511fe2fec64517`，父 `284505e` = `feat/i3-wbsim`；`git diff 284505e..49e7f87 --stat`：12 文件 / +9172 −1 —— `crates/wb_sim/src/ai/{mod,utility,rules,claim,life,step}.rs`、`crates/wb_sim/src/lib.rs`（+6 −1）、`crates/wb_sim/examples/ai_bench.rs`、`crates/wb_sim/results/ai_run{1,2,3}.txt`、`docs/I3_WBAI_REPORT.md`；未触碰 `Cargo.toml` / `Cargo.lock` / `crates/wb_sim/Cargo.toml` / 任何既有 `wb_sim` 模块文件 / 其他 crate）。
> 权威依据：`E:/新worldbox项目调查/参考项目/synthesis/blueprint/CONTRACTS-R0.md` **v0.3.1**（§2.1 STAGE-01..08、§2.2 `SYS-0030/0034/0063/0066/0073/0092/0093`、§2.3 分频/错峰、§2.4 `C-02/HASH-01` 唯一派生入口、§4.2 `C-04/STG-4U` 两列预算、§4.7/DEG-05）；草案蓝图 `05-生物与神话生物AI.md` §3.5/§5.1–5.5/§9.3、`06-人类个体与家庭.md` §4.4/§4.5/§5.3–5.4、`20-内容数据大全…几万条规则).md` §3.1–3.3/§4.3–4.4、`13-性能工程与基准.md` §2.1/§3.3/§5.2；`prototype/ai-bench/`（`【原型实测·开发机】`，仅量级参照，DR-06）；`game` 仓库 `feat/i2-wbdata`（`acef8b6`）的 `crates/wb_data/src/dsl/atoms.rs`（`wb_data::dsl::atoms` 目前只在未合并的 `feat/i2-wbdata` 上；`main` 的 `wb_data` 仍是 I0 占位）、`main` 的 `wb_core` v0.3（`crates/wb_core/src/{rng,sys,hash,math}.rs`）与 `crates/wb_sim/src/*`（`5988ad2` 修复后）、`synthesis/blueprint/TOOLCHAIN_DECISIONS.md` D-10、`docs/DEV_STANDARDS.md`、`docs/TESTING.md`。
> 审校方式：只读审查全部源码/测试/示例/报告与 diff；在 worktree 内独立运行 `cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`，并以 `--config 'profile.release.package.wb_sim.overflow-checks=true'` 追加跑了一次 `ai_bench`（模拟 `main` 的 D-10 release profile）；未修改 game 仓库任何文件、未做 git 写操作（复核后 `git status --short` 为空）；未访问 `repos/`。
> 环境：`rustc 1.100.1`；`CARGO_TARGET_DIR=E:\rust\target-review-wbai`（另用 `E:\rust\target-review-wbai-oc` 跑 overflow-checks 对照；未写 C 盘仓库文件）。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass）。** 实现范围克制、结构清晰、确定性意识强：`ai` 子模块五件套（效用 / 规则索引 / JobClaim / 宏观 LifeEvent / Schedule 集成）均为纯整数、纯 `std`、零外部依赖、`#![forbid(unsafe_code)]`，无 `HashMap` 迭代序、无浮点、无墙钟、库代码无 `unwrap`；与 05/06/20/13 与 R0 v0.3.1 的**结构**大体同构，未实现的项基本都在 `docs/I3_WBAI_REPORT.md` §7 的 13 条 open 中如实列出；`fmt`/`clippy -D warnings`/`test --workspace` 全绿（`wb_sim` 118 = 既有 65 + 新增 53），基准数字经复跑可复现。**无 P0。** 需处理 **2 条 P1**：

1. **P1-1（合并目标 profile 变了，基准结论失效 / 违反 D-10）**：分支基准在**未启用** `overflow-checks` 的 release profile（`284505e` 的 `Cargo.toml`）下测得；`main` 已按 D-10 对 `wb_sim`/`wb_core` 等核心 crate 设 `[profile.release.package.wb_sim] overflow-checks = true`（`main:Cargo.toml:67-68`，注释明写「基准数字须在启用 overflow-checks 后复测」）。审校用 `--config` 覆盖单次复跑显示全部指标约 **1.8–2.2×** 变慢：效用 N=2000 think=1 98.4→**212.3 µs**（4u 峰值 70.8%、已超常规 0.20 ms），规则 128×2000 159.45→**239.05 µs**（峰值 79.7%），JobClaim 默认 167.5→**263.55 µs**（87.9%），LifeEvent E=100/500 8.1/39.4→**17.4/90.4 µs**，集成步进 think=1 170.6→**314.2 µs（104.7% 峰值，超 4u）**、think=5 65.3→**135.1 µs**（峰值 45.0%）。报告 §3.6「预算内」「56.9%」等结论在合并后不成立，必须在合并后的 profile 下重跑 `ai_bench`、更新 `results/ai_run*.txt` 与报告（并复核 4u/DEG-05 结论）。
2. **P1-2（本地随机派生与 `wb_core::rng::derive_seed` 不同式，且报告/注释称「逐式一致」不实）**：`ai::splitmix64`（`mod.rs:117-122`，含 `+0x9E37…` GAMMA 增量）与 `ai::derive_seed`（`mod.rs:131-136`）照搬 `prototype/ai-bench/src/rng.rs`；而权威唯一入口 `wb_core::rng::derive_seed`（`main:crates/wb_core/src/rng.rs:249-288`）内部 `splitmix64 = mix64`（**无** GAMMA），固定测试向量 `derive_seed(WorldSeed(135), PLANNING, 7, Tick(400), 0) == 0x801db9a0719b851d`；本模块同参数算出 **`0xde175dd0404f3b3b`**（审校独立复算）。`main` 上 wb_core v0.3 已就绪，合并后 `wb_sim` 内将同时存在两套同名不同式的 `splitmix64`（`freq::splitmix64`=mix64 vs `ai::splitmix64`=带 GAMMA）与两个 `derive_seed` 口径，违反 R0 §2.4「唯一派生入口」；未来按报告 open #1 切换会使 AI 的全部随机派生值（规则掷骰、`think_phase`、`expand` 起点、MacroLife 抽样、`AiState::new` 个体生成）改变，必须重录金样。报告 §7 #1 虽已列为待切换并提到「需补金样向量测试」，但 `docs/I3_WBAI_REPORT.md:235` 与 `ai/mod.rs:126` 的「与 R0 §2.4 伪代码逐式一致」表述错误；且 `ai/mod.rs:126-136` 的 `ai::splitmix64` 并非 `wb_core` 的 SplitMix64。建议合并前二选一：① 立即改调 `wb_core::rng::{derive_seed, stream}`（并按 wb_core 口径重录常量/测试）；② 明确裁定「本批保留 prototype 口径」，把报告/注释改为「与 prototype 同式、与 wb_core v0.3 不同式；切换将改值」并建切换任务。
   
另 18 条 P2（文档/测试/边界/报告事实误差），均不阻塞合并，详见 §6。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 与 05/06/20/13/R0 一致性 | 7.8 | 效用/曲线/平局/规则索引/JobClaim/宏观 LifeEvent 的结构与数值口径基本对齐；偏差（原子/效果子集、无 exposure/abandon、think_phase 公式、尺度不统一）部分未显式列出；P1-2。 |
| 2. 确定性 | 7.8 | 全整数、无 HashMap/浮点/墙钟、全序平局、双实例 10,000 tick 哈希一致；本地派生口径与 wb_core 不一致（P1-2）。 |
| 3. 基准复核与对照 | 6.8 | 数字可复现、差异机制说明基本成立、4096 超 4u 如实标注；但合并 profile 下结论翻转（P1-1），JobClaim/网格对照未归因，`claims/tick` 分母含 warmup 偏高。 |
| 4. 测试/规范/报告诚实性 | 8.4 | 53 测质量高（手算 oracle、暴力对拍、双实例、边界）；open 清单覆盖全部要求项；存在 4 处事实误差与少量装饰断言。 |
| 5. 可合并性 | 9.0 | 仅 `lib.rs` 1 处注释冲突；Cargo.lock/Cargo.toml/其他 wb_sim 模块零冲突；合并后需重跑门禁+基准。 |
| **总评** | **8.1 / 10** | 可合并；合并时/合并后需处理 P1-1（重跑基准改结论）与 P1-2（派生口径裁定）。 |

复核结果（本地实跑，只读）：
- `cargo fmt --check` → **exit 0**。
- `cargo clippy --workspace --all-targets -- -D warnings` → **exit 0**（0 warning；`missing_docs = "warn"` 亦通过）。
- `cargo test --workspace` → **exit 0**；`wb_sim` **118 passed, 0 failed**（新增 53：mod 3 + utility 12 + rules 12 + claim 9 + life 11 + step 6），`wb_core` 87 passed，doctest 4 passed，其余 crate 0。
- 重跑 `cargo build --release -p wb_sim --example ai_bench`（未加 overflow-checks）：N=2000 think=1 **98.40 µs**（报告 98.4）；think=5 20.40（20.6）；think=10 10.20（10.15）；规则 128/2000/4096 = **162.05 / 1500.15 / 2821.30 µs**（报告 159.45 / 1429.85 / 2709.55，共享机噪声）；网格 108.1 ns/req、默认 JobClaim **166.95 µs**（167.5）；Life E=100/500/2000 = **8.00 / 39.30 / 157.25 µs**（8.10 / 39.40 / 156.05）；集成 think=1 **171.30 µs**（170.60）、think=5 69.15（65.30，噪声）。**报告数字与 `results/ai_run{1,2,3}.txt` 一致，3 次中位计算逐项复核无误。**
- 追加 `--config 'profile.release.package.wb_sim.overflow-checks=true'`（模拟 main profile，单次运行、共享机）：见 §3.4（P1-1）。

---

## 1. 检查项 1 — 与 05/06/20/13 章及 R0 v0.3.1 一致性 — **PARTIAL（P1-2、P2 若干）**

### 1.1 需求向量 / 响应曲线 / 效用打分 / 平局规则（基本 PASS，2 条 P2）
- **需求向量**：`Needs` 6 项 `0..=1000` 整数（`E:/新worldbox项目调查/game-worktrees/i3-wbai/crates/wb_sim/src/ai/utility.rs:108-176`，`NeedKind::{Hunger,Energy,Health,Social,Safety,Warmth}`），构造/写入钳制 1000、`raise`/`relieve` 饱和。05 §5.1 为 4 项（`hunger/energy/health/social`，Q12 `0..=4096`）+ `safety` 派生不存；实现采用 06/原型 6 项 0..=1000，与 `prototype/ai-bench/src/agent.rs` 一致，已在报告 §2.1 注明来源。**P2**：`GroupAgent.needs_avg`（`life.rs:190`）为 Q12 `0..=4096` 而个体 `Needs` 为 `0..=1000`，同一 crate 两种需求尺度，靠 `need_to_q12`（`mod.rs:84-87`）换算；接入 06 热列（Q12）时需统一尺度或钉死换算单点。
- **响应曲线**：`ResponseCurve` 33 节点（步长 128，Q12 `0..=4096`）、3 形状 `Linear/Square/InvSquare` 编译期生成（`utility.rs:199-256`），与 05 §5.1「饱和曲线 LUT 33 项（步长 128）」一致；`eval` 先 `need→Q12`（`(n·4096+500)/1000`）再分段线性插值（+64 半舍入），端点 0/4096、单调、越界钳制（测试 `utility.rs:877-918`）。✓
- **效用打分**：`UtilityScorer::score_core`（`utility.rs:604-634`）与 05 §5.1 同构：`q12_mul(base,diligence)+bias+Σ((w_i·sat_i)·benefit_i)·w_eff − time_cost − (冷却? >>1) + (a==current ? 614)`；`commit_bias=614 ≈ 0.15` ✓；`DEFAULT_WEIGHTS`（`utility.rs:404-435`）数值取自 ai-bench 合成常量（`kind/base/time/benefit/cooldown` 与原型一致；**微小偏差**：`cooldown_on_switch_ticks` 原型是「决策次数」`[4,2,3,0,2,2,2,0]`，实现是 tick `[40,20,30,0,20,20,20,0]`（×10 缩比），已在代码注释说明）。
  - **P2（公式偏差未显式列）**：05 §5.1 的 `− w_expo·exposure(a) − w_abandon·abandon(current,a)` 两项与 `cred(a)` 的「目标信念置信度」语义未实现（`cred_q12` 为上下文常量、`exposure/abandon` 权重视为 0）；报告 §2.1 公式未提及省略，open 清单也未列。
  - **P2（冷却/承诺顺序与报告/测试式不符）**：实现先对 `base+bias+acc−time` 做冷却折半 `>>1`，再加 `commit_bias`（`utility.rs:626-632`，与原型 `score_candidate` 一致）；但报告 §2.1（`docs/I3_WBAI_REPORT.md:44`）与测试 `utility.rs:1084-1093` 写的是「`sum(need_terms)+base+bias+commit_bias+time_cost`（冷却时 `>>1`）= score」。当 `cooldown_mask` 命中当前动作时二者不等：`((sub)>>1)+614 ≠ (sub+614)>>1`。该测试用 `UtilityContext::neutral()`（无冷却、无 current），未覆盖该组合。建议统一为「折半后加 commit_bias」并补 `cooldown+current` 用例。
- **平局规则**：`choose_with_sat`（`utility.rs:713-755`）在 `s > bs || (s == bs && cand < bc)` 时替换，平局取候选 id 小者，与切片顺序无关（测试 `utility.rs:966-992`、`1211-1242`）；对应 05 §5.4 的 `kind_rank` 全序（单主体、无目标维度）。**P2（边角）**：`choose_from` 文档允许「重复候选 id」，若输入含重复 id，`runner_up_score` 会被写成与 `score` 相等（`utility.rs:740-744` 的 else 分支）；建议去重或文档禁止重复。
- **解释向量**：`explain`（`utility.rs:758-799`）输出 `need_terms[6]/base/bias/time_cost/commit_bias/cooldown_applied/reason`，主导需求取最大正 `need_term`（并列取小 id），全 0 → `Base`；满足 I-02 B0「分数与 reason 一同输出」。✓

### 1.2 `think_rate` 错峰（基本 PASS，1 条 P2）
- `think_phase`/`think_due`/`build_think_groups`（`utility.rs:816-844`）：`period ∈ {1,5,10}`，累计速率不变（任意连续 `period` tick 恰 1 次；测试 `utility.rs:1145-1166`）；相位分组完备互斥、组内下标升序、与 `think_due` 等价（测试 `1169-1208`）；个体相位分布均匀（±8% 容差，`1111-1142`）。✓
- **P2（派生公式偏离 R0 §2.3 Hash 错峰 / `due()`）**：`think_phase = derive_seed(seed, sys::PLANNING.raw(), stable_id, 0, SALT_THINK_PHASE) % period`（`utility.rs:816-822`），并非 `freq::hash_phase(seed, salt, stable_id, period)`（`main:crates/wb_sim/src/freq.rs:808-816`，R0 §2.3 `Hash` 公式；同 crate `rules::periodic_due` 用的却是它，`rules.rs:2245-2254`）。05 §3.5 要求「周期与相位全部来自 `FREQ_TABLE`/`due()`」，R0 §2.2 `PLANNING` 为 1–4 按 LOD / Hash。实现沿用原型 `derive_seed(...) % period`（prototype `agent.rs:301`），在同 seed/id/period 下与 `hash_phase(...) % period` 给出不同相位（例：seed=0x5EED、id=1、period=10：实现=0，`hash_phase(0x5EED, 0x504C414E,1,10)=2`）。当前因 `DEFAULT_FREQ_SPECS` 中 `PLANNING` 仅 variant 0（period 1 / None）而不与调度器冲突，但 LOD 变体落地时应改走 `due()`/`phase_of_spec`；报告称「R0 §2.3 Hash 错峰」不准确。

### 1.3 `RuleDef` 与闭合枚举原子（≥16 达成；与 `wb_data::dsl::atoms`/20 章的偏差**未全部显式列出**）— **PARTIAL（P2）**
- `RuleDef` 字段 `{id, on, when, then, priority, weight, cooldown, tags, source}`（`rules.rs:916-935`）**逐字对齐** 20 §3.1（含 `#[serde(deny_unknown_fields)]` 的字段集；`priority` 校验 `[-1000,1000]`、`weight ≤4096`、`cooldown` u16、`then` 非空、`ApplyEffect` 概率 ≤4096、`Tick(every) ∈ 1..=10000`，`rules.rs:938-965`；`validate_cond` 拒绝 `Not(Not)`/空 `All/Any`/越界/尾随，`rules.rs:391-433`）。✓
- `CondAtom` **16 变体**（`rules.rs:266-299`）：`True / Hunger / Energy / HealthPct / Age / Dist / PackSize / HasTag / Tag / HasEffect / HasFlag / HasTrait / InWater / Night / Chance / EventArg`；`Cmp` 5 变体（`rules.rs:214-225`）；组合子 `All/Any/Not` 前缀编码定长 16 节点（`rules.rs:303-385`）。数量 ≥16 达成，测试钉住 16 变体（`rules.rs:2520-2538`）、16 原子真值表与单位口径（`rules.rs:2616-2674`）。
- **偏差表（审校对照 `feat/i2-wbdata:crates/wb_data/src/dsl/atoms.rs` 与 20 章 §3.2/§3.1）**——报告 §2.2/§7 #3 只列了「目标角色版 `HasTag(role,tag)`/`TagOf(Other,…)`/`Dist(Other,…)`/`Exists`/`First`/`Count`/`ForEach`」，**其余未列全**：

| 项 | 实现（16 原子 / 7 效果 / 5 触发器） | `wb_data::dsl::atoms`（47 原子 + 5 组合子 / ~48 效果 / 9 触发器） | 性质 |
|---|---|---|---|
| `Trigger` | `Event / Tick / Contact / Death / StateEnter`（`rules.rs:729-740`） | 另缺 `Enter / Leave / Timer / Zone` | 缺 4 类（20 EBNF/`wb_data::Trigger` 有）；报告未列 |
| `Source` | `Handwritten / Derived(&str)`（`rules.rs:907-912`） | 另缺 `Template`、`Derived{from}`（结构）、`Variant{def}` | 缺 `Variant`/`Template`；报告未列 |
| `Effect` | 7：`PushIntent(Intent,ttl)/ApplyEffect/SetFlag/ClearFlag/Emit/Log/NoOp`（`rules.rs:888-903`） | 另有 `Damage/Heal/Kill/RemoveEffect/AddTrait/SetIntent/MoveTo/Flee/Spawn/Transform/Spread/…/Chain/Choose/Chance/If/ForEach/Once/WithCooldown/PickNeighbor` | 缺 ~40 效果；`PushIntent` 缺 `Role` 参数（20/`wb_data` 为 `(intent, role, ttl)`）；报告 §2.2 只能说「闭环子集」，未逐项列 |
| `CondAtom` 缺失 | — | `False, TagOf, HungerOf, Altitude, Depth, InBiome/Biome, Layer, CanSense/CanReach/CanContact/CanSenseZone/CanSenseTarget/LineOfSight/SameSpecies, HasEffectOf, Immune, Resist/ResistOf, DamageType, Time, Season, Weather, Exists, First, Count, OnFire, Day, Wounded, Armed, Domesticated, TamedBy, IsSapient, IsMythic`（~33 个） | 仅 `Exists/First/Count` 列入报告 TODO；其余未列 |
| 表示/语义差异 | `HasTag(u16 mask)`、`Tag(u16)`、`HasEffect(u16)`、`HasTrait(u16)`、`HasFlag(u16)`、`Chance(Cmp)`、`EventArg(u16,u16)`、`Age` 年（`age_ticks/400`）、`Dist` 整数格（主体）、`PackSize` 整数 | `HasTag(Role,String)`、`Tag(String)`、`HasEffect(String)`、`Trait(String)`、**无 `HasFlag`**（20 EBNF 有，`wb_data` 无）、`Chance(Q12)`、`EventArg(String)`、`Age` Q12 0..=1、`Dist(Role,Cmp)` Q12、`PackSize(Cmp)` Q12 | 单位为原型/最小模型口径；`HasFlag` 与 `wb_data` 双向缺口；报告仅在 §2.2 写了单位口径，未逐项列 |
| `tags` | `&'static [u16]`（`rule_tags::*` 0..=15，`rules.rs:177-210`） | `Vec<RuleTagId>`（字符串 id） | 已列 TODO（§7 #3） |
| 规则条数/周期占比 | `RULES` 44 条：9 条 `Tick`（`Tick(2)×1, (4)×4, (8)×2, (10)×2`）= **20.5%**，覆盖 15/16 事件（缺 `StateEnter`） | 20 §3.3：「`Tick` 类占比建议 ≤10%」；建议 ≥2 且错峰 | 44 条中 9 条周期超建议值，报告未标注（样例表非编译展开终稿，P2） |
| `validate_rule` 未校验项 | — | 20 §3.1：「`weight=0` 仅事件规则允许」；`True`/`False` 仅模板；`Derived.from` 指向 `Template` | 未校验（P2） |

- `RULES` 实际统计：44 条，**40 条含 `PushIntent`、4 条纯效果**（`r_disease_plague_spread / r_myth_terror_roar / r_myth_boss_summon / r_mimic_disguise_hold`）；报告 `docs/I3_WBAI_REPORT.md:55` 写「41 条产出 `PushIntent`，3 条为纯效果规则」——**事实误差**（P2）。`ai/mod.rs:12`、`rules.rs:15,968,987,989` 仍写「40 条样例规则」——陈旧注释（P2）。

### 1.4 事件×tag 倒排位集 + 周期分桶（PASS）
- `RuleIndex::build`（`rules.rs:1882-1947`）：`event_any[16×words]` + `postings[16×16×words]`（u64 位集，`words=ceil(n/64) ≤64`，4096 条 = 139,264 B）；`collect_required_tags`（`rules.rs:2321-2355`）仅从根 `Tag`/`HasTag` 或 `All` 顶层直接子节点提升标签约束，`Any/Not` 保守进 `event_any`（绝不漏规则）；多 tag 规则同时进各 tag posting → 查询 OR 为**超集**，`when` 全量复检（`rules.rs:2001-2050, 2052-2118`）。与 20 §4.3/§4.4 的 `(event × subject_tag)` 复合倒排 + 「位集约束提升到顶层正合取」一致。✓
- 周期桶 `PeriodicBucket{period, any_tag[words], by_tag[16×words]}`（`rules.rs:1715-1742, 1895-1938`），按 `period` 升序；查询期实体相位门控 `periodic_due(seed, stable_id, period, tick) = tick % period == freq::hash_phase(seed, SALT_PERIODIC=0x5045_5249, stable_id, period)`（`rules.rs:2245-2254`，与 R0 §2.3 Hash 公式/mix64 一致）。对应 20 §4.4 第 3 条 `(period, phase, subject_tag)` 二次分桶的等价实现（period×tag 固化、phase 以实体 hash 逐查询计算；报告 §2.2 已说明）。✓
- 求值顺序与裁决：候选按规则下标升序枚举；命中后 `weight==0` 禁用、`weight==4096` 直通、否则 `rule_roll_q12(roll_base, rid) < weight`（`rules.rs:2098-2102, 1861-1864`）；`best` 按 `(priority DESC, rule_id ASC)`（`rid < best_rid`，`rules.rs:2103-2113`）；`roll_base = derive_seed(seed, PLANNING, actor.stable_id, tick, SALT_RULE_ROLL)`（`rules.rs:2068-2074`），与枚举顺序无关。**P2 说明**：平局用表内下标 `rid` 作 `rule_id`（报告定义「表内下标 = 规则稳定 id」），若将来 RON 编译产物排序变化，平局结果会变；20 §3.3 写的是语义 `rule_id` 字典序，接入 `wb_data` 编译产物时应改为语义 id 排序或钉住表序。✓（设计选择，非 bug）
- 对拍验证：索引 vs 暴力扫描（`rules.rs:2147-2196`，独立全表扫描 + 相同触发/相位/权重规则）在 600 随机主体 × 16 事件（内置表 + 生成 256 条）与全标签主体覆盖 16 事件上 `hits`/`best` 全等、`candidates/evaluated` 漏斗约束成立（测试 `rules.rs:2677-2728`）；周期桶 64 tick 到期 8 次且与暴力一致（`2811-2854`）；权重门 ≈25% 统计（`2883-2904`）。✓
- `select_job`（`rules.rs:2202-2230`）：只在含首个 `PushIntent` 的命中规则中取最优，写 `(rule, subject)` 冷却（`cooldown>0` 时 `until = tick + cooldown`，半开区间 `until > tick` 为冷却中），无命中 `None` 不改冷却（fail-closed；测试 `3034-3072`）。**P2**：`then` 中其余效果（`ApplyEffect/SetFlag/ClearFlag/Emit/Log`）未入任何队列即被丢弃（报告 §7 #4 已列为开放项，但注意连 `EffectQueue` 结构都尚未创建，规则如 `r_prey_flee` 的 `ApplyEffect(PANICKED)` 在集成路径上实际丢失）。
- `RuleCooldowns`（`rules.rs:1762-1855`）：每主体 8 槽环形表（无 HashMap），同规则覆盖、否则覆盖 `until` 最小槽。**P2**：>8 条同时冷却时静默驱逐仍有效的冷却（测试 `3092-3098` 明确验证「写 12 留 8」），报告只在 open #5 提「无 target 维度」，未标注容量驱逐近似与风险；建议按内容评估容量或计 eviction 计数。
- 索引构建校验：`RuleIndexError::{TooManyRules, InvalidRule}`（`rules.rs:1679-1709`），`build` 拒绝 >4096 条与非法规则（测试 `3117-3158`）；`from_builtin` 唯一 `expect`（`rules.rs:1954-1957`，带 invariant 注释，被 `2492-2550` 钉住）。

### 1.5 JobClaim / Reservation（基本 PASS，4 条 P2）
- `JobBoard`（`claim.rs:251-881`）：稀疏 `Slot{pos, kind, state, holder, release_tick, respawn_tick, version}`；16×16 网格桶（64 格/桶、1024² 世界）、Chebyshev 环 `0..=MAX_RING(12)` + Manhattan 精确 + 平局槽 id 小者，环搜索未得且仍有空位时退回全表直扫（`claim.rs:417-453`）；提前退出条件 `bd ≤ r·64` 经推导正确（环 r+1 的点 Chebyshev ≥ r·64+1）。与 `find_slot_direct` 逐项一致（测试 `claim.rs:918-952`：512 槽 × 2000 随机位置 0 不一致，含等距平局）。✓
- `claim(actor, job, pos, tick)`（`claim.rs:514-551`）：任务书签名 + 逻辑 tick；`Busy::{NoFreeSlot, AlreadyHolding, SlotConflict, UnknownActor}`（`claim.rs:184-199`）；`claim_with(&ClaimRequest, tick)` 带显式评分/首选槽（`554-594`）；`plan_request`（`475-508`）不修改槽位，已持有/无空闲 → `None`；`claim_score = priority_class·1_000_000 + natural·1000 + min(wait,600)·10 − dist·8`（`claim.rs:242-247`）与 R-SA §3.4/ai-bench 同式；工作时长 `12 + (actor+slot)%28`。✓
- `adjudicate`（`claim.rs:645-717`）：`sort_unstable_by(|a,b| b.score.cmp(&a.score).then_with(|| a.actor.cmp(&b.actor)))` → 全序 `(score DESC, stable_id ASC)`；首选槽可用直接分配（先匹配后移除），否则 `contended += 1` 并回退 `find_slot(pos)`（`fallbacks += 1`）或 `failed += 1`；已持有 actor `skipped += 1`；空请求/已持有跳过；`check_invariants` 全过（测试 `claim.rs:1089-1202`、`1252-1307`）。**与 R0 v0.3 `SYS-0034` 的差距**（报告 open #6 已列）：无 07 的 8 因子 `assign_score`、≤20 匈牙利匹配、16 tick 聚落工单周期、多候选回退上限、`pre_reqs`、`(owner, job_id)` 释放与 TTL 回收；`adjudicate` 为贪心 top-1 回退，不是有界匹配。`actor` 为 `u32` 而非 `u64 stable_id`（N<2^32 无碍）。
- 释放/重生：`release(actor, tick)` / `force_release(slot, tick)` / `release_due(tick)`（`claim.rs:722-802`）；资源节点 → `Depleted`（`respawn_tick = tick + 20 + slot%20`），工位 → `Available`；`release_due` 每 tick 全表扫（512 槽量级）。**P2**：`release_slot_inner` 返回的 `Claim` 回执 `job: JobKind::Idle`、`claimed_tick: release_tick - 1`、`dist:0/score:0` 为捏造占位（`claim.rs:766-776`），未保留原 claim 的 job/score/claimed_tick；调用方若依赖回执会误读。**P2**：文档 `claim.rs:14` 称环搜索退回全表直扫「计入 `fallbacks`」，但三个调用点都忽略 `find_slot` 的 `used_fallback` 返回值（`claim.rs:530, 587, 693` 的 `_fallback`/`_fb`），`stats.fallbacks` 只统计 `adjudicate` 首选冲突回退。**P2**：`JobBoard::new`/`from_positions` 未校验 `n_slots ≤ NO_SLOT-1(65534)`（`i as u16` 截断）；`JobBoard::new` 固定 `DEFAULT_ACTOR_CAPACITY=4096`（`claim.rs:59,294`），`AiState::new` 若 `n_actors>4096` 超出的 actor 在 `plan_request` 静默 `None`（无告警）。**P2**：`waiting_since` 在每次 claim 时写为 `tick`（`claim.rs:625`），`wait = tick − waiting_since` 语义是「距上次领取时长」而非「自成为空闲起等待」；报告已写明公式但未说明该近似。

### 1.6 宏观 LifeEvent（PASS，3 条 P2）
- `GroupAgent`（`life.rs:178-197`）：`{id, settlement, count, member_lo, composition[4](幼/青/壮/老 ‰), needs_avg[4](Q12)}` 逐项对齐 06 §4.4 原型字段；扩展 `culture/faith/pos` 并在报告/注释标 `TODO(merge)`。owner=06：`TODO(merge)` 注明 08/21/12 统一。✓
- `expand(seed, group_id, tick)`（自由函数 `life.rs:257-263` + `GroupAgent::expand_with_cap` `205-231`）：按 `derive_seed(seed, LIFE_EVENT, group_id, tick, SALT_EXPAND)` 对 `[member_lo, member_lo+count)` 做循环平移，返回 `min(count, EXPAND_CAP=4096)` 个互异 `PersonId`，超 cap 返回 `deferred`；`expand_band` 用二项近似抽该年龄带人数（`235-251`）；`binomial_approx`（`274-303`，n≤64 精确伯努利、大 n Irwin–Hall 正态近似）与 `poisson_approx`（`334-352`，乘积法 + `exp_neg_q32` Q32 5 项泰勒 + 1024 次平方，λ≤16 钳制）均整数/带 cap/确定性。测试 `life.rs:882-953, 954-1030, 1031-1069` 覆盖均值/cap/边界/确定性。✓
- **20,000 统计群体**：`MACRO_GROUPS = 20_000`（`life.rs:44`），`MacroLife::new(n, seed)`（`586-628`）参数化，基准用 20,000；功能测试用 2000/50/8 组（无 20,000 功能测试，仅 bench）。**P2**：无常量默认构造（`AiState::new` 传 `MacroLife::new(0, seed)`，`step.rs:319`，为空占位），也未断言默认档 n；报告已列 open #10「不驱动 LIFE_EVENT」。
- **P0 12 类 `LifeEventKind` 占位**：`Birth/Death/Marry/HaveChild/Migrate/MoveOut/Inherit/StartJob/QuitJob/Promote/ConvertFaith/Feud`（`life.rs:76-101`），带 `name/importance/cadence_ticks`（`127-170`）；效果：Birth/HaveChild 人口 +1、Death −1、Migrate/MoveOut 组间转移（总人口守恒），其余只计 `counts[k]`。与 06 §5.4 的 24 个 `LifeEventDef` 清单（court/marry/divorce/have_child/apprentice/…/befriend/…）不同（06 清单不含 Birth/Death，含 befriend/apprentice 等），报告 §2.4/§7 #8 已注 `TODO(merge): 06 章 O-06-13 … 待裁决`。✓（占位符合任务书要求，偏差已披露）
- `LifeEventSampler::weights`（`life.rs:369-397`）整数派生（基础权重 ×16 + 饥饿/健康/幼年/文化信仰修饰；满员 Birth/HaveChild=0；`count≤1` Death/Migrate/MoveOut=0）；`sample`（`407-421`）整数前缀和 + `AiRng::below`；`Fenwick`（`447-526`）`lower_bound` 与暴力对拍。**P2**：`sample` 对任意 `[u32;12]` 用 `rng.below(total) as u32`（`life.rs:412`），若外部传入巨大权重致 `total > u32::MAX` 会截断（内部派生权重不触发）。
- `MacroLife::step`（`698-796`）：每事件一次 `rng.below(fenwick.total())` → `lower_bound` 定组 → 同一抽样值在组内 12 类整数前缀上定类型（一次抽样同时决定组+类）；状态变化按权重差 `fenwick.add` 更新；`sampled == applied + capped`（`st.capped` 含满员/下限/目标满）；守恒 `population == pop0 + births − deaths`；测试 `1193-1247`（500 tick 双实例一致 + 12 类均发生 + 守恒）、`1250-1273`（cap 可见）、`1276-1385`（独立线性前缀 oracle 逐步对拍）。✓ **P2**：迁移分支 `rng.below(31)`（`life.rs:749`）使随机消耗与分支相关（R0 §2.4 硬规则 ③ 针对无状态派生「先判条件后取随机」；此处为顺序流，同状态确定性可复现，但切换事件类型会改变后续所有抽样；报告 §6 未提）。
- `state_hash`（`799-828`）覆盖 `pop0/ticks/totals/fenwick.total()/每组 count/composition/needs_avg/culture/faith/pos`。**P2**：未覆盖 `seed` 与逐组 `id/settlement/member_lo`（不可变），可比性 OK。

### 1.7 `4u` 预算（14,000 固定工作量）对照 — **PARTIAL（P1-1、P2）**
- 常量（`step.rs:54-66`）：`AI_WORK_UNITS_PER_TICK=14_000`（D-05-05/05 §9.3【推算】）、`AI_UTILITY_ACTION_UNITS=4`、`AI_RULE_QUERY_UNITS=8`、`AI_JOB_REQUEST_UNITS=2`、`JOB_CLAIM_PERIOD=4`；`planning_phase_step`（`step.rs:444-475`）每 tick `budget.begin_tick()`，只经 `Scheduler::for_each_due` 处理 `Phase::Planning` 下 `sys::PLANNING(0x0030)` 与 `sys::JOB_CLAIM(0x0034)`，**未改**调度器签名/语义；规范序 PLANNING 先于 JOB_CLAIM（同 tick 产请求同 tick 裁决）。✓
- 预算耗尽：`try_consume(12)` 失败 → `budget.defer(remaining×12)` + `deferred_evals/deferred_units/report.deferred` 可见；`think_period==1` 游标跨 tick 续跑（`step.rs:483-503, 571-573`）；`think_period>1` 不跨相位追赶（下 tick 从新桶头开始，欠账计入 `deferred_evals`；报告/注释已列 open #10）。测试 `step.rs:674-735` 验证 60 单元预算切分不丢个体（12 tick 覆盖 50 人）、`738-767` 相位桶、`770-795` N=2000 think=1 10,000 tick 双实例检查点哈希一致（含 claims/争用/顺延）。✓
- 报告 §3.6 对照 4u 常规 0.20 ms / 峰值 0.30 ms 的百分比计算复核无误（98.4/300=32.8%，159.45/300=53.1%，167.5/300=55.8%，170.6/300=56.9%）；三项叠加 425 µs=142% 如实标注。**P2**：512² 的 0.15 ms 档未做固定工作量缩放（`AI_WORK_UNITS_PER_TICK` 单档常量按 0.30 ms 推算），报告只在文件头提及 0.15。**P1-1**：合并 main 的 `overflow-checks=true` profile 后百分比翻转（集成 think=1 314 µs = 104.7% 峰值，超 4u）。

---

## 2. 检查项 2 — 确定性 — **PASS（P1-2 口径问题；无 P0/P1 功能缺陷）**

- **本地占位 / wb_core v0.3**：按要求本地占位可接受（`ai/mod.rs:111-191`：`splitmix64`/`derive_seed`/`AiRng`；`AiRng::below` 128 位乘移位无取模偏差；`roll_q12` 取高 12 位）。**但见 P1-2**：本地 `derive_seed` 与 `wb_core::rng::derive_seed` 不同式，报告「逐式一致」不实；且 `ai::splitmix64` 与 `freq::splitmix64` 同名不同式（`mod.rs:113-114` 有注，但风险高）。
- **双实例 10,000 tick 哈希一致**：`step.rs:770-795`（N=2000、think=1、512 槽、14,000 单元；2000/5000/8000/10000 检查点 `state_hash` 逐字节相等，含 claims/争用/顺延）；`claim.rs:1252-1307`（300 tick `state_hash`+统计）；`life.rs:1193-1247`（500 tick 双实例 hash）；`rules.rs:2677-2728` 索引 vs 暴力对拍；`utility.rs:988-991` 平局稳定。`AiState::state_hash`（`step.rs:355-399`）覆盖 seed/游标/统计/个体可变列/规则冷却/Job 板/pending/索引条数。✓
- **无浮点累加 / 无 HashMap 顺序**：扫描非测试代码：`f32/f64/HashMap/HashSet/unsafe` 仅出现在文档注释；`std::time::Instant` 仅在 `examples/ai_bench.rs`；`BTreeSet` 仅测试用（`rules.rs:2494`）；排序均为显式全序（`adjudicate` `(score, actor)`、规则 `(priority, rid)`、效用候选 id）。✓
- 状态哈希覆盖缺口（P2 minor）：`AiState::state_hash` 未包含 `macro_life.state_hash()`（当前 `AiState.macro_life` 为空占位，不影响）；`RuleIndex` 只写 `len`（规则表不可变）。

---

## 3. 检查项 3 — 基准复核 — **PARTIAL（P1-1；其余 PASS/P2）**

### 3.1 报告数字复核（与 `results/ai_run{1,2,3}.txt` 一致；3 次中位计算逐项复算无误）
| 项 | 报告（3 次中位） | 审校复跑（单次，未 overflow-checks） | 结论 |
|---|---:|---:|---|
| 效用 N=2000 think=1/5/10 | 98.4 / 20.6 / 10.15 µs | 98.40 / 20.40 / 10.20 µs | 复现 ✓ |
| 效用 N=500 think=1/5/10 | 22.2 / 4.5 / 2.2 µs | 22.00 / 4.50 / 2.20 µs | 复现 ✓ |
| 规则 128/2000/4096 × 2000 q/tick | 159.45 / 1429.85 / 2709.55 µs | 162.05 / 1500.15 / 2821.30 µs | 同量级（共享机噪声）；4096 超 4u 903% 如实 ✓ |
| 网格最近位（512 槽×2 万） | 111.6 ns/req（直扫 ~800） | 108.1 ns/req（直扫 782.5） | 复现 ✓ |
| JobClaim 默认（N=2000, think=4, 512 槽） | 167.5 µs，claims/tick 18.4，争用 97.0% | 166.95 µs，claims/tick 18.4，争用 97.0% | 复现 ✓（指标口径见 P2） |
| LifeEvent E=100/500/2000 | 8.10 / 39.40 / 156.05 µs | 8.00 / 39.30 / 157.25 µs | 复现 ✓ |
| 集成 think=1 / think=5 | 170.60 / 65.30 µs | 171.30 / 69.15 µs | 复现（think=5 噪声）✓ |

- 报告 §3 表格 `reps_us` 与 `ai_run*.txt` 逐项一致；「3 次运行中位再取中位」复算一致（如规则 2000：1429.70/1494.40/1429.85 → 1429.85 ✓）。**P2（口径）**：报告中的 P95/P99 取的是同一次 bench 的「最后一次 rep」值（`ai_bench.rs:175-176, 273, 542-543` 每次 rep 覆写 `last_p95/last_p99`），不是 3 次中位；例如效用 think=1 的 P95 三次为 103.3/169.9/103.6，报告写「P95 ≈103」（取 run1/3），建议注明口径或改为 3 次中位。
- 4096 条规则超 4u：报告 §3.2/§3.6/§7 #11 明确标 903.2%、需事件驱动+错峰+压缩候选，与 ai-bench（367 µs，1.22×）同结论；128 条 53.1% 峰值 / 79.7% 常规、JobClaim 55.8% 峰值、集成 think=1 85.3% 常规均如实。**未虚报。**

### 3.2 与 ai-bench 原型对照差异是否说明
- **效用 98.4 vs 45.1 µs（2.18×）**：报告归因「本实现每次决策对 6 需求做 33 节点分段线性 LUT 求值（含 need→Q12 与插值），ai-bench 用预构建 1001 项整表直接查表；另含 `w_eff` 与平局/`runner_up` 维护」——审校核对 `prototype/ai-bench/src/agent.rs:149-172`：`score_candidate` 确实直接 `sat[CURVE[i]][needs]`、无 `w_eff`、无 runner_up（且原型还多做了 `apply_action` 与冷却递减），归因**属实且偏保守**；未做消融拆分（P2 minor）。
- **规则 128×2000：159.45 vs 70.3 µs（2.27×）**：报告归因「每次查询 `derive_seed` + 命中后 `rule_roll_q12` 概率门；通用前缀条件树 + 语义 Match；周期桶对每个 bucket 计算 `hash_phase` 并 OR 位集；4096 时 64-word 位集 OR/拷贝」——核对 `prototype/ai-bench/src/rules.rs:213-254`：原型 `query` 无 RNG、`when_ok` 为标量 if、无周期桶，归因**方向成立**；但未单列「候选漏斗不同」（实现 cand/q=2.4 vs 原型 1.76，因合成规则/主体分布不同）与缺少消融，属**机制级说明、非精确拆分**（P2 minor）。
- **JobClaim 167.5 vs 156.9 µs（1.07×）**：报告未显式归因；差异小，但报告列出的 `claims/tick 18.4` 与原型 `14.9` 是**指标分母口径不一致**所致（见下），稳态实际 ~14.8，与原型一致；+7% 未说明（P2）。
- **网格最近位 111.6 vs 86.8 ns（1.29×）**：未说明（同算法/同分布，差异可能来自桶 `Vec<Vec<u16>>` 遍历与主机噪声）（P2 minor）。
- **LifeEvent E=100/500：8.10/39.40 vs 7.9/39.6 µs**：基本一致（<3%），无需归因。✓
- **集成步进 170.6/65.3 µs**：原型无直接对应项（原型含哈希整机步进 102.5 µs/tick 不同口径），报告未硬比，仅与 4u 对照。✓
- **P2（`claims/tick` 分母）**：`ai_bench.rs:383` 用 `stats.claims / ticks`，但 `stats` 自 warmup（100 tick）起累计、`ticks=400` 仅测时段 → 18.4 偏大；真实稳态 7378/500=14.76，与原型 14.9 吻合。报告 §3.3 应改口径或注明。

### 3.3 基准方法学
- `ai_bench.rs` 手写 `Instant` + 3 reps 中位，`#![forbid(unsafe_code)]`，计时含 `Instant::now()` 开销（每 tick 一次，量级 20-30 ns 可忽略）；效用/规则/JobClaim/Life/集成五段覆盖任务要求；输出格式固定、3 次原始结果入库。`bench_rules` 2000 查询按 `EventKind::ALL[i%16]` 轮转 16 事件（同 tick 内混合，与原型口径近似）；`run_job_scenario` 用 `i % 4 == t % 4` 近似 IdMod（与 `freq::phase_of(JOB_CLAIM)` 等价）。✓（`ai_bench.rs:231-235` 的 `if n_rules==128 { generate_rules(128) } else { generate_rules(n_rules) }` 冗余，纯风格）。

### 3.4 P1-1：合并目标 profile 下复测（审校追加单次运行，`--config 'profile.release.package.wb_sim.overflow-checks=true'`）
| 项 | 分支 profile（报告） | `wb_sim overflow-checks=true`（模拟 main，单次） | 占 4u 0.30 ms 峰值 |
|---|---:|---:|---:|
| 效用 N=2000 think=1 | 98.4 µs | **212.3 µs**（P95 231.6） | **70.8%**（常规 0.20 ms 的 **106%**） |
| 效用 N=2000 think=5 / 10 | 20.6 / 10.15 | **41.85 / 21.40** | 14.0% / 7.1% |
| 规则 128×2000 | 159.45 | **239.05 µs** | **79.7%**（常规 119.5%） |
| 规则 2000 / 4096 | 1429.85 / 2709.55 | **1954.35 / 4804.70** | 651% / 1602% |
| JobClaim 默认 | 167.5 | **263.55 µs** | **87.9%** |
| 网格最近位 | 111.6 ns | 203.1 ns | — |
| LifeEvent E=100/500/2000 | 8.10/39.40/156.05 | **17.40 / 90.40 / 363.55** | （阶段 7 BUD-CYC 0.20/0.30） |
| 集成 think=1 | 170.6 µs | **314.20 µs**（P95 569.1，P99 1238.9） | **104.7%**（超 4u 峰值；常规 157%） |
| 集成 think=5 | 65.3 | **135.10 µs**（P95 239.8） | 45.0%（常规 67.5%） |

说明：单次、共享机、仅覆盖 wb_sim 包（main 还对 wb_core/wb_api/… 开启 overflow-checks，`state_hash` 等依赖路径可能略增），数字为量级证据而非验收值；但 2× 量级差异与机制（热路径全为 i32/i64 乘法/移位，溢出检查不消除）一致。**结论：D-10 要求下必须重跑并更新报告；「预算内」结论在合并 profile 下多处翻转。**

---

## 4. 检查项 4 — 53 新测试质量 / 规范 / 报告诚实性 — **PASS（P2 若干）**

- **53 测统计核对**：`grep -c '#[test]'`：mod 3、utility 12、rules 12、claim 9、life 11、step 6 = **53**；`cargo test --workspace` 实跑 `wb_sim 118 passed`（= 既有 65 + 53，零回归）。✓
- **质量**：多数为有意义的正/反/边界/确定性测试，期望值多来自手算小例（Forage 4196、need 300→Q12 1229、轻度饥饿 Drink 242 > Forage/2=234 等 `utility.rs:944-1049`）、独立 oracle（`derive_seed` 按 R0 公式手写展开 `mod.rs:228-238`、暴力规则扫描 `rules.rs:2677-2728`、线性前缀 life oracle `life.rs:1276-1385`、Fenwick 暴力前缀 `life.rs:1136-1173`、直扫最近槽 `claim.rs:918-952`、`e^{-λ}` 数学常数）、双实例（`claim 300 tick`、`life 500 tick`、`step 10,000 tick`）、边界（空表/越界/零权重/满板/空 MacroLife/时间钳制）。**P2 瑕疵**：① `utility.rs:1133-1136` 的 `assert_ne!(think_phase(seed,1,10), think_phase(seed,2,10).wrapping_add(1000))` 为恒真装饰断言（0..10 vs +1000）；`988-991` 循环重复断言同一结果；② `utility.rs:1085-1088` 解释和式在「冷却+当前动作」组合下与实现不符（见 §1.1），测试未覆盖；③ life 的「oracle」与实现同构（镜像算法），独立度有限（但覆盖了双实例/守恒/12 类均发生）；④ `claim.rs` 缺 `find_slot` 环溢出回退分支的单测（`MAX_RING=12` 外才触发，需构造稀疏远端槽），也未验证 `stats.fallbacks` 不计环回退；⑤ 无 20,000 群体的功能测试（仅 bench），无 >8 槽冷却驱逐的显式「丢失」验证（只验证留 8 条）；⑥ `step.rs:770-795` 双实例测试只比较两次运行互相一致，未与固定金值哈希比对（可接受，防回归弱）。
- **规范**：`#![forbid(unsafe_code)]`（`lib.rs:32` + `ai_bench.rs:21`）；零外部依赖（`Cargo.toml`/`Cargo.lock` 零改动，`git diff 284505e..49e7f87` 可证）；`missing_docs = "warn"` 下 clippy `-D warnings` 通过；库代码无 `unwrap`/`expect`/`HashMap`/浮点/墙钟：唯一 `expect` 在 `rules.rs:1956`（带 `// invariant:` 注释 + 单测钉住，文档 `# Panics` 已写）；`Cond` 的 `all/any/not/combine` 为 `const fn` 含 `assert!`（`rules.rs:336, 350-351, 364`），编译期/编程错误 panic，文档仅在 `Cond` 类型说明，未在这些公开函数上标 `# Panics`（P2）。索引边界：`slots.get`/守卫覆盖，未发现可触发 panic 的库代码路径（`ai_bench`/测试中的 `unwrap/expect` 允许）。`std::time::Instant` 仅在示例；`f32/f64` 仅在示例统计与文档（可接受）。
- **报告诚实性**：open 清单 13 项覆盖任务要求的全部「open」：wb_core v0.3/wb_api 切换（#1/#2）、目标角色原子（#3）、EffectQueue/07 工单/TTL（#4/#6/#7）、具名 LifeEvent（#8/#9）、跨相位追赶（#10）、4096 超 4u 需事件驱动+错峰（#11）、未测项（#12）、接口约定（#13），并注明「原型数字非验收阈值 DR-06」「共享开发机非空闲 GAP-P01」。✓
  - **P2 事实误差 4 处**：① `docs/I3_WBAI_REPORT.md:55` 「41 条产出 PushIntent，3 条纯效果」→ 实际 **40 / 4**；② `report:171` 「每 tick 2000 到期 → 12,000 > 14,000 单元预算」→ 2000×12=**24,000**（`step.rs:773` 注释正确）；③ `report:44` / `utility.rs:1085-1088` 解释和式在冷却+当前动作下不成立（见 §1.1）；④ `report:235` 与 `ai/mod.rs:126` 「与 R0 §2.4 逐式一致」不实（见 P1-2）。另 `ai/mod.rs:12`、`rules.rs:15,968,987,989` 陈旧写「40 条」；`ai/mod.rs:27-29` 「当前分支 wb_core 仍是 v0.1 / freq::sys 待 wb_core v0.2 合并」在合并 main 后过时（main 已 v0.3、`freq::sys` 已 re-export `wb_core::sys`）。

---

## 5. 检查项 5 — 可合并性 — **PASS（1 个注释冲突）**

- **merge-base**：`284505e`（分支父提交）；`main` 已前进到 `410b7f1`，包含 `5988ad2`（wb_sim review 修复：R0 v0.3 `FreqSpec`/`INTEGRATE enabled=false`、时间轮取消过滤、`deferred/outstanding`、`Command` 换 `wb_api` 类型等）、`5362bc0`（wb_core v0.3 `SystemId`/`FreqSpec`/`due`/`rng::derive_seed/stream`、wb_api、wb_world）、`7fe50bf`（wb_sim 合并）、`b210788`（D-01..D-18 docs/CI/toolchain）、`fe5f589`/`43dca04`/`410b7f1`（wb_world::elem）、以及 `main` 的 wb_data 仍为占位、`wb_sim/tests/pipeline_smoke.rs` 新增。
- **只读模拟合并**（`git merge-tree 284505e main HEAD`）：
  - **唯一冲突文件**：`crates/wb_sim/src/lib.rs`，**1 处冲突块**（crate 文档 `//! - command`/`//! - budget` 条目处；分支在 `budget` 条目后追加 `//! - [ai]`，main 重写了 `command`/`budget` 两行文案）。`pub mod ai;` 与 `pub use ai::{AI_WORK_UNITS_PER_TICK, AiState, AiTickReport, planning_phase_step};` 两处纯新增无冲突（main 的 `pub use budget` 行改动在下一行）。
  - **wb_sim 其他模块**：分支**未改** `phase/freq/schedule/timewheel/command/budget.rs` 与 `examples/bench.rs`、`results/run1.txt`（`git diff 284505e..49e7f87 --stat` 仅含 `ai/**` + `lib.rs` + 新增文件）→ 全部零冲突，合并后取 main 的 5988ad2 版本。
  - **Cargo.lock / Cargo.toml / crates/wb_sim/Cargo.toml**：分支零改动、main 已改 → 零冲突。
  - **新增文件**：`crates/wb_sim/src/ai/*.rs`、`examples/ai_bench.rs`、`results/ai_run{1,2,3}.txt`、`docs/I3_WBAI_REPORT.md` 均为分支单侧新增 → 零冲突。
- **语义兼容（合并到 main 后能否编译/通过）**：逐一核对 main 上 `ai` 所用 API：`wb_core::sys::SystemId::{PLANNING,JOB_CLAIM,LIFE_EVENT}` 及 `.raw()` ✓（`main:crates/wb_core/src/sys.rs:412,420,475`）；`wb_sim::freq::sys` 别名 ✓（`main:crates/wb_sim/src/freq.rs:38-...`）；`freq::{hash_phase, phase_of}` 签名/实现与分支一致（`hash_phase` 为 mix64 同式；`phase_of(JOB_CLAIM)`=IdMod period 4）✓；`Scheduler::{from_builtin, new, for_each_due}` ✓；`BudgetGuard::{new, begin_tick, try_consume, defer, done_units, deferred, remaining, ticks}` ✓（`defer` 额外维护 `outstanding`，语义兼容）；`wb_core::hash::StateHasher::{with_seed, write_u8/u16/u32/u64, finish}` ✓；`wb_core::math::isqrt_u64` ✓；`wb_core::time::Tick::new` ✓；`#![forbid(unsafe_code)]`/`missing_docs=warn` ✓。`sys::PLANNING`（period 1 / None）与 `JOB_CLAIM`（4 / IdMod）在 main 的 `DEFAULT_FREQ_SPECS` 中 `enabled=true` 且在 `Phase::Planning`，`for_each_due` 每 tick 派发容器（实体相位门控在 `step.rs:550-551`）→ 行为与分支一致，测试无需改逻辑；但 **P1-1 profile 变化会改基准数字**，且 `ai` 模块测试中依赖 `derive_seed` 的断言均为本地对拍不受影响。
- **语义重叠/待对齐**：`wb_core::rng::derive_seed`（main）vs `ai::derive_seed`（P1-2）；`wb_data::dsl::atoms` 仅在 `feat/i2-wbdata`（`acef8b6`，未合并 main），合并后需与 `CondAtom`/`RuleDef` 对齐（open #3）；`wb_api` 已合并 main 但只有 `JobId`/`TargetRef::Job`，无 `Job`/`Reservation`/`Location`/`JobKind`（`main:crates/wb_api/src/lib.rs:42-54,379`），报告 open #2 仍成立（措辞「待 wb_api 合并」宜改为「待 07 工单类型进入 wb_api」）；`ai/mod.rs:27-29`「wb_core 仍 v0.1」在合并后过时。
- **合并顺序建议**：① 先处理 P1-2 口径裁定（若切换 `wb_core::rng` 则在分支上改并重录测试/金样，再合并）；② `git merge main`（或 rebase 到 main）解决 `lib.rs` 单处冲突（保留 main 文案 + 追加 `[ai]` 条目 + `pub mod ai;` + `pub use ai::…`）；③ 合并后立即在 main profile 下重跑 `cargo fmt --check`、`clippy --workspace --all-targets -D warnings`、`cargo test --workspace`、`cargo build --release -p wb_sim --example ai_bench` 与 `ai_bench`，更新 `results/ai_run*.txt`、`docs/I3_WBAI_REPORT.md` §3/§3.6（P1-1、D-10）并重写 4 处事实误差；④ 同步修正 `ai/mod.rs` 过时版本说明与「逐式一致」表述；⑤ 后续任务：`wb_data` 原子/DSL 单一真源对齐（待 i2-wbdata 合并）、EffectQueue/07 工单/TTL、具名 LifeEvent、跨相位追赶、事件驱动+错峰降 4096 成本。

---

## 6. 问题清单

| ID | 级别 | 位置（worktree 根 `E:/新worldbox项目调查/game-worktrees/i3-wbai/`） | 问题 | 修法 |
|---|---|---|---|---|
| P1-1 | P1 | `docs/I3_WBAI_REPORT.md` §3/§3.5/§3.6（:119-188）；`crates/wb_sim/results/ai_run{1,2,3}.txt`；`main:Cargo.toml:49-71`（D-10） | 基准在未启用 `overflow-checks` 的 release profile 测得；合并 main 后 `wb_sim` 启用 `overflow-checks=true`（D-10 明写须复测），审校覆盖复跑约 1.8–2.2× 变慢：效用 think=1 212.3 µs（峰值 70.8%、超常规 0.20 ms）、规则 128 239.05 µs（79.7%）、JobClaim 263.55 µs（87.9%）、Life E=100 17.4 µs、集成 think=1 314.2 µs（**104.7% 峰值，超 4u**）、think=5 135.1 µs；「预算内/56.9%」结论失效 | 合并后在本 profile 下重跑 `ai_bench` 并更新结果/报告；复核 4u/DEG-05 结论（可能需降 think_rate、分帧或进一步优化热路径）；在报告注明 profile 与 D-10 |
| P1-2 | P1 | `crates/wb_sim/src/ai/mod.rs:111-136,126`；`docs/I3_WBAI_REPORT.md:235`；`main:crates/wb_core/src/rng.rs:249-288`；R0 §2.4 | 本地 `splitmix64`（含 GAMMA）/`derive_seed` 照搬 prototype，与 `wb_core::rng::derive_seed`（mix64 无 GAMMA）**不同式**：同参数 `derive_seed(135, PLANNING, 7, 400, 0)`：wb_core=`0x801db9a0719b851d`，本模块=`0xde175dd0404f3b3b`；合并后 crate 内两套同名不同式 `splitmix64` 与两个 `derive_seed` 口径，违反 R0 §2.4「唯一派生入口」；切换会改变全部 AI 派生值/测试金样；报告/注释「与 R0 §2.4 逐式一致」不实（open #1 已列待切换但未指出公式不同） | 二选一：① 合并前改调 `wb_core::rng::{derive_seed, stream}` 并按 wb_core 口径重录测试/金样（推荐，main 已具备 wb_core v0.3）；② 裁定保留 prototype 口径，把注释/报告改为「与 prototype 同式、与 wb_core v0.3 不同式；切换将改全部派生值」并建切换任务+MIGRATION 说明 |
| P2-1 | P2 | `ai/mod.rs:114-115,131-136`、`ai/rules.rs:1861-1864`、`ai/utility.rs:816-822`、`ai/life.rs:218-224,705` | `think_phase` 用 `derive_seed(...) % period` 而非 R0 §2.3 `freq::hash_phase`/`due()`（同 crate `periodic_due` 却用 hash_phase）；报告称「R0 §2.3 Hash 错峰」不准确；LOD 分频变体落地时相位不一致 | 改 `think_phase = freq::hash_phase(seed, SALT_THINK_PHASE_U32, stable_id, period)` 或统一经 `due()/phase_of_spec`；更新报告措辞 |
| P2-2 | P2 | `ai/rules.rs:266-299,729-740,888-903,907-912,177-210`；`feat/i2-wbdata:crates/wb_data/src/dsl/atoms.rs` | 闭合枚举偏差未列全（见 §1.3 表）：Trigger 缺 Enter/Leave/Timer/Zone；Source 缺 Template/Variant；Effect 缺 ~40 个且 `PushIntent` 缺 Role；CondAtom 缺 ~33 个；`Chance(Cmp)` vs `Chance(Q12)`、`EventArg(u16,u16)` vs `String`、`Age` 年 vs Q12、`Dist` 整数 vs Q12、`HasFlag` 不在 wb_data；`tags` u16 vs 字符串 id；`RULES` 周期规则 9/44=20.5% > 20 章建议 ≤10% | 报告 §2.2/§7 #3 增补完整偏差表与周期占比说明；`wb_data` 合并后以 `wb_data::dsl::atoms` 为单一真源做编译映射 |
| P2-3 | P2 | `ai/rules.rs:938-965` | `validate_rule` 未校验：`weight=0` 仅事件规则允许；`True` 仅模板；`Derived.from` 指向 `Template`；`Trigger::Tick(1)` 仅警告 | 补校验/告警；`RuleIndex::build` 接入 |
| P2-4 | P2 | `ai/rules.rs:1762-1855`（`set` 1816-1834）；`docs/I3_WBAI_REPORT.md` §7 #5 | `RuleCooldowns` 每主体 8 槽在 >8 条同时冷却时静默驱逐仍有效冷却（测试 `3092-3098` 验证「写 12 留 8」），报告只列「无 target 维度」；无 eviction 计数 | 报告标注为有界近似/风险；按内容评估槽数或增加 `evictions` 计数与测试 |
| P2-5 | P2 | `ai/rules.rs:2202-2230`；`docs/I3_WBAI_REPORT.md` §7 #4 | `select_job` 只取首个 `PushIntent`；其余 `Effect`（ApplyEffect/SetFlag/ClearFlag/Emit/Log）未入任何队列即丢弃（`EffectQueue` 结构不存在）；多效果规则（如 `r_prey_flee` 的 PANICKED）在集成路径失效 | 提前建最小 `EffectQueue` 或在报告/代码显著标注「then 非首 PushIntent 效果当前丢弃」；open #4 措辞改「未入队」而非「只入队」 |
| P2-6 | P2 | `ai/claim.rs:14,417-453,530,587,693` | 文档称环搜索退回全表直扫「计入 `fallbacks`」，但调用方忽略 `used_fallback`，`stats.fallbacks` 只计 adjudicate 首选冲突回退；缺环溢出回退单测 | 修正文档或累计 `stats.fallbacks`（及 `ClaimStats` 新字段）；补稀疏远端槽测试 |
| P2-7 | P2 | `ai/claim.rs:745-777,768,773` | `release`/`force_release`/`release_due` 返回的 `Claim` 回执 `job=Idle`、`claimed_tick=release_tick-1`、`dist/score=0` 为捏造占位，非原 claim | 保存原 claim 字段或在文档标注回执仅含 slot/actor/pos/version |
| P2-8 | P2 | `ai/claim.rs:59,264-298,301-325`；`ai/step.rs:317` | `JobBoard::new/from_positions` 未校验 `n_slots ≤ 65534`（`i as u16` 截断）；`new` 固定 actor 容量 4096，`AiState::new(n_actors>4096)` 超限 actor 在 `plan_request` 静默 `None` | 构造期校验/断言或返回错误；`AiState::new` 按 `n_actors` 传容量（或扩展 `JobBoard::new_with_capacity`） |
| P2-9 | P2 | `ai/claim.rs:625,493-494` | `waiting_since` 在每次 claim 时覆写为 `tick`，`wait` 语义为「距上次领取」而非「自变为空闲/工单排队」；报告只写公式未说明近似 | 报告/文档注明；07 工单接入时改为 job 发布/空闲起点 |
| P2-10 | P2 | `ai/utility.rs:626-632,758-799`；`ai/utility.rs:1084-1093`；`docs/I3_WBAI_REPORT.md:44` | 冷却折半在 `commit_bias` 之前，报告和测试写的是「含 commit_bias 后折半」；测试用中性 ctx 未覆盖组合 | 统一报告/注释公式为「`((base+bias+acc−time)>>1) + commit_bias`」；补 cooldown+current 测试 |
| P2-11 | P2 | `ai/utility.rs:404-435`、`docs/I3_WBAI_REPORT.md` §2.1；05 §5.1 | 未实现 05 §5.1 的 `exposure(a)`/`abandon(current,a)` 项与「目标信念置信度 `cred(a)`」（`cred_q12` 为常量）；`cooldown_on_switch_ticks` 为 tick `[40,20,30,0,20,20,20,0]` 而原型为决策次数 `[4,2,3,0,2,2,2,0]` | 报告 §2.1/§7 open 明列省略项与缩放；接 06/05 时补权重表字段 |
| P2-12 | P2 | `ai/utility.rs:740-744`；`ai/utility.rs:1133-1136,988-991` | `choose_from` 重复候选 id 会令 `runner_up_score == score`；测试含恒真装饰断言（`think_phase(1,10)` vs `think_phase(2,10)+1000`、循环重复断言） | 候选去重/文档禁止重复；删除装饰断言或改有意义的分布/边界断言 |
| P2-13 | P2 | `ai/utility.rs:739`；`ai/step.rs:319`；`ai/life.rs:44,586,412,749` | 需求尺度不统一（个体 0..=1000 vs `GroupAgent.needs_avg`/规则阈值 Q12）；`MACRO_GROUPS=20_000` 无常量默认构造、无 20,000 功能测试；`sample` 对任意 u32 权重 `as u32` 截断；迁移分支随机消耗依赖分支（顺序流） | 统一 Q12 或钉死换算单点；`MacroLife::default_seed(seed)`；`sample` 用 u64 比较；报告注明随机流语义 |
| P2-14 | P2 | `ai/life.rs:76-101`；`06-人类个体与家庭.md` §5.4 | P0 12 `LifeEventKind`（含 Birth/Death/Feud/ConvertFaith…）与 06 §5.4 的 24 个 `LifeEventDef`（不含 Birth/Death，含 court/divorce/apprentice/befriend…）清单不一致；报告已注 `TODO(merge)` 待 O-06-13 裁决 | 裁决后统一命名/增删；当前在报告显著标「占位、非 06 24 清单」 |
| P2-15 | P2 | `ai/mod.rs:12,27-29`；`ai/rules.rs:15,968,987,989` | 陈旧注释：多处「40 条样例规则」（实为 44）；「当前分支 wb_core 仍是 v0.1 / freq::sys 待 wb_core v0.2 合并」（合并 main 后过时） | 改 44；更新版本说明 |
| P2-16 | P2 | `docs/I3_WBAI_REPORT.md:44,55,171,235`；`examples/ai_bench.rs:175-176,383` | 报告事实误差：41/3 vs 40/4；「12,000 > 14,000」应为 24,000；「逐式一致」；`claims/tick=18.4` 分母不含 warmup 但分子含（稳态 14.8，与原型 14.9 一致）；P95/P99 取最后一次 rep 而非 3 次中位；JobClaim +7%、网格 +29% 与原型差异未归因 | 逐项修正并注明口径 |
| P2-17 | P2 | `ai/rules.rs:336,350-351,364,461-489`；`ai/step.rs:54-66` | `Cond::all/any/not` 运行时传入空/超 16 节点会 panic，缺 `# Panics` 文档；`Cond::eval` 文档称「短路」但 `All/Any` 不短路（语义等价，纯文档）；`AI_WORK_UNITS_PER_TICK` 单档常量无 512²(0.15 ms)/2048²(0.40 ms) 缩放 | 补 `# Panics`；改文档为「全量求值、前缀完整消耗」；注明固定工作量按 0.30 ms 推算、另有档位待接 |
| P2-18 | P2 | `ai/step.rs:404-419`；`ai/step.rs:148-177` | `event_for_actor` 由静态标志/需求派生（非阶段 3 `Observation`）；`AiState` 中 `needs`/`flags` 在步进中不变，规则事件与决策在合成个体上静态重复（基准用合成分布，报告 open #10 已列） | 待完整 8 阶段管线接入（阶段 3 产出 / 阶段 7 更新需求）；报告继续标明「合成占位」 |

**最严重项**：P1-1（合并目标 profile 下基准结论翻转，违反 D-10「须复测」）；其次是 P1-2（本地派生与 wb_core v0.3 唯一入口不同式且表述不实，切换会改全部派生值）。

---

## 7. 合并建议

1. **建议合并**（可合并性 PASS：仅 `lib.rs` 1 处注释冲突、Cargo/toml/lock 零冲突、新增文件独立、API 与 main 的 wb_sim/wb_core 兼容）；合并时或合并前处理 **P1-2**（推荐直接切 `wb_core::rng::{derive_seed, stream}` 并重录本地金样/测试；若主进程裁定保留 prototype 口径，则改报告/注释并建切换任务）。
2. 合并后立即在 `main` 的 release profile（`wb_sim` `overflow-checks=true`）下重跑 `ai_bench` 并更新 `results/ai_run*.txt`、`docs/I3_WBAI_REPORT.md` §3/§3.6、`docs/I3_WBAI_REPORT.md` 的 open #11/DEG-05 结论（**P1-1**）；同时修正 4 处事实误差与陈旧注释（P2-15/16）。
3. 在报告 §7 open 中补列：`think_phase` 未走 `due()`/`hash_phase`（P2-1）、`then` 非首效果未入队（P2-5）、8 槽冷却驱逐近似（P2-4）、需求尺度不统一（P2-13）、`JobBoard` 容量上限（P2-8）、`derive_seed` 与 wb_core 不同式（P1-2）。
4. 合并顺序：`feat/i3-wbai` 基于 `284505e`，`main` 已含 `7fe50bf`（wb_sim 合并）+`5988ad2` 修复 + wb_core v0.3 + wb_api + wb_world + D-01..D-18 → `git merge main` 进 `feat/i3-wbai` 或直接把 `feat/i3-wbai` merge 到 main（resolve `crates/wb_sim/src/lib.rs`），再跑 `fmt/clippy/test --workspace` + 重跑 bench；`wb_data::dsl::atoms` 对齐待 `feat/i2-wbdata` 合并后另立任务；`wb_api` 的 `Job`/`Reservation` 仍待 07。
5. 建议主进程在 INBOX 登记 1 条：`i3-wbai` 审校发现「release profile overflow-checks（D-10）改变 4u 预算结论」——所有 I3 基准任务（wbpath/wbsim/econ/worldgen 等）在 main profile 下可能都需复测，建议统一在合并后 profile 下重跑并登记 evidence。

---

## 8. 审校复核原始输出（摘要）

```text
worktree: E:/新worldbox项目调查/game-worktrees/i3-wbai   HEAD=49e7f87 (parent 284505e)
fmt:     cargo fmt --check -> exit 0
clippy:  cargo clippy --workspace --all-targets -- -D warnings -> exit 0
test:    cargo test --workspace -> exit 0; wb_sim 118 passed (65 existing + 53 new), wb_core 87, doctests 4
bench (branch profile, single run):
  utility N=2000 think=1/5/10: 98.40 / 20.40 / 10.20 us
  rules 128/2000/4096 x2000q:  162.05 / 1500.15 / 2821.30 us
  job default 512 slots:       166.95 us; grid 108.1 ns/req vs direct 782.5
  life E=100/500/2000:         8.00 / 39.30 / 157.25 us
  step think=1/5:              171.30 / 69.15 us
bench (wb_sim overflow-checks=true, single run, main-profile simulation):
  utility N=2000 think=1: 212.30 us; think=5/10: 41.85/21.40
  rules 128/2000/4096:    239.05 / 1954.35 / 4804.70 us
  job default:            263.55 us; grid 203.1 ns/req
  life E=100/500/2000:    17.40 / 90.40 / 363.55 us
  step think=1/5:         314.20 / 135.10 us
git merge-tree 284505e main HEAD: 1 changed-in-both file (crates/wb_sim/src/lib.rs), 1 conflict hunk
git status --short (after review): clean
```
