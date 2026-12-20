# `arch-ai-dsl-unify`（P0-4：`wb_sim::ai` 平行 DSL 统一）· 独立审校报告（任务 `review-arch-ai-dsl-unify`）

> 对象：`feat/arch-ai-dsl-unify @ 66ef19a`（worktree `game-worktrees/arch-ai-dsl-unify`，基线 `b26aa54`，未合；工作树干净；仅 1 个提交 `66ef19a`；`docs/ARCH_AI_DSL_UNIFY_REPORT.md` 为随分支交付）。
> 审校时 `main = 4f5525d`（分支基线之后 95 个提交；含 `v0-04/06/17`、`T1`、`T4`、`i6-powers-handlers`、`2e41d23` patrol-D r2、`c451788` arch-p0-types-unify 等）。`c451788`（Q12 统一）**已合入 main**。
> 方法：**只读**。① 分支 worktree 实跑 `cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test -p wb_sim --lib ai::`、`cargo test -p wb_sim --test ai_dsl_unify`、`cargo test --workspace --locked`、`check_layering.mjs`；② 在临时 detached worktree（`tmp-review-aidsl-base @ b26aa54` 与 `tmp-review-aidsl-merge @ 66ef19a + main`，审校后均已删除）实测基线度量、真实合并冲突、解冲突后的 Q12 适配编译与测试、`check_layering` 合并后度量；③ 在临时 worktree 写入一次性探针测试（`zz_review_probe.rs`，仅临时 worktree，已删除）实测 `compile_wb_data_rules` 产物分布、`ContentRuleSet::intents_for` 覆盖、`HealthPct`/`Energy`/`Day`/`Chance` 两侧求值对比、`All([Day; 8])` 编译是否 panic；④ 用脚本把 main 版 `ai/{rules,utility,life,step}.rs` 按改名表机械归一化后与分支逐行 diff，确认除改名外无语义改动；⑤ 扫描全部 40+ 本地分支对旧 `ai` 类型名的引用。`CARGO_TARGET_DIR=E:\rust\target-review-aidsl`（审校后已删）。**未改原分支/worktree/main 任何源码，未合并、未推送、未提交。**

---

## 0. 结论摘要

**结论：有条件通过｜总评 6.8/10｜P0×1 / P1×3 / P2×8｜不可按现状直接合并 main（需 rebase 到 main：解 2 处冲突 + 适配 `wb_data::Q12` 新 newtype，共 30 个编译错误；建议同批修 3 个 P1）。**

**一句话**：分支声明的**改名/度量/门禁全部真实**（10 项改名 + `RuleSource::Template`；`duplicate_type_names 34→28`、`watchlist 27→21`、`hollow_edges 7→6`、`P0=0`；ai 单测 65、集成 3、workspace 61 套件 1803 passed / 14 ignored；fmt/clippy 全过；旧 44 条规则路径行为零变化）；`ContentRuleSet` 对 `wb_data::index::match_event` 的使用与确定性正确。**但**：① 分支基线早于 `c451788`（`wb_data::Q12` 已改为 `ContentQ12(pub wb_core::Q12)`），直接合 main **编译失败 30 处**（全在 `ai/wb_rules.rs`），且与 `2e41d23` 的 `ai/mod.rs`、`lib.rs` 有 2 处文本冲突（机械可解，解后实测 65 + 3 测试全过）；② `compile_condition` 存在**真实语义缺陷与 panic 面**：`Day`/`False` 节点计数少算 1 → `All([Day;8])` 触发 `not()/combine()` 断言 **panic**；`HealthPct`/`Energy` 与旧 IR 原子**极性相反**（探针实测 wb_data=true / old_ir=false），且等价测试用 `need_from_q12(health_pct)` 投影把极性反了掩盖；`Day→Not(Night)` 在 Dawn/Dusk 不等价；③ `ContentRuleSet::intents_for` 只扫 `then` 顶层，**9/49 条含 `PushIntent` 的内容规则**（`ForEach`/`If`/`Chain` 嵌套）静默丢失意图且不进 `unmapped`；④ 报告称「8 条编译成功、96 条跳过」实为 **9 / 95**（`r33_sated_rest` 也可编译），「51 条件 + 51 动作」实为仅条件求值 + 仅映射 `PushIntent`（`wb_data` 无效果执行器）。

---

## 1. 声明与门禁逐项核对

### 1.1 声明数字（审校要点 ①④）

| 项目 | 报告声明 | 独立实测 | 判定 |
|---|---|---|---|
| 盘点/改名 | 盘点 11 项；统一/改名 10 项（`RuleDef→CompiledRule`、`Trigger→RuleTrigger`、`Effect→RuleEffect`、`Intent→RuleIntent`、`Cmp→RuleCmp`、`CondAtom→RuleAtom`、`PeriodicBucket→RulePeriodicBucket`、`NeedKind→UtilityNeedKind`、`Needs→UtilityNeeds`、`LifeEventKind→MacroLifeEventKind`）+ `RuleSource::Template` | 逐项在源码命中；旧名无兼容别名（符合「避免同名计数」）；`EventKind` 保留 + `event_kind_from_name` 映射 | ✅ |
| 跨 crate 同名 | `duplicate_type_names 34→28`、`watchlist 27→21` | 基线 `b26aa54`：34 / 27 / hollow 7 / P0=0；分支 `66ef19a`：**28 / 21 / hollow 6 / P0=0**（`check_layering.mjs --no-baseline`） | ✅ |
| 空壳边 | 7→6（`wb_sim→wb_data` 真实使用） | `wb_sim/src/lib.rs:128-130` 仅余 `use wb_core as _; use wb_path as _;`；`wb_data` 经 `ai::wb_rules` 真实使用 | ✅ |
| 行为零变化（旧路径） | RULES 44 条/`Cond`/`RuleIndex`/`select_job`/`UtilityScorer`/`JobBoard`/`MacroLife` 未改 | 把 main 版 `ai/{rules,utility,life,step}.rs` 按改名表机械归一化后与分支 diff：删除行仅 20/10/4/7 行，全部为改名后本应消失的旧名文本/文档/测试断言与 `RuleSource::Template` 校验放宽；无逻辑改动 | ✅ |
| ai 单测 | 65 passed | 实跑 `cargo test -p wb_sim --lib --locked ai::` → **65 passed / 0 failed**（317 filtered） | ✅ |
| 集成测试 | 3 passed | 实跑 `--test ai_dsl_unify` → **3 passed**（104 规则加载、编译报告、等价求值） | ✅ |
| workspace | 61 套件 1803 passed / 14 ignored | 实跑 `cargo test --workspace --locked` → **61 套件 / 1803 passed / 0 failed / 14 ignored** | ✅ |
| fmt / clippy | 通过 | `cargo fmt --all -- --check` exit 0；`cargo clippy --workspace --all-targets --locked -- -D warnings` exit 0（0 warning） | ✅ |
| 内容编译报告 | 104 = 8 编译 + 96 跳过（报告 §3/§5.1） | 探针实测 `compile_wb_data_rules(&loaded.rules)`：**compiled=9, skipped=95**（8 模板 + `r33_sated_rest`） | ❌ 报告数字小误（测试只断言 `>=8` 未钉住） |
| 改名影响面 | 全仓仅 `ai_bench.rs`/`step.rs` 引用旧名 | 分支全仓 grep + 全部 40+ 本地分支 tips 扫描：外部仅 `examples/ai_bench.rs` 两处 `Needs`；`wb_app/session`、`session_root.rs` 只用 `AiState`/`MAX_THINK_PERIOD`/`build_think_groups`/`claim::JobBoard` | ✅ |

### 1.2 门禁复跑记录（审校要点 ④）

| 门禁 | 命令 | 结果 |
|---|---|---|
| 格式 | `cargo fmt --all -- --check` | ✅ exit 0 |
| Lint | `cargo clippy --workspace --all-targets --locked -- -D warnings` | ✅ exit 0（1m15s） |
| ai 单测 | `cargo test -p wb_sim --lib --locked ai::` | ✅ 65 passed / 0 failed（12.8s） |
| 集成 | `cargo test -p wb_sim --test ai_dsl_unify --locked` | ✅ 3 passed / 0 failed（0.86s） |
| 全 workspace | `cargo test --workspace --locked` | ✅ 61 suites / 1803 passed / 0 failed / 14 ignored |
| 分层 | `node workspace/scripts/check_layering.mjs --path <branch> --json --no-baseline` | ✅ `findings_p0=0`；28/21/6；`undeclared=0`、`cycles=[]`、`unsafe=0` |
| 生产 panic 面 | 新文件 `wb_rules.rs` grep `unwrap(/expect(/panic!/unreachable!` | 生产段 0（仅 `unwrap_or(u16::MAX)`；`expect` 均在 `#[cfg(test)]`）；但见 P1-1 的隐式 `assert!` panic |

---

## 2. 统一真实性与语义等价（审校要点 ①②）

### 2.1 改名与 `Intent` 统一

- 10 个旧名全部消失、10 个新名在 `ai/mod.rs` 重导出；`wb_sim` 根导出未变（`AI_WORK_UNITS_PER_TICK/AiState/AiTickReport/planning_phase_step`），`wb_app::session`、`session_root.rs` 零改动。
- `RuleIntent`（14 行为语义 id）→ `wb_api::Intent`（`wb_api/src/command.rs:163`）映射正确：`to_intent_kind()` 9 类白名单全覆盖（`Hunt/Fight→Attack`、`Flee/Wander/Patrol→Move`、`Work→Build`、`Graze→Produce`、`LeadAway→Follow`、其余 6 项→`Interact`）；`to_api_intent()` 字段逐项对齐；`ContentIntent::to_api_intent` 按 `urgency` 派生 `priority_class`（≥200→0、≥120→1、≥60→2、其余→3），`targets_other==false` 时丢弃 target（`wb_rules.rs:641-664`）；`RuleIntent::job()` 旧映射未变（`rules.rs:907-925`）。
- `UtilityNeeds::from_life_needs`（`utility.rs:186-200`）与 `life::needs::Needs` 文档极性一致：`hunger_q12`（0 饱–4096 饿极）同向；`energy_q12`（0 力竭–4096 充沛）、`social_q12`（0 孤立–4096 充足）、`safety_q12`（0 危险–4096 安全）、`shelter_q12` 反相；`health_q12` 由调用方传入反相；`hygiene/recreation` 无槽位忽略（文档化）。`need_from_q12` 与 `need_to_q12` 互逆（四舍五入），测试覆盖 2048→500、5000→1000。
- `MacroLifeEventKind::{to_life_kind,from_life_kind}`（`life.rs:178-214`）：12/12 正向可映射，反向 4 个生命引擎辅助事件（`Apprentice/Befriend/LineageExtinct/MentalBreak`）→ `None`，与报告一致；`LifeEventKind` 16 变体匹配完整（编译期穷尽）。
- `RuleSource::Template` 新增并在 `validate_rule` 放宽 `when: True`（`rules.rs:1043-1049`），旧 `RULES` 不受影响。

### 2.2 `ContentRuleSet` 全 DSL 桥（`wb_rules.rs:680-788`）

**正确之处**
- `from_loaded` 只读借用 `Loaded::{rules,index,reg_idx}`；`query` 直接委托 `wb_data::index::match_event(index, rules, ctx, reg_idx, k, salt)`，条件求值（51 条件 + 权重掷骰 + 倒排/周期桶 + `pair_cache`）与排序 `(priority DESC, rule_id ASC)`、Top-K 截断均由 `wb_data` 单一真源完成，符合 M-04/Q-20-1 方向。
- 确定性：同 `(ctx, salt)` 重复查询命中集合/意图/`unmapped` 逐字段一致（仅 `stats.cache_hit` 因 `pair_cache` 命中而变，测试已排除）；`match_event` 的 `pair_cache` 为内部 `Mutex`，`ContentRuleSet` 为 `Copy` 只读视图。
- `intents_for` 将未识别意图名写入 `unmapped`（不静默丢弃）；`then_len`、`cooldown`、`priority` 取自规则定义；`urgency` 映射到 `u16`（溢出钳制 `u16::MAX`，与编译路径报 `OutOfRange` 不一致，见 P2-6）。

**问题**
- **P1-3（静默丢失嵌套意图）**：`intents_for` 只对 `def.then` 顶层元素做 `if let Effect::PushIntent(..)`（`wb_rules.rs:759-784`），不递归 `If`/`ForEach`/`Chain`/`Choose`/`Chance`/`Once`/`WithCooldown`/`PickNeighbor`。探针实测真实内容包 104 条规则：**49 条含 `PushIntent`**（任意深度），`intents_for` 给出意图 32 条、`unmapped` 8 条（`approach`×2、`seek_shade`×2、`stampede`、`hide`、`charge`、`strike_vessel`）、**9 条静默为 0**：`r12_mythic_roar`、`r14_hazard_panic`、`r16_parent_protect`、`r17_herd_ring`、`r18_sentinel_alarm`、`r20_swarm_defend`、`r21_pack_rally`、`r41_mishandled_abandon`、`r75_myth_lowfly_fear`（均为 `ForEach`/`If`/`Chain` 内 `PushIntent`）。合成 `then: [If(True, PushIntent("hunt", Other, 120), NoOp)]` 实测 `intents=0, unmapped=0`。这 9 条既不产意图也不产诊断，与「全 DSL 运行时」定位不符；且 `compile_effects` 对顶层 `Chain([PushIntent(..)])` 会展平并产出意图，两条路径行为不一致。
- **P2-7（报告措辞夸大）**：报告 §2.2 写「完整 51 条件 + 51 动作，编译后 `Cc` 求值」；实际 `wb_data` **没有效果执行器**（无 `apply_effect`/`EffectQueue`，`match_event` 只对条件/权重求值），`ContentRuleSet` 也只提取 `PushIntent`，其余 50 类动作（`ApplyEffect`/`SetFlag`/`Emit`/`Log`/`Damage`…）既未执行也未诊断。应改为「全 DSL 条件求值 + 仅映射 `PushIntent` 动作；效果执行待 `EffectQueue`/阶段 6」。
- **P2-6**：`from_parts(rules, index, reg_idx)` 允许三者不一致（`matched` 下标来自 `index`，`rule_def` 查 `rules`），错配时静默给错规则；`intents_for` 每次查询为每条意图 clone `rule_id: String`（热路径分配）；`urgency` 两条路径溢出行为不一致。
- 性能（审校要点 ②）：104 规则远低于 4096 预算场景（`PERF_BUDGET.md`：规则 ≤0.08 ms、4096 规则 ≤~1600 查询/tick），`match_event` 已有位集/周期桶/`pair_cache`；但分支**未新增任何基准/实测数字**，`ContentRuleSet::query` 的 104 规则与 4096 规则成本未证据化（P2-8）。

### 2.3 `compile_rule_parts` 紧凑 IR 子集（`wb_rules.rs:208-603`）

**正确之处**
- 触发 `Tick/Event(16 名)/Contact/Death/StateEnter`、条件 16 原子子集、效果 `NoOp/Chain/PushIntent/ApplyEffect/SetFlag/ClearFlag/Emit` 与报告表一致；不支持项返回 `RuleCompileError { rule_id, kind }`（`UnsupportedTrigger/UnsupportedCondition/UnsupportedEffect/OutOfRange/Invalid`）；`compile_wb_data_rules` 覆盖全部输入（9+95=104，不丢条目）。
- `Cmp` Q12 位直传、`PackSize` 按 `÷4096` 截断（与 main `wb_data/src/index.rs:1091` 同式）、`Dist` 要求整数格并 `÷4096`、`Hunger` 同向、`Wounded→HasFlag(WOUNDED)`、`False→Not(True)` 在正常节点数下正确；`CompiledRuleParts::validate` 与旧 `validate_rule` 同口径（含 `RuleSource::Template`）。
- 探针实测跳过原因分布（95 条）：`Event(name)` 22、`Exists` 13、`TagOf` 12、`Trait` 8、`Weather` 8、`InBiome` 6、`CanSense` 4、`Tag(unknown)` 4、`Enter` 3、`IsMythic` 3、`SetIntent` 2、`Armed/Biome/CanContact/CanSenseZone/Depth/Dist(non-integral)/Domesticated/HasEffect(unknown)/HasEffectOf/Immune` 各 1 —— 显式、可读、可诊断。

**问题**
- **P1-1（节点计数少算 → panic，红线）**：`count_cond_nodes` 把 `C::False`（`wb_rules.rs:259`）与 `C::Day`（`:270`）各计 **1** 节点，但 `compile_cond_inner` 分别展开为 `not(atom(True))` / `not(atom(Night))`（`:307`、`:352`）共 **2** 节点。`all()/not()/combine()` 内为 `assert!(len < MAX_COND_NODES)`（`rules.rs:341-380`，硬 panic，非 `Result`）。合法输入 `Condition::All(vec![Condition::Day; 8])` 计数 1+8=9 ≤ 16 通过检查，展开 1+8×2=17 > 16 → **panic**；探针 `catch_unwind` 实测 `panicked=true`。任何含 ≥8 个 `Day`/`False` 或 `Not(Day)` 组合的合法 `wb_data` 规则都会让 `compile_condition`/`compile_rule_parts` 崩溃（违反 H-11 生产无 panic 红线与「显式报错」契约）。当前内容包仅 1 处 `Day`（`70_myth_undead.ron:59`，且同规则有 `Weather` 先报错），暂未触发。
- **P1-2（`HealthPct`/`Energy` 极性相反）**：旧 IR `RuleAtom::HealthPct(c)` 求值 `c.test(need_to_q12(needs.get(UtilityNeedKind::Health)))`，`UtilityNeedKind::Health` 文档为「健康（越大越需治疗/休息）」（`utility.rs:67-69`）；`RuleAtom::Energy(c)` 求值 `needs.get(UtilityNeedKind::Energy)`，文档「精力（越大越疲惫）」（`utility.rs:65-66`）。而 `wb_data` 的 `EntityCtx.health_pct` 默认 `Q12::ONE`（满血）、`energy` 默认 0.6，内容规则 `HealthPct(Lt(0.30))` 表示「生命 < 30%」、`Energy(Lt(0.5))` 表示「精力 < 50%」（`r33_sated_rest`：饱足后精力低→休息）。`compile_condition` 对 `C::Energy`/`C::HealthPct` 直接位直传（`wb_rules.rs:331-332`），**未反相**。探针实测：`HealthPct(Lt(0.30))` @ health=10% → `wb_data=true, old_ir=false`；`Energy(Lt(0.5))` @ energy=25% → `wb_data=true, old_ir=false`。且集成测试 `tests/ai_dsl_unify.rs:282-285` 用 `need_from_q12(health_pct)` 投影（把「健康度」当「需求」），与 `from_life_needs` 的反相规则矛盾，因测试只覆盖 `Hunger` 而未暴露。正确映射应为 `Energy/HealthPct` 取反比较（如 `Lt(p)→Gt(4096-p)`、`Ge(p)→Le(4096-p)` 等），并补对拍测试。
- **P2-1（`Day→Not(Night)` 不等价）**：`TimeOfDay` 有 `Dawn/Day/Dusk/Night` 四值（`wb_data/src/schema/creature.rs:253-262`）；`Day` 在黎明/黄昏为 false，而编译产物 `Not(Night)` 为 true。探针实测 `TimeOfDay::Dusk`：`wb_data=false, old_ir=true`。旧 IR 无 `Day` 原子，应返回 `UnsupportedCondition("Day")` 而非静默近似。
- **P2-2（`Chance` 掷骰源不同）**：`wb_data` 用上下文 `ctx.roll < p`（`index.rs:1170`）；旧 IR `RuleAtom::Chance` 用 `splitmix64(roll_base ^ 0x4348_414E_4345 ^ rule_rid) >> 52`（`rules.rs:576-580`）——两者概率同分布但**非同一随机源**，同输入不保证同结果（探针 `roll=0` 恰好两侧同为 true，属巧合）；`Chance(p)→RuleCmp::Lt(p)` 方向正确但不可宣称「等价」。
- **P2-3（`PushIntent` 第三参语义）**：`wb_data::Effect::PushIntent(String, Role, u32)` 文档为 `urgency`（`atoms.rs:462-463`）；旧 IR `RuleEffect::PushIntent(RuleIntent, u16)` 文档与 `JobChoice.ttl` 为「TTL（tick）」（`rules.rs:974-975, 2504-2505`）。`compile_effects` 把 `urgency` 直接写入旧 `ttl` 字段（`wb_rules.rs:406-413`）且**丢弃 `role`**；当前 `ttl` 未被 `step.rs` 消费，影响低，但字段语义错位需改名/注释，`role` 丢失应文档化。
- **P2-4**：`compile_condition(&Condition::Not(Box::new(Condition::Day)))` 返回 `Ok`，但产物是 `Not(Not(Night))`（`validate_cond` 拒绝）；探针实测 `compile_condition ok=true, validate=Err("禁止 Not(Not(...))")`。`compile_rule_parts` 会经 `parts.validate()` 兜住，但公开的 `compile_condition` 单独调用会返回非法 `Cond`；应在 `compile_condition` 内做 `validate_cond` 或拒绝 `Not(Day/False)`。
- **P2-5（`Dist` 分数距离边界）**：`wb_data` 以 Q12 距离比较（`q.dist` 可为 9.5 格）；旧 IR `actor.dist` 为整数格（`u16`）。编译要求整数阈值，但主体距离非整数时边界会分歧（如 dist=9.5 格：wb_data `Le(9.0)` false，旧 IR 若截断为 9 则 true）；等价性仅在整数格距离下成立，测试与文档未说明。
- **P2-6（诊断/元数据）**：`Event(name)` 不支持时报 `UnsupportedTrigger("Event(name)")` 丢失具体事件名（`&'static str` 限制）；`tags` 未知名静默忽略（`wb_rules.rs:551-555`）；`wb_data::Source::Variant` 映射为 `Handwritten`（`:560`）、`Derived` 丢失模板名（`:559`）。
- **P2-7（报告/测试覆盖）**：见 §2.2；另外等价测试 `t0_wb_data_rule_compiles_to_compact_ir_with_equivalent_eval` 只覆盖 `Hunger/Tag/Dist/PackSize`，未覆盖 `Energy/HealthPct/Chance/Day/Wounded/Not`，也未覆盖 `PushIntent` 嵌套；报告 §5.1 未披露嵌套 `PushIntent` 丢失与极性差异（仅说 `Age` 量纲/目标侧原子/`Log`）。

---

## 3. 与 main 的兼容冲突（审校要点 ③）

### 3.1 main 在基线后的相关演进

- `2e41d23`（patrol-D r2，stability）改了 `crates/wb_sim/src/ai/{claim,mod,rules,step,utility}.rs`：`MAX_THINK_PERIOD`（utility + mod 导出）、`JobBoard::new_clamped`、`RuleIndex::from_builtin` 不再 `expect`（失败退 `empty()`）、`AiState::new` 防御性钳制（去 panic）。**分支必须保留这些修复**。
- `c451788`（arch-p0-types-unify，**已合 main**）：`wb_data::Q12` 变为 `pub struct ContentQ12(pub wb_core::Q12)` 并 `pub use ContentQ12 as Q12`（`wb_data/src/q12.rs:26-33`），提供 `to_bits()/from_bits()/to_core()/from_core()`；`wb_data/src/index.rs:1091` 等改用 `.to_bits()`。`Phase/Command/FirstDivergence` 亦统一（与 ai 无直接关系）。
- `v0-04/06/17/T1/T4/i6-powers` 等新增模块（`content`/`fauna`/`chronicle`/`powers`/`session`）不引用被改名类型；`wb_sim/src/lib.rs` 根导出与 `ai` 模块结构未变（仅末尾 `use` 注释与 `wb_data as _` 仍存在）。

### 3.2 临时 detached worktree 真实合并实测

在 `game-worktrees/tmp-review-aidsl-merge`（`66ef19a` + `git merge --no-commit main`）：

| 项 | 结果 |
|---|---|
| 文本冲突 | **2 文件**：`crates/wb_sim/src/ai/mod.rs`（`pub use utility::{…}` 块：main 加 `MAX_THINK_PERIOD` vs 分支改名 `UtilityNeeds/UtilityNeedKind/need_from_q12`）；`crates/wb_sim/src/lib.rs`（末尾 `use wb_data as _;` 注释块） |
| 自动合并 | `ai/rules.rs`、`ai/step.rs`、`ai/utility.rs`、`examples/ai_bench.rs` 干净合并；核对结果同时保留 main 的 `MAX_THINK_PERIOD`/`new_clamped`/`RuleIndex::empty()` 与分支的 `UtilityNeeds`/`UtilityNeedKind`/`CompiledRule` 改名 |
| 解冲突后编译 | **失败 30 处（全在 `ai/wb_rules.rs`）**：lib 16 + lib test 14。根因全部是 `wb_data::Q12` 新 newtype：`q.0`/`c.value().0`/`p.0`/`prob.0`/`rule.weight.0` 现为 `wb_core::Q12`（需 `.to_bits()`）；测试 `Q12(4096)` 构造需 `Q12::from_bits(4096)`。`tests/ai_dsl_unify.rs` 的 `Q12(2458)` 等与 `ctx.subject.hunger.0`/`ctx.dist.0` 也需同步 |
| 机械适配后 | 在临时 worktree 做机械替换（生产段 `.0→.to_bits()`；测试 `Q12(x)→Q12::from_bits(x)`、`.0→.to_bits()`）后：`cargo test -p wb_sim --lib --locked ai::` → **65 passed**；`cargo test -p wb_sim --test ai_dsl_unify --locked` → **3 passed**（0.60s）。适配纯机械、无设计变更 |
| 合并后分层 | `duplicate_type_names 40→35`、`watchlist 22→17`、`hollow_edges 4→4`（main 当前 40/22/4；消除 `Cmp/Effect/PeriodicBucket/RuleDef/Trigger` 5 个名字；`Intent` 仍剩 `wb_api` vs `wb_app` 2 处，`NeedKind` 仍剩 `wb_data` vs `life::needs`）；`findings_p0=1` 为 main 既有 `wb_app` default bevy（与分支无关） |

**结论**：分支**不可按现状直接合 main**；需 rebase 到 main → 解 2 处冲突（保留两侧）→ 适配 `Q12`（`to_bits()/from_bits`，仅 `wb_rules.rs` 与 `ai_dsl_unify.rs`）→ 重跑门禁。上述适配已在临时 worktree 验证可行且测试全过。另注意：`arch-p0-types-unify` 已合 main，不再有「先合谁」的问题；在飞分支扫描仅 `examples/ai_bench.rs` 引用旧 `Needs`（合入 main 后自动获得更新），改名清单对在飞分支**无其他机械替换需求**。

---

## 4. 问题清单

### P0（合并阻塞）

| ID | 问题 | 证据 | 修复 |
|---|---|---|---|
| **P0-1** | **合 main 编译失败 30 处 + 2 文件冲突**：分支基线早于 `c451788`（`wb_data::Q12` → `ContentQ12(pub wb_core::Q12)`）与 `2e41d23`（ai stability） | `crates/wb_sim/src/ai/wb_rules.rs:212-216,233,239,244,354,418,424,546,808-876`；`tests/ai_dsl_unify.rs:67,81-91,238-247,282-292`；合并冲突 `ai/mod.rs:73-81`、`lib.rs:164-173` | rebase 到 main；`ai/mod.rs` 合并 `MAX_THINK_PERIOD` + 改名导出；`lib.rs` 保留 main 注释并去掉 `use wb_data as _;`；`wb_rules.rs` 生产/测试与 `ai_dsl_unify.rs` 改 `.to_bits()` / `Q12::from_bits(..)`；保留 main 的 `new_clamped`/`empty()`/`MAX_THINK_PERIOD` |

### P1（重要，建议合并前同批修）

| ID | 问题 | 证据 | 修复 |
|---|---|---|---|
| **P1-1** | `compile_condition` 对 `Day`/`False` 节点计数少算 1 → `all()/not()/combine()` 断言 **panic**（合法输入 `All([Day;8])` 实测 panic）；违反 H-11 与显式错误契约 | `wb_rules.rs:255-301`（`False` 计 1、`Day` 计 1）vs `:303-359`（展开为 2 节点）；`rules.rs:341-380` `assert!(len < MAX_COND_NODES)`；探针 `panicked=true` | `count_cond_nodes` 对 `False`/`Day` 计 2（或改 `not`/`combine` 返回 `Result`/先构造再校验）；补 `All([Day;8])` 负例测试；`compile_condition` 出口加 `validate_cond` |
| **P1-2** | `compile_condition` 的 `Energy`/`HealthPct` 与旧 IR 原子**极性相反**；等价测试用错误投影掩盖 | `wb_rules.rs:331-332`；`rules.rs:564-565`（测 `UtilityNeeds` 需求，越大越差）；`utility.rs:65-69`；`tests/ai_dsl_unify.rs:284`（`need_from_q12(health_pct)` 未反相）；探针 `wb_data=true / old_ir=false`（Health 10%、Energy 25%） | `Energy/HealthPct` 编译时取反比较（`Lt(p)→Gt(4096-p)`、`Le(p)→Gt(4096-p-1)`、`Gt(p)→Lt(4096-p)`、`Ge(p)→Le(4096-p)`、`Eq` 反相），或直接在旧 IR 增加「正向」原子；测试投影改用 `from_life_needs` 同口径并补 `Energy/HealthPct` 对拍 |
| **P1-3** | `ContentRuleSet::intents_for` 只扫 `then` 顶层，9/49 条含 `PushIntent` 的内容规则静默丢意图且无 `unmapped`；与 `compile_effects` 对 `Chain` 展平的行为不一致 | `wb_rules.rs:752-787`（仅顶层 `if let Effect::PushIntent`）；探针：`rules_with_any_push=49, with_intent=32, with_unmapped=8, silent=9`（名单见 §2.2） | 递归遍历 `If/Chain/ForEach/Choose/Chance/Once/WithCooldown/PickNeighbor` 提取 `PushIntent`（`If` 两分支、`Chain`/`Choose` 全部），至少把嵌套项显式计入 `unmapped`/诊断；补 9 条内容规则用例 |

### P2（改进项）

| ID | 问题 | 证据 |
|---|---|---|
| **P2-1** | `Day→Not(Night)` 在 `Dawn/Dusk` 不等价（`TimeOfDay` 四值）；应报 `UnsupportedCondition("Day")` | `wb_rules.rs:352`；`schema/creature.rs:253-262`；探针 Dusk：`wb=false, old=true` |
| **P2-2** | `Chance` 两侧随机源不同（`ctx.roll` vs `splitmix(rule_rid)`），仅概率同分布，不可宣称等价 | `wb_rules.rs:354`；`rules.rs:576-580`；`index.rs:1170` |
| **P2-3** | `PushIntent` 第三参 `urgency` 写入旧 IR `ttl` 字段且丢弃 `role`；字段语义错位 | `wb_rules.rs:406-413`；`rules.rs:974-975,2504-2505`；`atoms.rs:462-463` |
| **P2-4** | `compile_condition(Not(Day))` 返回 `Ok` 但产物 `Not(Not(Night))` 非法（仅 `compile_rule_parts` 的 `validate()` 兜住） | `wb_rules.rs:307,352,362-368`；探针 `ok=true, validate=Err` |
| **P2-5** | `Dist` 等价仅在整数格距离成立；主体距离非整数时 `wb_data` Q12 比较 vs 旧 IR 整数 `actor.dist` 边界分歧 | `wb_rules.rs:236-245`；`rules.rs:567`；探针/静态 |
| **P2-6** | 诊断/元数据：`Event(name)` 错误丢失事件名；未知 `tags` 静默忽略；`Variant→Handwritten`、`Derived` 丢模板名；`from_parts` 可错配三件套；`urgency` 溢出两条路径不一致（钳制 vs 报错）；`intents_for` 每条意图 clone `rule_id: String` | `wb_rules.rs:380-382,551-561,702-712,763-772` |
| **P2-7** | 报告/测试覆盖不实：编译产物实为 **9 / 95**（非 8/96）；「51 条件 + 51 动作」实为仅条件求值 + 仅映射 `PushIntent`（`wb_data` 无效果执行器）；「量纲等价」未覆盖 `Energy/HealthPct/Day/Chance`；等价测试只测 `Hunger/Tag/Dist/PackSize`；§5.1 未列嵌套 `PushIntent` 与极性差异 | `docs/ARCH_AI_DSL_UNIFY_REPORT.md:44-50,65-71,105`；探针 `COMPILE_REPORT compiled=9 skipped=95` |
| **P2-8** | 无 `ContentRuleSet::query`/104 规则性能基准或实测；`match_event` 复用 `pair_cache` 共享可变缓存（并发/重复查询仅 `cache_hit` 差异）；P0-4 仅部分闭环（44 条 `RULES` 保留、`AiState` 仍用旧 `RuleIndex`、`freq.ron` D2 未动） | `wb_rules.rs:739-749`；报告 §5.1 已披露后两项；无 bench 文件/数字 |

---

## 5. 评分与合并建议

| 维度 | 分数 | 说明 |
|---|---:|---|
| 统一真实性（改名/去重/分层） | 8.5 | 10 项改名 + 模板来源真实落地；34→28、27→21、7→6 独立复现；旧行为零变化 |
| 语义正确性（桥/编译/映射） | 6.0 | `ContentRuleSet` 委托 `match_event` 正确；但 `Energy/HealthPct` 极性反、`Day/False` 计数 panic、嵌套 `PushIntent` 丢失、`Day/Chance/Dist` 近似过度宣称 |
| 测试与门禁 | 7.5 | 65+3+61 套件 1803 全过、fmt/clippy 干净；但等价测试覆盖窄且投影错误，编译产物 9/95 未钉住，无 bench |
| main 兼容性 | 5.0 | 需 rebase + 2 冲突 + 30 处 Q12 编译修复；机械可解（临时 worktree 已验证适配后 65+3 全过） |
| 报告与文档 | 6.5 | 结构清晰、未做项/派生任务诚实；但「51 动作」「8/96」「量纲等价」失实，遗漏嵌套与极性 |
| **总评** | **6.8/10** | **有条件通过；需 rebase 适配 + 修 P0-1 与 P1×3 后合并** |

**合并建议（按序）**
1. rebase 到 `main@4f5525d`（或更新）；解 `ai/mod.rs`（`MAX_THINK_PERIOD` + 新导出）与 `lib.rs`（保留 main 注释、去 `use wb_data as _;`）；确认 `rules/step/utility` 自动合并保留 main 的 `new_clamped`/`RuleIndex::empty()`/`MAX_THINK_PERIOD`。
2. 适配 `wb_data::Q12` 新 newtype：`wb_rules.rs` 生产段 `.0→.to_bits()`；测试 `Q12(x)→Q12::from_bits(x)`；`tests/ai_dsl_unify.rs` 同步（已实测机械可行）。
3. 修 P1-1（`count_cond_nodes` 计 2 + `validate_cond` 兜底 + 负例测试）、P1-2（`Energy/HealthPct` 反相 + 修测试投影 + 对拍）、P1-3（递归提取嵌套 `PushIntent` 或显式诊断）。
4. 同步修报告：9/95、去掉「51 动作」表述、标注 `Day/Chance/Dist/urgency` 非等价、补嵌套限制与派生任务。
5. 重跑 `cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace --locked`、`check_layering.mjs`；预期合并后 `duplicate_type_names 35`、`watchlist 17`。

---

## 6. 证据索引与只读声明

- 分支：`E:/新worldbox项目调查/game-worktrees/arch-ai-dsl-unify` @ `66ef19a`（`git status` 干净；基于 `b26aa54`；未合）。
- 分支源码：`crates/wb_sim/src/ai/wb_rules.rs`（1-975）、`ai/rules.rs`（`RuleIntent` 844-925、`RuleEffect` 973-987、`eval_atom` 560-583、`validate_rule` 1025-1062、`not/combine` 341-380、`RuleIndex::select_job` 2326-2356）、`ai/utility.rs`（60-205）、`ai/life.rs`（77-214）、`ai/mod.rs`、`ai/step.rs`、`crates/wb_sim/src/lib.rs:128-130`、`crates/wb_sim/examples/ai_bench.rs`、`crates/wb_sim/tests/ai_dsl_unify.rs`、`docs/ARCH_AI_DSL_UNIFY_REPORT.md`。
- `wb_data`（分支=main 除 Q12 外）：`crates/wb_data/src/index.rs:1090-1099,1132-1170,1224-1310`、`dsl/atoms.rs:31-95,128-176,195-262,462-463`、`schema/rule.rs:21-50`、`schema/creature.rs:253-262`；main `crates/wb_data/src/q12.rs:26-70`。
- main：`4f5525d`；相关提交 `2e41d23`（ai stability）、`c451788`（arch-p0-types-unify，已合 main）。
- 度量 JSON（临时）：`/tmp/layering-base.json`（34/27/7）、`/tmp/layering-aidsl.json`（28/21/6）、`/tmp/layering-main.json`（40/22/4，P0=1 既有）、`/tmp/layering-merge.json`（35/17/4）；测试日志 `/tmp/review-aidsl-ws.log`、`/tmp/review-aidsl-clippy.log`、`/tmp/review-probe.log`、`/tmp/review-merge-ai-dsl.log`、`/tmp/review-merge-ai-lib.log`。
- 临时 worktree `tmp-review-aidsl-base`、`tmp-review-aidsl-merge` 及 `E:/rust/target-review-aidsl*` 均已删除；**未改原分支/worktree/main 任何源码，未合并、未推送、未提交**。
