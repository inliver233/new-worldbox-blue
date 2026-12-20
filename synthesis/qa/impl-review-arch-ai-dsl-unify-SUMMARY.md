# `arch-ai-dsl-unify`（P0-4 统一）· 独立审校摘要（任务 `review-arch-ai-dsl-unify`）

**结论：有条件通过｜总评 6.8/10｜P0×1 / P1×3 / P2×8｜不可按现状直接合并 main（需 rebase 到 main：解 2 处冲突 + 适配 `wb_data::Q12` 新 newtype 共 30 个编译错误；建议同批修 3 个 P1）。** 详版 `synthesis/qa/impl-review-arch-ai-dsl-unify.md`。

**对象**：`feat/arch-ai-dsl-unify @ 66ef19a`（worktree `game-worktrees/arch-ai-dsl-unify`，基线 `b26aa54`，未合；审校时 main=`4f5525d`，领先 95 提交）。交付：`ai/{rules,utility,life,step,mod}.rs` 改名与映射、新增 `ai/wb_rules.rs`（975 行）、`tests/ai_dsl_unify.rs`、`lib.rs` 去 `use wb_data as _;`、`docs/ARCH_AI_DSL_UNIFY_REPORT.md`。

**声明核对（独立复跑，全部 ✅）**：盘点 11 项 / 改名 10 项（`RuleDef→CompiledRule`、`Trigger→RuleTrigger`、`Effect→RuleEffect`、`Intent→RuleIntent`、`Cmp→RuleCmp`、`CondAtom→RuleAtom`、`PeriodicBucket→RulePeriodicBucket`、`NeedKind→UtilityNeedKind`、`Needs→UtilityNeeds`、`LifeEventKind→MacroLifeEventKind`）+ `RuleSource::Template` 真实；`check_layering` 基线 `b26aa54` 34/27/hollow 7/P0=0 → 分支 **28/21/hollow 6/P0=0**；旧路径行为零变化（main 版按改名表归一化后 diff 仅增无逻辑删改）；ai 单测 **65 passed**、集成 **3 passed**、workspace **61 套件 1803 passed / 0 failed / 14 ignored**；`cargo fmt --check` 与 `cargo clippy --workspace --all-targets -- -D warnings` 通过。`RuleIntent→wb_api::Intent` 9 类白名单映射、`UtilityNeeds::from_life_needs` 极性、`MacroLifeEventKind` 双向映射均与文档一致；全 40+ 本地分支扫描仅 `examples/ai_bench.rs` 引用旧 `Needs`（改名影响面确认）。**报告数字小误**：编译产物实测 **9 compiled / 95 skipped**（8 模板 + `r33_sated_rest`），非报告「8/96」；「51 条件 + 51 动作」实为仅条件求值 + 仅映射 `PushIntent`（`wb_data` 无效果执行器）。

**main 兼容（临时 detached worktree 实测，已删除）**：
- 冲突 **2 文件**：`ai/mod.rs`（main 加 `MAX_THINK_PERIOD` vs 分支改名导出）、`lib.rs`（末尾 `use` 注释块）；`rules/step/utility` 自动合并，保留 main `2e41d23` 的 `MAX_THINK_PERIOD`/`JobBoard::new_clamped`/`RuleIndex::empty()` 与分支改名。
- **P0-1**：main `c451788`（已合）把 `wb_data::Q12` 改为 `ContentQ12(pub wb_core::Q12)`；解冲突后 **30 个编译错误**（lib 16 + lib test 14，全在 `ai/wb_rules.rs`：`q.0`/`c.value().0`/`p.0`/`prob.0`/`rule.weight.0` 需 `.to_bits()`，测试 `Q12(x)` 需 `Q12::from_bits(x)`；`tests/ai_dsl_unify.rs` 同步）。临时 worktree 机械适配后实测 `ai::` **65 passed**、`ai_dsl_unify` **3 passed**。
- 合并后分层：`duplicate_type_names 40→35`、`watchlist 22→17`、`hollow 4→4`（`Intent` 仍剩 `wb_api` vs `wb_app`；`NeedKind` 仍剩 `wb_data` vs `life::needs`）；main 既有 `P0=1`（`wb_app` default bevy）与分支无关。

**问题**：
- **P1-1（panic）**：`count_cond_nodes` 把 `Day`/`False` 计 1 节点，编译展开为 `not(atom(..))` 2 节点；`All([Day; 8])` 计数 9≤16 但展开 17>16 → `not()/combine()` `assert!` **panic**（探针实测 `panicked=true`）；`compile_condition(Not(Day))` 还返回非法 `Not(Not)`（仅 `compile_rule_parts` validate 兜住）。违反 H-11。
- **P1-2（极性反）**：旧 IR `Energy`/`HealthPct` 测 `UtilityNeeds` 需求（越大越差），`wb_data` `energy`/`health_pct` 越大越好；`compile_condition` 直接位直传未反相。探针实测 `HealthPct(Lt(0.30))` @10% 与 `Energy(Lt(0.5))` @25% 均 `wb_data=true / old_ir=false`。等价测试 `ai_dsl_unify.rs:284` 用 `need_from_q12(health_pct)` 未反相掩盖（且只测 `Hunger/Tag/Dist/PackSize`）。
- **P1-3（静默丢意图）**：`ContentRuleSet::intents_for` 只扫 `then` 顶层 `PushIntent`；真实 104 规则中 49 条含 `PushIntent`，32 条有意图、8 条进 `unmapped`、**9 条静默为 0**（`r12_mythic_roar/r14_hazard_panic/r16_parent_protect/r17_herd_ring/r18_sentinel_alarm/r20_swarm_defend/r21_pack_rally/r41_mishandled_abandon/r75_myth_lowfly_fear`，均在 `ForEach/If/Chain` 内）；合成 `If(True, PushIntent("hunt"), NoOp)` 实测 `intents=0, unmapped=0`。
- **P2×8**：`Day→Not(Night)` 在 Dawn/Dusk 不等价（探针 Dusk `wb=false/old=true`）；`Chance` 随机源不同（`ctx.roll` vs `splitmix(rule_rid)`）；`PushIntent` 第三参 `urgency` 写入旧 IR `ttl` 字段且丢 `role`；`Dist` 非整数格边界；`compile_condition` 不校验 `Not(Not)`；诊断（`Event(name)` 丢名、未知 tags 忽略、`Variant→Handwritten`、`from_parts` 可错配、`urgency` 溢出不一致、`rule_id` clone）；报告失实（9/95、51 动作、量纲等价、嵌套未披露）；无 104 规则 bench/实测、P0-4 仅部分闭环（44 `RULES` 保留、`AiState` 未切、`freq.ron` D2 未动，报告已披露）。

**合并建议**：rebase main → 解 2 冲突（保留两侧）→ `Q12` 机械适配（`.to_bits()`/`Q12::from_bits`）→ 修 P1-1/2/3 → 同步修报告 → 重跑 fmt/clippy/workspace 测试/`check_layering`。临时 worktree 与 target 目录均已清理；未改原分支/main，未合并、未推送。
