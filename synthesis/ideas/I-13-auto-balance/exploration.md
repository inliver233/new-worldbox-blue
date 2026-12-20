# I-13 探索报告：Auto-Balance / 模拟驱动内容调参与程序化内容生成

> - 议题：I-13（天马行空实验室）｜阶段：exploration｜日期：2026-12-21
> - 范围：回答「如何用自动化模拟（headless 批量跑场景 / 多 seed / 参数扫描 / 进化搜索）来校准生物·规则·神力参数与生成新内容变体，让『世界活起来』、内容平衡可回归，并且生成结果可审校、可回滚（内容版本 / 哈希 / 许可 / AI 披露）」。产出三轨方案：**Track A 调参闭环（SimTune）**、**Track B 内容候选管线（Content Forge）**、**Track C 平衡回归门禁（Balance Gate）**；外加与本项目 I-03/I-05/I-06/I-08/I-10/I-12 的边界、成本与风险、V0/V1/V2 分阶段建议与辩论题。
> - 本地锚点（文档仓 `E:/新worldbox项目调查/参考项目`）：`synthesis/ideas/README.md`；`synthesis/ideas/IDEAS_REGISTRY.md`；`synthesis/ideas/I-08-evolution-lab/verdict.md`（B 分阶段：P0 只读观察台 / P1 条件实验档 LabProfile / P2 铸造器门控；EVO 默认关）；`synthesis/ideas/I-12-logic-swap/exploration.md`（逻辑槽位 + A/B 三档 T0/T1/T2 + `wb_headless ab`）；`synthesis/ideas/I-05-living-world-director/verdict.md`（LLM 仅可选出书人声音、默认关、Narrative 不入 `world_hash`）；`synthesis/qa/content-balance-review-SUMMARY.md` 与 `content-balance-review.md`（平衡成熟度 6.0/10；P0×2 / P1×19 / P2×12；行 299 V0 体验风险；行 325 P0-2 fire/meteor；行 332 P1-2 rain）；`synthesis/qa/content-playability-review-SUMMARY.md`（6.8/10）；`synthesis/blueprint/V1_SCOPE_PLAN.md`（V1-P13 内容门禁、V1-P14 可扩展性演练、D-V1-03 神力 20→全谱、D-V1-04 守 40 T0 物种 + 26 生境、batch2 冻结）；`synthesis/blueprint/GAME_DEV_REQUIREMENTS-SUMMARY.md`（§2 F-01…F-196、NFR-19 性能回归门禁、F-171 BenchReport、F-34 `--eco-run`）；`CLAUDE.md` D43/D48/D49/D50/D51；`web_refs/idea-i13-autobalance/SOURCES.md`（W13-01…W13-58，2026-12-21 抓取）。
> - 本地锚点（游戏仓 `E:/新worldbox项目调查/game`，只读快照：main `01bda43`「merge(sim): V0-T2 SimSession real section save/restore + WBH2 world_hash」；另只读参考了在飞 worktree `game-worktrees/v0-T7-port`（`6a8d828` 神力编号修正）、`game-worktrees/life-births`（`97e5605` WIP 生命平衡）、`game-worktrees/content-balance-v0`（`1dd85fc` WIP 神力生命周期）——均为 2026-12-21 只读快照，未合并、可能继续前进）：
>   - `crates/wb_headless/src/`：`scenario_file.rs`（`ScenarioFile` `:360`、`PhaseSpec` `:184`、`CheckSpec` `:256`）、`runner.rs::execute_scenario` `:468`（产物 `metrics.json/trace.jsonl/events.jsonl/events.log/summary.txt/asserts.txt/manifest.json`）、`scenario_runner.rs::run_scenario_check` `:1140`、`driver_capabilities` `:577`（当前恒返回空集）、`bench.rs::run_bench` `:336`、`longrun.rs::execute_longrun` `:1199`、`extract_live_entities` `:1162`（按 `live_entities|population|entities` 取数）、预算 `TIER-01` 2.0/4.0 ms（512²）与 `TIER-02` 4.0/8.0 ms（1024²）（`longrun.rs:151-159`）、`real_driver.rs`（`fnv1a_16` `:63`、`map_power_command` `:80`、`power_id = (fnv1a_16(name) % 4000) + 1` `:96`、`center` 只读 `x`/`y` `:97-98`、`metrics()` `:290`）、`json.rs`（零依赖 `JsonValue`）、`lib.rs`（导出 `execute_scenario`/`execute_longrun`/`run_bench`/`RealDriver`/`CheckObservation` 等）。
>   - `crates/wb_headless/scenarios/`：`v0_slice.ron`（1024²/seed 3271/240 tick/6 阶段/19 断言/`checkpoints [0,120,240]`）、`first-minute.ron`（512²/120 tick/13 断言）。
>   - `crates/wb_sim/src/`：`session/host.rs`（`SimConfig` `:95`；`SimSession::new` `:431`；`from_world_inner` `:506` 用夹具 `LifeSystem::new` `:529` 与 `PowerRegistry::builtin()` `:548`；`from_bootstrapped` `:634`；`apply_command` `:1031`；`resolve_power_op` `:1438`）、`session/ports.rs`（`system_as` `:58`、`life_state` `:77`、`econ_state` `:72`、`ai_state` `:82`）、`session/bootstrap.rs`（`INITIAL_HOUSEHOLD_FOOD = 8` `:94`、`spawn_one_household` `:1059` 成人 18–40 岁、`household_range` 默认 3–6 户/处、`pregnancy_ticks = 300` 等）、`session/systems.rs`（`LifeSystem::new` `:268` 夹具随机投放、无户、`born_tick = 0`、`lifespan = 70`）、`life/mod.rs`（`LifeConfig` `:138` 默认 `pregnancy_ticks: 300` `:201`、`postpartum_ticks: 200` `:202`、`base_fertility_q12: 184` `:203`、`min_food_for_conception: 6` `:204`、`birth_food_cost: 2` `:205`、`step_needs` `:459` 进食 `food_store -= 1` `:511`、`step_mood`/`sub_period = health_period.max(period)` `:618`、`step_health` `:701`、`step_repro` `:835`、`try_conceive` `:891`、`LifeState` 字段 `:261-300`、`LifeStats` `:220-258` 含 `births/deaths/birth_blocked/disease_infections/…`）、`life/events.rs`（`fertility_q12` `:446`、`birth` `:529`）、`life/needs.rs`（`EAT_ENTER_Q12 = 2253`、`MEAL_BASE_Q12 = 2458`、`HUNGER_RATE_LIGHT_Q12 = 41`、`meal_drop_q12` `:215`、`Needs::step` `:365`）、`life/health.rs`（`HEALTH_STARVE_DAMAGE_Q12 = 41` `:53`、`HEALTH_AGE_DAMAGE_Q12 = 41` `:55`、`health_delta_per_tick` `:530`）、`powers/registry.rs`（`POWER_DEFS: [PowerMeta; 52]` `:154`、`builtin_id` `:1487`、`by_name` `:1585`、`from_wb_data_defs` `:1629` 只覆盖元数据不换 handler）、`powers/runtime.rs`（`gate_check` `:649`、`apply_power_inner` `:831`）、`observatory/`（只读观察台 `Observatory` + `export_json`）、`phase.rs`（`DAY_TICKS = 240`、`TICKS_PER_YEAR = 400`）。
>   - `crates/wb_data/src/`：`validate.rs::validate_all` `:3931`、`hash.rs`（`data_hash`/`rule_hash`）、`load.rs::load_dir` `:1770`、`source.rs::DirContentSource`。
>   - `crates/wb_mod/src/manifest.rs`（`ModManifest` 含 `version/api_version/game_version/data_schema/depends/patches/trust/signature/authors/license/homepage`；无 `ai` 披露字段）、`crates/wb_app/src/ui/powers.rs`（`V0_POWERS` 12 项 `power_id_by_name` `:91`）。
>   - `content/`：`manifest.ron`（`content_version: "0.1.0"`、`generated: "2026-12-17"`、141 文件 / 841,919 B / 101 物种 / 96+8 规则 / 26 群系 / 52 神力 / 16 商品 / 12 配方 / 13 天气 / 14 灾害 / 20 建筑 / 12 科技 / 13 职业 / 117 tags）、`schema.ron`、`registry.ron`（117 tags）、`powers.ron`（fire `:218` `cooldown_ticks: 0` / `max_radius: 38`；meteor `:283` `cd 60`；rain `:88`）、`creatures/batch1/01_deer.ron`、`rules/10_predation.ron`；`tools/`（`check_content.mjs` 1,599 行、`check_batch2.mjs` 689、`check_ron_balance.mjs`、`recompute_prey_of.mjs`、`author/{build_pack,build_manifest,build_lore,data_creatures,data_rules,data_world}.mjs` 合计 ~4,900 行）；README 注明无 license/credits/provenance 文件、无 `ai` 披露字段。
>   - `docs/V0_18_SOAK_LONGRUN_REPORT.md`（真实内核实测：512² 2000 tick `auto`（sim）`gen.ms` 269.7 ms、`wall_ms` 1945.1 ms（1028 tick/s）、`step_ms` P50 0.0175 / P95 0.0375 / P99 44.15 ms、`live_entities 64 → 0`、`events_total = 20`；1024² 2000 tick `wall_ms` 11672.3 ms、`gen.ms` 2659 ms、`live_entities 64 → 0`；P99 尖峰 2% 规律性出现 → 性能门禁 FAIL 的真实线索）；`scripts/soak.mjs`（643 行，零依赖 Node 汇总器，可借鉴其 CLI 调用 + JSON 汇总 + 诚实门禁口径）；`scripts/verify_v0.mjs`（3,884 行）；`scripts/verify.config.json`（第三方依赖白名单：`arrayvec/bitflags/cfg-if/proc-macro2/quote/ron/serde/serde_core/serde_derive/syn/typeid/unicode-ident`）。
>   - 在飞 worktree 只读快照：`v0-T7-port`（`RealDriver` 改用 `wb_sim::builtin_id(name)` 修 PowerId 下标口径；`v0_slice`（`--driver sim`）19/19 PASS、`first-minute` 13/13 PASS；`births_observed`/`deaths_observed` 当时来自 `FaunaSystem::last_events()`）；`life-births`（WIP：家庭觅食 `FORAGE_PERIOD_TICKS=40` / `FORAGE_YIELD_PER_ADULT=2` / `MAX_HOUSEHOLD_FOOD=60`、火种长辈与推定孕期、夹具户、life→story 事件桥；自测 bootstrapped 1024² 240 tick 人口 54→57（出生 7、死亡 4 全 Aged、饿死 0），fixture 512² 64 人 240 tick 64→70（出生 11、死亡 5 全 Aged））；`content-balance-v0`（WIP：fire 燃料/时长/上限 4096 燃格、rain 削弱、lightning_storm 8 道 + 25% 伤、quake/meteor 加深下沉与击倒树、半径钳到 max_radius≤64、cd/信仰成本、bless/curse/heal 效果）。
> - 外部资料：`web_refs/idea-i13-autobalance/SOURCES.md`（W13-01…W13-58，全部 2026-12-21 抓取；`raw/` 下 50 份快照与 `raw/openalex_results.json` 165 条去重作品；`scripts/openalex_search.py`、`scripts/show_abstracts.py`）。未 clone 任何仓库，未运行被调研项目。
> - 证据口径：代码/文档锚点写 `文件:行号`；网页写 URL＋抓取日期＋W13-nn；推断标 `[推断]`、归纳标 `[归纳]`、项目自述标 `[自述]`、未核验标 `[待验证]`、估算标 `[估算]`/`[推算]`。术语沿用《新世界盒》统一口径（逻辑刻 tick、`DAY_TICKS=240`、`TICKS_PER_YEAR=400`、`SimSession`、`world_hash`/`StateHash`、`content_hash`/`data_hash`/`rule_hash`、`ScenarioFile`、`CheckSpec`、`RealDriver`、`Observatory`、`LabProfile`、`balance_report.json`/`balance_budget.json`）。

---

## 0. 结论速览（先给判断，后文给证据）

**一句话结论**：I-13 不是要做一个「AI 自动改游戏」的黑箱，而是把**已经散落在 `wb_headless`（scenario / bench / longrun / dual）、`wb_sim::observatory`、`content/tools/*.mjs`、`content/tools/author/*.mjs` 与 `wb_data::validate` 里的现成能力**串成一条**离线、只读、可复现、结果可审校可回滚**的「模拟驱动调参 + 候选内容生成 + 平衡回归」流水线：**搜索发生在离线工具里（Node/Python 或 `wb_headless` 批量子命令），写回只经过「自动闸 → 模拟 smoke → 独立审校/主进程裁决 → PR + 清单哈希 + provenance/AI 披露 → 可一键回滚」**；运行时确定性、单步 4 ms 预算、`world_hash` 口径与 R0 分层**一字不动**。

### 0.1 五条关键判断

1. **调参之前先修「尺子」和「结构」，否则搜索只会把 bug 调成「看起来能跑」**。当前实测 `SimSession` 240 tick 人口 64→0，静态推算的根因不是某个数值偏了 10%，而是三处结构缺陷叠加：夹具路径 `LifeSystem::new` 投的是「无户、无粮、`born_tick = 0`」的 64 个孤立个体（`session/systems.rs:268-290`、`host.rs:529`），`step_needs` 只在 `!home.is_none()` 时才进食（`life/mod.rs:500-513`）→ 永不进食 → 饥饿 100 tick 顶到 4096、每 40 tick 子步扣 41×40 健康 → 约 tick 220 全部饿死；而 `bootstrap` 户只有 18–40 岁成人、无长辈，`pregnancy_ticks = 300` 超过 240 tick 观测窗，40 tick 受孕抽样期望约 890 tick 一次（`184/4096 ≈ 4.5%/次`），窗口内自然出生必为 0；`LifeState.events` 又无人入账（`life-births` WIP 笔记已给出同一诊断，并在结构修复后报告 54→57 / 64→70）。**因此 I-13 的 V0 次序是：先把指标与批量 runner 做出来（量出问题），让结构修复任务把人口盘活，再用 SimTune 校准参数并锁回归**；反过来用参数搜索去掩盖结构缺陷是反模式。
2. **「平衡」不是单一分数，而是「硬约束 + 目标区间 + 多目标 + 跨种子稳健性」**。业界与学术的共识是：单目标优化必然过拟合（W13-23 明确指出必须 multi-objective；W13-26/28/47/48 反复强调噪声、昂贵评估、可迁移性）。对《新世界盒》落地为：**硬约束**（不变量 `audit_violations == 0`、无 `SystemErrors`、不崩溃、性能预算不退化）→ **目标区间**（人口曲线带、出生/死亡率、神力 Δ 效果带、配方价值比 0.9–1.1×、物种种群带）→ **稳健性**（训练 5 seed 中位数 + 留出 5 seed 同向）→ **改动幅度惩罚**（越小越好，避免「为过闸改 40 个数」）。
3. **搜索算法按「评估成本 × 维度 × 噪声 × 可解释性」阶梯选型**：1D/低维参数先做**网格扫描/坐标下降**（可解释、可画曲线）；3–12 维连续参数用**随机搜索/拉丁超立方 → (μ+λ) 进化 / CMA-ES-lite → TPE 贝叶斯优化**；需要「多样性候选」时用 **MAP-Elites 存档**（W13-34/35）；**不引入 RL 训练、不引入在线遥测、不引入新第三方依赖**：游戏仓第三方白名单只有 `arrayvec/bitflags/cfg-if/proc-macro2/quote/ron/serde*/syn/typeid/unicode-ident`（`scripts/verify.config.json`），搜索器要么是零依赖 Rust（`std::thread` 进程内分片），要么是 `content/tools/` 下的零依赖 Node 脚本，重量级（optuna/nevergrad，均 MIT，W13-50/51）只在**离线实验/研究**中用，不入仓、不进门禁。
4. **LLM 只做「候选起草者 + 文案助手」，永不做裁决者、永不直接写 RON、永不在运行时生成**：Stellaris 的 Dev Diary #444（W13-10）给出业内最清晰的界线——「直接生成的 AI 内容达不到上线质量门槛，因此不入游戏」，LLM 只用于事件脚手架、原型、文档、脚本维护，且**文本与事件流始终由内容设计师把关**，并自 The Machine Age 起每个版本都带 AI 声明；学术侧 LLMaker/function calling（W13-41）、文法约束解码（W13-42）说明「用结构化工具/语法约束保证一致性」是缓解幻觉的正解，LLM-as-judge 的 agreement 指标（W13-53）则提醒「用 LLM 当裁判必须先量它与人的一致率」。本项目落法：LLM 输出 **JSON 候选规格**（schema 校验）→ 确定性 renderer 产出 RON → `wb_data::validate_all` + `check_content.mjs` + 模拟 smoke + 独立审校子进程 → 主进程裁决；每条 AI 参与的内容在 provenance 中登记工具、prompt 摘要、人工改写说明；Steam Content Survey 的 Pre-Generated 披露口径（W13-16）预留在 `content/PROVENANCE` 扩展里；在线 Live-Generated 生成驳回（与 I-05 裁决「LLM 仅可选、默认关、Narrative 不入 world_hash」一致）。
5. **V0 只做最小的三件事，且不占 V0 冻结资源（D43/D48）**：① 一个**零依赖 Node 的批量评估脚本** `content/tools/balance_sweep.mjs`（或 `wb_headless` 已有 `scenario/longrun --json` 的外层编排），跑「种子 × 场景」矩阵并输出 `balance_report.json`（人口曲线、出生/死亡、事件、神力 Δ）；② 一条**平衡 smoke 门禁断言**（`population_min ≥ 1` 且 240 tick 内有出生与死亡各 ≥1：直接承接 `v0_slice.ron` 里已有 `births_observed`/`deaths_observed`/`bootstrap_population` 三条 `requires_driver: real` 的断言在 `v0-T7-port` 修正后已被 `RealDriver` 真实求值的事实）；③ 一份**可调参数清单** `content/tools/author/tunables.json`（首版只覆盖 V0 8 神力 + 生命 6 个参数 + 4 个爆炸繁殖种），由 `content-balance-v0`/`life-births` 两个在飞分支修完后用 SimTune 跑一次 1D 扫描复核。**V1** 才做 `wb_headless sweep` 子命令、`Balance Gate` 进 `verify_v1 --lite`、Content Forge 候选包 7 关管线；**V2 门控**才谈 MAP-Elites 多样性库、LLM 文案批量起草、社区投稿候选包。

### 0.2 采纳建议速览

| 阶段 | 做什么 | 契约影响 | 预估成本 `[估算]` | 建议 |
|---|---|---|---|---|
| **V0（现在～M9 关闭）** | ① `balance_sweep.mjs`（零依赖 Node：调 `wb_headless scenario/longrun --driver sim --json`，多种子并跑、汇总 `balance_report.json`、与 `baseline.json` 对比漂移）；② 平衡 smoke 断言（人口不归零 + 240 tick 内 births≥1、deaths≥1 + events≥1；复用 `v0_slice.ron` 现有断言，不新增 Rust 断言类型）；③ `tunables.json` + 首轮 SimTune 复核（V0 8 神力 cd/radius/strength、生命 6 参数、4 个爆炸繁殖种密度上限、6 个巨型种 HP）——**在 `content-balance-v0` / `life-births` 结构修复合入后执行**；④ 在 `content/tools/README` 约定「候选包目录 `content_candidates/<id>/` + 不得直接改 `content/`」 | 零 R0 改动；不改 `wb_sim`/`wb_data`/`wb_headless` 的公开类型；`content_hash`/`world_hash` 口径不变；无新依赖 | 2–3 人日（脚本 1–1.5 + 参数清单与扫描 0.5–1 + 文档 0.5） | **采纳**（作为内容平衡修复的验证工具，不占 V0 新派资源） |
| **V1（V0/M9 关闭后；V1-P13/V1-P14 门控内）** | ① `wb_headless sweep` 子命令（Rust 进程内批量：`std::thread` 分片 N 个 `SimSession`，读 `tunables.json` 覆盖层，输出 `sweep_report.json`；支持网格 / 随机 / (μ+λ) / TPE-lite 四种采样器）；② `wb_balance_gate.mjs` 进 `verify_v1 --lite`（3 种子 × 240/4000 tick 人口带、神力 Δ 带、配方价值比、物种种群带；漂移 > 阈值 → FAIL/WARN）；③ Content Forge 7 关管线（模板/数值扰动生成器 + 可选 LLM JSON 起草；`wb_data` 校验 + `check_content` + 模拟 smoke + 独立审校）；④ `content/PROVENANCE.ron`（来源/许可/AI 披露/审校人/版本号）；⑤ `wb_mod` 之外的候选包评审流（不入 `wb_mod` 运行时） | 零 R0 改动；`content_hash` 因内容版本 bump 而变（预期内，金值随 PR 更新）；`wb_headless` 新增只读子命令 | 8–12 人日（sweep 3–4 + gate 2 + forge 2–3 + provenance/审校流 1–2） | **采纳（分阶段）** |
| **V2 门控** | MAP-Elites 多样性档案（物种/规则变体库）；LLM 文案批量起草（本地/离线，默认关）；社区投稿候选包（PR 模板 + 自动闸）；进化搜索生成新物种模板（联动 I-08 P2 铸造器）；WFC/grammar 只用于世界生成（I-07 方向） | 需新裁决；可能触及 `wb_data` schema 增字段（`provenance`/`ai`） | — | **延后**（门控见 §11.3） |

---

## 1. 问题定义：什么叫「Auto-Balance / 模拟驱动内容调参」

### 1.1 从实测问题出发

`content-balance-review`（快照 game main `f67303a`）给出的词条：**平衡成熟度 6.0 / 10**（物种 6.5 · 神力 4.0 · 群系天气灾害 6.0 · 经济物品 4.5 · 生态规则 7.5 · 一致性 7.0），P0×2 / P1×19 / P2×12。与本议题直接相关的四类实测问题：

- **V0 实跑链路的「活不起来」**：`verify-v0-live-run` 实测 `SimSession` 240 tick 人口 64→0 / 48→16 且无出生（`content-balance-review.md:299`）；`V0_18_SOAK_LONGRUN_REPORT.md` 的 512²/1024² 2000 tick 长跑同样记录 `live_entities 64 → 0`。没有人口曲线就没有「世界活起来」，更谈不上调参。
- **8 个 V0 神力空转**：`SimSession::apply_world_command` 只做 `SetMoist(+strength/100)`、`RealDriver` 用 FNV 造 PowerId、`wb_app` 面板 PENDING 且 `V0_POWERS` 旧 id + 6 占位。静态核验 main `01bda43` 的 `real_driver.rs:96`：`power_id = (fnv1a_16(power_name) % 4000) + 1`，实测 `fire→863`、`rain→2426`、`meteor→2296`，而 `PowerRegistry::meta(pid)` 是按 `POWER_DEFS` 下标 `entries.get(id.0 as usize)`（`registry.rs:1568`）且只有 52 条（0..51）→ `gate_check` 必然返回 `InvalidParams("unknown power")`（`runtime.rs:649-652`）。在飞 `v0-T7-port`（`6a8d828`）已改为 `wb_sim::builtin_id(name)` 并报告 `v0_slice` 19/19 PASS——**这是「先修尺子」的活例子：在 PowerId 口径错位时，任何关于神力强度的搜索结果都是错的**。
- **设计态神力过强/不灭**：`fire`/`meteor` 无燃料、无燃烧时长、`fire` 无 cd 默认 r10≈190 格（`content-balance-review.md:325`）；`rain` r45≈6362 格瞬时 +12 湿、cd 8（`:332`）；`quake` 半径参数 100 > `max_radius 64`（`:335`）。在飞 `content-balance-v0`（`1dd85fc`）已给出第一版修复（燃料/时长 256 tick/上限 4096 燃格/天气灭火/rain 削弱/lightning_storm 8 道 + 25% 伤/quake·meteor 加深/半径钳制/cd 与信仰成本/bless·curse·heal 效果）——**这些数值是否「恰好」需要 SimTune 用 Δ 指标复核，而不是拍脑袋**。
- **物种/经济失衡**：6 个 1100–2600 HP 巨型种无天敌、tiger 普通层 DPS 最高（2.31）、9 个爆炸繁殖种（locust 倍增 6 tick、bee 9、anchovy 9、shrimp 10）；配方价值倒挂（`forge_iron_tool` 0.47×、`mint_coin` 0.80×）、7/12 配方引用无定价物品、goods 与 econ 价格 12/16 不一致。

### 1.2 三个子问题与三条轨道

| 子问题 | 一句话 | 对应轨道 | 输入 | 输出 |
|---|---|---|---|---|
| **调参** | 已知结构和公式，找一组「在目标区间内、跨种子稳健、改动最小」的数值 | **Track A：SimTune** | `tunables.json`（可调参数闭集与范围）+ 场景/种子矩阵 + 指标定义 | 候选参数 diff（JSON Patch / RON 覆盖层）+ 评估报告 + 排名 |
| **生成** | 产出「新的内容变体」（物种/规则/数值/文案），或对现有内容做系统性派生 | **Track B：Content Forge** | 模板（8 条 Template 规则、12 类目物种矩阵、lore 结构）+ 可选 LLM JSON 起草 | 候选包 `content_candidates/<id>/`（overlay 补丁 + provenance + 评估报告） |
| **回归** | 把「平衡」固化成可重复执行的断言，改动前后可比较、可阻断退化 | **Track C：Balance Gate** | 平衡指标预算表 + 场景×种子矩阵 + 基线 `baseline.json` | PASS/WARN/FAIL + 漂移报告（谁变好/谁变坏/证据链） |

三者是同一套基础设施（**指标向量 + 批量 runner + 报告 schema**）的三个用法：Track A 是「搜索器把评估器当黑盒」，Track C 是「CI 把评估器当门禁」，Track B 是「生成器把评估器当过滤器」。所以工程上先建**评估器**（V0 的 `balance_sweep.mjs`），再谈搜索与生成。

### 1.3 「平衡」的可操作定义

维基百科词条给的定义是「通过调整奖励、挑战和/或元素来创造预期玩家体验」（W13-01）。对单机上帝模拟沙盒（无 PvP 胜率可测），「平衡」不是「公平」，而是四件事的合取 `[归纳]`：

1. **活得住（Viability）**：默认开局在 1 昼夜（240 tick）与 10 年（4000 tick）窗口内，人口曲线在目标带内（不在 240 tick 内归零、不指数爆炸、不长期停滞）；出生/死亡有自然来源且死因分布合理（饥饿/年老/疾病/捕食各占其位）。
2. **神力有「手感」且不失控（Power Δ）**：每次施放对世界产生可测量的变化量 Δ（地形改动格数、燃烧峰值与熄灭 tick、湿润增量与衰减、死亡/治愈数、出生增益），并落在设计者声明的区间内；冷却/信仰成本使「连续施放」不成为一键抹平。
3. **内容之间有张力（Ecology & Economy）**：顶级捕食者能压制巨型种、爆炸繁殖种受密度上限/天敌约束、配方价值比接近 1、物价不长期发散。
4. **可回归（Regressable）**：以上每一条都能用「固定 seed × 固定场景 × 固定指标」在多次运行间复现并比较。

反面例子是「单一平衡分」：把所有指标加权成一个数，优化器会牺牲一个不可见维度去讨好权重最高的那个（Goodhart 定律）；W13-23 对单目标方法的批评、W13-52 对「PCG 缺乏公认评估方法」的提醒都指向同一件事：**指标必须向量化、带区间、带证据链**。

### 1.4 硬约束（任何方案都要逐条过）

| 约束 | 来源 | 对 I-13 的含义 |
|---|---|---|
| **确定性 DetL1**：同构建/同平台/同种子/同命令 → 逐字节一致；随机只经 `stream(seed, sys, entity, tick, salt)` | `wb_sim/src/lib.rs` 模块文档；`phase.rs`；`CONTRACTS-R0` | 搜索器在**模拟之外**用自己独立的随机（seeded 搜索轨迹可复现）；模拟内核不加任何「调参时用的随机源」；同一种子评估两次结果哈希必须一致（评估器自带 `--dual` 抽检） |
| **单步预算 4 ms / 8 ms（1024²）** | `longrun.rs:151-159`、`C-04/TIER-02`、NFR-19 | 调参只用「数据」不改「算法」；任何新增运行时逻辑（如 foraging）必须经性能闸；搜索的新增成本只在离线工具，不在 `step()` 里 |
| **R0 分层与依赖白名单**（`wb_headless` 禁 Bevy/wb_render/wb_app；第三方白名单 12 个） | `scripts/verify.config.json`、D44 | `wb_headless` 新增子命令不得引入新 crate；`std::thread` 够用；搜索算法零依赖 |
| **只读世界 / 不回写** | I-05（Director 只读）、I-08（观察台只读）、`observatory/` | 评估器只读 `SimSession`/`Observatory`/`EventLog`；写 `content/` 只发生在「候选包 → 审校 → PR」路径 |
| **离线、非运行期** | I-01 裁决 B（不建 `wb_script`）、I-12（装配期替换，非运行期热插拔） | 调参/生成/搜索全部离线；游戏运行时没有「自动平衡器」在改参数 |
| **V0 冻结 / V1 口径** | D43、D48（V1-P13/P14；D-V1-03 神力 20→全谱；D-V1-04 守 40 T0 + 26 生境，batch2 冻结） | V0 只做工具与 smoke；V1 的调参对象限于已入 V1 范围的内容；batch2 冻结不放宽 |
| **内容版本 / 哈希 / 许可 / AI 披露** | `content/manifest.ron`（`content_version`、每文件 sha256）；W13-16 Steam Content Survey；I-10 的 `artpack.ron` 先例（license + ai 字段） | 每个入库变更都 bump `content_version`、重算 manifest、记 provenance；AI 参与必须披露 |

---
## 2. 联网调研：别人怎么做（≥10 来源，真实 URL + 2026-12-21 抓取）

> 全部来源清单与逐条摘录见 `web_refs/idea-i13-autobalance/SOURCES.md`（W13-01…W13-58）。以下按五组归纳，每条给出 DOI/URL 与可借鉴点、不可照搬处。

### 2.1 自动化游戏平衡（学术：仿真 + 搜索 + 学习）

| 来源（2026-12-21 抓取） | 做法要点 | 可借鉴 | 不可照搬 / 边界 |
|---|---|---|---|
| **Demonstrating the Feasibility of Automatic Game Balancing**（GECCO 2016，W13-23，DOI 10.1145/2908812.2908913，被引 68） | 以卡牌 Top Trumps 为对象，用**模拟目标 + 牌组目标**双目标进化算法自动调平衡；并论证单目标方法不足，必须多目标 | ①「用模拟器代替人类试玩来评估」；② 多目标与 Pareto 前沿；③ 先声明目标作为适应度 | 其对象是离散卡牌、目标明确（胜率）；沙盒模拟没有胜率，要用生存/多样性区间代理 |
| **Automated game balancing of asymmetric video games**（IEEE CIG 2016，W13-24，DOI 10.1109/cig.2016.7860432，被引 38） | 借确定性模拟枚举 + 搜索处理非对称阵营平衡 | 「用确定性模拟做基准，搜索只改参数」 | 关注 PvP 胜率公平；本项目无 PvP |
| **Automated Game Balancing in Ms PacMan and StarCraft Using Evolutionary Algorithms**（2017，W13-25，DOI 10.1007/978-3-319-55849-3_25，被引 38） | 直接用演化算法在模拟中搜索游戏参数 | 「EA 调参」的早期可行性 | 未处理噪声/预算；搜索前要先有快速评估器 |
| **The N-Tuple bandit evolutionary algorithm for automatic game improvement**（IEEE CEC 2017，W13-26，DOI 10.1109/cec.2017.7969571，被引 46） | 指出用 AI agent 打分时「结果噪声大、评估昂贵」，用代理模型 + bandit 估计未采样点 | ① 每评估成本 = 一次仿真；② 代理模型/bandit 可减少评估次数；③ 目标「N-tuple」衡量玩法多样性 | 其代理模型基于 GVGAI 通用 agent；我们用确定性的内置统计（人口曲线等），噪声主要来自种子而非 agent |
| **GEEvo: Game Economy Generation and Balancing with Evolutionary Algorithms**（IEEE CEC 2024，W13-27，DOI 10.1109/cec60901.2024.10612054，被引 13） | 「现代游戏经济极其复杂，对极小的数值调整都很敏感」；用 EA 同时生成并平衡图结构经济，与具体游戏解耦 | ① 经济参数（价格、配方产量）本身就是敏感调参对象；② 用「图结构 + 数值」联合表示 | 图级经济生成超出 V0/V1；本项目经济有实体守恒（`wb_sim::econ` 测试 `t1_conservation…`） |
| **Game Balancing via PCG and Simulations**（AIIDE 2025，W13-28，DOI 10.1609/aiide.v21i1.36856） | 用 PCG 方法自动生成平衡的关卡与规则；批评现有方法「绑定特定环境、难迁移」，且「仿真昂贵」→ 主张**领域无关**方法 | ① 场景/指标定义应与具体物种/神力解耦（`metrics.json` 通用）；② 承认仿真昂贵 → 早停/剪枝（见下 Optuna pruning） | 研究计划论文，尚无开源实现 |
| **Toward Automated Game Balance: A Systematic Engineering Design Approach**（IEEE CoG 2021，W13-29，DOI 10.1109/cog52621.2021.9619032，被引 19） | RTS（microRTS）三层框架：智能 bot + 自对弈生成数据 + 可解释 AI（XAI）+ 不确定性量化（UQ）+ 最优学习；用「预测胜率」度量平衡，再提出扰动方案 | ① **不确定性量化**：种子间方差要报出来，而不是只报均值；② XAI：解释「为什么这组参数好」；③ 扰动-再平衡循环 | 依赖自对弈 bot 与 RL，工程量大；我们的「尺子」是确定性指标而非胜率 |
| **Dungeons & Replicants: Automated Game Balancing via Deep Player Behavior Modeling**（IEEE CoG 2020，W13-30，DOI 10.1109/cog47356.2020.9231958，被引 80） | 用 213 名真实玩家的行为模型生成多样 agent 行为来预测改动结果，优于只靠启发式或最优策略 | 「玩家/操作画像要多样」，单一人群测试会漏掉某些失衡 | 需要真实玩家数据；本项目当前阶段无遥测，用「不同种子 + 不同神力施放策略」代理玩家多样性 |
| **Simulation-Driven Balancing of Competitive Game Levels With Reinforcement Learning**（IEEE ToG 2024，W13-33，DOI 10.1109/tg.2024.3399536） | 把平衡建模为 PCG 任务：生成器 + 平衡 agent + 奖励建模仿真，反复仿真给出奖励 | 「生成-评估-修复」闭环的正式化 | RL 训练成本高；我们的闭环用搜索器 + 区间目标 |
| **Taking the Human Out of the Loop: A Review of Bayesian Optimization**（Proc. IEEE 2015，W13-47，DOI 10.1109/jproc.2015.2494218，被引 8398） | 对黑盒昂贵函数做联合参数优化；强调「联合优化比逐参数手调收益大」 | 「昂贵黑盒 + 联合优化」正是仿真调参；BO 的代理模型（GP/TPE）适用于 3–12 维、评估次数有限的情形 | 维度 >20 或离散/类别混杂时 BO 优势下降；维度高先做敏感性筛选 |
| **Bayesian Optimization is Superior to Random Search… BBO Challenge 2020**（arXiv 2104.10201，W13-48） | 2020 黑盒优化挑战赛：在有限预算下 BO 显著优于随机搜索，但优势依赖调参与预算 | 「BO 值得用，但不是免费的」；小预算/低维先随机或网格 | 竞赛任务为 ML 超参；我们的评估噪声来自离散种子，需先做「同参多 seed」方差估计 |
| **The CMA Evolution Strategy: A Tutorial**（arXiv 1604.00772，W13-49） | CMA-ES：连续域非线性非凸黑盒优化的随机方法 | 连续数值（半径、冷却、血量）可上 CMA-ES-lite（仅需均值/步长/协方差对角，几十行） | 全协方差高维需大量评估；我们用对角近似 + 小种群 |
| **Optuna README**（MIT，W13-50）/ **Nevergrad README**（MIT，W13-51） | Optuna：define-by-run 搜索空间、TPE/CMA-ES/NSGA-II 采样器、**pruning**（早停不 promising 的 trial）、并行化到数百 worker；Nevergrad：gradient-free 优化平台 | ① **pruning**：种子里先跑一个「快评估」（240 tick），指标已越界就不跑 4000 tick 长评估；② 结果存 JSON，可断点续跑；③ 只在离线研究用，**不入游戏仓依赖** | 两者都是 Python 库、MIT 许可；游戏仓第三方白名单不允许；可在 `参考项目/web_refs/idea-i13-autobalance/experiments/` 做外部原型 `[待验证]` |
| **Expanding Expressive Range: Evaluation Methodologies for PCG**（AIIDE 2018，W13-52，DOI 10.1609/aiide.v14i1.13012，被引 69） | 指出 PCG 领域「没有公认的生成器评估方法」，提出 expressive range 等评估技术 | 「先定义评估，再谈生成」；生成器要做分布对比（而非只看单个样本） | 面向关卡；我们面向数值/规则内容 |
| **Automated playtesting**（程序化 personas，IEEE ToG 2018，W13-31，DOI 10.1109/tg.2018.2808198，被引 171；自动试玩参数调优 active learning，arXiv 1908.01417，W13-32；DRL 自动测试，W13-44/45/46） | ① 用 MCTS + 进化启发式的「程序化人格」模拟不同玩家风格来测内容；② 用 active learning 选择最有信息量的试玩来做低层参数调优；③ DRL agent 提升测试覆盖率、发现 exploit/bug | ① **玩家代理多样性**：不同「神力使用频率/攻击性」策略 = 不同 persona；② active learning 思路：在参数空间里优先采样「不确定性最大」的点；③ 自动测试用于发现「未意图玩法」（例如 raze 神力无 cd 刷屏） | 我们不需要训练 MCTS/DRL；场景脚本本身即可表达 persona（`CommandSeq` 的 tick/神力选择就是策略参数） |

### 2.2 Self-play / 联赛式调参（AlphaStar、OpenAI Five）给了什么、没给什么

- **AlphaStar**（Nature 2019-10-30，W13-18；DeepMind 博客，W13-17）：关键不是「赢」，而是 **League（主 agent + exploiter agents）**——exploiter 专门「暴露主 agent 的缺陷」，且整个联赛训练是**全自动**的；`[自述]` "playing to win is insufficient… we need both main agents whose goal is to win versus everyone, and also exploiter agents that focus on helping the main agent grow stronger by exposing its flaws"。同时 AlphaStar 受到与人类相同的约束（相机视野、APM 上限）。
- **OpenAI Five**（博客 W13-19；arXiv 1912.06680，W13-20）：五个网络组成一队，大规模 self-play、长时域、不完全信息，在限制英雄池下战胜业余队，目标 TI。
- **对本项目的含义** `[归纳]`：① 「exploiter」思想可以直接借用为**对抗性场景（Adversarial Scenarios）**：不训练 agent，而是写「捣乱剧本」——例如「玩家每 20 tick 放一次 fire + rain」「在人口最多格放 quake」「连续 spawn_person 100 次」——用来暴露参数失衡（类似于「最坏情况测试」），这正是内容平衡审查所做的「中国人民的 10 种玩法」的自动化版本。② 「联赛/自对弈」需要可训练的 agent 与数百万局评估，单机单机上帝模拟沙盒没有 PvP，**不做 RL**；③ 但「主 agent + exploiter」的**评估分工**可借：一部分场景找「会不会崩」，一部分场景测「正不正常」。

### 2.3 程序化内容生成（PCG）：WFC、文法、Quality-Diversity、进化

- **WaveFunctionCollapse**（W13-22，GitHub stars 25,649，MIT）：从单个示例位图生成「局部相似」的新位图——约束是「输出中每个 N×N 模式都必须出现在输入里」（C1）且分布相近（weak C2）。**WFC is constraint solving in the wild**（FDG 2017，W13-36）指出 WFC 本质是贪心约束求解；**Tessera**（FDG 2021，W13-37）说明 WFC 的可用性问题限制了落地。**边界**：WFC 适合**地形/房间/关卡**这类局部约束的像素/瓦片生成，是**世界生成（I-07）**与 tileset 的素材，不是「物种/规则数值」的生成器。本议题只在「内容变体的结构性约束」上讲 WFC 的精神：**候选必须满足由示例/模板给出的局部约束**。
- **文法与属性文法 PCG**（W13-55/56/57）：`Procedural Content Generation in Games` 教材（DOI 10.1007/978-3-319-42716-4，被引 849）；文法进化 + 属性文法把「语法结构」与「数值属性」分开——**这正是 Content Forge 要借鉴的**：模板（结构）+ 参数（数值 + 约束区间）→ 候选。本项目已有雏形：`content/rules/00_templates.ron` 8 条 `tpl_*` 模板 + `Derived(from: "tpl_predation")`（`rules/10_predation.ron:17`）；`data_creatures.mjs` 里 12 类目 × ≥3 的批 2 物种。
- **Quality-Diversity / MAP-Elites**（IEEE CoG 2019，W13-34，DOI 10.1109/cig.2019.8848053，被引 197；Interactive Constrained MAP-Elites，IEEE ToG 2020，W13-35，DOI 10.1109/tg.2020.3046133）：QD 不找单一最优，而找「覆盖行为空间每个格子的一组好解」；interactive constrained MAP-Elites 让设计者动态选维度、并把人工修改反馈进档案。**借鉴**：将来（V2）做「物种/神力变体库」时，用行为维度（如「DPS 档 × 体型档」「AOE 半径 × 冷却」）分格保存一个最佳候选，设计者像逛图鉴一样挑——比给一个「最优解列表」更符合设计师直觉；`[推断]` 对《新世界盒》1024² 地图上的内容多样性特别贴切。
- **PCGML / 深度学习 PCG / 综述**（W13-38 DOI 10.1109/tg.2018.2846639，被引 693；W13-39 AIIDE 2024 综述+LLM 集成，DOI 10.1609/aiide.v20i1.31877，被引 125）：机器学习 PCG 需要训练语料；本项目只有 101 物种 + 96 规则，**样本量不足以训练生成模型** `[推断]`；所以 V1 的生成器是「模板 + 参数扰动 + 约束校验」，不是模型。

### 2.4 LLM 辅助游戏内容创作与校验

- **MarioGPT**（arXiv 2302.05981，W13-40）：用预训练 LLM 从头生成马里奥关卡，并指出「生成有意义、满足特定意图与约束的内容仍难，且多数 PCG 不能开放式生成」。**借鉴**：LLM 适合「开放式草案」；约束满足要靠外部校验器。
- **LLMaker / Consistent Game Content Creation via Function Calling**（IEEE CoG 2024，W13-41，DOI 10.1109/cog60054.2024.10645599，被引 22）：直指 LLM 两大毛病——**幻觉**与**忽略用户请求的一部分**；解法是让 LLM 只通过 **function calling（工具）** 表达内容，由工具保证结构一致。**这正是 Content Forge 的结构**：LLM 不直接写 RON 文本，而是产出受 schema 约束的 JSON（或调用渲染函数）→ 确定性 renderer 生成 RON。
- **Grammar-Constrained Decoding**（EMNLP 2023，W13-42，DOI 10.18653/v1/2023.emnlp-main.674，被引 601）：在解码期用形式文法约束输出，保证结构合法；`[推断]` 若将来在本地/API 支持 grammar 约束（如 RON/JSON schema），可进一步降低解析失败率。
- **Agentic PCG**（SSRN 2026，W13-43，DOI 10.2139/ssrn.6499021）：tool-using LLM 做 PCG 的新方向——让 LLM 调用生成器/校验器工具，而不是一次性产出；与本项目「LLM 起草 + 工具闸门」一致。
- **LLM-as-Judge 的 agreement metrics**（arXiv 2026，W13-53，DOI 10.48550/arxiv.2606.00093）：若要用 LLM 当裁判，先要报告它与人类标注的一致率（不同判断尺度、弃权处理都会改变数字）。**结论**：审校裁决必须由人/独立审校子进程做，LLM 审查只能当「预筛 + 风险标注」，且需与人工结论比对一致率后才可采信 `[推断]`。
- **Stellaris Dev Diary #444 – AI Usage in Stellaris**（2026-12-08，W13-10，`[自述]`）：目前最具体的 3A 工作室披露——直接生成内容**不入游戏**；LLM 用于：bug 报告聚合、事件脚手架（「Content team is still in complete control of the text and how the event flow goes」）、系统原型与分析（甚至让 Claude 生成 HTML 读 `-logempirestats` 的 TSV 来盯过夜 build 的帝国数据）、设计文档、通用脚本维护、bug 修复；且**自 The Machine Age 起每个版本都带 AI disclaimer**。**借鉴**：① 「LLM 做脚手架 + 人控文本」；② 用 LLM 写**分析工具**读模拟日志（我们的 `metrics.json`/`trace.jsonl` 正是这类 TSV/JSON）；③ 明确披露制度。
- **Steamworks Content Survey**（W13-16）：Pre-Generated（发布时随游戏分发、开发期由 AI 工具辅助生成的内容）与 Live-Generated（运行时由 AI 生成）两类披露；后者还需说明 guardrails。**对《新世界盒》**：入库内容若由 AI 辅助起草，属于 Pre-Generated，须在 provenance 中登记；运行时 LLM 叙事（I-05 C）若启用则属于 Live-Generated，默认关、不进发布包（与 I-05 裁决一致）。

### 2.5 成熟游戏的平衡与内容管线

| 游戏 | 做法（来源） | 对《新世界盒》的启示 |
|---|---|---|
| **RimWorld**（W13-03/07/08/13） | ① AI Storyteller（Cassandra/Phoebe/Randy）+ 难度预设 + 自定义难度，事件频率/类型由「殖民地财富、建筑财富、殖民者数量、动物数量、近期死亡/重伤、距上次大事件的时间」共同决定；② **Adaptation** 分数随时间增长、受伤下降（「you're doing well → more challenge」）；③ 内容全部是 XML `Defs`（ThingDef/RecipeDef/ResearchProjectDef…），mod 以 `Defs/` 文件夹加载，可引用 vanilla 模板；④ 从 Unity 迁到自研 Waylith 引擎后「看起来玩起来完全一致，性能 2–4×」（`[自述]`） | ① **自适应难度**思路（对「神力施放频率/强度」做加权）可作 V2 的「动态压力」——但沙盒是玩家主动施力，不是 AI 施压；② `Defs` + 模板引用的内容组织与 `content/` 的 `CreatureDef`+`RuleDef`+Template 完全同构；③ 「性能提升但行为不变」正是确定性回归（T0 等价）的价值观——平衡回归门禁也应当先证明「重构不改变行为」再谈「调参」 |
| **Dwarf Fortress**（W13-04/09） | 世界生成是「游戏的心脏」，一次性生成独特地理、历史、语言；文明兴衰在生成期与游玩中持续发生；steam 版后持续更新 | 「生成期模拟」本身就是内容生产：世界历史由模拟产生 → 我们的 Balance Gate 也应覆盖 `wb_world::gen` 产物（群系占比、树木数、陆地比例）而非只覆盖 tick 后 |
| **WorldBox**（W13-05/14/15） | Steam 商店自述「a petri dish for your fantasy civilizations… Watch civilizations grow, form kingdoms, colonize new lands, sail to far continents, wars to ignite, empires to fall, and towns to burn」；`Steam Workshop` + `level editor`；以 0.50/0.51 版本 + 公开测试推进内容（2026-06 更新「85% 完成，最后 15% 感觉像前 85%」） | 沙盒的「平衡」最终是「文明能不能活、会不会乱」；更新靠大版本 + 公测，内容变更多、数值敏感 → 需要一个「版本级平衡回归」；社区分享（Workshop）意味着未来会有用户内容包 → provenance / 校验 / 只读候选流的先例 |
| **Stellaris**（W13-06/10/11/12） | ① 4.3 用约 14 周 Open Beta 专攻「fleet balance 与 4.0–4.2 的 power creep」；4.5 长公测后社区找出关键问题「帮助调 ethics drift 与 AI 经济」；② 承认公测偏向硬核英文玩家，「blindside 大部分社区」；③ 设计师用 Claude 生成 HTML 读 `-logempirestats` 的 TSV 检查过夜 build 的帝国表现；④ 每个补丁 Release Notes 首节是 Balance；⑤ AI 使用公开披露（见 2.4） | ① **「过夜 build + 日志分析」就是 SimTune 的原始形态**：不一定要复杂优化器，先有「多种子 × 过夜跑 → 表格 → 人看」；② 公测的盲区提醒我们：单一种子/单一策略（硬核玩家）会漏掉大量失衡 → 用多种子 + 多策略（exploiter 场景）；③ Balance 作为发版条目 → 我们的 Balance Gate 报告也应作为 V1 出口证据的一部分（V1-P13 内容门禁的细化） |
| **Thrive Auto-Evo**（GitHub `doc/auto_evo.md`，W13-21，最近提交 2024-08-20） | Miche = Multi-Niche 树；每个节点一个 Selection Pressure（适应度函数，≤0 即失败）；每个 Pressure 带 Mutation Strategy（有 MP 成本，限制每代突变数）；三步：Generate Miche（按斑块内能量源建分支）→ Insert（物种逐个插入、失败剪枝、与叶 occupant 加权比较）→ Mutate（对每个 occupant 沿 root 路径的 Pressure 生成突变、再插入；占据叶的突变成为新物种，失去所有叶的物种灭绝；玩家例外） | ① **「选择压力 + 约束突变 + 替换/灭绝」** 是程序化生成「新物种变体」的成熟范式；与 Content Forge 的关系：V2 若做「程序化物种变体」，应复用 I-08 P2「铸造器」的闭集部件 + I-13 的评估过滤，而不是另起炉灶；② 「突变有预算（MP）」→ 我们的候选生成也要有「改动幅度预算」，防止一次改 50 个字段；③ Thrive 的 Auto-Evo 在**运行时**跑作为玩法；本项目 I-08 已裁决 **EVO 默认关**，I-13 的生成只在**离线**，不冲突 |

### 2.6 归纳：十条可迁移的做法

1. **尺子先于搜索**：先有确定性、快速、可解释的评估器（本项目 `wb_headless` 已有 `MetricsReport`/`longrun_report`/`metrics.json`），再谈优化器（W13-23/28/29）。
2. **多目标 + 区间，而非单分**（W13-23/52）。
3. **噪声与方差要量化**：种子间方差、置信区间、留出种子（W13-26/29）。
4. **昂贵评估要剪枝与续跑**：快评估筛掉越界者，慢评估只给幸存者；结果存 JSON（W13-50）。
5. **算法阶梯**：网格/坐标下降 → 随机/LHS → EA/CMA-ES-lite → TPE；不要一上来就 BO/RL（W13-47/48/49）。
6. **多样性档案（MAP-Elites）适合「给设计师挑」而不是「给玩家发最优」**（W13-34/35）。
7. **LLM 只做「受约束的起草者」**：JSON/function calling + 外部校验 + 人类把关 + 披露（W13-41/42/10/16）。
8. **Exploiter/对抗剧本**比更多「正常剧本」更容易暴露失衡（W13-17）。
9. **内容即数据 + 模板引用**（RimWorld Defs、本项目 Template 规则）让「候选生成」有结构可依（W13-07/08）。
10. **版本级平衡回归 + 公开披露**：每次变更 bump 内容版本、重算哈希、重跑基线、写清 AI 使用（W13-10/11/16）。

---

## 3. 本项目现状盘点（`game` 只读快照 `01bda43`）

### 3.1 已经有的「积木」

| 积木 | 位置 | 现状（事实） | 对 I-13 的用途 |
|---|---|---|---|
| **场景 DSL `ScenarioFile`** | `crates/wb_headless/src/scenario_file.rs`（`v0_slice.ron`、`first-minute.ron`） | 阶段/命令/断言/RON 子集；`CommandSeq(tick, issuer, kind, stage, params)` 表达 `Bootstrap/Spawn/Power/Save/Load/SetSpeed/Pause/Resume`；`AssertionKind` 13 种（`metric_range/event_count_min/…`）；未知字段拒绝 | 「评估场景」直接用 `.ron` 描述：固定种子、开局、在指定 tick 施放指定神力、断言指标落带 |
| **真实驱动 `RealDriver`** | `wb_headless/src/real_driver.rs` | 包装 `SimSession`；`--driver sim|real`（`cli.rs:1087`）；`metrics()` 输出 `tick/population/settlements/realms/events/commands/duplicates/due_systems/deferred/budget_used/budget_max/steps`；每 100 tick 一条含 `pop=` 的 `TickMilestone` | 批量的「执行单元」；`population` 已在 metrics 里，但**没有 births/deaths/死因/神力 Δ 的逐 tick 时间线** |
| **场景 runner & 断言器** | `runner.rs::execute_scenario` `:468`；`scenario_runner.rs::run_scenario_check` `:1140` | 写 `metrics.json/trace.jsonl/events.jsonl/events.log/summary.txt/asserts.txt/manifest.json`；`scenario_runner` 的 `driver_capabilities` 恒空集 → 真实驱动断言在 `wb_scenario_check` 下仍报 pending；在飞 `v0-T7-port` 已给 `RealDriver` 接上能力声明（19/19、13/13 PASS） | 批量 runner 直接调用 `execute_scenario::<RealDriver>` 或未来的 `sweep` 子命令；`metrics.json` 是可机读的单次运行摘要 |
| **长跑/soak 报告** | `longrun.rs::execute_longrun` `:1199`；`scripts/soak.mjs` | `longrun_report.json`：`step_ms{p50,p95,p99,max,mean}`、`tick_debt`、`verdict`、`gate_eligible`、`live_entities_{start,end,max}`、`progress[{tick,wall_ms,live_entities,rss_mb}]`、`final_state_hash`、`gen{ms,content_hash,land_cells,tree_cells,biome_kinds_present}` | 「性能 + 人口粗曲线」已有；`progress[]` 每 `--progress-every` tick 一个 `live_entities` 采样，已经是一条**粗人口曲线**（2000 tick / 每 100 tick = 20 个点） |
| **观察台 `Observatory`** | `wb_sim/src/observatory/`（P0 已合 `9dc0e00`） | 只读：`record_population`、`PopulationCurve`（趋势/峰值/灭绝 tick）、`TraitTrajectory`、`NicheRelation`、`snapshot()`/`export_json()`/`export_ron()`；`observe_history(&EventLog, species_table)`、`observe_view` | V1 评估「物种曲线/生态位」直接复用；当前 `SimSession` 未把 `LifeState`/`FaunaState` 自动喂给 `Observatory`（接入是 `observatory/content.rs` 与调用方的事） |
| **`SimSession` 状态访问** | `session/ports.rs:58-95`（`life_state()/econ_state()/ai_state()/story_state()/poli_world()/weather()/hazards()`）、`host.rs::stats()` | 按类型下钻 `&LifeState`：`roster`、`households`（`food_store`）、`stats: LifeStats{births,deaths,joins,emigrations,marriages,life_events,mental_breaks,birth_blocked,disease_infections,spawned,…}`、`events`、`deaths` | **V0 零成本指标来源**：`life_state().stats` 直接给出 births/deaths/birth_blocked/disease_infections；`households` 给出户粮；`LifeState.events` 给出事件流 |
| **内容校验** | `wb_data::validate::validate_all` `:3931`；`content/tools/check_content.mjs`（1,599 行）、`check_batch2.mjs`、`check_ron_balance.mjs`、`recompute_prey_of.mjs`；`wb_data/tests/content_pack.rs` | 字段/枚举/区间/引用/计数；`E-*` 错误与 `W-*` 警告；`content_hash`/`data_hash`/`rule_hash` | Content Forge 的「第一道闸」，任何候选先过它 |
| **作者侧生成器** | `content/tools/author/*.mjs`（`data_creatures.mjs` 902 行、`data_rules.mjs` 419、`data_world.mjs` 331、`build_pack.mjs` 315、`build_manifest.mjs` 152、`build_lore.mjs` 231） | 「数据表（JS 数组）+ 渲染器 → RON」；`build_manifest.mjs` 重算 counts/sha256；`build_pack.mjs` 可重跑 | 「模板 + 参数 → RON」的渲染器已经存在；Content Forge 只需在它前面加「候选参数生成 + 校验/评估」，后面加「provenance + 审校」 |
| **清单与哈希** | `content/manifest.ron`（`content_version: "0.1.0"`, `generated`, `counts`, 141 个 `ManifestFile(path, category, count, bytes, sha256)`）；`wb_data::hash`（`data_hash`/`rule_hash`）；`wb_mod::hash`（`source_hash/overlay_hash/shape_hash`） | 内容版本是手写字符串；`sha256` 用 `"TBD"` 占位（manifest 自身）；`data_hash` 运行期计算 | 每次调参/候选入库：bump `content_version`（semver）→ `build_manifest` 重算 → `content_hash` 金值随 PR 更新（预期内变更） |
| **`wb_mod` 清单** | `wb_mod/src/manifest.rs`（`ModManifest`：version/api_version/game_version/data_schema/depends/optional_depends/incompatible_with/load_after/patches/trust/signature/authors/license/homepage…） | 有 `authors/license/trust/signature`，**无 AI 披露 / provenance 字段** | provenance 不进 `wb_mod` 运行时；作为 `content/` 侧的并列文件（见 §7） |

### 3.2 缺口清单（按优先级）

| # | 缺口 | 证据 | I-13 中的处置 |
|---|---|---|---|
| G-1 | **没有「批量多种子评估」的一等入口**：`scenario` 一次一个种子/一个场景；`longrun` 一次一个 seed、单线程；`soak.mjs` 只汇总性能 verdict | `cli.rs` 子命令 `scenario/bench/gen-progress/longrun`；`soak.mjs` 逻辑 | V0：`balance_sweep.mjs` 外层编排（先 `scenario` 或 `longrun` 多次）；V1：`wb_headless sweep` 进程内并行 |
| G-2 | **没有出生/死亡/死因/神力 Δ 的结构化指标**：`RealDriver::metrics()` 只有 `population`；`longrun` 只能从 `progress[].live_entities` 得粗曲线；神力效果没有「施放前后差异」的量化 | `real_driver.rs:290-315`；`longrun.rs:1162`；`content-balance-review.md:299` | V0：sweep 脚本读 `life_state().stats` 不可行（跨进程）→ 先复用 `trace`/`events` 里 `TickMilestone` 的 `pop=` 与 `Receipt`；**V1：`RealDriver::metrics()` 增只读指标** `births/deaths/birth_blocked/disease_infections/households/food_total`（从 `sim.life_state().stats` 读，零逻辑改动）与 `latest_events` 尾差；神力 Δ 用「同种子有/无神力两跑差」计算 |
| G-3 | **评估拿到的是终态快照而非曲线**：`MetricsReport.metrics` 只有终态；`progress[]` 只存在于 `longrun` | `report.rs:492-580`；`longrun.rs` | V0：从 `trace.jsonl` 的 `TickMilestone`（含 `pop=`）解析曲线；V1：`sweep` 直接每 `--interval` 采样 `driver.metrics()` |
| G-4 | **没有平衡预算/基线文件**：`docs/benchmarks/longrun_thresholds.json` 只管性能；没有 `balance_budget.json` | `docs/benchmarks/` 目录 | V0/V1：新增 `content/tools/balance_budget.json`（区间 + 种子数 + 容差） |
| G-5 | **没有 provenance / AI 披露位置**：`content/README.md` 无 license/credits 文件；`manifest.ron` 只有 `notes[]` 自由文本 | `content/README.md`；`manifest.ron:8-22` | V1：`content/PROVENANCE.ron`（独立文件，不进 schema 加载，只做审计与发布披露）；`manifest.notes` 追加一行引用 |
| G-6 | **无「候选包」概念**：作者直接改 `content/` 并用 `author/*.mjs` 生成；没有隔离的候选目录与 diff 评审流 | `content/tools/author/build_pack.mjs` 直接写 `content/` | V0 约定 `content_candidates/<id>/`（不入 `content/`，不改运行时）；V1 加 `check_candidate.mjs` 7 关 |
| G-7 | **参数不可分离**：物种/规则/神力数值硬编码在 `data_*.mjs`（JS 数组）与 `content/*.ron`；没有「可调参数闭集（名字、路径、范围、类型、归属文件）」的单一清单 | `author/data_world.mjs`、`powers.ron` 等 | V0：`content/tools/author/tunables.json`（≤40 个条目起步）；V1：sweep 读它做覆盖层（内存中替换 RON 里的数值字段，不落盘） |
| G-8 | **`scenario_runner` 的 `driver_capabilities` 恒空** → 真实驱动场景断言在 `wb_scenario_check` 路径永远 pending | `scenario_runner.rs:577`；在飞 `v0-T7-port` 已修 | 随 T7 合入自然消解；Balance Gate 用 `wb_headless scenario --driver sim --json` 或新 `sweep`，不依赖 `wb_scenario_check` |
| G-9 | **`SimSession::new`/`from_gen_output` 夹具路径与真实开局不一致**（无户、无粮、`born_tick = 0`）｜`from_bootstrapped` 才有户/粮/关系 | `host.rs:529`；`systems.rs:268-290`；`bootstrap.rs:1059-1130` | 不是 I-13 要改的，但 **SimTune 的「评估种子」必须显式选择开局模式**：`fixture`（夹具，仅用于压测）与 `bootstrap`（真实开局）两套场景分开建预算；`life-births` WIP 已在修夹具 |
| G-10 | 神力编号口径错位（FNV→越界 id）使神力 Δ 评估此前全部无效 | `real_driver.rs:96`；`registry.rs:1568`；在飞 `v0-T7-port` `6a8d828` | 作为 Balance Gate 的「前置自检」：评估前先跑 `v0_slice` 断言 `powers_used ≥ 2 && powers_refused == 0`，不过则整个神力调参结果作废 |

### 3.3 现状静态推算（用于说明「为什么先修结构」）

按 main 代码常量静态推算 `[推算]`（未运行 `cargo`，仅公式）：

- **夹具路径 240 tick 人口归零**：`LifeSystem::new` 生成的 64 人 `home = HouseholdId::NONE`、`hunger_q12 = 0`；`step_needs` 每 4 tick 推进 Light 劳动饥饿 +41×4 → tick 100 左右 `hunger_q12 = 4096`（饿极）；`step_mood` 每 8 tick，`sub_period = health_period(40).max(8) = 40`（`life/mod.rs:618`）→ 每 40 tick 调 `step_health(…, 40)`，`health_delta_per_tick = -41` → 每步 -1640，4096/1640 ≈ 3 步 = 120 tick → 约 tick 220 全部 `Starved`。与 `V0_18_SOAK_LONGRUN_REPORT.md` 的 `live_entities 64 → 0`（2000 tick 上报终态 0）一致。
- **有户路径同样会饿死**：`bootstrap` 每户 `INITIAL_HOUSEHOLD_FOOD = 8`（`bootstrap.rs:94`），但 main 上没有觅食/产出回填 `food_store` 的路径（`grep` `food_store` 只出现在消耗与受孕门槛处）；一餐从饥饿 2255 降到约 640（`meal_drop_q12`：`2458 × HUNGER_CURVE[55] / 4096 ≈ 1613`），之后约每 40 tick 再吃 1 次（每 tick +41 → 40 tick 回 2253 左右）→ 每成人约 45 tick 吃 1 单位，8 单位粮撑不过 ~360 成人·tick；2 成人户 240 tick 需 ~10–11 单位 → 户粮见底 → 受孕门槛（≥6）过不了、`birth()` 扣 2 失败（`birth_blocked`）。
- **240 tick 窗内自然出生期望 <1**：受孕抽样每 40 tick 一次、概率 `fertility_q12/4096`，25 岁健康成年女性约 `184×1000/1000=184` → 4.5%/次 ≈ 期望 890 tick 一次受孕；孕期 `pregnancy_ticks = 300 > 240`。18 户 × 240/40 = 108 次抽样 × 4.5% ≈ 4.9 例受孕期望，但分娩都在 300 tick 之后 → 240 tick 窗口 births = 0。
- **在飞修复后的量级**：`life-births` WIP 笔记自测 bootstrapped 1024² 240 tick `pop 54→57 births=7 deaths=4 (aged=4 starved=0)`；fixture 512² 64 人 `64→70 births=11 deaths=5 (aged=5 starved=0)`。**这说明「结构修完之后」数值已落在「不归零且有点增长」的合理带**，SimTune 的任务是把「带」和「参数」显式化并可回归，而不是去救火。

---
## 4. 三轨方案总览

```text
                        ┌──────────────────────────────────────────────────────────────────────┐
                        │                     离线层（不进运行时、不进 world_hash）                │
                        │  wb_headless (Rust, 零新依赖)        content/tools/*.mjs (Node, 零依赖)   │
                        │  ├─ scenario --driver sim --json     ├─ balance_sweep.mjs   (V0 编排器)    │
                        │  ├─ longrun   --driver sim --json    ├─ balance_gate.mjs    (V1 门禁)      │
                        │  └─ sweep [V1] (线程分片 SimSession) ├─ check_candidate.mjs (V1 7 关)       │
                        └───────────────┬───────────────────────────────┬──────────────────────┘
                                        │ 读：metrics.json/trace/events │ 读：content_candidates/<id>/
                                        ▼                               ▼
   ┌─────────────┐   采样/搜索   ┌──────────────────┐  评估   ┌──────────────────┐  候选 artifact  ┌────────────────────┐
   │ tunables.json│ ───────────▶ │ Track A SimTune   │ ──────▶ │ 仿真评估器        │ ──────────────▶ │ ┌ 阶段1 自动闸       │
   │ (闭集+区间)  │  (网格/随机/  │ 生成参数候选      │ ◀────── │ scaffold×seed×    │                 │ │ wb_data::validate │
   └─────────────┘   EA/TPE)     └──────────────────┘  指标回流 │ 指标向量          │                 │ ├ 阶段2 模拟 smoke   │
                                                               └──────────────────┘                 │ ├ 阶段3 独立审校     │
   ┌─────────────┐  模板/参数/LLM起草(JSON)  ┌──────────────────┐   过闸候选    ┌──────────────┐   │ ├ 阶段4 主进程裁决   │
   │ 模板+词表    │ ───────────────────────▶ │ Track B Content   │ ───────────▶ │ 候选补丁+    │──▶│ └ 阶段5 入库/回滚    │
   │ (tpl/类目)   │  renderer(确定性) → RON  │ Forge             │              │ provenance   │   └────────────────────┘
   └─────────────┘                          └──────────────────┘              └──────────────┘             │
                                                                                                           ▼
   ┌─────────────┐  平衡预算 balance_budget.json + baseline.json    ┌──────────────────┐        content/ (bump content_version,
   │ Track C      │ ◀───────────────────  3–5 seed × 场景矩阵  ──── │ 仿真评估器        │         build_manifest, PR 更新 content_hash 金值,
   │ Balance Gate │ ── PASS/WARN/FAIL + 漂移报告 ─────────────────▶│ (同一套指标)      │         CHANGELOG + provenance 追溯)
   └─────────────┘                                                 └──────────────────┘
```

**一张表钉死三轨与现有系统的关系**：

| 维度 | Track A SimTune（调参） | Track B Content Forge（生成） | Track C Balance Gate（回归） |
|---|---|---|---|
| 改什么 | `tunables.json` 里列出的**已有**数值字段 | 新/派生的内容条目（物种/规则/神力变体/配方/文案） | 什么都不改：只断言、只报告 |
| 何时跑 | 离线、按需（改数值前/后） | 离线、按需（内容扩产时） | CI（`verify_v1 --lite` / 每晚 / 合并前） |
| 输出 | 参数覆盖层 + 评估报告 + 排名 + 证明 | `content_candidates/<id>/`（补丁 + provenance + 报告） | `balance_report.json` vs `baseline.json` + 漂移清单 |
| 写 `content/` 吗 | 不直接写：候选给 PR（人审） | 不直接写：过 7 关 + 裁决后由 PR 合入 | 不写 |
| 与 I-12 关系 | 用 I-12 的 A/B 报告字段（`git_sha`/`module_manifest`/`data_hash`/`rule_hash`/种子） | 不用逻辑替换 | 复用 I-12 的 T1 指标向量与阈值声明风格 |
| 与 I-08 关系 | 用 I-08 P1 实验档（`LabProfile` 闭集参数）作为「实验条件」来源（V1 后） | 用 I-08 观察台看曲线；P2 铸造器若采纳则复用其闭集部件 | 读 I-08 观察台快照（`Observatory::export_json`） |
| 与 I-03 `wb_mod` 关系 | 调参**不走** `wb_mod` overlay；搜索器的参数覆盖只在离线工具内存中 | 候选补丁格式可复用 `wb_mod` 的 `PatchOp` 闭集语义（V1 只输出「整文件替换 + diff」，不做补丁语言） | 不涉及 |

---

## 5. Track A：SimTune——模拟驱动调参

### 5.1 评估器（先建它；V0 的 `balance_sweep.mjs` 是它的外壳）

**输入**（一份 `sweep_spec.json`，人写、入 git）：

```json
{
  "schema": "wb_balance_sweep/v1",
  "id": "v0_life_240",
  "scenario": "crates/wb_headless/scenarios/v0_slice.ron",
  "driver": "sim",
  "size": 1024,
  "ticks": 240,
  "seeds": [3271, 135, 42, 7, 9001],
  "holdout_seeds": [1111, 2222, 3333, 4444, 5555],
  "sampling": { "every": 20 },
  "objectives": ["pop_min_ratio", "births", "deaths_aged", "events"],
  "constraints": { "must_equal_0": ["panics", "errors", "audit_violations"] },
  "timeout_ms": 120000
}
```

**单次评估 `eval(scenario, seed, override_set)` 的产物**（每 run 一个目录 `runs/<scenario>__<seed>__<run_id>/`）：

- `metrics.json`（`execute_scenario` 现成产物：终态 `metrics` + `assertions` + `hash` + `driver`）；
- `trace.jsonl`（`TickMilestone` 的 `detail` 里含 `pop=… events=… due=… deferred=… budget=used/max`：**零改动解析出粗人口曲线**）；
- `events.jsonl`（`CommandQueued`/`PowerRefused`/`Receipt`/`TickMilestone`…）；
- 由脚本补充 `derived.json`：`pop_series`（从 `TickMilestone` 正则抽 `pop=(\d+)`）、`births/deaths`（V1 前先从 `Receipt`/事件里数，或直接调用 `wb_headless sweep`；**V0 的诚实做法：如果当前 main 上 `trace` 里没有出生/死亡事件，就只报告 `pop_series` 与终态，不伪造**）。

**指标向量（经 `derived.json` 汇总到 `balance_report.json` 的 `runs[]` 与 `summary{}`）**：

| 指标 | 定义 | 数据来源（V0→V1） | 目标带示例 `[示例，待主理人定]` |
|---|---|---|---|
| `pop_end` / `pop_min` / `pop_max` | 终态/全程最小/最大人口 | `TickMilestone` 的 `pop=`（V0）→ `sweep` 逐 `--interval` 采样 | `pop_end ≥ 0.5 × pop_start` 且 ≤ 2× `pop_start`（240 tick） |
| `extinct_tick` | 人口首次为 0 的 tick | 同上 | `null`（不得归零） |
| `births` / `deaths` / `deaths_by_cause` | 窗口内出生/死亡数及死因分布 | `life_state().stats`（V1 `metrics()` 增字段）或 `LifeState.events`/`deaths` | 240 tick 内 `births ≥ 1`、`deaths ≥ 1`；`starved == 0`（结构修复后） |
| `birth_blocked` | 因户粮不足被阻的分娩次数 | `LifeStats.birth_blocked` | `== 0` 或 ≤ 阈值 |
| `household_food_min` | 户粮最小值（跨户） | `LifeState.households[*].food_store` | `≥ 2`（受孕门槛 6 以下不阻断存续） |
| `events` | 世界事件数 | `TickMilestone` 的 `events=` / `StoryState.log.len()` | `≥ 5`（V0 断言 `events_non_empty` 的强化） |
| `power_delta.<power>` | 神力施放前后差：`Δpop/Δterrain_cells/Δmoist_sum/Δburning_peak/Δburning_ticks/Δspawned` | 同种子「有神力」减「无神力」两次运行（**计数器差分法**，见 §5.3） | 例：`fire` 燃烧峰值 ∈ [30, 400] 格、熄灭 ≤ 300 tick；`rain` Δmoist 均值 ∈ [3, 10]；`spawn_person` Δpop = count（± 正常生死） |
| `power_refused` | 合法神力被拒次数 | `events.jsonl` 的 `PowerRefused` / `Receipt::Refused` | `== 0`（合法参数下） |
| `species_pop.<id>` / `extinct_species` | 物种曲线/灭绝数 | `Observatory`（V1 接 `FaunaState`/`EventLog`） | 无 T0 物种在 4000 tick 内灭绝 |
| `recipe_value_ratio.<id>` | 产出价值 / 投入价值 | 静态：`goods.ron` 价格 × `recipes.ron` | ∈ [0.9, 1.1] |
| `top_dps_species` / `giant_without_predator` | 种族强度与「无天敌」检查 | 静态：`creatures/**` + `_lineage.ron`/`prey_of` | 普通层 DPS 最高者与第二名差 ≤ 15%；`giant` 至少 1 个天敌 |
| `step_ms.p95` / `p99` | 单步耗时（**只做约束，不做目标**） | `metrics.json.step_ms` / `longrun_report` | 1024² P95 ≤ 4.0、P99 ≤ 8.0 ms |
| `audit_violations` / `system_errors` / `panics` | 硬约束 | `metrics.json` | 全 0 |

> 设计要点：**指标分三类**——`hard`（必须为 0/必须成立）、`band`（区间目标）、`report_only`（只记录趋势、不设阈值，避免「未理解的指标」过早设闸造成假红灯）。每一条指标必须在 `balance_budget.json` 里写明 `owner`（何时由谁定）、`rationale`（为什么是这个带）。

### 5.2 可调参数闭集 `tunables.json`

只允许**列出来的**参数被搜索。首版（V0）≤40 条：

```json
{
  "schema": "wb_tunables/v1",
  "content_version": "0.1.0",
  "entries": [
    { "id": "power.fire.cooldown_ticks", "file": "powers.ron", "power": "fire", "field": "cooldown_ticks",
      "kind": "int", "min": 0, "max": 120, "step": 4, "default": 0, "group": "V0_powers", "risk": "low" },
    { "id": "power.fire.max_radius", "file": "powers.ron", "power": "fire", "field": "max_radius",
      "kind": "int", "min": 8, "max": 38, "step": 2, "default": 38, "group": "V0_powers" },
    { "id": "power.rain.max_radius", "file": "powers.ron", "power": "rain", "field": "max_radius",
      "kind": "int", "min": 12, "max": 64, "step": 4, "default": 64, "group": "V0_powers" },
    { "id": "life.pregnancy_ticks", "file": "life/mod.rs(LifeConfig default)", "field": "pregnancy_ticks",
      "kind": "int", "min": 100, "max": 400, "step": 20, "default": 300, "group": "life", "locked": true,
      "lock_reason": "06 §2.4 蓝图常数，改需裁决（life-births 笔记：t25/t42 断言 300）" },
    { "id": "life.base_fertility_q12", "file": "life/mod.rs(LifeConfig default)", "field": "base_fertility_q12",
      "kind": "int", "min": 92, "max": 736, "step": 46, "default": 184, "group": "life" },
    { "id": "creature.locust.density_cap", "file": "creatures/batch*/…locust*.ron", "species": "locust", "field": "reproduce.density_cap",
      "kind": "int", "min": 4, "max": 40, "step": 2, "default": 40, "group": "creatures" }
  ]
}
```

约定：① `locked: true` 的条目（蓝图常数，如 `pregnancy_ticks = 300`）**只允许报告、不允许搜索改动**——想改走裁决（`life-births` WIP 笔记已明确「不改常数、用推定孕期」）；② 每条 `entry` 必须指向 `content/` 某个 .ron 字段或 `wb_sim` 的某个 `Default` 常量（V1 起后者需要一个小型「参数注入」接口，见 §5.6）；③ 搜索器只改 `value`，不改结构。

### 5.3 评估方法与「神力 Δ」的计数器差分法

**为什么用「差分」而不是「单跑读数」**：沙盒里神力施放后世界本来就在演化（人口自然波动、天气随机），单跑读数无法区分「神力效果」与「自然波动」。差分法：

1. 用同一个 seed、同一个场景脚本跑两次：**A 组**在执行到 `Power(power, center, radius, strength)` 的 `CommandSeq` 处照常施放；**B 组**把该 `CommandSeq` 删掉（其余完全相同，包括 `Scenario` 命令顺序——注意删命令会改变命令 seq 编号若用 `next_command_seq` 自增，`RealDriver` 里每个命令 `sim.next_command_seq()` → 只影响 `seq` 数值本身，不影响随机流：`stream(seed, sys, entity, tick, salt)` 不含 seq `[推断，需以 `--dual` 同构验证]`）。
2. 在施放格周围 `radius + 4` 的窗口内、施放时刻 `t0` 起至 `t0 + 2×duration` 的窗口内，对比两组：`Δterrain_cells`（`terrain_snap`/`WorldView` 读取的 `edit_revision` 变化格数）、`Δmoist_sum`（窗口内湿度字段和）、`Δburning_peak`（tick 级 `burning` 格数峰值——V1 由 `PowerRuntime` 暴露只读计数器，V0 从 `trace` 中的 `PowerUsed`/`Receipt` 与后续 `TickMilestone` 近似）、`Δpop/Δbirths/Δdeaths`、`Δspawned`。
3. `power_delta = metrics(A) − metrics(B)`（窗口内积分）。

**优点**：天然消掉「自然波动」；同一对（A,B）也可用于「有/无某规则」「有/无某物种」的效果评估。**成本**：每个神力 Δ 需要 2 次运行；5 种子 × 8 神力 = 80 次短跑（240 tick，512² 每跑 `[推算]` 0.3–0.5 s 含 gen → 40 s 以内）`[估算]`。

### 5.4 搜索算法阶梯与伪代码

**阶梯**（按维度与预算选，全部在 `sweep` 内实现「采样器 trait」）：

| 阶段 | 采样器 | 适用 | 评估次数（量级） | 何时用 |
|---|---|---|---|---|
| L0 | 单参数 1D 扫描 `x ∈ {min..max step}` | 1 个参数、要看「响应曲线」 | 8–20 | `fire.cooldown_ticks`、`rain.max_radius` 等首轮 |
| L1 | 坐标下降（coordinate descent） | ≤8 维、可分离、需要可解释 | 2–3 轮 × 维数 × 3 点 | 第一轮联合调参 |
| L2 | 随机搜索 / 拉丁超立方 + 精英保留 | 3–12 维、有离散+连续混合 | 40–150 | 噪声较大时的稳健基线 |
| L3 | (μ+λ) 进化 / 对角 CMA-ES-lite（`std` 实现，~120 行） | 连续参数 ≤10 维、预算 ≥150 评估 | 80–200 | 需要「联合」优化且 BO 不可用时的主力 |
| L4 | TPE-lite（KDE 代理）或离线 Optuna（仅研究） | 3–12 维、预算紧（≤100 评估）、有剪枝 | 40–100 | 评估昂贵（4000 tick × 1024²）时的首选 |
| L5 | MAP-Elites 档案（V2） | 「给我 12 种不同风味的神力/物种」 | 300+ | 多样性库，不进 V1 |
| — | RL / 自对弈训练 | 不适用 | — | **不做**（§2.2） |

**统一函数签名**（伪代码，Rust `sweep` 与 Node `balance_sweep.mjs` 同构；`[推断]` 性能按 512² 240 tick `[推算]`）：

```text
# ── 评估器（Track A/C 共用）────────────────────────────────────────────
fn evaluate(cfg, seed_set, override_set, budget) -> EvalResult:
    runs = []
    for seed in seed_set:                      # 顺序执行（V0）或线程池（V1）
        r = run_scenario(cfg.scenario, seed, override_set)   # SimSession + 脚本回放
        if not r.hard_ok:                       # panics/errors/audit_violations/超时
            return EvalResult.infeasible(seed, r.reason)      # 硬约束失败 = 不可行，不进目标
        runs.append(extract_metrics(r))
    return aggregate(runs)                      # 逐指标: median, min, max, iqr; 跨种子方差

# ── 目标与约束（多目标，Pareto 支配）────────────────────────────────────
fn score(eval: EvalResult, budget) -> Score:
    hard_ok = all(eval.hard[i] == 0 for i in budget.hard)
    viol = []
    for m in budget.band:
        if eval.median[m] not in m.range: viol.append(distance_outside(eval.median[m], m.range))
    # 稳健性: 训练种子与留出种子中位数同向（带内比例）
    robust = fraction(seeds where metric in range)
    # 改动幅度: L1 距离 / 范围
    move = sum(|override[k] - default[k]| / (max[k] - min[k]) for k in override)
    return Score(hard_ok, viol, -robust, move, eval.vector)
    # 比较: 可行 > 不可行；violation 总和小者优；robust 大者优；move 小者优（字典序/ε-约束）

# ── 搜索主循环（L2 随机搜索 / L3 EA 共用壳）──────────────────────────────
fn search(spec, budget, samples: usize, pop: usize, generations: usize) -> SearchResult:
    rng = SplitMix64(spec.search_seed)          # 搜索器自己的随机；轨迹可复现
    archive = []                                # 所有 (override, Score) 落盘 results.jsonl
    scored = {}
    fn try(x):                                  # 缓存去重（同一个 override 不重复评估）
        key = canonical_json(x)
        if key in scored: return scored[key]
        fast = evaluate(spec, spec.train_seeds[:2], x)     # 快评估：2 种子
        if not feasible(fast) or worst_violation(fast) > early_stop_threshold:
            scored[key] = fast; archive.append((x, fast)); return fast   # 剪枝（pruning）
        full = evaluate(spec, spec.train_seeds, x)          # 全评估：5 训练种子
        scored[key] = full; archive.append((x, full)); return full

    # L0/L1: 1D 扫描 + 坐标下降
    for k in budget.dims_by_sensitivity:        # 敏感性排序（见下）
        for v in grid(budget[k]): try(with(x, k, v))

    # L2/L3: 初始化 + 迭代
    P = [try(random_override(rng, budget)) for _ in range(pop)]
    for g in range(generations):
        P.sort(key=score)                       # 可行+低violation+高robust+小move
        elites = P[:pop//2]
        children = [mutate_or_crossover(rng, pick(elites), budget) for _ in range(pop - pop//2)]
        P = elites + [try(c) for c in children]
    # 留出验证（只在最后对前 K 个候选做，避免过拟合留出集）
    top = P[:K]
    for c in top: c.holdout = evaluate(spec, spec.holdout_seeds, c.x)
    return SearchResult(ranked=top, archive=archive)
```

**敏感性排序**：在扫参数之前，先做一轮「一次动一个参数 ±1 step」的慢评估（`OFAT`），按目标变化量排序，把预算集中在前 6 个参数上——避免 40 维盲目搜索 `[归纳，来自 W13-47 对高维 BO 失效的提示]`。

**剪枝（pruning）**：`fast = 2 种子 × 240 tick`，若 `pop_min == 0` 或 `violation > 10×容忍` 直接淘汰，不进入 5 种子/4000 tick——这就是 Optuna「efficiently pruning unpromising trials」（W13-50）在本项目的最小实现。

### 5.5 落地形态：V0 的 `balance_sweep.mjs` 与 V1 的 `wb_headless sweep`

**V0（不改 Rust，先可用）**：

```text
content/tools/
├── balance_sweep.mjs        # 编排器：读 sweep_spec.json → 调 wb_headless scenario（--driver sim --json）
│                            #   → 多种子串行/并行（child_process）→ 解析 metrics.json/trace.jsonl
│                            #   → 写 <out>/balance_report.json（含 pop_series/差值/漂移）
├── balance_budget.json      # 区间/硬约束/种子数（V0 只含 population/births/deaths/events/step_ms）
├── baselines/balance_v0_0_1.json  # 基线快照（commit + content_version + data_hash + seed + 指标向量）
└── author/tunables.json     # 可调参数闭集（§5.2）
```

`balance_sweep.mjs` 关键约定：
- 只调 `wb_headless` 已有 CLI：`scenario <file-or-name> --driver sim --seed <s> --out <dir> --json`；二进制路径解析复用 `soak.mjs` 的做法（`WB_HEADLESS_BIN` → `$CARGO_TARGET_DIR/release` → `target/release` → `target/debug`，`scripts/soak.mjs` 头部注释）；
- 并发：`child_process.spawn` 池，默认 `min(4, cpus-1)`（Windows 上 `wb_headless` 进程冷启动 + 1024² gen 约 0.3–2.6 s，见 `V0_18_SOAK_LONGRUN_REPORT.md` 表 6.1；512² 约 0.27 s）→ **种子间并行、种子内串行**，保证模拟本身仍是单线程确定性；
- 覆盖层（override）：V0 **不直接改 `content/`**——把 `content/` 复制到 `<out>/overlay_content/`（或使用 `wb_mod` 之外的最小复制），只对 `tunables.json` 指向的字段做字符串级替换（对 .ron 文件做「字段名 + 值」精确正则替换，并由 `check_content.mjs` 复验）——**这是 V0 的权宜**；V1 的 `wb_headless sweep` 在内存里注入（不落盘）。
- 诚实性：若 `metrics.json` 的 `driver != "sim"` 或缺少 `gen.ran` → 报告 `gate_eligible=false`（沿用 `soak.mjs` 口径），不把 toy 跑当证据。

**V1 `wb_headless sweep`（Rust，进程内批量子命令）**：

```
wb_headless sweep --spec content/tools/sweep/v0_life_240.json --out out/sweep_001 --json
  ├─ 读 SweepSpec（零依赖 JSON 子集，复用 json.rs）
  ├─ 对每个 seed：构造 SimConfig / 场景命令序列（复用 scenario_file 的解析 + 命令映射，不启进程）
  ├─ 进程内线程分片：N = --threads（默认 min(4, cpus-1)），每线程独立 SimSession（无共享状态）
  ├─ 参数覆盖层：Override { power_meta 字段, LifeConfig 字段, 物种/规则数值 } 在装配期注入
  │     · 神力：PowerRegistry::from_wb_data_defs 已能覆盖 base_radius/max_radius/default_strength/cost_faith/cooldown_ticks
  │       （registry.rs:1629-1663）→ 覆盖层只需在装配后 set_meta 再叠加一次
  │     · 生命：SimConfig / LifeConfig 目前不是 SimConfig 字段 → 需最小增量：LifeSystem::from_state 前构造 LifeState 并写 cfg，
  │       或 SimConfig 增 #[serde(skip)]? 不可（存档兼容）→ 用“装配期注入回调”而非改 SimConfig（见 §5.6）
  │     · 物种/规则：wb_data 的 ContentFiles 由 RON 文本解析 → 覆盖层 = 对解析后的 Def 结构改数值再 build_bundle
  │       （build_bundle(&ContentFiles) 是纯函数，不碰文件系统；bundle.rs:194）
  ├─ 流式收集：每 seed 每 --interval tick 采样 metrics() → pop_series/births/deaths（只读，不进世界状态）
  └─ 输出 sweep_report.json：schema/内容哈希/git_sha/种子列表/每种子指标/聚合/排名/耗时/漂移
```

### 5.6 与 `SimSession` 的最小接口增量（V1，不改 R0 契约）

| 增量 | 位置 | 形状 | 风险 |
|---|---|---|---|
| `RealDriver::metrics()` 增只读计数 | `wb_headless/src/real_driver.rs:290` | 追加 `births, deaths, birth_blocked, disease_infections, households, food_total, marriages, mental_breaks, live_events`（读 `sim.life_state()` / `sim.econ_state()`） | 极低：只读；不改 `SimState`/哈希；`metrics.json` 多几个键后 `scenario_file` 的 `metric_range` 断言可直接用 |
| 生命周期参数注入：`SimSession::from_bootstrapped_with_life_cfg`（或 `LifeSystem::from_state` 后 `life_state_mut()` 改 `cfg` 再 `rehash`） | `wb_sim::session` | 装配期函数（非运行期开关） | 中：`LifeState.cfg` 参与 `state_hash`（`life/codec.rs:914` `Enc for LifeConfig`）→ 注入后必须重算哈希；仅用于 sweep 进程，不进存档路径 |
| `override_enabled: Option<OverrideSet>` 传给 `SimConfig`？ | **不做**：SimConfig 被序列化进存档载荷（`host.rs:1223-1238`） | — | 避免存档兼容变更（同 I-12 §注：V0/V1 不往 SimConfig 加字段） |
| `wb_headless sweep` 子命令 | `wb_headless/src/sweep.rs` + `cli.rs` | 新增 `CliCommand::Sweep` | 低：只增不改；不引入依赖；`wb_headless` 已有依赖集足够（`wb_sim`/`wb_data`/`wb_world`） |
| `Observatory` 接入 sweep 报告（可选） | `wb_sim::observatory::content` | 每个物种一条 `PopulationCurve` | 低：只读；`export_json` 有 1.4 MB 体量（`I6_EVO_OBSERVATORY_REPORT.md`），sweep 只取摘要 |

> 上述增量全部在 `wb_headless` 与 `wb_sim` 装配层，**不改 `wb_api` 公开类型**（除非 `SimDriver` trait 要加 `sample()`——不需要，sweep 不经过 trait，直接用 `SimSession` 循环 `step_one()` 并在循环里 `metrics()`）。

### 5.7 首轮扫描建议（V0 收尾/V1 开工时执行，供辩论与裁决参考）

| 组 | 参数 | 扫描 | 主要看什么 | 预期 |
|---|---|---|---|---|
| G-life | `base_fertility_q12`、`min_food_for_conception`、`forage` 相关常量（`life-births` 合入后） | 1D 各 5 点 | 240 tick `pop_end`/`births`，4000 tick 曲线是否指数爆炸 | `base_fertility_q12 ∈ [138, 230]` 内 `pop_end/pop_start ∈ [0.8, 1.3]` `[推断]` |
| G-fire | `fire.cooldown_ticks`、`fire.max_radius`、`fire.default_strength` | 1D 各 5–6 点 + 3 维随机 20 点 | 燃烧峰值格数、熄灭 tick、`pop` 影响 | cd 20、r24、strength 450 附近进入「烧得起来但不失控」带（`content-balance-v0` 的初值） |
| G-rain | `rain.cooldown_ticks`、`rain.max_radius`、`default_strength` | 1D 各 4 点 | Δmoist、灭火时间、与 fire 的先后克制 | cd 40、r48 附近 |
| G-creature | 4 个爆炸繁殖种 `density_cap`、`litter`；6 个巨型种 `hp` | 1D 各 4 点 | 4000 tick 种群曲线是否爆炸/灭绝 | locust 等 `density_cap` 降到 1/3–1/2，巨型种 hp 或纳入天敌 |
| G-econ | 7 个无定价物品、12 配方 `value_ratio` | 静态重算（不需要模拟） | 0.9–1.1 | 直接改 `goods.ron`/`recipes.ron` |

### 5.8 成本估算（`[估算]`）

- V0 `balance_sweep.mjs` + `balance_budget.json` + `tunables.json` + 基线：1–1.5 人日（脚本 ~350–450 行，复用 `soak.mjs` 风格）。
- V0 首轮扫描实际墙钟：512² 5 种子 × 1 场景 × 每跑 ~0.5–1 s（含 gen 0.27 s + 240 tick）→ 单组 1D 扫描 6 点 ≈ 30 s；全部 G-life/G-fire/G-rain ≈ 5–10 分钟；1024² 每跑 gen 约 0.3–2.6 s（共享机负载波动大，`V0_18_SOAK_LONGRUN_REPORT.md` 表 6.1 记录 269.7 ms vs 2659 ms）→ 建议 V0 扫描统一用 512² + seed 3271 为主、1024² 只做终验。
- V1 `wb_headless sweep` + 采样器 + `RealDriver::metrics()` 扩展 + 生命周期注入：3–4 人日；`balance_gate.mjs` + 预算 + CI 接线：2 人日；Content Forge 7 关 + provenance：2–3 人日；合计 8–12 人日（不含内容创作与审校）。

---
## 6. Track B：Content Forge——候选内容生成与审校入库管线

### 6.1 定位：生成器「起草」，闸门「过滤」，人「裁决」

借鉴 RimWorld `Defs` 的「模板 + 引用」（W13-08）、文法 PCG 的「结构 + 属性」（W13-56）、LLMaker 的「function calling 保证一致性」（W13-41）、Stellaris 的「LLM 脚手架 + 人控文本 + 披露」（W13-10）、Steam 的「Pre-Generated 披露」（W13-16），Content Forge 由三类生成器与五道闸门组成：

```text
   ┌──────────────────────────── 生成器（离线，可插拔）────────────────────────────┐
   │ G1 数值扰动/模板派生（确定性，零依赖 JS）                                        │
   │    · 规则：从 8 条 tpl_* 模板 + 参数（触发周期/阈值/冷却/权重/效果幅度）派生变体    │
   │    · 物种：按 12 类目矩阵 + 生态位/体型/食性/密度上限组合派生（参考 data_creatures 的 60 个 batch2）│
   │    · 神力：从五套参数化 handler 模板（V1 D-V1-03「40 占位以五套参数化 handler 工厂转正」）派生  │
   │    · 配方/商品：按价值比与投入产出派生                                              │
   │ G2 LLM 起草（可选、默认关、离线；只产出 JSON 候选，不写 RON）                         │
   │    · 输入：schema 摘要（wb_data 字段集/枚举/区间）+ 3 个同类示例 + 设计要求（JSON）     │
   │    · 输出：{"id","fields":{...},"rationale_zh":"…","sources":[…],"ai_assisted":true} │
   │    · 约束：只允许「文案/lore/描述/命名 + 数值初稿」；不允许新机制、不允许新 tag/enum 值     │
   │ G3 组合器：G1/G2 的字段合并 → 交给确定性 renderer（现有 author/*.mjs 风格）产出 RON     │
   └──────────────────────────────────────────────────────────────────────────────┘
                                        │ 候选包 content_candidates/<candidate_id>/
                                        ▼
   ┌─────────────────────────── 五道闸门（每道都有脚本/命令与可机读输出）──────────────────────────┐
   │ 闸 1 结构：wb_data::validate（Rust 终审）+ check_content.mjs + check_batch2 + recompute_prey_of  │
   │       · 0 error；warnings 必须逐条附说明（现有 45 warn 口径：8 模板常量/27 无主语 tag/10 信仰圣地）│
   │ 闸 2 模拟 smoke：wb_headless scenario（含新内容的场景）/ balance_sweep（5 seed × 240 tick）       │
   │       · 新条目被实际加载（counts +1 / content_hash 变）；无 panic/error；相关指标不越界             │
   │ 闸 3 平衡回归：balance_gate.mjs（见 §7）——不劣化既有基线（漂移在容差内）                          │
   │ 闸 4 独立审校：审校子进程按《内容审校 checklist》（可玩性、生态张力、数值区间、可解释性、许可/AI 披露）│
   │ 闸 5 主进程裁决：adopted / revise / rejected → 入库 PR（bump content_version、重算 manifest、     │
   │       更新 content_hash 金值、写 CHANGELOG 与 PROVENANCE）→ 可一键回滚（git revert + 版本回退）    │
   └─────────────────────────────────────────────────────────────────────────────────────────────┘
```

### 6.2 候选包格式 `content_candidates/<candidate_id>/`（V0 只约定目录，不入运行时）

```text
content_candidates/I13-2026-1221-fire-goblin/
├── manifest.json          # candidate_id, generator(G1/G2), base_content_version, created_at, status, author
├── candidate.json         # 结构化候选规格（JSON，schema 校验对象）
├── content_overlay/       # 仅放受影响的 .ron 文件（整文件，含人读注释头：Generated-by / AI-assisted / Human-edited）
│   ├── creatures/batch2/…_fire_goblin.ron
│   └── lang/zh_cn.additions.ron  (可选：文案 key)
├── provenance.json        # 来源/许可/AI 披露/审校记录（见 §6.4）
├── eval/                  # 闸 2/3 的输出：sweep_report.json、gate_report.json
└── review.md              # 审校意见（闸 4）与主进程裁决（闸 5）指针
```

**硬规则**：候选目录**不得**直接出现在 `content/`；`content/` 只接受经闸 5 的 PR。`wb_data` 加载器只扫 `content/`，候选目录天然不被运行时读取（`load_dir` 仅接受 `.ron` 递归 + 已知文件，`wb_data/src/load.rs`）。

### 6.3 三条生成线的具体做法

**G1-a 规则变体**（风险最低，建议 V1 首批）：
- 现有 96 条规则已有 8 条模板（`tpl_predation/tpl_fear/tpl_contagion/tpl_scavenge/tpl_herd/tpl_combat/tpl_fire`…）；一条候选规则 = `{template, on:{every}, when 参数化, then 参数化, priority, weight, cooldown, tags, source: Derived(from: template)}`。
- 生成逻辑（伪代码）：

```text
fn rule_candidates(rng, templates, vocab, n):
    out = []
    for _ in range(n):
        t = pick(rng, templates)
        p = sample_params(rng, t.param_space)        # 每个模板声明：周期∈{4,8,20,40}、阈值∈[0.2,0.7]、冷却∈[4,60]、权重∈[0.2,1.0]
        r = instantiate(t, p)                         # 只用 dsl::atoms 闭合枚举 + registry 里已有的 tag/effect/intent
        r.id = "r_cand_" + slug(t, p)
        r.source = Derived(from: t.id)
        if not validate_rule_atoms(r, vocab): continue # 引用闭包（tag/effect/intent/event 都在 registry.ron）
        out.append(r)
    return dedupe_by_semantic_hash(out)               # 与现有 96 条 + 彼此的 (when-kinds, then-kinds, targets) 语义去重
```

- 约束：新规则**只能引用 registry 已有的 tag/status/intent/event**（`registry.ron` 117 tags）；不得引入新枚举值（避免 schema 变更）；`priority` 落在 `[50, 200]`（现有 R-01=100、R-02=200 的区间）。

**G1-b 物种变体**（V1 后半或 V2，风险中等）：
- 复用 `data_creatures.mjs` 的 12 类目矩阵：新物种必须声明 `taxonomy(niche, body_class, sapience, faction_kind)`、`diet`、`habitat`（26 群系子集）、`capacity(per_cell, global_cap)`、`reproduce(density_cap, litter, gestation)`、`prey_of`（由 `recompute_prey_of.mjs` 反向重算）。
- **生态位约束**（来自 `content-balance-review` 的教训）：新物种必须至少满足「有 ≥1 天敌 或 有 ≥1 猎物 或 是生产者」之一（不然就是孤立点；审查发现 18 个孤立种、39 个非神话无天敌）；`giant` 体型必须被至少 1 个 `predator` 的 `prey_of` 包含；爆炸繁殖种（`gestation ≤ 20` 或 `litter ≥ 3`）必须 `density_cap ≤ 20` 且速度/捕食者为它提供反馈。
- **数值锚**：以同类目已有物种的 `hp/attack/xp/capacity` 分位数 [P25, P75] 为默认带（`content-balance-review.md` §2.1–2.4 的分位数口径），超出必须写 `rationale`。

**G1-c 神力变体/转正**（与 V1 D-V1-03 对齐）：
- V1 的 40 个占位 handler「五套参数化 handler 工厂转正」本身就产生 `PowerDef` 参数（base_radius/max_radius/strength/cd/cost_faith/params），Content Forge 的职责是：对每个转正神力，用 SimTune 的 `power_delta` 评估器量出 Δ 并检查是否落在「D-03 神力强度带」内；不在带内 → 生成参数候选（cd/radius/strength）→ 再评。
- 「强度带」建议（`[示例]`）：以 V0 8 神力为参照系，按类别定义：**地形类** 改动格数 ∈ [r²·0.15, r²·0.6]；**灾害类** 死亡/伤害数 ≤ 同半径 `fire` 的 3×、燃烧/残留时长 ≤ 2 天（480 tick）；**增益类**（bless/heal）效果持续 ∈ [100, 400] tick 且不叠加为永久；**生成类**（spawn_person）count ≤ 10 且受人口上限约束。

**G2 LLM 起草**（可选、默认关；V1 可做小试点）：
- 使用场景限定为：① 新内容的 `loc` 文案（中/英）与 `lore` 描述草稿；② 规则/物种候选的 `rationale_zh` 与命名；③ 数值初稿（必须再过 G1 的约束与闸 1–3）。
- **协议**：系统提示给出 JSON schema（字段集/类型/枚举/区间/禁用项：不得新增 tag/枚举/机制）；few-shot 用 3 个已入库条目；要求输出严格 JSON；解析失败重试 ≤2 次；任何字段缺失/越界即拒收。若未来模型支持 grammar-constrained decoding（W13-42）或 function calling（W13-41），优先用工具调用返回结构化参数。
- **禁止**：LLM 生成 RON 文本直接落盘（必须经 renderer）；LLM 决定机制/公式/新枚举；LLM 作为最终审校；LLM 在运行时生成（Live-Generated 驳回）。
- **记录**：每条候选在 `provenance.json` 记 `ai_assisted: true, tools: ["<model-name>"], prompt_digest: "sha256:…", human_edit: "…"`。

### 6.4 provenance 与 AI 披露：`provenance.json`（候选）/ `content/PROVENANCE.ron`（入库）

候选包 `provenance.json` 字段（JSON，schema `wb_provenance/v1`）：

| 字段 | 含义 | 例 |
|---|---|---|
| `entry_id` | 内容条目 id | `creature.fire_goblin` |
| `origin` | `human` / `template` / `llm_assisted` / `llm_drafted_human_edited` | `llm_assisted` |
| `generator` | 生成器 id + 版本 | `forge-g1b/0.1.0` |
| `ai` | `{assisted: bool, tools: [...], prompt_digest, human_edit_note}` | 与 I-10 `artpack.ron` 的 `ai` 字段同构 |
| `license` | 条目内容许可（SPDX 或 `project-internal`） | `project-internal`（官方内容默认） |
| `sources` | 引用的外部资料/灵感（URL/文献）与「是否复制文本」 | `[]` |
| `review` | 闸 4 审校人/子进程 id、结论、日期 | `review-forge-2026-12-21: pass with notes` |
| `adopted_in` | 入库 `content_version` 与 PR/commit | `0.2.0 / feat/content-forge-batch1` |

入库后由 `build_manifest.mjs` 的扩展（或独立 `build_provenance.mjs`）汇总为 `content/PROVENANCE.ron`（只追加、不修改历史条目；与 `manifest.ron` 互不替代），并在发布物中生成 `CREDITS`。**与 Steam Content Survey 的对应**：`ai_assisted=true` 的入库条目 = Pre-Generated AI content，发布时在 Content Survey 中勾选并说明「AI 仅用于文案/数值初稿，经人工审校与自动校验」；运行时无 AI 生成（`ai.live = false`）`[推断，以发行时 Valve 实际表单为准]`。

> 说明：`manifest.rs`（`wb_mod::ModManifest`）没有 `ai` 字段，本议题**不改 `wb_mod` 清单**——provenance 是官方内容包的发布/审计元数据，不是运行时加载输入；未来社区内容包若要披露，可在 `wb_mod` 的 V2 schema 里加可选 `ai` 字段（不阻塞本议题）。

### 6.5 回滚

- **版本回滚**：`content_version` 采用 semver（`0.1.0` → `0.2.0` 加内容 → `0.2.1` 调参）；每次入库 PR 的 `content_hash` 金值与 `baseline.json` 在同一提交更新；回滚 = `git revert` 该 PR + 重跑 `build_manifest` + 重跑 Balance Gate 对齐基线。因为 `content_hash` 由 `wb_data::hash` 对内容文件确定性计算（`hash.rs`），回滚后的哈希与回滚前基线逐字节一致 `[推断，由 data_hash 定义保证]`。
- **候选回滚**：候选目录不参与运行时，废弃候选只需将 `manifest.json.status` 置 `abandoned` 或移入 `content_candidates/_rejected/`。
- **调参回滚**：SimTune 只产出 `results.jsonl` + 推荐覆盖层；未入 PR 的推荐不影响任何文件。

---

## 7. Track C：Balance Gate——平衡回归门禁

### 7.1 门禁结构

```text
verify_v1 --lite（每次合并） / 每晚 / 发布前
   └─ balance_gate.mjs
        ├─ 读 content/tools/balance_budget.json（指标、区间、种子、容差、owner、rationale）
        ├─ 读 content/tools/baselines/<content_version>_<git_sha>.json（基线指标向量）
        ├─ 跑 3 个场景 × 3 种子（快速档）：v0_life_240（240 tick）· v1_life_4000（4000 tick，10 年）
        │     · v1_powers_delta（8/20 神力 Δ，差分法，5 种子）· v1_eco_static（静态：配方价值比/物品定价/物种生态矩阵）· v1_gen_4000（worldgen 产物统计）
        ├─ 逐指标:  |x - baseline| ≤ tol → OK；在区间内但漂移 > tol → WARN；
        │           越出区间 → FAIL；硬约束（panics/errors/audit_violations/step_ms 预算）→ FAIL
        └─ 写 out/balance_gate/report.json：overall PASS|WARN|FAIL，逐项证据（场景/种子/值/基线/区间/漂移/owner）
```

**指标预算文件 `balance_budget.json` 的条目形状**：

```json
{
  "metric": "pop_end_ratio", "scenario": "v0_life_240", "seeds": "train",
  "band": [0.8, 1.4], "drift_tol": 0.15, "kind": "band", "owner": "content-balance",
  "rationale": "240 tick(一昼夜) 出生~死亡应大致平衡，允许 ±20% 波动（life-births WIP 实测 54→57 / 64→70）"
}
```

**分级**：`P0-gate`（硬约束与「人口不归零」——红灯阻断）；`P1-band`（区间与漂移——WARN，登记）；`P2-report`（只报告）。与 `soak.mjs` 的门禁诚实口径一致：任何非 `gate_eligible`（`driver != sim`、`world_stepped=false`）的运行只能记 PENDING，不得当 PASS。

### 7.2 静态指标（不需要模拟，秒级；V0 即可做）

| 指标 | 计算 | 数据 | 现状值（`content-balance-review`） | 目标带 `[示例]` |
|---|---|---|---|---|
| 配方价值比 | `Σ(output.price×qty) / Σ(input.price×qty)` | `goods.ron`+`recipes.ron` | `forge_iron_tool 0.47`、`mint_coin 0.80`；7/12 引用无定价物品 | 全部 ∈ [0.9, 1.1] |
| 商品价格双轨 | `goods.price` vs `wb_sim::econ` 内置价 | `goods.ron` vs `econ` | 12/16 不一致 | 16/16 一致 |
| 顶级 DPS 差 | 普通层 DPS 第一名与第二名比值 | `creatures/**` | tiger 2.31 最高 | ≤ 1.15 |
| 巨型种天敌数 | `prey_of` 含巨型种 id 的捕食者数 | `creatures/**` | 6 个巨型种无/近无天敌 | ≥ 1 |
| 爆炸繁殖种 | `gestation`/`litter`/`density_cap` 排序 | 同上 | locust 倍增 6 tick、bee 9、anchovy 9、shrimp 10 | 全部 `density_cap ≤ 20` 且有反馈 |
| 孤立物种数 | 无 prey/predator/共生边 | `_lineage.ron`+`prey_of` | 18 | ≤ 5（非神话） |
| 捕食图成环 | DAG 检测 | 同上 | 0 环（健康） | 0 |
| 群系权重和 | 26 群系的权重设计 | `biomes.ron` | 阈值覆盖、无权重 | 不适用（记录） |
| 物种数值分位数 | 同类目 hp/dps/capacity 的 P25/P50/P75 | `creatures/**` | §2.1–2.4 已测 | 新物种落在 P25–P75 或附 rationale |
| 规则覆盖 | 96 规则的主语 tag 覆盖、窄规则数 | `rules/**` | 27 条无主语 tag、21 条极窄 | 不恶化 |

静态指标全部可由 `content/tools/check_balance_static.mjs`（或扩展现有 `check_content.mjs` 的 `--report` 模式）在 1 秒内算出，零 Rust、零依赖——最适合放进 V0 收尾与每次内容 PR 的快速门禁。

### 7.3 模拟指标（V0 最小集 → V1 完整集）

- **V0**：`v0_life_240`（`scenario v0_slice.ron --driver sim`，5 种子）：`pop_min ≥ 1`、`pop_end_ratio ∈ [0.5, 2.0]`、`births ≥ 1`、`deaths ≥ 1`、`events ≥ 5`、`power_refused == 0`、`panics/errors/audit_violations == 0`、`step_ms P95 ≤ 4.0`。这组阈值全部直接由 `v0_slice.ron` 已有断言（`bootstrap_population`、`births_observed`、`deaths_observed`、`powers_used`、`powers_not_refused`、`no_error`）覆盖——**V0 不需要新断言类型**，只需外层 `balance_sweep.mjs` 多种子跑 + 汇总。
- **V1**：加 `v1_life_4000`（10 年，人口不在 4000 tick 内指数爆炸/灭绝；死因分布含 `Aged`/`Starved`/`Disease`/`Predation` 各类非零但各自 ≤ 60%）、`v1_powers_delta`（20 神力 Δ 带）、`v1_creature_4000`（`Observatory` 物种曲线：T0 物种无一灭绝）、`v1_eco_4000`（`wb_sim::econ` 价格/库存有界——已有测试 `t1_steady_state_price_bounded_no_divergence` 40k tick，作为长评估器可直接复用）。
- **数据来源**：见 §5.1 指标表；V1 起 `RealDriver::metrics()` 增只读计数后，`scenario_file.rs` 现有 `metric_range`/`metric_min` 断言即可表达「`births ≥ 1`」等，而不用解析 trace。

### 7.4 报告与漂移

`balance_gate` 的输出包含三层：① `summary{overall, counts, gate_eligible}`；② `metrics[]`（逐指标：值、基线、区间、漂移、状态、owner）；③ `evidence`（每个指标的 run 目录相对路径、seed、`data_hash`/`rule_hash`/`content_version`/`git_sha`、`host`）。「谁变好/谁变坏」由与上一版 `baseline.json` 的差分直接给出；`balance_report.json` 的 `schema` 与 `longrun_report.json`/`soak_summary.json` 同风格（`schema_version` + `kind` + 键顺序固定）。

---

## 8. 与 I-08 / I-05 / I-10 / I-12 / I-03 / I-07 的边界（一张表钉死）

| 议题 | I-XX 做什么 | I-13 做什么 | 边界（不做什么） |
|---|---|---|---|
| **I-08 演化实验室**（verdict：P0 只读观察台 / P1 条件实验档 `LabProfile` / P2 铸造器门控；EVO 默认关） | 面向**玩家**的可玩功能：观察台看谱系/种群；实验档在隔离世界改环境条件做对照；铸造器（P2）让玩家设计物种 | 面向**作者/开发**的离线工具：产出并校准 `content/` 的内容与数值，不产生玩家可见玩法 | I-13 不新增游戏内 UI；不启用 EVO；不调 `LabProfile` 的玩家侧语义；Online/玩家驱动调参不做。**可复用**：`Observatory` 作为指标源；`LabProfile`（P1 后）作为「实验条件」的合法表达；P2 铸造器的闭集部件（若采纳）作为 G1-b 的上游 |
| **I-05 活世界导演** | 只读导演、故事卡、D-lite 神话；LLM 只可选出书人声音（默认关、Narrative 不入 `world_hash`） | Content Forge G2 的 LLM 只产出**离线候选文案/JSON**，经闸门后以静态内容入库 | 不做运行时 LLM；不做 LLM 导演；不让 LLM 写 `lore` 以外的机制文本入 `world_hash` 表面 |
| **I-10 Art Pack** | 美术包 `artpack.ron`（license + ai 字段）、校验、回退、切换 | provenance 的 `ai`/`license` 字段形状与 `artpack.ron` **同构**（同一套披露口径）；若未来美术包与内容包联合发布，provenance 合并展示 | I-13 不碰美术资产；不定义 `artpack_hash`；不改 `wb_render` |
| **I-12 Logic Swap** | 逻辑模块槽位/端口 trait/A-B 三档（T0 逐字节等价、T1 行为可接受、T2 预算）+ `wb_headless ab` | 调参属于「有意改数据」→ 归 T1 行为档：**不要求 `world_hash` 相等**，要求 T1 指标向量（采用 I-12 §6.3 的最小指标集）+ T2 预算；sweep 报告字段与 I-12 A/B 报告对齐（`git_sha`/`module_manifest`/`data_hash`/`rule_hash`/种子/主机） | 不做算法替换（那是 I-12）；不建端口 trait；不做运行期热插拔 |
| **I-03 内容 API** | 内容 schema/校验/哈希/overlay | 候选内容必须过 `wb_data::validate_all`；候选补丁 V1 只做整文件替换 + diff，不发明补丁语言 | 不新增 `wb_data` 字段（`provenance` 在 `content/` 旁的独立文件，不进 schema 加载）；不改 `wb_mod` overlay |
| **I-07 种子 DSL** | `WorldSeedDoc`/`SeedShare v2` 参数卡 | sweep 的 `sweep_spec.json` 与 `SeedShare` 的种子字段对接（同 seed/id 语义），但不定义新种子格式 | 不做种子分享/挑战玩法 |
| **`wb_mod`** | 运行时 Mod 数据 overlay（五阶段、`PatchOp` 闭集）、**不加载代码** | Content Forge 是 **作者侧**；不向玩家暴露；候选包不是 Mod | 不把 `content_candidates/` 加进 `wb_mod` 加载路径；不做社区下载/在线仓库（V2 门控） |
| **I-01 脚本** | 裁决 B：数据 DSL，不建 `wb_script` | 搜索器/Candidate 生成器是离线工具代码，不是游戏内脚本 | 不建 `wb_script`；不在 `content/` 里放可执行脚本 |
| **V1-P13 / V1-P14** | 内容门禁（validate 0 error、`content_hash` 稳定、artqa）与可扩展性演练（新增 1 物种 0 行 Rust） | Balance Gate 是 V1-P13 的「平衡维度」细化（validate 管结构、gate 管行为）；Content Forge 是 V1-P14「新增物种 ≤4 文件 0 行 Rust」的加速器 | 不替代 artqa、palette_lint、性能回归（NFR-19） |

---

## 9. 与「内容版本 / 哈希 / 许可 / AI 披露 / 回滚」的端到端追溯

一条内容条目从出生到入库的版本轨迹：

```
tunables.json / template / LLM JSON
   → 候选包 content_candidates/<id>/   [provenance.json: origin=template|llm_assisted, ai{...}, generator, base_content_version]
   → 闸 1..5（evaluate + review + 裁决）
   → PR: content/** 改动 + content/manifest.ron（content_version 0.1.0→0.2.0, 重算 counts/sha256）
        + content/PROVENANCE.ron（新增 entry）+ content/tools/baselines/balance_0.2.0_<sha>.json
        + content_hash 金值更新（wb_data 测试）+ CHANGELOG 一行
   → CI: check_content + cargo test -p wb_data --test content_pack（0 error）
        + balance_gate（PASS 或已登记 WARN）+ verify_v1 --lite
   → 合入 main；回滚 = git revert + 重跑 manifest/provenance/gate，content_hash 回到旧值
```

**哈希口径**：`content_hash`（`wb_data::hash`）= 规范化内容态的 blake3；`rule_hash` = blake3(domain ‖ data_hash ‖ schema_version ‖ sim_version ‖ …)（`wb_data/src/hash.rs:1-12`）；`world_hash` 不含任何 provenance/AI 字段。**任何调参入库都必然改变 `content_hash`**（因为数值变了），所以「`content_hash` 稳定」在 V1-P13 的含义是「同一 `content_version` 多次构建哈希不变」，而不是「调参不改哈希」；金值更新随 PR 走并在 PR 描述里写明 `old → new`。

**许可**：官方 `core_default` 内容全部 `project-internal`（随游戏发布）；若未来引用外部 CC0/CC-BY 文本（如维基）——G2 禁止 LLM 照抄外部文本，`sources[]` 只记 URL 与「未复制文本」；发布 CREDITS 由 `PROVENANCE.ron` 自动生成。

---

## 10. 成本、风险与缓解

| 风险 | 说明 | 缓解 |
|---|---|---|
| **确定性被破坏** | 搜索器若在 `wb_sim` 里引入随机/线程竞态/墙钟，DetL1 失守 | 搜索器不进 `wb_sim`；`sweep` 每线程独立 `SimSession`（无共享可变状态）；每候选跑一次 `--dual` 抽检（同种子两次 `world_hash` 一致）；`balance_gate` 的 `evidence` 写 `final_state_hash` |
| **Goodhart / 过拟合** | 优化器为达标把不可见维度弄坏（如把生育率调到 0.99 规避饥荒死亡） | 硬约束优先；留出种子；改动幅度惩罚；`report_only` 指标记录；审校 checklist 必看「死因分布」「被调参数是否偏离蓝图常数」 |
| **把结构 bug 调成「看起来能跑」** | 如夹具路径无户无粮，用 `base_fertility_q12` 调高来「补人口」 | 「先修尺子再调参」：调参前先过 G-10 前置自检 + `life-births` 结构修复；`locked` 参数（蓝图常数）不得被搜索 |
| **审校负担** | 每个候选都要人/子进程看 | 自动闸 1–3 过滤 90% 以上 `[推断]`；审校只需要看「过闸候选」+ 证据链；每批 ≤8 个候选；批量审校 checklist |
| **AI 披露 / 许可** | LLM 生成内容无披露、抄外部文本 | provenance 强制字段；G2 禁止新机制/新枚举；`sources` 记「未复制」；发布时按 Steam Content Survey 勾选 Pre-Generated |
| **内容版本/hash 漂移** | 调参 PR 改金值被当成「测试坏了」 | PR 模板写明「数值变更 → `content_hash` 金值随 PR 更新」；`baseline.json` 与 `content_version` 同提交 |
| **时间盒膨胀** | 从「一个扫描脚本」膨胀到「自建 Optuna + RL + 在线平台」 | V0 只做 3 件（§0.2）；V1 上限 8–12 人日；V2 全部门控；不做 RL/在线/遥测 |
| **Windows 环境细节** | 长路径、`spawn` 引号、并发进程数、`cargo` 冷启动 | 复用 `soak.mjs` 的 `spawnSync` 封装与二进制路径解析；512² 优先；`--out` 使用仓库外/`target/` 下短路径 |
| **与在飞分支冲突** | `life-births`/`content-balance-v0`/`v0-T7-port` 正在改同一批文件 | I-13 的 V0 产物只在 `content/tools/` 新增文件；不改 `wb_sim`/`wb_headless` 源码（`sweep` 在 V1 才做） |

**成本汇总（`[估算]`）**：V0 2–3 人日；V1 8–12 人日；每次内容 PR 的 Balance Gate 机器时间：静态 < 1 s，240 tick × 3 种子 `[推算]` 约 3–10 s（512²），4000 tick × 3 种子 `[推算]` 约 30–120 s（受 `V0_18_SOAK_LONGRUN_REPORT.md` 中 P99 尖峰影响，需配合 `perf-spike-fix`）；首轮 SimTune（G-life/G-fire/G-rain）墙钟约 5–15 分钟 `[推算]`。**时间盒**：V0 产物一个子进程会话（≤1 天）；V1 拆 4 个任务（sweep / gate / forge / provenance）各 ≤2–3 天。

---

## 11. V0 / V1 / V2 分阶段建议与辩论题

### 11.1 V0（现在～M9 关闭；不占 V0 冻结资源，只做「尺子」）

1. `content/tools/balance_sweep.mjs`（零依赖 Node；读 `sweep_spec.json`，调 `wb_headless scenario --driver sim --json` 多种子；解析 `metrics.json` + `trace.jsonl` 的 `TickMilestone` 得 `pop_series`；写 `balance_report.json`；`driver != sim` 时 `gate_eligible=false`）。
2. `content/tools/balance_budget.json` + `content/tools/baselines/balance_v0_0_1.json`（V0 最小指标：`pop_min`、`pop_end_ratio`、`births`、`deaths`、`events`、`power_refused`、`panics/errors`、`step_ms`）。
3. `content/tools/author/tunables.json`（≤40 条：V0 8 神力 + 生命 5 个非锁定参数 + 4 个爆炸繁殖种 `density_cap` + 6 个巨型种 `hp` + 配方价值比相关；`locked` 标注蓝图常数）。
4. `content/tools/check_balance_static.mjs`（配方价值比 / 价格双轨 / DPS 顶差 / 巨型种天敌 / 爆炸繁殖种 / 孤立物种 / 捕食成环——全部来自 `content-balance-review` §2/§5 的现成口径，秒级）。
5. 在 `life-births` 与 `content-balance-v0` 合入后**跑一次首轮 SimTune**（G-life 1D、G-fire 1D、G-rain 1D），把推荐值与证据写进 `synthesis/qa/balance-sweep-v0.md`；不直接改 `content/`（改动由后续 `content-balance-fix` PR 承接）。
6. `content_candidates/` 目录约定 + `content/tools/README` 一页说明（候选不入 `content/`）。

**不做**：`wb_headless sweep`、Rust 改动、LLM、provenance 文件、CI 门禁接线（这些是 V1）。

### 11.2 V1（V0/M9 关闭后；V1-P13/V1-P14 门控内）

1. `wb_headless sweep` 子命令（Rust 进程内线程分片；JSON spec；网格/随机/(μ+λ)/TPE-lite 四种采样器；读 `tunables.json` 覆盖层）；`RealDriver::metrics()` 只读计数；装配期注入（神力 meta 叠加已可用 `from_wb_data_defs` + `set_meta`；`LifeConfig` 注入函数）。
2. `wb_balance_gate.mjs` 进 `verify_v1 --lite`；`balance_budget.json` 补 V1 指标（4000 tick 人口带、20 神力 Δ、T0 物种不灭绝、死因分布、经济有界）。
3. Content Forge 7 关管线：G1-a 规则变体 + G1-c 神力参数候选 + `check_candidate.mjs`；`content/PROVENANCE.ron` + `build_provenance.mjs`；PR 模板。
4. G2 LLM 起草小试点（可选、默认关；≤5 个 lore/文案条目；记录 `prompt_digest` 与 `human_edit`；不进入发布的关键机制文本）。
5. 首批上线：对 V1a 的 ≥20 神力逐个跑 `power_delta`，输出「神力强度带报告」供 `content-balance-fix` 与 V1-P04 验收引用。

### 11.3 V2 门控（不启动，除非全部门控满足）

1. V1 已发布且 `balance_gate` 在 CI 稳定运行 ≥1 个迭代；2. `content/PROVENANCE.ron` 与 Steam Content Survey 口径经主进程裁决；3. `wb_data` schema 是否需要 `provenance` 内嵌字段有裁决（当前不进 schema）；4. 有一份「LLM-as-judge 与人工审校一致率」实测报告（W13-53）且一致率达标才允许 LLM 预筛；5. 有社区投稿需求证据（否则不做社区候选包）。
**早于门控明确驳回/延后**：运行时自动平衡（游戏里边玩边调参）、在线遥测驱动调参、LLM 运行时生成（Live-Generated）、RL/自对弈训练调参、把搜索器放进 `wb_sim`/`wb_app`、WFC 生成物种数值（WFC 只属于地形/关卡方向）。

### 11.4 辩论题（供 debate 阶段逐条交锋）

1. **V0 是否值得做 `balance_sweep.mjs`，还是直接用 `wb_headless longrun --progress-every 20` 人工看？**（正方：自动化多种子 + 报告可回归；反方：`longrun` 已有 `progress[].live_entities`，脚本属于「工具膨胀」）
2. **神力「强度带」是否应该以 V0 8 神力为参照系定义？**（会让 V0 神力成为「标准」，可能把整体强度锁在偏弱或偏强的水平）
3. **`base_fertility_q12`/`pregnancy_ticks` 等 `LifeConfig` 常数是否允许被搜索？（`locked` 的边界在哪；「蓝图常数」与「可调参数」如何划线）**
4. **是否引入 `RealDriver::metrics()` 新字段**（读 `life_state().stats`）而不是让脚本解析 `trace.jsonl`？（前者更结构化但碰 `wb_headless` 源码；后者零改动但脆弱）
5. **IA 分级：TPE-lite 是否值得在 `wb_headless sweep` 里自研**，还是只用「网格 + 随机 + EA」直到有证据表明不够？
6. **LLM 起草在 V1 做不做试点？**（正方：文案/变体起草收益大且已有 Stellaris 先例；反方：本项目文本量小、审校负担与披露成本 > 收益、且没有可靠评测）
7. **`provenance.json` 放 `content/PROVENANCE.ron` 独立文件，还是进 `ContentManifest`/`wb_mod::ModManifest`？**（独立文件不改 schema/wb_mod；进 schema 则单一真源但触 R0/内容 schema）
8. **Balance Gate 的 `WARN` 是否阻断合并？**（与 NFR-19 性能回归的「退化 >10% 即 FAIL」对齐 → 硬 FAIL；还是先 WARN 观察一个迭代）
9. **候选内容是否必须 100% 经过模拟 smoke，还是「lore 文案类」可只过静态校验？**
10. **`content_candidates/` 是否入 git（体积/审计）还是放 `target/`（不入库、不可追溯）？**
11. **调参后「最优点」是多目标 Pareto 前沿由人挑，还是单一代价函数自动选？**
12. **与 I-08 P2 物种铸造器的关系**：若 P2 被采纳，Content Forge 的 G1-b 是否应并入铸造器的闭集部件（避免两套物种生成器）？
13. **`worlddata` content 版本号**：调参 PR 每次 bump 还是按批 bump（版本噪声 vs 可追溯）？
14. **在多 Agent 子进程体系里**：「审校子进程」是否足够独立（同一模型）还是必须有人工抽检？

---

## 12. 局限与待验证

- 未运行 `cargo`/`wb_headless`/`wb_app`；§3.3 的人口归零推算为**静态公式推算**（`[推算]`），与 `V0_18_SOAK_LONGRUN_REPORT.md` 的 `live_entities 64 → 0` 一致，但具体 tick 以实跑为准；在飞 worktree 的自测数字（`54→57`、`64→70`）来自其 WIP 笔记，**未合并、未复验**。
- `RealDriver` 的命令 `seq` 是否影响随机流（§5.3 差分法前提）为 `[推断]`——`stream(seed, sys, entity, tick, salt)` 不含命令 seq，但 `CommandQueue` 的 `seq` 影响 `Receipt` 顺序与可能的派发，需要在 V0 用 `--dual` 同构验证。
- `wb_data::validate_all` 的 warnings 口径（现有 45 warn）会随 registry addendum 等合入变化；`balance_gate` 不应把 warning 数当硬阈值。
- 外部来源：OpenAlex API 无水印快照但依赖其索引；WebSearch 当轮不可用，搜索结果页反爬，部分工业博客（Ubisoft/EA/Game Developer）未能取得可引用正文；CMA-ES 维基 429 改用 arXiv 教程；《The Witcher/League》类平衡博客 404 未引用。所有引用以 `web_refs/idea-i13-autobalance/SOURCES.md` 为准。
- 指标目标带（§5.1、§7.2）均为**示例**，需由主进程/内容负责人在 V1 定稿并写 `owner`/`rationale`；本报告不擅自设闸。
- `content_hash` 金值、`PROVENANCE.ron` 的 RON schema、`sweep_spec.json`/`balance_budget.json` 的字段命名都是建议稿，尚未经 `wb_data`/`wb_headless` 实现验证。

---

## 13. 结论与推荐

**推荐方向：`B_staged`（分阶段采纳）**——「离线评估器 + 调参闭环 + 候选内容管线 + 平衡回归门禁」，全部在工具层与内容层，**不改模拟内核、不改 R0、不改运行时确定性**。

- **V0（现在，2–3 人日）**：`balance_sweep.mjs` + `check_balance_static.mjs` + `balance_budget.json` + `baselines/` + `tunables.json` + `content_candidates/` 约定；在 `life-births` / `content-balance-v0` 合入后跑首轮 1D 扫描复核。零 Rust 改动、零新依赖、不占 V0 冻结资源。
- **V1（V0/M9 关闭后，8–12 人日）**：`wb_headless sweep`、`RealDriver::metrics()` 只读计数、`balance_gate.mjs` 进 `verify_v1 --lite`、Content Forge 7 关（G1-a 规则变体 + G1-c 神力参数候选 + 可选 G2 LLM 文案起草）、`PROVENANCE.ron`。
- **V2 门控**：MAP-Elites 多样性库、社区投稿候选包、LLM 预筛（须先测一致率）、与 I-08 P2 铸造器合并的物种生成。**驳回**：运行时自动平衡、在线遥测、RL、LLM 运行时生成。

**给主进程的三句话**：① 先让 `wb_headless` 的尺子能批量、能出曲线、能算神力 Δ（V0 脚本即可），再调参数；② 调参/生成的结果一律走「候选包 → 五道闸 → 裁决 → PR」且带 provenance/AI 披露，**永不直接落 `content/`**；③ 与 I-08（玩家侧演化实验室）、I-12（逻辑替换）、I-10（美术包）的边界按 §8 钉死，LLM 只做离线起草者。
