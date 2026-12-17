# I6 `wb_sim::econ` 经济系统实现审校报告（task `i6-econ`，commit `c9ecdd7`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i6-econ`，分支 `feat/i6-econ`，commit `c9ecdd7`（父 `5362bc0` = `feat/i3-wbsim`，且 `5362bc0` 是当前 `main` `410b7f1` 的祖先，`git merge-base main HEAD == 5362bc0`）。
> 改动面：`crates/wb_sim/src/econ/{mod,goods,recipe,market,settlement,state,bench,tests}.rs`（3,987 行）、`crates/wb_sim/src/lib.rs`（+4）、`docs/I6_ECON_REPORT.md`（276 行）、`crates/wb_sim/results/econ_run1..3.txt`（47×3）；未动 `Cargo.toml`/`Cargo.lock`/根配置/其他 crate。
> 权威依据：`CONTRACTS-R0.md` **v0.3**（`C-02/SYS-0066/0067/0068/0071` L228-239、`C-03/TYPE-35` L572、`R0-DEC-05` L880）、`synthesis/blueprint/SHARED_CONTEXT.md` D-05（L75）与 **M-07-1..4**（L93-96）、草案 `从零开始的全新worldbox文档大全（也是最初的草案）/08-文明经济与政权.md` §2A–§2D（L180-412）、§5.5（L678-706）、§13.4（L1288-1306）、§16 D-08-11/12、§17、§18，`synthesis/blueprint/prototype-results-economy.md`，`game/docs/DEV_STANDARDS.md`、`game/docs/TESTING.md`。
> 审校方式：只读审查全部源码/测试/基准/报告与 `git show` diff；不修改代码、不做 git 写操作、未访问 `repos/`；在 worktree 内独立运行门禁与 release 基准重跑。
> 环境：`rustc 1.100.1`；`CARGO_TARGET_DIR=E:\rust\target-review-econ`（未写 C 盘）。复核后 worktree `git status --short` 为空。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass）。** 实现质量高、范围克制、与 08 章/D-05/M-07 口径基本一致：16 核心商品（不含 `Potion`）、定长 `GoodMap<T>([T;16])`、`Price(i64)`、`SPEED_Q12=82`/`SMOOTH_Q12=31`/置信度 `+410`/周期、`expm1` 截断泰勒、`ema 0.8/0.2`、双购买概率、专精 0.75× 锚 + 补货价格弹性、40 tick 结算、T0 库存/配方/最低库存派单、T1 市场、T2-lite 价差贸易、T3-lite 人头税/国库/稳定度均真实实现；全整数 Q12、零外部依赖、`#![forbid(unsafe_code)]`、确定性好（4 场景 10k tick 双实例逐字节一致，金值 `0x075dea6882474977` 复现）；报告对未实现/偏差（open-1..8）披露充分。**无 P0。**

需在合并前或紧随修复 **2 条 P1（均为小改）**：
1. **P1-1（文档与实现/报告矛盾，零行为改动）**：`econ/mod.rs:29-31`、`econ/market.rs:13-15,167`、`econ/settlement.rs:370-371` 的注释写 `desired = max(0, plan_target_eff − c)`，而**实际代码** `settlement.rs:600` 与报告 §4.2/open-1 都是 `desired = max(0, target − c)`（基准目标，不含价格弹性）。这正是 open-1 待主进程/08 owner 裁决的公式，注释与实现相反极易误导裁决。
2. **P1-2（行为缺陷，一行修复）**：`settlement.rs:188` 声明 `scan_failed` 为"库存变化时复位"，但 T2-lite 进口 `state.rs:503-504` 给买方 `stock += qty` 时未复位买方 `scan_failed`，导致缺料订单在进口后仍被空闲工人跳过，最多延迟到该聚落下一个 40 tick 周期末才恢复取单（≤40 tick；守恒/确定性不受影响）。

另 12 条 P2（年度税触发未走 `YEAR_LEDGER`、SoA 布局/共享 `RecipeDef` 命名、惰性 `fee_paid/tariff` 字段未披露、`new_exp_pb` 边界式、8 聚落静默上限、公开 API 溢出边界、`Instant` 置于 `wb_sim` 测试内、报告个别措辞偏差、测试小缺口等），不阻塞合并。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 08 章/D-05/M-07 一致性 | 8.3 | 商品/类型/常数/公式/T0/T1 逐项对齐；`desired` 偏离 08 R2 字面但报告有据（open-1）；源码三处注释与代码矛盾（P1-1）；T2/T3 简化与年报触发为非字面（已披露/见 P2）。 |
| 2. 确定性 | 9.5 | 全整数 Q12、无浮点累加、无 HashMap、运行期不取随机；`wb_core::stream` v0.3 五参用于初始化抖动；4 场景 10k tick 逐字节一致；金值复现。 |
| 3. 基准与可复现 | 8.5 | 方法学正确（black_box、3 reps 中位、warmup 20%、per-due-tick 周期计时已披露）；确定性指标与 3 份 `econ_run*.txt` 逐字复现；计时在审校机并发负载下偏高但同量级（open-7 已披露）；报告"略高 10–30%"措辞偏保守（P2-9）。 |
| 4. 测试/工程/诚实性 | 8.5 | 44 测（43 常规 + 1 `#[ignore]` 基准）正/反/边界/守恒/金值覆盖好；fmt/clippy/test 全绿；open 清单诚实（P1-2 与若干小缺口见 P2）。 |
| 5. 可合并性 | 8.5 | 基于 `5362bc0`（main 祖先）；仅 `crates/wb_sim/src/lib.rs` 预计 2 处文本冲突（文档段 + re-export 段），`Cargo.toml`/`Cargo.lock` 零冲突；静态核对合并后可编译，合并后需在 main 上复跑门禁。 |
| **总评** | **8.5 / 10** | 可合并；建议顺手修 P1-1/P1-2（<0.5 h）并重跑门禁。 |

**复核结果（本地实跑，只读）：**
- `cargo fmt --check` → 退出码 0。
- `cargo clippy --workspace --all-targets -- -D warnings` → 退出码 0（0 warning）。
- `cargo test --workspace` → 退出码 0；`wb_sim` **108 passed / 1 ignored**（econ 43 常规 + 1 ignored，其余模块 65），`wb_core` 120+prop、`wb_world` 51+prop+contract、doc-tests 全过；`cargo test --release -p wb_sim --lib econ` → **43 passed / 1 ignored**。
- `cargo test --release -p wb_sim --lib econ_bench_suite -- --ignored --nocapture` → PASS（3.48 s）；结果见 §3。
- 金值测试实测输出：`golden hash = 0x075dea6882474977, cycles_done=1000`；稳态 `steady: samples=48000 mean_rel=33‰ max_rel=250‰ max_step=2‰ half_diff=1‰ food_unmet=0/480000 backlog=4240/48000 stability=49..52`；冲击 `lost=341 pre=916‰ peak=6439‰ (+103 cyc) recovery=484 post_last50=978‰ stockout_cycles=101 units=7906 cons=true`——与报告 §5/§6 完全一致。

---

## 1. `econ/**` 与 08 章 / D-05 / M-07 一致性 —— **PARTIAL（P1-1；其余 PASS，偏差均披露或见 P2）**

### 1.1 商品、类型与常数（PASS）
- **16 核心商品不含 `Potion`**：`E:/新worldbox项目调查/game-worktrees/i6-econ/crates/wb_sim/src/econ/goods.rs:58-61` `GOOD_NAMES = ["Grain","Flour","Bread","Meat","Fish","Hide","Wood","Plank","Stone","Ore","Ingot","Tool","Weapon","Cloth","Coin","Luxury"]`，顺序与 08 §2B L268-269 / M-07-1 逐字一致；`goods.rs:256` 断言 `!GOOD_NAMES.contains(&"Potion")`。`Weapon`/`Luxury` 不再作 Medicine/Wine 占位（M-07-1 恢复），配方改为 `ForgeWeapon`/`CraftLuxury`（`recipe.rs:133-156,362-374`）。
- **`GoodMap<T>`**：`goods.rs:148-204` `[T; 16]` 定长、`const fn new/gm`、`Index/IndexMut<GoodId=u8>`、零堆分配；`GOOD_COUNT=16`（`:19`）；`Q12: i64 = 4096`（`:64`）。与 08 §2B L266-267 / R0 `TYPE-35` 一致。
- **`Price(i64)`**：`market.rs:50-52` `#[repr(transparent)] pub struct Price(pub i64)`，`MIN_PRICE_Q12=1`（`:28`）、`MAX_PRICE_Q12=1<<24`（`:30`），与 R0 v0.3 `C-03/TYPE-35`（`CONTRACTS-R0.md:572`）及 08 L271-272 一致（非旧 `i32`）。
- **参数**：`SPEED_Q12=82`（`market.rs:24`）、`SMOOTH_Q12=31`（`:26`）、`CONF_GAIN_PER_CYCLE_Q12=410`（`:32`，R0-DEC-05/`CONTRACTS-R0.md:880`）、`EXP_DELAY_Q12=410`（`:34`）、`EMA_OLD_Q12=3277`/`EMA_NEW_Q12=819`（`:36-38`）、`ELASTIC_MIN_Q12=3072`/`ELASTIC_MAX_Q12=6144`（`:40-42`）、`SPECIALTY_ANCHOR_PERMILLE=750`（`:44`）、`CYCLE_TICKS=40`/`YEAR_TICKS=400`/`CYCLES_PER_YEAR=10`（`settlement.rs:24-28`，取自 `TimeConsts::MONTH_TICKS/YEAR_TICKS`）、`TAX_RATE_PERMILLE=100`（`:30`，落在 08 §2D 0–300‰ 内）、`POLL_UNIT_Q12=4096`（`:32`）、`WORKER_SHARE_PERMILLE=500`（`:34`）、`SPECIALTY_LABOR_PERMILLE=700`（`:36`）、`TRADE_MARGIN_PERMILLE=150`/`TRADE_TARIFF_PERMILLE=50`（`:38-40`）、`MAX_BATCHES_PER_ORDER=4`（`:42`）、`INITIAL_TREASURY_PER_POP_Q12=4096`（`:44`）。全部为具名常量。
- **活跃商品/食物份额**：`goods.rs:91-93` `ACTIVE_GOOD` 除 `Coin` 外 15 种为真、`TRADEABLE=ACTIVE_GOOD`；`goods.rs:102` `FOOD_GOODS=[(BREAD,300),(GRAIN,350),(FISH,250),(MEAT,100)]` 合计 1000（测试 `:263-264`）；`Hide` 收支平衡在 `goods.rs:100-101,134,142` 与报告 §3.1 已核对。`Coin` 预留（`ACTIVE_GOOD=false`、`TARGET=0`、无配方），符合 P0-4/D-08-03。

### 1.2 T1 市场与价格公式（PASS，除 P1-1 注释）
- `price_step`（`market.rs:83-93`）：`s = supply×4096 + 31`、`d = demand×4096 + 31`、`p_sell = min((d×Q)/s, Q)`、`p_buy = min((s×Q)/d, Q)`、`delta = expm1_trunc_q12(p_sell − p_buy)`、`step = (((cur×delta)>>12)×82)>>12`、`next = clamp(cur+step, 1, 2^24)`——与 08 §2B L319-327 逐行一致（两侧同一 `SMOOTH_Q12`，`supply==demand` 严格不变，测试 `market.rs:308-324`）。
- `expm1_trunc_q12`（`market.rs:70-75`）：`x + x²/2 + x³/6`，`x∈[-1,1]` clamp，q12 截断，与 08 L313-318 一致；测试覆盖 `x=±1` 已知点（`4096 → 4096`、`-4096 → -2730`）、单调、超界（`market.rs:283-305`）。
- `conf_step`（`market.rs:97-102`）：`r = min(old,new)<<12 / max(old,new)`，`conf×r>>12 + 410`，clamp `1..=4096`——与 08 L328-333 及 R0-DEC-05 一致。
- `ema_step`（`:106-109`）0.8/0.2；`act_pb`（`:113-121`）`min(supply/demand,1)`、`demand==0→0`；`new_exp_pb`（`:125-133`）与 `exp_pb_step`（`:137-140`）对齐 08 L341-345（唯一偏差见 P2-5）；`settle_market`（`:269-275`）仅结算 15 个 `ACTIVE_GOOD`，`Coin` 价格恒为基准价（测试 `:411-413`、`tests.rs:83-87`）。
- **合意库存 `desired`（open-1，需裁决）**：08 R2 字面为 `desired = max(0, plan_target_eff − stock)`（08 L296）；实现为 `desired = max(0, target − c)`（`settlement.rs:591-603`，`c = consumed_need_cycle + inputs_used_cycle + exported_cycle`），副产物 `Hide` 取 `start_stock`（`:594-596`，符合 08 §2A L216/§2B L356）；补货侧 `plan_target_eff = target × clamp(price/anchor, 0.75, 1.5)`（`market.rs:146-154,241-245`；`settlement.rs:583` 冻结快照）。报告 §4.2 L150-154 与 §8 open-1 如实给出偏离 08 字面的理由与实测（`plan_target_eff − c` 抵消负反馈、`plan_target_eff − stock` 把均衡推到 target/2 触底），并建议 08 R2 改写；**代码与报告一致，但与仓库内 4 处源码注释相反（P1-1，见 §6）**。结论：行为可接受（原型验证式），需 08 owner/主进程裁决并将源码注释改为一致。
- `supply = start_stock + produced_cycle + imported_cycle`（`settlement.rs:587-589`），`demand = c + desired`（`:603`），与报告 §4.2 一致；`Market` 结构为 SoA（`market.rs:158-193`）而非 08 §2B 的 `Market { goods: GoodMap<MarketGood> }`（见 P2-3）。

### 1.3 T0 库存池 / 配方 / 最低库存派单（PASS，P1-2/P2 见 §6）
- 14 条配方（`recipe.rs:44-157`）覆盖食物/木材/石料/工具/武器/布/奢侈品/铁 8 类 + 中间链；`PRODUCER_RECIPE`（`:160-177`）`Hide`/`Coin` 为 `None`；`validate_recipe`（`:278-298`）拒绝空产出/负数量/零劳动/主产出缺失/槽位超限；稀疏输入/输出表 `RECIPE_INPUTS/OUTPUTS`（`:236-269`）由 `const fn` 从 `RECIPES` 派生并与 `GoodMap` 一致性测试（`:305-338`）。与 07 §6.2 的副产物规则（副产物不单独派单）一致。
- 工人推进 `step_workers`（`settlement.rs:482-556`）：每 tick 减 `remaining`，到 0 扣 `wip_inputs`、产出入库、记 `ledger.produced/inputs_consumed/recipe_batches`；空闲工人按 FIFO 取首条**可领取**订单（`:559-575` 检查投入 × 批数 ≤ 库存），领取即扣料进 `wip_inputs` 并记 `inputs_used_cycle`；`remaining = labor_ticks × batches`，专精主产出 `labor × 70%`（`:358-365`）。
- `plan_restock`（`settlement.rs:372-415`）：`projected = stock + inflight_outputs`（含排队+在制全部产出含副产物，`:387,408-411`），`projected < plan_target` 时 `want = min(plan_target − projected, ceiling − projected)`，单订单 ≤4 批；副产物不派单（`:374-376`）。`floor = target`（OrderUpToTarget，`market.rs:208`）、`ceiling = 2×target`（`:209`）。与 08 §2A L188-200 的语义一致（差异：不接 07 `custody` 四过滤在途、`distribute_food`/`FamineState`/`FloorTarget` 未实现，报告 open-3/5/6 已披露）。
- 消费 `consumption_need/consume_cycle`（`settlement.rs:313-354`）：按 `FOOD_GOODS` + 非食物磨损，`acc_need`（`:200-204`）千分比进位 `consume_carry` 保证长期平均精确（测试 `:640-654`，333 人 1000 周期精确 116550）；不足不扣负、累计 `food_need_units/food_unmet_units/stockout_cycles`。
- 守恒账本 `Ledger`（`settlement.rs:79-106`）与 `check_conservation`（`state.rs:161-268`）：逐聚落×商品 `stock + wip = initial + produced + imported − inputs_consumed − pop_consumed − exported − taxed − lost`，并校验无负库存/负在制、配方台账 = 配方×批数、`inflight_outputs` = 订单+在制产出、税账恒等式、国库≥0、稳定度 0..100、贸易净额为零、国库总额 = 初始 + 实征。测试每 tick 对账 4 场景 4000 tick（`tests.rs:24-55`）与篡改检测（`state.rs:673-691`）。

### 1.4 40 tick 结算与调度相位（PASS，P2-1）
- `economy_cycle`（`settlement.rs:580-628`）：消费 → 冻结 `plan_targets`（`:583`）→ T1 结算（`:586-605`）→ `tax_due` 时年度税（每 10 周期且 `cycle_idx>0`）+ `stability_step` + `tax_mult_permille`（`:607-615`）→ `plan_restock`（`:617`）→ 复位周期累计（`:619-627`）。与 08 §13.4 L1295-1301 的「产出入库之后、补货规划之前」顺序相符（细节顺序差异见 P2-11）。
- 周期/相位唯一来源 `wb_sim::freq::FREQ_TABLE` + `due()`：`state.rs:67-73` `spec_for` 取 `ECONOMY` 0x0068(40)/`TRADE` 0x0067(16)/`TAX` 0x0071(40) 首条启用条目，存入 `EconState`（`:45-60,95-97`）；`run_due_cycles`（`:414-454`）每 tick 用 `due(&trade_spec, tick, a, seed)`/`due(&economy_spec, tick, id, seed)`/`due(&tax_spec, …)`；`step_economy` 先 `step_workers` 再 `run_due_cycles`（`:383-392`）。测试 `t0_specs_come_from_freq_table`/`t0_cycle_phase_is_staggered_by_settlement_id`（`state.rs:547-598`）、`t1_cycle_counts_match_freq_phases`（`tests.rs:418-435`）验证 `IdMod` 相位（聚落 0 在 40,80…；聚落 i>0 首周期在 tick i）。代码无字面 `tick % 40 == 0`。
- 年度税以 `tick / CYCLE_TICKS % 10` 推导（`settlement.rs:608-610`），非 `YEAR_LEDGER` 0x0075 `due()`（P2-1）；`TAX` 用 `IdMod(settlement_id)` 而非蓝图 `IdMod(realm_id)`（`state.rs:12-14`、报告 open-5 已披露）。

### 1.5 T2-lite 与 T3-lite（简化，报告诚实披露）
- **T2-lite**：`state.rs:421-440` 在 `a` 的 `TRADE` 相位遍历 `(a<b, goods asc)`；`try_trade`（`:458-514`）：`pb − ps > ps×150‰ + pb×50‰` 才触发；卖方保留 `target/2`、`half_avail=(avail+1)/2`、买方空间 `ceiling − stock`、可负担 `treasury/pb`；`pay = qty×pb` 国库转移；即时交割、无在途/载具/路径成本/关系表关税、`Coin` 仅预留、`TradeRoute`/`TradeCaravan` 未建——报告 §4.3 与 open-4 如实列出；与 08 §2C 完整版（custody 抵达回执、传播挂回执、工资欠薪）的差距已披露。测试 `state.rs:601-637`（货物/国库守恒、阈值不足、反向无货）与 `tests.rs:438-455`（20k tick 贸易发生且守恒）。
- **T3-lite**：`tax_year`（`settlement.rs:448-476`）：`base=pop×4096`、`assessed = base×rate/1000×mult/1000`、按 `FOOD_GOODS` 顺序（Bread→Grain→Fish→Meat）按基准价从库存征实物、`written_off = assessed − collected` 严格成立、`treasury += collected`；`stability_step`（`:421-443`）：食物库存/目标比（clamp 0..1500‰）→ `(min(ratio,1000)−800)×25/1000`、国库≥0 +5/−10、缺粮 −10、`target = 50 + soft_half(c)`、`(old×80 + target×20)/100` 夹 0..100；`soft_half`（`:217-225`）与 08 §5.5 L683 一致；`tax_mult_permille = clamp(1000+(stab−50)×4, 0, 2000)`（`:613-614`）。测试 `settlement.rs:696-759`、`tests.rs:370-416`（4000 tick 37 次年税、`assessed=collected+written_off`、稳定度 30..70）。缺失项（土地/贸易/关税税种、`Treasury` 分项与支出、赤字/破产、`FamineState`/`distribute_food`、08 §5.5 完整稳定度项、`Realm` 聚合、`TaxLedger` 年度逐笔）在报告 §4.4 与 open-5 中如实列出（结构差异未逐一点名，见 P2-11）。

### 1.6 未实现/偏差诚实性（PASS）
报告 §8 open-1..8 覆盖任务点名的全部 open：desired 字面式发散与建议改法（open-1）、`wb_data` 配方/`active_goods` 数据驱动（open-2，并明确当前 15 种 vs 08 示例 8 种）、最终参数/专精分配/积压口径（open-3）、T2 完整版（open-4）、T3 完整版（open-5）、`custody`/`Scheduler::run_tick` 集成（open-6）、基准环境/多种子（open-7）、隐藏耦合 `Hide` 平衡（open-8）。报告数字与 `econ_run1..3.txt`、测试实测逐项吻合（见 §3/§4）；个别措辞偏差见 P2-9。报告 §7 门禁声明经复核属实。

---

## 2. 确定性 —— **PASS**

- **随机流**：仅初始化抖动用随机——`settlement.rs:233-246` `stream(WorldSeed(seed), SystemId::ECONOMY, id as u64, Tick::ZERO, SALT_INIT_STOCK=0x1001 / SALT_INIT_PRICE=0x1002)`，签名与 `wb_core/src/rng.rs:295-303` v0.3 五参一致；`range_inclusive`（`:208-213`）用 `rng.below`。运行期 tick 不消耗随机（`TRADE`/`TAX` 无需随机故未建流，符合"无状态派生/不依赖顺序"）。盐为固定标签常量（`:46-48`），非计数器。
- **无 HashMap / 无浮点累加**：`grep` 全部 `econ/*.rs`（除 `bench.rs` 的显示用 `f64`）无 `HashMap/HashSet/f32/f64/Instant/SystemTime/rand`；遍历顺序固定：聚落 id 升序（`state.rs:422,443`）、商品 id 升序（`:427,586`）、配方 id 升序（`settlement.rs:198,373`）、订单 FIFO（`:527-555`）、贸易 `(a<b, good asc)`（`state.rs:426-427`）、工人按下标（`settlement.rs:485,527`）。
- **4 场景 10k tick 双实例逐字节一致**：`state.rs:640-659`（4×600）、`tests.rs:548-560`（2×200、8×2000）、`bench.rs:360-381`（全部 4 场景，`identical=true`，bytes 6,444 / 13,204 / 26,032 / 28,242，异种子不同）。审校重跑 bench 复核全部 `identical=true`、`diff_seed_differs=true`、`conservation=true`，终态 hash：s2 `0x734eace28121b0cb`、s4 `0x075dea6882474977`、s8_1200 `0x4c9871eb52db1aff`、s8_2000 `0xdb3ff50216b57e35`，与报告 §4.6 及 3 份结果文件完全一致。
- **金值**：`tests.rs:458-467` `SEED=0x5EED_E0C0_0001_0001`、4 聚落/600 人、10,000 tick → `cycles_done=1000`、`state_hash=0x075dea6882474977`；`cargo test` 实测通过并输出同值。
- **快照完备性**：`state.rs:271-367` 规范 LE 字节包含 `EconState{seed,tick,cycles_done}` 与聚落全部可变字段（工人/订单/市场 16 槽数组/账本/统计/`scan_failed` 等）；`state_hash` 用 `wb_core::hash::fnv1a_64`（`:370-372`）。未入快照的仅 `economy_spec/trade_spec/tax_spec`（由常量表派生、不可变），无遗漏。
- 边界：0 人口（`state.rs:713-739`、`tests.rs:470-489`）、满库存（`tests.rs:492-510`）、极端价格/供求（`market.rs:327-361`）均不越界、确定性通过。

---

## 3. 基准与可复现性 —— **PASS（计时受同机负载波动；确定性数值完全复现）**

### 3.1 与 `econ_run1..3.txt` 对照（报告取 3 次中位）
| 项 | run1 / run2 / run3 | 报告中位 | 审校重跑（第 4 次） |
|---|---|---|---|
| `bench_price_200x8` µs | 18.63 / 17.24 / 23.37 | **18.63** | **19.72**（reps 19.72/19.68/23.44） |
| `200×16` µs | 39.03 / 36.38 / 72.55 | 39.03 | 43.29 |
| s2 tick avg / cycle p95 µs | 0.288/0.8 ; 0.243/0.5 ; 0.419/0.9 | 0.288 / 0.8 | 0.266 / 0.600 |
| s4 | 0.669/0.9 ; 0.558/0.5 ; 0.856/1.0 | 0.669 / 0.9 | 0.651 / 0.900 |
| s8_1200 | 1.106/0.6 ; 1.115/0.7 ; 1.338/1.0 | 1.115 / 0.7 | 1.349 / 1.100 |
| s8_2000 | 1.583/0.7 ; 1.565/0.7 ; 2.161/1.3 | 1.583 / 0.7 | 2.549 / 1.300 |

- 报告 §6 数字与 3 份结果文件逐项核对无误（含 s2/s4/s8_1200/s8_2000 的均值、p95、稳态、贸易、税账、确定性行；40t p95 中位 0.7–0.9 µs 对应 0.8/0.9/0.7/0.7）。审校机（共享、有其他负载）计时偏高（`s8_2000` 2.55 µs，与作者 run3 的 2.16 µs 同趋势），仍远低于预算（≤0.07% 整步 4 ms）；报告 open-7 已披露"未空闲机复测、数字仅作量级"。**确定性指标**（稳态偏差、缺货、积压、贸易次数/件数、税账三项、金值 hash、快照字节数、冲击–恢复）在 4 次运行中**逐位一致**：run1/2/3 与审校重跑均为 mean_rel 39/34/34/33‰、max 250‰、stockout 0‰、backlog 54/88/100/106‰、trade 490/2090/5942/6187 与 2619/16503/46599/77833、税账 `20521604=20439040+82564` 等、冲击 `lost=341 pre=916 peak=6439 (+103) recovery=484 post_last50=978 stockout 101/7906`。
- **与原型对照**（`prototype-results-economy.md`）：`bench_price_200x8` 18.39 → 18.63 µs（+1.3%）；tick avg 0.189/0.499/1.099/1.423 → 0.288/0.669/1.115/1.583（+52%/+34%/+1.5%/+11%，报告写"略高约 10–30%"偏保守，见 P2-9）；稳态偏差 32–38‰ → 33–39‰；最大偏差 424–557‰ → 250‰（Hide 收支平衡后下降，合理）；缺货 0‰；积压 0–8‰ → 54–106‰（报告 §6.3/open-3 解释为 `plan_target_eff` 弹性 + order-up-to-target 导致 `stock>target`，有界且不影响稳定）；冲击 6.4×/487 → 6.4×/484；T3 税账恒等式成立。量级与趋势一致，结论（无需降级 80 tick、≤0.04% 整步预算）成立。
- **基准方法学**：`bench.rs` 用 `std::hint::black_box`（`:14,168-172`）、每项 3 reps 取中位（`:111-114`）、每 tick 计时含 `Instant` 开销（报告 §6 披露）、40t 周期仅记录到期 tick 的 `run_due_cycles` 段耗时（`state.rs:397-411`，含到期检查与同 tick 贸易，报告 §6 口径明确）、稳态采样在计时循环外且 warmup=20%（`bench.rs:264,284-286`）；bench 内 `determinism_check` 与 `run_shock` 与 `tests.rs` 的 `run_shock` 重复实现（数值一致，轻微冗余 P2-10）。基准原始输出已入仓（`crates/wb_sim/results/econ_run1..3.txt`），可由 `cargo test --release -p wb_sim --lib econ_bench_suite -- --ignored --nocapture` 复现。

---

## 4. 测试质量与工程门禁 —— **PASS（P2 小缺口见 §6）**

- **数量与结构**：44 项（43 常规 + 1 `#[ignore]` 基准）经清点属实：goods 2、recipe 3、market 7、settlement 9、state 8、tests 13、bench 2；`cargo test --workspace` 中 `wb_sim` 108 passed / 1 ignored 与报告 §7 一致。
- **覆盖质量**：正例（配方合法、价格方向、贸易发生、全部 14 配方实际运转 `tests.rs:58-88`）、反例（`validate_recipe` 拒绝 5 类畸形 `recipe.rs:378-402`、无料订单不可领取 `settlement.rs:802-828`、阈值不足/反向无货 `state.rs:626-636`、篡改守恒检测 `state.rs:673-691`）、边界（0 人口、满库存、`i64::MAX` 供求、极端价格、`x=±1` expm1）、守恒（4 场景 4000 tick 逐 tick 对账、贸易净额/国库、税账恒等式）、金值（`0x075dea6882474977`）、确定性（双实例 10k tick 逐字节）、联动（低库存→周期末派单→价格涨→工人完工 `tests.rs:513-545`）、冲击恢复（峰值 ≥2×、600 周期内恢复、末 50 均值 ±20%）。测试阈值标注为"本实现基线、非蓝图验收阈值"（`tests.rs:4`），符合 DR-06。少量缺口：`scan_failed` 由进口复位的路径未测（测试手工复位 `settlement.rs:822`）、`t1_determinism_sweep_all_scenarios` 名不副实（只跑 2/4 场景）、`GOLDEN_HASH_PLACEHOLDER` 命名、守恒反例仅覆盖 stock/treasury 篡改（见 P2-10）。
- **静态约束**：`#![forbid(unsafe_code)]` 在 crate 根 `lib.rs:34` 与 `econ/mod.rs:45`；全目录 `unsafe` 零命中（除该属性）；零外部依赖（`Cargo.toml` 未改，`Cargo.lock` 未改）；非测试代码无 `HashMap`/浮点/`unwrap`/`panic!`；唯一 `expect` 为 `state.rs:72` 的 `spec_for`（`FREQ_TABLE` 必含三项，文档已声明 `# Panics`）。`cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace` 审校实测全部退出码 0（wb_sim 108 passed / 1 ignored；release econ 43 passed / 1 ignored）。
- **只改允许路径**：`git show --stat c9ecdd7` 13 个文件，全部在 `crates/wb_sim/src/econ/**`、`crates/wb_sim/src/lib.rs`、`docs/I6_ECON_REPORT.md`、`crates/wb_sim/results/econ_run{1,2,3}.txt`。

---

## 5. 可合并性 —— **PASS（仅 `lib.rs` 文本冲突，需合并后复验）**

- **基线关系**：`git merge-base main c9ecdd7 = 5362bc0`（`feat/i3-wbsim` 的同步提交，已被 `main` `410b7f1` 包含）。分支相对基线的改动只有 13 个文件（上述）。
- **冲突预判**：`5362bc0..main` 改了 `crates/wb_sim/src/lib.rs` 的模块文档（L3-31）、`pub use command::*`/`freq::*`/`phase::*` 导出块以及整个 `freq/command/budget/phase/schedule/timewheel.rs`；econ 分支对 `lib.rs` 的改动为 +4 行（文档 bullet L14-15、`pub mod econ;` L38、`pub use econ::{EconState, step_economy};` L53）。预计 **2 处文本冲突**：① 模块文档 bullet 段（main 重写了 `budget` bullet 与确定性段）；② `pub use econ::…` 插入点上下文（main 改写了 `command` 与 `freq` 导出块）。`pub mod econ;` 插入点上下文两边相同，大概率自动合并。`Cargo.toml`/`Cargo.lock`/`.github/workflows/ci.yml` econ 侧未动 → 无冲突。
- **合并后编译性（静态核对）**：econ 仅用 `crate::freq::{FREQ_TABLE, FreqSpec, due}`、`crate::freq::Stagger`（测试）与 `wb_core::{SystemId, stream, fnv1a_64, Tick, WorldSeed, TimeConsts, RngStream}`。main 的 `wb_sim/src/freq.rs:30,270,858` 重导出 `FreqSpec`=`wb_core::sys::FreqSpec`（同 8 字段、`Copy+Clone+Debug+PartialEq+Eq`，`crates/wb_core/src/sys.rs:133-154`）、`FREQ_TABLE=&DEFAULT_FREQ_SPECS`、`due()` 同签名 wrapper，`Stagger` 同；`wb_core/src/sys.rs:647-657` 的 `TRADE(16)/ECONOMY(40)/TAX(40)` 均 `IdMod, phase 7, enabled=true`，且 `IdMod` 相位公式两边同为 `entity % period`（base `freq.rs:1796` ↔ `wb_core/src/sys.rs:213-223`）。故解决 `lib.rs` 冲突后**预期可编译且语义不变**（审校未实际做合并，合并后必须在 main 上复跑 fmt/clippy/test 与 `t1_baseline_golden_hash` 确认金值未变）。
- **合并顺序建议**：`feat/i6-econ` 只依赖 `wb_sim`，与其余待合并分支无类型耦合；`feat/i3-wbai` 也修改 `crates/wb_sim/src/lib.rs`（base `284505e`，+6/−1，新增 `pub mod ai;` 与导出），两者第二个合并者需在 `lib.rs` 同时保留 `pub mod ai; pub mod econ;` 及各自 `pub use`。建议：`feat/i6-econ` 直接并入 `main`（解 `lib.rs` 两处冲突、保留 main 的导出并追加 econ 三行）→ 复跑门禁 → 再合 `feat/i3-wbai`（同理解 `lib.rs`）。或先合 `wbai` 再合 `econ`，顺序不影响正确性。
- **`#[ignore]` 基准处理评估：合适**。`docs/TESTING.md:102` 明确"长跑用 `#[ignore]` 或独立二进制入口，由夜间/发布脚本显式调用"；bench 4 场景×3 reps×100k tick + 4×10k×3 确定性 ≈ 1.35M tick，release 3.5 s、debug 下会显著拖慢 `cargo test --workspace`（当前 wb_sim 0.31 s）；`#[ignore = "bench: run with …"]`（`bench.rs:590-594`）自带运行命令说明，报告 §5/§7 如实写"44 项：43 常规 + 1 ignored"与 `108 passed / 1 ignored`，无隐瞒。唯一规范提醒：`bench.rs:15` 与 `state.rs:405`（`#[cfg(test)] step_economy_timed`）在 `wb_sim` crate 内使用 `std::time::Instant`，`docs/DEV_STANDARDS.md:120` 字面只允许墙钟出现在 `wb_headless` 基准计时/渲染/日志（`wb_sim` 既有先例为 `crates/wb_sim/examples/bench.rs`，`feat/i3-wbai` 也新增 `examples/ai_bench.rs`）——见 P2-8。

---

## 6. 问题清单

### P0（阻塞）— 无

### P1（合并前修复；均为小改）
1. **P1-1 源码注释与实现/报告对 `desired` 公式矛盾（文档一致性）**
   - 位置：`crates/wb_sim/src/econ/mod.rs:29-31`（"desired = max(0, plan_target_eff − c) … 升级为 plan_target_eff"）、`crates/wb_sim/src/econ/market.rs:13-15,167`（同）、`crates/wb_sim/src/econ/settlement.rs:370-371`（"与 T1 结算的 desired 使用同一快照"）。
   - 事实：代码 `settlement.rs:600` 为 `(self.market.target[g] as i64 - c).max(0)`（`target`，不含弹性）；`docs/I6_ECON_REPORT.md:150-154,269` 亦明确采用 `max(0, target − c)`，`plan_target_eff` 仅用于补货目标。
   - 风险：open-1 正待主进程/08 owner 裁决，源码注释与报告相反会直接误导裁决与后续 `wb_data` 迁移。
   - 修法：把上述 4 处注释改为 `max(0, target − c)`（`plan_targets` = `plan_target_eff` 仅供热路径补货），并补一句"08 R2 字面 `plan_target_eff − stock` 的偏离见报告 open-1"。零行为改动；`fmt`/`clippy`/`test` 应保持全绿（金值不变）。
2. **P1-2 T2-lite 进口后未复位买方 `scan_failed`（行为缺陷，一行修复）**
   - 位置：`crates/wb_sim/src/econ/state.rs:503-504`（`b.market.stock[g] += qty;`）；字段语义 `settlement.rs:188`（"库存变化时复位"）、快速跳过 `settlement.rs:524-526`。
   - 事实：若买方聚落因缺料置 `scan_failed=true` 且工人空闲，随后 `try_trade` 把所需商品送入该聚落，`scan_failed` 仍为真，`step_workers` 直接 `return`（`:524-526`），工人在该聚落下一个 40 tick 周期末（`settlement.rs:626` 复位）或某工人在制完工（`:518-520`）之前不会重新扫描订单。
   - 影响：取单延迟最多 ≤40 tick；不破坏守恒/确定性（确定性仍成立），但削弱 T2 进口对 T0 生产的响应，且与字段自身文档矛盾。测试 `t0_order_not_claimable_without_inputs` 用 `s.scan_failed = false;`（`settlement.rs:822`）手工复位绕过，未暴露该路径。
   - 修法：在 `try_trade` 写入买方库存后加 `b.scan_failed = false;`（卖方库存减少无需），并加回归测试：买方 `scan_failed=true` 且缺料 → 进口后下一 tick 即可领单扣料。重录 `t1_baseline_golden_hash`（金值会变，属预期行为变化，需在报告注明新金值）。

### P2（建议改进 / 记录，不阻塞）
1. **P2-1 年度税触发未走 `YEAR_LEDGER`**：`settlement.rs:608-610` 用 `tick / CYCLE_TICKS % CYCLES_PER_YEAR == 0` 决定年度税，而 08 §2D L404 / §13.3 L1282 规定年度清册由 `YEAR_LEDGER` 0x0075 `due()` 触发（周期 400、`IdMod(realm_id)`）。实现无字面 `tick % 40`，但年度节拍非 `FREQ_TABLE`/`due()` 单一来源；副作用是错相聚落 `i>0` 的年度税固定落在 `tick≈400+i`（测试 `tests.rs:387-389` 已固化该行为：s0 10 次、其余 9 次）。建议：在 `EconState` 取 `YEAR_LEDGER` 条目并用 `due()`，或在报告 §4.4/open 明记"年度税由周期索引推导、未接 `YEAR_LEDGER`"。
2. **P2-2 `active_goods` 与 08 草案示例不同**：`goods.rs:91-93` 启用 15 种（除 `Coin`），08 §2B L261 示例首版 8 种；报告 open-2/open-3 已披露，待 `wb_data::economy.ron`。
3. **P2-3 `Market` 布局与共享类型命名**：08 §2B L274-289 为 `Market { goods: GoodMap<MarketGood> }` + `MarketGood.reserved`，实现为结构数组（SoA，`market.rs:158-193`）且无 `reserved`；R0 `C-02/SYS-0068` 要求 09/15 共享 `RecipeDef`/`Stock`/账本"不另起同名类型"，实现命名 `Recipe` 且自建 `Ledger`（当前其他 crate 尚无同名类型，未冲突）。建议在 open-2/6 补记，接 `wb_data`/07/09/15 时统一。
4. **P2-4 惰性字段未披露**：`Market.fee_paid/tariff_in/tariff_out`（`market.rs:188-192`，初值 `0/50/50`，`:235-237`）全程不更新，T2-lite 关税只进阈值不进账（`state.rs:473`）。报告 open-4 未明说这三个字段当前为常量占位。
5. **P2-5 `new_exp_pb` 的 `demand==0` 边界**：`market.rs:128-129` 返回 0；08 §2B L343-344 伪代码分母为 `demand×Q+1024`，`supply>0, demand==0` 时得封顶 4096。实现取值更合理，但建议在报告或 08 R2 注明口径。
6. **P2-6 8 聚落静默上限**：`state.rs:41,81` `MAX_SETTLEMENTS=8`、`EconState::new` 对 `settlements` 静默 `clamp(1, 8)`（传 0 变 1 个、传 >8 丢弃）。报告 §2.4 写了"`1..=8` 聚落"但未列入 open；接入真实世界（多聚落/200 市场压测）前需移除上限或显式报错/分片，并补测试。
7. **P2-7 公开 API 溢出/恐慌边界**：`price_step` 的 `cur.0 * delta`（`market.rs:91`）、`conf_step` 的 `lo << 12`（`:100`）、`plan_target_eff` 的 `price << 12`（`:152`）在传入超出契约的 `Price`（如 `i64::MAX`）时 debug 溢出 panic；`Market::new` 的 `(pop as i32) * per`（`:205`，pop ≳ 1.07M 时 Grain/Luxury 目标溢出 i32）与 `Settlement::new` 的 `pop * WORKER_SHARE_PERMILLE`（`settlement.rs:275`，pop > 8,589,934 溢出 u32）在 debug panic、release 回绕错误。内部状态价格恒 ≤2^24、测试人口 ≤2000，故不触发；建议改用 i64/u64 中间量或在 `new` 校验人口上限。
8. **P2-8 墙钟在 `wb_sim` 测试代码**：`bench.rs:15`、`state.rs:405` 在 `wb_sim` crate 内用 `std::time::Instant`，`docs/DEV_STANDARDS.md:120` 字面只允许 `wb_headless` 基准计时/渲染/日志（`wb_sim` 既有微基准在 `examples/bench.rs`，`feat/i3-wbai` 用 `examples/ai_bench.rs`）。虽 `#[cfg(test)]` 不进库构建、不触规则/哈希路径，建议迁到 `crates/wb_sim/examples/econ_bench.rs`（或登记豁免并更新 DEV_STANDARDS 表述）。
9. **P2-9 报告个别数字/措辞偏差**：(a) 报告 §6.2 "略高约 10–30%" 实为 +52%/+34%/+1.5%/+11%（0.288/0.669/1.115/1.583 vs 原型 0.189/0.499/1.099/1.423）；(b) 报告 §5 "平均相对基准价偏差 33–34‰" 实测单值 33‰（`t1_steady_state_price_bounded_no_divergence` 打印）；(c) 报告 §4.2 L151-152 两个反例数字（913‰、`plan_target_eff − stock` 触底）标注"实测"但提交内无对应日志（仅 `econ_run1..3.txt`），建议补 evidence 或标"推断/原型依据"；(d) 基准未在空闲机复测（open-7 已披露，审校重跑计时偏高同趋势）。
10. **P2-10 测试小缺口/命名/冗余**：`tests.rs:548-560` `t1_determinism_sweep_all_scenarios` 只跑 2 个场景（另 2 个由 `bench.rs` 覆盖）；`tests.rs:467` `GOLDEN_HASH_PLACEHOLDER` 命名似占位；`settlement.rs:802-828` 手工复位 `scan_failed`（见 P1-2）；`check_conservation` 反例仅测 stock/treasury 篡改，未测 inflight/配方台账/负库存/税账篡改；`SettlementStats.trade_*` 仅记卖方（`state.rs:511-513`），买方为 0（bench 汇总恰为每笔 1 次）；`bench.rs:395-446` `run_shock` 与 `tests.rs:287-338` 重复实现。
11. **P2-11 T3-lite 结构与顺序细节**：`tax_year`（`settlement.rs:451`）直接读 `self.stability` 计算乘数，而 `tax_mult_permille` 字段在 `stability_step` 之后才更新（`:613-614`），即年度税使用上一周期稳定度（顺序未在报告显式写明）；08 §2D 的 `TaxPolicy`/`Treasury{income_year_q12,…}`/`TaxLedger{entries}` 结构未建模、仅累计账本（open-5 实质覆盖，但未点名结构差异）。
12. **P2-12 T2-lite 阈值式**：`state.rs:473` `unit_cost = ps×150‰ + pb×50‰`，08 §2C L375 写 `cost + tariff_b×price_b/1000 + risk×price_b/1000`（风险按 `price_b`），原型描述为"15% 运输/风险 + 5% 关税"；报告 §4.3 已写明实现式，建议 08 统一表述。

---

## 7. 检查项结论表

| # | 检查项 | 结论 | 依据/备注 |
|---|---|---|---|
| 1 | `econ/**` 与 08 章 / D-05 / M-07 一致性 | **PARTIAL** | 商品/`GoodMap`/`Price(i64)`/常数/公式/T0/T1/40t 结算逐项对齐（§1.1-1.4）；`desired = max(0,target−c)` 偏离 08 R2 字面但报告 open-1 有据；源码注释矛盾（P1-1）；年度税触发与 TAX 错相非字面（P2-1/P2-2）；T2/T3 简化与未实现项报告诚实披露（open-1..8，§1.6）。 |
| 2 | 确定性（stream/双实例/金值/无 HashMap 浮点） | **PASS** | `stream` v0.3 五参仅初始化（§2）；4 场景 10k tick 逐字节一致（审校重跑复核）；金值 `0x075dea6882474977` 复现；无 HashMap/浮点累加；只读/调试/释放全一致。 |
| 3 | 基准 0.29/0.67/1.12/1.58 µs、40t p95 0.7–0.9 µs、18.63 µs、稳态 33–39‰/无发散/缺货 0‰/冲击 6.4×/484、与原型对照/可复现 | **PASS** | 报告数字与 `econ_run1..3.txt` 逐项核对一致；审校重跑确定性指标逐位复现，计时在共享机负载下偏高但同量级（19.72 µs、0.266–2.549 µs，open-7 已披露）；方法学正确；报告"略高 10–30%"措辞偏差 P2-9。 |
| 4 | 44 测试质量、`forbid(unsafe)`、零外部依赖、无 panic 路径、报告诚实性 | **PASS** | 44=43+1（与报告一致），正/反/边界/守恒/金值齐备（§4）；fmt/clippy/test 实测全绿；无 unsafe/外部依赖；`spec_for` expect 已文档化；公开 API 边界溢出 P2-7；open 诚实（P1-2 与 P2-6/9/10 为小缺口）。 |
| 5 | 可合并性（基于 5362bc0；冲突；合并顺序；`#[ignore]` 处理） | **PASS** | 仅 `crates/wb_sim/src/lib.rs` 预计 2 处文本冲突（文档段 + re-export 段），`Cargo.toml`/`Cargo.lock` 零冲突；静态核对 main 的 `freq` 重导出兼容；建议 `i6-econ` 先入 main 并解 `lib.rs`，`feat/i3-wbai` 随后（同样解 `lib.rs`）；`#[ignore]` 处理合适（TESTING.md:102），`Instant` 位置建议见 P2-8。 |

> 审校未修改 worktree 任何文件；报告路径：`E:/新worldbox项目调查/参考项目/synthesis/qa/impl-review-i6-econ.md`（摘要 `-SUMMARY.md`）。
