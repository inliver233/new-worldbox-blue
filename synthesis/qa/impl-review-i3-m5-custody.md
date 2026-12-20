# I3 M5 `wb_sim::custody`（保管 / 工单 / 建造 / 制作 / 载具）独立审校报告

> 任务：`review-i3-m5-custody`｜审校对象：`feat/i3-m5-custody-jobs-build @ 256dbb5`（worktree `E:/新worldbox项目调查/game-worktrees/i3-m5-custody-jobs-build`，父 `6164961`；未合并）。
> 审校时 `main = 4f5525d`（已合 v0-01/03/04/06/17、T1 seg、simroot、poli、econ、wx、fauna、session 等；`git merge-base 256dbb5 main = 6164961`）。
> 改动面：新增 `crates/wb_sim/src/custody/{mod,types,items,reserve,jobs,works,vessel,stockpile,sim,tests,bench}.rs`（9,895 行含测试/基准）、`examples/custody_{demo,bench}.rs`、`results/custody_run{1,2,3}.txt`、`docs/I3_M5_CUSTODY_JOBS_BUILD_REPORT.md`；仅改 `crates/wb_sim/src/lib.rs`（+8：`pub mod custody;` + 4 个根 re-export + 模块文档）；`Cargo.lock` 未变、无新依赖。
> 权威依据：草案 `07-劳动建造与物流.md`（§1–§12/§16）、`06`、`08`、`20`；`synthesis/blueprint/GAME_DEV_REQUIREMENTS.md`（F-46/61/62/181/182、PLY-16、T-next-05）；`docs/I3_M5_CUSTODY_JOBS_BUILD_REPORT.md`；main 的 `ai/claim.rs`/`econ/*`/`session/*`/`lib.rs`。
> 审校方式：只读通读 custody 全部源码/测试/基准/报告；在分支 worktree 实跑 `cargo fmt --check`、`cargo clippy -p wb_sim --all-targets --locked -- -D warnings`、`cargo test -p wb_sim --lib custody --locked`、release `custody_bench` 与 `custody_demo -- 600`；用 `git merge-tree --write-tree` 做只读合并面分析；在临时 detached worktree 写 2 个复现测试（已删临时 worktree，未改分支任何文件）。`CARGO_TARGET_DIR=E:\rust\target-review-custody`。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass），P0×0 / P1×5 / P2×14；总评 7.6/10。**
**可合入 main 作为独立模块（需 rebase 解决 `crates/wb_sim/src/lib.rs` 单文件冲突；V1 属性，接线可延后），但不建议在未修 P1-1/P1-2 前就接线到 `SimSession`/`wb_app` 玩法循环。**

核心（`transfer` 七步/守恒/`ops` 窗口、六种 `ReserveTarget`+TTL、11 态 `LEGAL_TRANSITIONS`、先匹配后移除的 ≤20×20 贪心/匈牙利、四阶段建造、两级效率 `craft_tick`、三级船/撤港/沉没、无 HashMap/浮点、RNG 走 `wb_core::stream`）实现质量高、文档诚实（§8 已披露大部分限制），33 项测试全部实跑通过且多数断言有效。主要问题：
1. **两个实测复现的逻辑缺陷**：① `Working` 阶段阻塞的 Craft/Build 工单永不超时/中断，永久占住工人（3000 tick 复现）；② 携货抢占后由另一工人续接，货物永久滞留在原工人手上且工单从仓库重新取货（5 石复现，守恒不破但不变量不查、工人单货种被卡死）。
2. **架构并行**：`custody` 自建 `JobSystem/ReserveTable/ItemRegistry/RecipeRegistry/Worker`，与 main 的 `ai::claim::JobBoard`（其注释明确等待 07 Reservation 接入）、`econ` 16 商品/14 配方/Worker、`life::Roster` 并行；`ai::planning_phase_step` 与 `custody::step_custody` 都处理 `JOB_CLAIM`(0x0034)，接入 session 前必须裁决统一口径。
3. **长跑与周期性能**：`OpsWindow.digest` 无上限增长；1000 工人/1000 工单 p99 0.5–1.3 ms 的尖峰主要来自 16 tick 周期全表扫描（`JOB_CYCLE`/`SETTLEMENT`），超出 07 §12 的 `≤0.02/≤0.05 ms` 子预算；20×20 匈牙利 20 组 ~397 µs 为 07 §16 目标 150 µs 的 2.6×。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 保管事务/守恒 | 8.5 | 七步顺序、幂等、阻塞+Wake、部分移动不携带预留、审计/年度期间增量对账；`digest` 无界、容量按物类语义存疑 |
| 预留/工单状态机 | 7.5 | 11 态表逐字对齐 07 §3.1、`(owner,job)` 对称释放、TTL/续期、先匹配后移除；`PickUp` 先释放预留、`Destination` 完成即释放、无 `Working` 超时 |
| 建造/制作 | 8.0 | 四阶段/协作/取消落地/依赖/残料/两级效率/副产物可复现；`from_content` 静默丢弃若干 `RecipeDef` 字段、`skill` 未用 |
| 载具 | 7.5 | 三船型参数/分舱容量/撤港/沉没四分类、失踪不推定死亡（优于 07 §7.5 伪码，符合 F-181）；无航线/维护 |
| 确定性 | 8.0 | 无 HashMap/浮点/墙钟；副产物 `stream(seed, JOB_EXEC, facility, tick, salt)`；`state_hash` 漏 `craft_progress`/堆/统计快照等 |
| 测试 | 7.5 | 33 项实跑通过、多数断言扎实；t13 仅顺序 transfer、缺阻塞/抢占携货/容量边界测试 |
| 性能 | 7.0 | 1000 规模 avg ~155–208 µs、p99 0.5–1.3 ms、偶发 max 1.9–17 ms；周期扫描尖峰与 2.6× 匹配超目标如实披露 |
| API/文档/分层 | 8.0 | 模块化清晰、`missing_docs` 满足、报告详尽诚实；pub 面偏宽、`types.rs` 复用 `life::VesselId` |
| 与 main 兼容/架构一致性 | 6.0 | 仅 `lib.rs` 冲突、API 兼容；但与 `ai::claim`/`econ`/`life` 三套并行、未注册 session/未写存档段 9/11 |

---

## 1. 交付物与门禁复核（实跑）

| 项 | 报告声明 | 审校实跑 | 判定 |
|---|---|---|---|
| `cargo fmt --all -- --check` | 通过 | exit 0 | ✅ |
| `cargo clippy -p wb_sim --all-targets --locked -- -D warnings` | 0 warning | exit 0（3m24s） | ✅（未复跑 workspace 全量 clippy） |
| `cargo test -p wb_sim --lib custody --locked` | 33 passed | **33 passed / 0 failed / 1 ignored（0.85 s）** | ✅ |
| 测试总数 | 「wb_sim 365 passed（33+332）」 | 分支 `--lib --list` = **369**（33 custody + 1 ignored bench + 335 其他）；报告口径略差（非阻塞） | ⚠ P2-11 |
| release `custody_bench` | run1–3 见 §7 | 自跑 run4：20×20×20 **396.7 µs**（19.8/组）；transfer **292.9 ns/op**；100/100 avg 13.0 µs p99 36.9 µs max 182.9 µs；1000/1000 avg **208.5 µs** p50 112.9 p95 270.2 p99 **891.9 µs** max **17,352 µs**；demo 0.7 µs | 量级复现；max 尖峰比报告 3 次更大 |
| release `custody_demo -- 600` | 13 jobs Done、3 buildings、木 186+4、石 114、sites 0、reservations 0、audit 0 | **逐项一致**（13 Done、buildings 3、Site1 wood 186+4、stone 114、grain 300、reservations 0、invariants Ok） | ✅ |
| 零新依赖 | `Cargo.lock` 未变 | `git diff --stat 6164961 256dbb5` 无 Cargo.* | ✅ |
| 文件规模 | 报告 §1 表 | 行数逐项一致（mod 84/types 299/items 991/reserve 502/jobs 1021/works 1121/vessel 378/stockpile 142/sim 3373/tests 1884/bench 100；examples 97/199；results 5×3） | ✅ |

未重跑：workspace 全量 test（分支基于旧基线，不代表合 main 后结果）、workspace clippy。已核对无 `HashMap/HashSet/f32/f64/SystemTime`（除 `bench.rs` 计时的 `Instant/f64`）；无 `unsafe`。

---

## 2. 正确性审查（按子系统）

### 2.1 `CustodyStore::transfer` 与守恒（items.rs）
- 七步顺序与 07 §1.3 一致：去重（`ops.lookup`）→ 参数/位置/容器深度校验 → `held/outstanding/free` → `accepted=min` → 阻塞诊断+Wake（`Empty→SupplyAt(from)`、`Full→FreeAt(to)`、`Reserved→At(tick+4)`、`Invalid→At(tick+1)`）→ 原子提交 → 回执（`items.rs:840-955`）。
- 整批移动保留批次 id/预留；部分移动拆新批且不携带源预留（源批 `reserved` 只覆盖未移动部分，因 `accepted <= outstanding`）；`Consumed` 扣减记 `processed` 并夹 `reserved`（`items.rs:912-951`）。内部搬运不改 `sum_held`，`audit_material` 与 `year_audit` 期间增量对账公式与 07 §9 一致。
- 容器深度与 07 §1.8 伪码 `depth_of(to)+1 <= MAX_CONTAINER_DEPTH` 一致；`Bulk` 入容器 Invalid；非容器实体 Invalid（`items.rs:866-876`、`location_exists:600-607`）。t04 语义与伪码一致（最大嵌套 1 层容器内物品）。
- 地面堆/容器/仓储容量：`free_capacity` 按 `(loc, kind)` 计算，即**按物类分别计容**（`items.rs:662-687`）。仓库「粮 100000/其他 999」按物类合理；但 `Location::Container` 的 `container_capacity` 是容器总容量（如麻袋 40），实现按物类分别算 → 40 斧 + 40 袋 = 80 件可塞进容量 40 的麻袋；`Ground`/`Cell` 255 同理可叠加多物类。07 §2.1 另要求 `free` 扣除 `reserved` 与 `earmarked`，实现只扣 `held`（earmarked 只在 `StockpileRegistry::disposable` 扣）。→ P2-4。
- `OpsWindow::compact`：在途永不淘汰、只从最旧已结算淘汰、推进 `floor`、写 `digest`（`items.rs:464-490`）；窗口外 `lookup` 计 `outside_window`。**但 `digest` 只插入不裁剪**（文档写「最近 K 条」，实际无 K），长跑内存线性增长且参与 `PartialEq/Clone` → P1-3。窗口外同 `op` 重复提交会重新执行（报告 §8.9 已披露）→ P2-6。

### 2.2 `ReserveTable`（reserve.rs）
- 六种 target 全 `BTreeMap` 全序；`Item/Tool` 同步 `Item.reserved`；同 `(claimant,job,target)` 幂等；`active_claims` 排除同 job；`Destination` 永不过期；`release_by_owner_job` 走 `by_owner_job` 二级索引 O(持有数)；`expire_due` 后 `rebuild_owner_index`；`check_item_invariants` 覆盖 `ReservedMismatch/OverReserved/DanglingItem`。t06–t08 断言有效。
- `can_reserve` 对 `Pile` 未扣已认领容量（`need <= pile.capacity`）；`Slot/Pile/Destination` 仅计数与互斥（报告 §8.8 已披露）。
- **`Destination` 在 `complete_job` 被 `release_by_job` 一并释放**，`obsolete_destination` 在 `sim.rs` 中无任何调用；与 07 §3.6「job 结束后保留到被新目标替代」不符（功能性无碍，语义偏差）→ P2-3。
- `refresh_job` 仅续 `r.expires > tick` 的项；`job_cycle` 先 `refresh_job` 后 `expire_due`，顺序正确（`sim.rs:2442-2507`）。

### 2.3 工单状态机 / 匹配 / 抢占 / 中断（jobs.rs, sim.rs）
- `LEGAL_TRANSITIONS` 11 态逐行对照 07 §3.1 一致（jobs.rs:129-158）；`set_phase` 非法拒绝并计 `illegal_transitions`（t09 全 121 对覆盖）；`interrupt_job` 拒绝 `Acceptance/Open/终态` 与 07 表「Acceptance 不可中断」一致。`interrupt/cancel/fail/acceptance-fail` 直接置 `phase`（报告 §8.3 已披露）绕过迁移诊断。
- 匈牙利：`solve_hungarian` 转置使行≤列、`max_w - w` 最小代价、末尾过滤 `w>0`；t11 用 100 组随机矩阵与暴力最优对拍（含负权/矩形），有效。`edge_weight = max(0, 10000 - min(dist,1000)*16 - (tool_ok&&skill_ok?0:2000))` 与 07 §4.5 一致。`assign_score` 八因子按 07 §4.1 实现但未被匹配流程使用（报告说明供后续/UI）。
- `match_and_claim`：按 `(settlement, 255-priority, kind)` 分组，先读快照求匹配再按 `(weight desc, JobId, PersonId)` 提交，失败回滚该对并 `attempts+=1`；相位门 `due(JOB_CLAIM, tick, settlement_raw, seed)`；每组 8 预算单位；`Periphery` 按 `job_id % shard_mod` 分片、`Background` 跳过。t12/t27/t28 有效。
  - 小缺陷：预算在确认「组内有可认领单且有空闲工人」之前就扣（`sim.rs:1672` 先于 1708）；匹配失败（如 Build `Destination` 超过 `work_site`）会 `attempts+=1`（`sim.rs:1758-1760`），叠加超时可能提前取消正常工单 → P2-9。
- 中断：非抢占中断落地手持货、释放预留/工人、`attempts+=1`，满 3 失败；抢占中断保存 `saved_phase/work_done_preserved` 回 `Claimed` 并保留预留，受 40/60 tick 冷却（t21 验证 Working 抢占与冷却）。`job_cycle` 仅对 `Open` 做等待超时/前置失败级联（t20/t22 有效）。
- **P1-1（实测复现）**：`advance_working` 对 `CraftEvent::Blocked(_)` 与 Build 的 `StageOutcome::Blocked(_)` 不做任何处理（`sim.rs:2281-2318`、`2266-2272`），`job_cycle` 的 `_` 分支只续预留不超时（`sim.rs:2497-2499`）。结果：缺料 Craft 工单永久停在 `Working` 并占住工人（3000 tick 后 `phase=Working, work_done=0, attempts=0, worker busy=Some(job)`）；`min_workers=2` 阶段若一张 Build 工单被取消/失败，剩余 Build 工单永久 `Blocked` 占住工人且 `builds_posted=true` 使 `SETTLEMENT` 不再补发，工地永久停滞。
- **P1-2（实测复现）**：抢占保留 `carried/carried_lot` 与货物（物理在旧工人 `Location::Person(old)`），`is_claimable` 允许任意空闲工人续接无主 `Claimed` 工单（`jobs.rs:581-587`）；新工人续接后 `HandOver` 从 `Location::Person(new)` 取货得 `Empty` → 中断 → `drop_carried` 从新工人处转 0 → 中断把 `carried=0/carried_lot=None`（`sim.rs:1881-1891`），旧工人手上的货无人引用、永久滞留；工单 `Open` 重试后从仓库**重新取一份**完成交付。复现实测输出：`old job: phase=Hauling carried=5 delivered=10 attempts=1 | stone on_a=5 on_b=5 store=190 sum=200`（守恒 200 不破、`check_invariants()==Ok`，但不变量不查 Person 滞留货）。旧工人此后手上单货种（`items.rs:883-891`）导致接其他货种工单 PickUp 必 `Full` 循环失败。另：`try_preempt` 在 `interrupt_job(cur)`+`detach_worker` 之后若 `claim_job(new)` 失败直接 `false`，旧单已被中断且无主，未回滚（`sim.rs:1799-1817`）。
- **P2-1**：`PickUp` 调 `transfer_for_job` 先释放该工单全部预留再 transfer（`sim.rs:626-629, 2102`）；若 transfer 失败（手满/源空），工单回 `Open` 但预留已丢，源批次可被其他工单预留/取走。应成功后再释放或中断时保留。
- **P2-2**：`Job.delivered` 在 PickUp 时累加（`sim.rs:2126`）而非 HandOver，实测重试后 `delivered=10` 但只交付 5。

### 2.4 建造（works.rs, sim.rs）
- `commission_build`：校验蓝图/越界/占格（仅建筑与工地，未查 `Cell` 预留 → 可与 gather/cleanup 的 Cell 预留重叠，P2 备注）、依赖（同名蓝图须已建成）、只加预留不动 `amount`、失败 `abort_commission` 回滚工单/预留/工地；多格 `ReserveTarget::Cell` 挂首张 Build 单。t14/t16/t18 有效。
- `post_stage_jobs`：按阶段材料逐种从源仓批次切分 `Haul`（预留 `Item(lot)`，claimant `NONE`），`min_workers` 张 `Build`（`pre_reqs=haul_ids`，`parent/children` 互链），源仓不足回滚并 `MaterialShort`。
- `advance_build_site`：依赖 + 材料实物在 `Site` + 在场 `Working` 且 `manhattan<=1` 的 Build 工人数 ≥ `min_workers` 三条件；进度按调用次数累加 `progress_per_worker_tick`（每名 Working 工人各调一次）；满 100 消耗阶段材料（`Site→Consumed`，`processed→built`，记 `invested`），末阶段 `finish_site`。t14（3 次阶段事件+完工+石 6/木 14）、t15（双人协作）有效。未实现 B0/B1（报告 §8.5 已披露）。
- `cancel_build`：已送达材料按占格逐格落地（每堆 255）→ 取消关联工单 → 释放 Slot/Cell → 移除工地 → 为落地堆发 `Retrieve`；t16 断言预留仅剩 retrieve 1 条、总量不变，有效。
  - 边界：若占格上的既有地面堆已满，剩余材料留在 `Site`，随后 `sites.remove` 使物品位置悬空（`check_invariants` 会 `ItemInvalidLoc`）→ P2-7。
- `demolish_building`：先 `buildings.remove` 再查蓝图（蓝图缺失时建筑已丢）；残料 `produce(Ground(pile))` 记 `produced`（报告 §8.7 已披露与 07 伪码差异），忽略堆容量；未清 `craft_progress` → P2-14。
- 蓝图数据：内置 5 张对齐 07 §5.1（`house_small` 四阶段 石4/木6/木4+石2/木4，min_workers 1/2/2/1，进度 2/2/3/3，salvage `[300,400,500,600]`）；`wb_data` 无 `buildings.ron` schema（报告 §8.6 已披露）；`validate` 未校验 `deps/upgrade_to` 引用。

### 2.5 制作（works.rs, sim.rs）
- `craft_tick`：第一级必需输入 `held*1000/qty` 取最小（封顶 1000），0 → `Blocked(Empty)`；第二级乘 tool/skill/tech 千分比夹 `1..=2000`；`edelta=max(work_ticks*eff/1000,1)`；达阈值时必需不足停在 `work_ticks-1`；扣料经 `consume_at→Consumed` 记 `processed`（必需足量、可选 `min(have,qty)`）；产出 `produce` 记 `produced` 并设 `spoil_at`；副产物 `stream(WorldSeed(seed), SystemId::JOB_EXEC, facility, tick, salt::CRAFT_BYPRODUCT ^ (kind<<32)) % 1000 < permille`。t19 覆盖 eff=500 减半、阈值前阻塞、1000‰ 副产物、Craft 工单闭环；t31 覆盖 `from_content` 新商品/设施/可选输入/副产物。
- 偏差：`wb_core::sys` 无 `CRAFT`（main 亦无），借 `JOB_EXEC`（报告 §8.1 已披露，R0 v0.4 候选）；`advance_working` 固定传 `1000,1000,1000`，`RecipeSpec.skill` 与工具/科技乘子实际不生效；`from_content` 忽略 `RecipeDef.tool/quality_from_skill/conditions/good_equiv/tags` 与 `GoodDef.tier/base_value/tags`，且内置商品覆盖内容定义（如 `wood.stack_max=999` 覆盖 `GoodDef` 默认 64）→ P2-8。

### 2.6 载具（vessel.rs, sim.rs）
- 三船型参数与 07 §7.1 一致；分舱 `allocate/deallocate` 与 `CustodyStore::free_capacity(Vessel)` 由 `CustodySim::transfer` 包装同步；t24 验证装 10、再装 100 截断 54、卸 4、撤港岸上落地/船上不动、沉没货损记 `lost`、幸存/死亡/失踪分开、守恒；`cart_shore_decision` 三路径 t25。`sink` 对无岸者归 `missing` 而非 07 §7.5 伪码的 `kill(Drowning)`，符合 F-181「失踪不推定死亡」要求，属合理改进。
- 限制（报告 §8.10 已披露）：无航线/船队调度、无速度推进/维护、乘员死亡不写 `wb_core::death`/life 档案、`port_removed` 依赖港口仍在 `buildings` 才能解析 settlement。

### 2.7 确定性 / 状态哈希 / 不变量
- 全整数、`BTreeMap`/排序 `Vec`、`BTreeSet`；无 `HashMap` 迭代序、无墙钟、无全局 RNG；副产物与错峰走 `wb_core::stream`/`freq::due`；`state_hash` 用 `StateHasher`。t26 双实例 600 tick 每 100 tick `state_hash`/`summary` 相同、年度审计 0 误差、demo 民居建成；不同种子不同。分支内 `state_hash` 覆盖 items（id/kind/amount/reserved/loc/spoil_at）、ops 回执摘要/floor、预留、工单（kind/phase/priority/worker/work_done/waited/attempts/carried/delivered/crafted）、工地、建筑、工人 pos/busy、船 state/hp/cargo_total、produced/processed/built/lost/spoiled。**未覆盖**：`works.craft_progress`、`custody.piles/next_pile`、`stockpiles`、`year_held/year_stats/audit_errors`、`events`/`jobs.events`、`config`、船 cargo 明细、`jobs.stats`、`seed`（作为 hasher seed 间接）→ 与报告 §3.10「覆盖全部权威状态」不符，读档/回放一致性测试可能漏检 → P2-5。
- `check_invariants` 覆盖预留、物品位置/数量、前置引用、工单-工人互指、工人忙指针；未检查 `by_owner_job` 索引一致性、未检查 Person 上滞留货（因此 P1-2 未被不变量捕获）；`amount==0` 误用 `ItemInvalidLoc` 变体。

---

## 3. 实测复现（临时 detached worktree，已清理）

在 `review-i3-m5-custody-tmp @ 256dbb5` 新增 `crates/wb_sim/tests/review_custody_repro.rs`（仅公共 API），实跑输出：

```text
running 2 tests
old job: phase=Hauling carried=5 carried_lot=Some(ItemId(4)) delivered=10 attempts=1 | stone on_a=5 on_b=5 store=190 sum=200
worker A busy=None, B busy=Some(JobId(1))
test repro_preempt_with_cargo_resumed_by_other_worker_strands_goods ... ok
craft job after 3000 ticks: phase=Working worker=Some(PersonId(1)) work_done=0 attempts=0 | worker busy=Some(JobId(1))
test repro_craft_job_blocked_on_missing_input_pins_worker_forever ... ok
```

- 复现 1：`Haul` 工单由工人 A 取 5 石进入 `Hauling` → 高优先级 Gather 单 `try_preempt` 抢占 A → 工人 B `claim_job` 续接旧单 → 运行 120 tick：旧单重试后从仓库另取 5 石继续 `Hauling`，A 手上 5 石无人引用（`sum=200` 守恒、`check_invariants()==Ok`）。
- 复现 2：`post_craft_job(workshop, saw_plank, 1)` 无木料 → 运行 3000 tick：工单停在 `Working`，`work_done=0`、`attempts=0`，工人 `busy_job` 永久指向该单。

---

## 4. 与 main 的兼容性 / 架构并行分析

### 4.1 合并面（只读 `git merge-tree`）
- `git merge-tree --write-tree 4f5525d 256dbb5`：**仅 `crates/wb_sim/src/lib.rs` 1 文件冲突**（3 stage）；其余 17 文件（全为新增/追加）自动合并。
- 分支代码对 main 依赖 API 兼容性核对：`wb_api::ids::{Cell::new, rowmajor_key, TargetRef::{Cell,Item,Build}}`、`wb_core::ids::{PersonId::from_raw/raw/NONE, ItemId/JobId/BuildId/SettlementId::from_raw/raw/NONE}`、`wb_core::rng::stream`(5 参)/`RngStream::below`、`wb_core::sys::SystemId::{JOB_CLAIM,JOB_EXEC,JOB_CYCLE,SETTLEMENT,ECONOMY,YEAR_LEDGER}`、`wb_core::hash::StateHasher::{with_seed,write_*,finish}`、`wb_sim::life::{LodTier,VesselId}`、`wb_sim::freq::{FREQ_TABLE,FreqSpec,due}`、`wb_sim::budget::BudgetGuard::{new,begin_tick,try_consume,defer,deferred,outstanding}`、`wb_data::schema::content::{ContentDefs,GoodDef,RecipeDef,Consume,GoodCategory}` 在 main 上均存在/未改签名（`wb_data` 仅 `Registry` 加 `auras` 字段，`life/roster.rs` 仅时间常量别名）。
- 需 rebase 适配：`lib.rs` 保留 main 的模块列表并追加 `pub mod custody;` 与 `pub use custody::{CustodyConfig, CustodySim, CustodyTickStats, demo_world as custody_demo_world, step_custody};`（+模块文档条目）；合入后建议重跑 fmt/clippy/workspace test。无需改 `Cargo.toml/Cargo.lock`。
- 注意：main 的 `wb_sim` 已有 `ai/budget/command/chronicle/content/econ/fauna/freq/life/path_bridge/phase/poli/powers/schedule/session/story/timewheel/wx`，`custody` 尚未注册到 `session::systems`（当前只有 Econ/Life/Poli/Ai/Story/Weather 适配器），也未接 `SimSession` 存档段 9/11（报告 §8.14 已披露）；合并后为「已合未接线」状态，符合 poli/econ/wx 先例。

### 4.2 平行体系（P1-4）
- **与 `wb_sim::ai::claim`**：`ai::claim::JobBoard`（稀疏槽位/16×16 桶/`adjudicate`）注释明确 `TODO(merge): 07 Reservation 的 (owner, job_id) 键、TTL 超时回收与精确 cell 占用表在 07 工单契约合并后接入`；`ai/mod.rs:33-35` 亦写「07 工单的 Job/Reservation … 待 07 工单契约落地后替换并建立映射表」。`custody` 实现了 `ReserveTable`/`JobSystem`，但**未复用/替换/映射 `ai::claim`**；`ai::rules::JobKind`（Travel/Graze/…/Work）与 `custody::jobs::JobKind`（Gather/Haul/…）为两套枚举。`ai::planning_phase_step` 与 `custody::step_custody` 都按 `SystemId::JOB_CLAIM (0x0034)` 派发，若同时挂到 session 会对同一 SystemId 双重派发/语义冲突；需主进程裁决：人类劳动工单以 custody 为权威、ai::claim 仅保留给非人代理工作位（或退役 JobBoard 并改走 custody）。
- **与 `wb_sim::econ`**：econ 已有 T0 库存池 + 16 个硬编码 `GoodId`/14 条 `Recipe` + `Worker`/`Order`/`Ledger`（`econ/goods.rs`、`econ/recipe.rs`）；custody 另建 19 内置 `ItemKind` + 5 内置配方 + `from_content(wb_data::ContentDefs)` + 自己的 `Worker`。同名配方 `saw_plank/bake_bread/...` 双真源，商品 id 三套（econ `GoodId`、custody `ItemKind`、`wb_data` 字符串）；报告 §9 已列「econ 对接」为后续，但合并后是两套并行库存/配方/工人，须按 HB-006 口径收敛（custody 为 07 权威、econ 改读 custody 或明确边界）。
- **与 `life::Roster/Person`**：custody `Worker`（pos/skill/tool/hunger/danger/role_fit/busy_job）是独立投影，移动为 1 格/tick 曼哈顿步进（先 x 后 y，无地形/碰撞/寻路，未接 `wb_path`/passgrid，报告 §8.4 已披露）；`Location::Person(PersonId)` 与 `life` 的 `PersonId` 共用域但无映射/存在性校验（`SimEnv::person_capacity` 只查 `workers` 表）。
- **与 `wb_data`**：`from_content` 是唯一直接消费 `wb_data::ContentDefs` 的路径（recipes/goods）；蓝图/堆区/工单模板仍无 schema（`buildings.ron`/`stockpiles.ron`/`work_orders.ron` 缺，`WorkOrderDef` 未实现），`validate_07` 仅部分落地（报告 §8.6/§9 部分披露）。

---

## 5. 性能与基准复核

- 自跑 release（`overflow-checks=true` 口径同分支 profile，`CARGO_TARGET_DIR=E:\rust\target-review-custody`，Windows 11 单线程）：见 §1 表。与报告 3 次 run 量级一致；1000 规模 `avg` 152–208 µs、`p99` 0.54–1.32 ms、`max` 1.9–17.35 ms（报告 run2 7.1 ms，本次 17.35 ms），说明 **>4 ms 偶发尖峰真实存在且幅度更大**。
- 尖峰归因（定量）：1000 规模 300 tick 中，`JOB_CYCLE`/`SETTLEMENT` 每 16 tick 到期（约 6.25% 样本）；`avg 208.5 µs ≈ 93.7% × ~100 µs + 6.3% × ~1.8 ms`，`p95 270 µs` 低于尖峰、`p99 892 µs` 恰落在尖峰段 → **p95–p99 尖峰主要是确定性周期全表扫描**（`job_cycle` 遍历全部工单并 `refresh_job`、`settlement_cycle` 遍历全部堆/物品/工单、`match_and_claim` 每组全扫 `workers`、`held/free_capacity` 全扫 `items`），报告 §7 将其归为「周期系统扫描与 OS 调度抖动」方向正确；`max` 级（>4 ms 至 17 ms）才主要是 OS 调度/缓存抖动。07 §12 给 `SETTLEMENT ≤0.05 ms/聚落`、`JOB_CYCLE ≤0.02 ms`，实测 1000 规模周期 tick ~1 ms，**超子预算约 20×**（总步 4 ms 内尚可，2048²/更多聚落会危险）→ P1-5。
- 20×20 匈牙利 ×20 组：自跑 **396.7 µs（19.8 µs/组）**，与报告 374–395 µs 一致；07 §16 目标 `<150 µs/20 组` → 2.6× 超目标（报告如实披露）。1000 规模每 4 tick 最多 20 组 ×8 预算单位 = 160 单位，匹配本身 ~0.4 ms/到期 tick。
- 100 规模自跑 avg 13.0 µs/p99 36.9 µs（报告 run2 出现 15.7 ms 孤立峰值，本次 max 183 µs），确认属孤立抖动。
- `transfer` 292.9 ns/op（单批次往返 200k 次，`ops.receipts` 无 compact 增长到 200k 条；真实 sim 中每 16 tick compact，故该基准偏悲观/不典型）。`held/free_capacity` O(lots) 已披露（§8.13）。
- `demo_world` 0.6–0.7 µs/tick 是 600 tick 稳态（13 单全部完成后空转）的测量，不代表负载；demo 实际负载集中在前期。

---

## 6. 测试有效性审查

- 33 项覆盖矩阵完整（t01–t33 与报告 §6 表一致），全部实跑通过（0.85 s）。多数断言有真实金值：t14 阶段事件数 3 + 石 6/木 14 + 预留清零；t16 预留仅剩 retrieve 1 条；t17 残料 600‰ 石 3/木 8 + `Produced` 精确值；t19 eff=500 进度 5/10 + 阈值前停 9 + 副产物；t23 999+1 满仓部分交付；t24 装/卸/撤港/沉没四分类 + 守恒；t27 预算 10 → 10 claim + ≤2 exec + 不丢单；t28 分片精确 1 单/tick；t30 采集→地面→自动回收→入仓（木 200→204、地面 0）；t31 `ContentDefs` 驱动新商品/设施/可选/副产物。
- 弱点/假阳性风险：
  - t13「争最后一根木材」仅对 `CustodyStore::transfer` 做两次顺序调用（`tests.rs:769-801`），未构造两工单/两工人经匹配/预留争抢同一批次的场景；真正并发争抢由 `reserved/outstanding` 保证，但测试未覆盖 → P2-12。
  - t26 仅同进程双实例同种子对比，无跨进程/读档后一致性；t17 含 `ground_wood >= 8 || store > 186` 宽松析取断言（随后有精确 `Produced` 断言补偿）。
  - 未覆盖：抢占携货（P1-2）、缺料 Craft/Build 卡死（P1-1）、取消/落地溢出（P2-7）、容器多物类容量（P2-4）、`ops.digest` 增长（P1-3）、`cancel_job` 级联父 attempts 双重递增、`try_preempt` 失败回滚。
  - 测试位于 `src/custody/tests.rs`（crate 内单元测试，可触达私有字段/内部 API），07 §16 指定的 `wb_sim/tests/{custody,jobs_chain,matching,reservation,works,recipes,vessel}.rs` 外部集成测试面未建立；公开 API 从 crate 外调用的路径未测。

---

## 7. 需求对照（F-46/61/62/181/182、07 §16）

| 需求/MUST | 状态 | 备注 |
|---|---|---|
| F-46 劳动真实（走到→采集→搬运→回仓→入账；400 tick 对账） | ✅ 最小闭环 | t30/t26 实测；WorkOrderDef/自动补货未做 |
| F-61 Job/JobStep/Reservation/两级链/级联失败/不变量 | ✅ 主体 | 11 态、8 步、6 target、TTL、`pre_reqs/parent/children`；Destination 持久语义、Slot/Pile 语义未全 |
| F-62 有界匹配 ≤20×20、先匹配后移除、40/60 冷却 | ✅ | 匈牙利/贪心/对拍；`assign_score` 未接入匹配 |
| F-182 四阶段/材料+工人+依赖/协作/取消/拆除/残料 | ✅ 最小 | B0/B1、Repair、部件未做；蓝图内置非数据驱动 |
| F-181 三级载具/舱位/撤港/沉没/失踪不推定死亡 | ✅ 主体 | 无航线/维护/速度推进 |
| 07 M07-01/02/03/04/05/07 | ✅ | t09/t03/t06-08/t11/t12/t27/t04 |
| 07 M07-06 存读档 400 tick 一致 | ❌ open | 段 9/11 未编码（报告 §8.14 披露） |
| 07 M07-08 数据校验（recipes/blueprints/stockpiles/work_orders） | ⚠ 部分 | 仅 recipes from wb_data + 内置蓝图校验 |
| 07 L05 工人死亡、L11 部件、H-21 B 档旗网、H-22 floor/ceiling 补货 | ❌ open | 报告 §8/§9 披露或列后续 |
| 07 §16 性能门槛 | ⚠ 未达 | 20×20 2.6× 超 150 µs；周期子预算超 ~20× |

---

## 8. 问题清单

### P0（阻塞）— 0 条

### P1（合并后接线前应修 / 需主进程裁决）
- **P1-1 阻塞的 Craft/Build 工单永不超时，永久占住工人**（`sim.rs:2266-2272, 2281-2318, 2497-2499`；实测 3000 tick 复现）。建议：`CraftEvent::Blocked`/`StageOutcome::Blocked` 时按 `SourceEmpty/TargetFull` 中断重试（复用 `attempts`/冷却），或为 `Working` 增加 `wait_ticks` 超时；`min_workers` 阶段一张 Build 工单取消/失败时补发或取消同阶段其余 Build 工单。
- **P1-2 携货抢占 + 他工人续接导致货物滞留/重取**（`sim.rs:1775-1818, 1838-1892, 1896-1948, 2164-2203`；`jobs.rs:581-587`；实测复现）。建议三选一：抢占时按非抢占口径落地携货；续接仅允许原工人（记录 `carried_owner`）或续接时先把旧工人处货物落地并派 retrieve；同时修 `try_preempt` 失败回滚。
- **P1-3 `OpsWindow.digest` 无上限增长 + `events`/`jobs` 无回收**（`items.rs:464-490`；`sim.rs:484`、`jobs.rs:650-667`）。长跑（V0-18 soak/小时级）内存线性增长；建议 `digest` 仅保留最近 K 条或只留计数/环形缓冲，`events` 提供 `drain`/上限，终态工单按保留窗口清理或归档。
- **P1-4 平行体系未统一（架构裁决）**：`custody` 的 `JobSystem/ReserveTable/ItemRegistry/RecipeRegistry/Worker` 与 `ai::claim::JobBoard`、`econ`（16 商品/14 配方/Worker）、`life::Roster` 并行；`JOB_CLAIM(0x0034)` 在 `ai::planning_phase_step` 与 `custody::step_custody` 双重派发风险；未注册 `session::systems`。需裁决：custody 为 07 权威、ai::claim 映射/退役、econ 改读 custody（或明确边界），并在 `CustodySystem` 适配器中只运行一次 `JOB_CLAIM`。
- **P1-5 周期扫描尖峰与匹配超目标**：1000 规模 p99 0.5–1.3 ms 来自 16 tick 全表扫描（`job_cycle/settlement_cycle/match_and_claim/held`），超 07 §12 子预算 ~20×；20×20×20 396.7 µs 为 §16 目标 2.6×。建议 `(loc,kind)`/空闲工人/待匹配工单索引、周期按聚落/分片拆分、匹配降级钩子或位运算优化；合并前至少在报告口径上把「p99 尖峰=周期扫描」写实（报告已接近）。

### P2（后续/清理）
- **P2-1** `PickUp` 先 `release_by_job` 后 transfer，失败丢预留（`sim.rs:626-629, 2102`）。
- **P2-2** `Job.delivered` 在 PickUp 累加而非 HandOver（`sim.rs:2126`），实测 `delivered=10` 但交付 5。
- **P2-3** `Destination` 预留随 `complete_job` 释放，`obsolete_destination` 从未调用（`reserve.rs:404`），与 07 §3.6 持久语义不符；`Slot/Pile` 容量语义未实现。
- **P2-4** 容量按 `(loc,kind)` 分别计容：`Container` 总容量被按物类放大（麻袋 40 可装 40×N 类）；`Ground/Cell` 255 同理；`free` 未扣 `reserved/earmarked`（`items.rs:662-687`，07 §2.1）。
- **P2-5** `state_hash` 漏 `craft_progress`、`piles/next_pile`、`stockpiles`、`year_held/year_stats/audit_errors`、`events/jobs.events`、`config`、船 cargo 明细（`sim.rs:3019-3105`），与报告「覆盖全部权威状态」不符；读档/回放测试前应补齐或收敛声明。
- **P2-6** `ops` 窗口外同 `op` 重放会再次执行（`items.rs:433-441, 840-844`）；`digest` 文档「最近 K 条」与实现不符。
- **P2-7** 溢出边界：`cancel_build` 占格堆满时残留留在已删 `Site`（`sim.rs:1101-1123, 1155`）→ 悬空物品/不变量失败；`drop_carried` 堆+格均满时货留 `Person` 但 job 清 `carried`（`sim.rs:1888-1889, 1896-1947`）；`advance_acceptance` 失败重置 `carried=0` 未落地（`sim.rs:2429-2430`，当前路径不可达但危险）。
- **P2-8** `from_content` 静默丢弃 `RecipeDef.tool/quality_from_skill/conditions/good_equiv/tags` 与 `GoodDef.tier/base_value/tags`；内置商品覆盖内容定义；`RecipeSpec.skill` 未参与 `craft_tick`（`works.rs:866-931`、`sim.rs:2299`）。
- **P2-9** `match_and_claim` 预算在空组前扣、认领失败 `attempts+=1`（`sim.rs:1672, 1758-1760`）。
- **P2-10** 07 §16/需求缺口未全部在报告 §8 列出：L05 工人死亡、H-22 floor/ceiling 补货、`WorkOrderDef`、`blueprints.ron/stockpiles.ron` schema、`validate_07` 全量；`CustodyConfig::default().world_size=512` 与 D24/R0 1024² 默认不一致。
- **P2-11** 报告口径：`wb_sim 365 passed（33+332）` vs 实际 `--lib` 369（33+1 ignored+335）；`Item::is_container` 对所有 Entity 返回 true（真正判定在 `location_exists`）；`check_invariants` 用 `ItemInvalidLoc` 报 `amount==0`；`interrupt/cancel/fail` 直写 phase 绕过 `illegal_transitions` 诊断（报告 §8.3 已披露）。
- **P2-12** 测试弱点：t13 仅顺序 transfer；t26 仅同进程双实例；缺 P1-1/P1-2/溢出/容器多类/`ops.digest` 用例；测试为 crate 内单元测试而非 07 §16 的 `tests/*.rs` 外部 API 测试。
- **P2-13** pub 面偏宽：`ReserveTable.by_target/by_owner_job`、`JobSystem.jobs/events`、`CustodyStore.items/ops/stats/piles`、`CustodySim` 全字段 pub；模块根 re-export ~100 符号；`types.rs` 复用 `life::VesselId`（与船独立 id 域耦合）。
- **P2-14** 其他边界：`demolish_building` 先删建筑再查蓝图（错误路径丢建筑）、残料 `produce` 忽略堆容量、`craft_progress` 拆除不清理；`economy_cycle` 按聚落各扫一遍全局物品（重复扫描）且预留部分要等解预留才腐坏；`location_exists(Cell)` 忽略 layer；`port_removed` 需港口仍在 `buildings`；`BlueprintRegistry/ItemRegistry::builtin` 忽略 `register` 错误；`BlueprintDef.validate` 不校验 `deps/upgrade_to` 引用。

---

## 9. 合并建议与后续任务

1. **合并结论**：**可合入 main 作为独立模块（V1 属性，接线可延后）**。合并方式：在现行 main 上 rebase/merge 解 `crates/wb_sim/src/lib.rs` 单文件冲突（保留 main 模块列表 + 追加 `pub mod custody;` 与 4 个根 re-export），重跑 fmt/clippy/`cargo test --workspace --locked`。合入本身不改变 main 既有行为（无调用方）。
2. **接线前必须修（建议随合并或紧邻 follow-up）**：P1-1（Working 卡死）、P1-2（携货抢占/续接与 `try_preempt` 回滚）、P2-1/P2-2/P2-3（预留/交付语义）；补对应回归测试（含外部集成测试）。
3. **架构裁决任务（主进程）**：P1-4 统一口径——custody 为 07 劳动/保管/工单权威；`ai::claim::JobBoard` 改为映射或退役（清 `TODO(merge)`）；`econ` 库存/配方/Worker 与 custody 的边界（避免 `JOB_CLAIM` 双派发）；确定 `CustodySystem` 适配器接入 `SimSession` 的 4/6/7 阶段方式与存档段 9/11 编码。
4. **性能任务**：P1-5 索引化 `(loc,kind)`/工人/工单、周期按聚落/分片、匹配 20×20 优化或降级；重跑 1024²/2048² 与 1000 规模基准（含 max 尖峰归因）。
5. **功能后续**：`wb_path` 寻路/`Wake::Path`、B0/B1、Repair/部件、WorkOrderDef、`buildings.ron/stockpiles.ron` schema、`CRAFT` SystemId（R0 v0.4）、`recycled` 栏或拆除记账口径、航线/船队、econ 对接、UI 面板视图接线。

---

## 10. 证据
- 分支：`feat/i3-m5-custody-jobs-build @ 256dbb5`（worktree `E:/新worldbox项目调查/game-worktrees/i3-m5-custody-jobs-build`，审校后 `git status --short` 空）；main `4f5525d`；`merge-base=6164961`。
- 实跑：`cargo fmt --all -- --check`（exit 0）；`cargo clippy -p wb_sim --all-targets --locked -- -D warnings`（exit 0，3m24s）；`cargo test -p wb_sim --lib custody --locked`（33 passed / 1 ignored / 0 failed）；release `custody_bench`（20×20×20 396.7 µs、transfer 292.9 ns、100/100 avg 13.0 µs p99 36.9 µs、1000/1000 avg 208.5 µs p99 891.9 µs max 17,352 µs、demo 0.7 µs）；`custody_demo -- 600`（13 Done/3 buildings/木 186+4/石 114/invariants Ok）。
- 复现测试：临时 detached worktree `game-worktrees/review-i3-m5-custody-tmp` 的 `crates/wb_sim/tests/review_custody_repro.rs`（2 passed，输出见 §3；worktree 已 `git worktree remove --force` 清理）。
- 对照：草案 `07-劳动建造与物流.md`（§1.3/§1.8/§2.1/§3.1/§3.3/§3.6/§4.5/§5/§6.2/§7/§9/§12/§16）、`GAME_DEV_REQUIREMENTS.md` F-46/61/62/181/182/T-next-05、`docs/I3_M5_CUSTODY_JOBS_BUILD_REPORT.md`；main `crates/wb_sim/src/ai/{claim,step,mod}.rs`、`econ/{goods,recipe,mod}.rs`、`session/systems.rs`、`lib.rs`、`freq.rs`。
- 缓存：`CARGO_TARGET_DIR=E:\rust\target-review-custody` 保留；未改分支源码、未合并、未做分支 git 写操作。

---

## 11. 修复复验（2026-12-18，任务 `i3-m5-custody-fix`）

> 修复分支：`feat/i3-m5-custody-jobs-build`（已合并 `main` `ed70654`；worktree `game-worktrees/i3-m5-custody-jobs-build`）；`CARGO_TARGET_DIR=E:\rust\target-custody`；报告 `game/docs/I3_M5_CUSTODY_JOBS_BUILD_REPORT.md` v1.1 §11。

- **结论**：P1×5 全部处理（4 修复 + P1-4 按主进程裁决落文档/注释、V0 不接线）；P2×14 修 11 项（9 完整 + 2 部分：P2-8/P2-10/P2-14 中的部分项），延后 P2-3、P2-13。两实测复现缺陷均修复并有回归测试；**建议可合入 main（V1 独立模块）**。
- **两 bug 复测**：
  - P1-1：`t34`（缺料 Craft，`work_block_timeout=20`：60 tick 内 `attempts≥1` 已中断重排；3 次失败后工人 `busy_job=None`，补料后新单 Done）、`t35`（Frame 取消一张 Build 单自动补发并完工）、`t36`（单人 `min_workers=2`：阻塞超时中断/失败不永久占工，补第二工人后完工）。原 3000 tick 卡死场景不再出现。
  - P1-2：`t37`（5 石携货抢占：旧单回 `Open`、`carried=0`、`attempts=1`；旧工人手上 0；货物落地 5 石 + 自动 `Retrieve`；旧单重试后 Done、`delivered=5`、目标格恰 5 石、守恒 200、不变量 Ok）；`t38`（抢占前置失败旧单原样保留）。
- **P1-3**：`OpsWindow.digest` 有界 `OPS_DIGEST_K=64`（`t41`）；事件上限 `EVENT_LOG_CAP=4096` + `drain_events`/`drain_job_events`、终态工单 `terminal_job_retention`（默认 2400 tick）回收（`t42`）。
- **P1-4 裁决落地**：`lib.rs`/`custody/mod.rs`/报告 §11.1 写明：custody 的 `ReserveTable`/`Job`/认领/预约是唯一权威层；`ai` 仅保留效用打分/决策并委托给 custody；`econ` 库存以 custody 为权威或提供转换；V0 不强接线，后续 `i3-m5-custody-wire`。
- **P1-5 性能**：`refresh_jobs` 单次遍历 `by_owner_job`、`JOB_CLAIM` 相位门跳过分组、`economy_cycle` 每 tick 至多一次、匈牙利 ≤20×20 栈上 `i32` 快路径。release bench（修复前审校 run4 → 修复后 3 次独立运行 `results/custody_fix_run1..3.txt`）：20×20×20 396.7→193.7–201.5 µs（仍为 150 µs 目标的 ~1.3×）；transfer 292.9→137.6–140.5 ns/op；100/100 avg 13.0→6.4–6.5 µs、p99 36.9→19.7–20.2 µs、max 182.9→20.9–21.7 µs；1000/1000 avg 208.5→91.1–96.7 µs、p99 891.9→236.8–268.0 µs、max 17,352→257.9–324.3 µs；demo 0.7→0.3–0.4 µs（并行构建高负载时测得一次 avg 172.5/p99 402.2/max 457.0 µs，仍远低于旧 max）。`custody_demo -- 600` 输出与审校一致（13 Done、3 buildings、木 186+4/石 114/粮 300、reservations 0、invariants Ok）。
- **P2 处理**：P2-1（PickUp 仅释放自身源批次预留，失败/中断恢复；`t39`）、P2-2（delivered 在 HandOver 累加；`t37/t39`）、P2-4（Container/Ground/Cell 总容量 + free 扣 reserved；`t40`）、P2-5（state_hash 补齐 config/堆/堆区/制作进度/年度审计/船明细/工单扩展/统计/事件尾；`t44`）、P2-6（窗口外 op 重放拒绝执行；`t41`）、P2-7（drop_carried 邻格溢出、cancel_build 溢出/先移工地、acceptance 先落地；`t43`）、P2-8 部分（`RecipeSpec.skill` 参与 Craft 效率；tool/quality/conditions/tags 仍未映射）、P2-9（预算在非空组后才扣、认领失败不增 attempts）、P2-10 部分（报告更新；`world_size=512` 默认保留）、P2-11（`ItemZeroAmount`/`OwnerIndexMismatch`/测试计数更正）、P2-12（新增 12 测试 `t34–t45`，含真实两单争抢 `t45`；外部 `tests/*.rs` 集成面留待接线）、P2-14 部分（demolish 先校验蓝图/清 `craft_progress`；`t44`）。延后：P2-3（Destination 仍随 `complete_job` 释放）、P2-13（pub 面收敛）。
- **合并 main**：`git merge main`（`ed70654`）仅 `crates/wb_sim/src/lib.rs` 3 处冲突（文档条目/`pub mod`/`pub use`），按并集解决；`Cargo.lock` 随 main 更新、未新增 custody 依赖；main 的 `ai` DSL 统一（`wb_sim::ai`）/T1 seg/v0-06 fauna/T4 与 custody 无接口依赖，无需适配代码。
- **门禁实跑**：`cargo fmt --all -- --check` 通过；`cargo clippy -p wb_sim --all-targets --locked -- -D warnings` 0 warning；`cargo clippy --workspace --all-targets -- -D warnings` 通过（exit 0，0 warning）；`cargo test --workspace --locked` 全绿（75 个 test binary；wb_sim 456 passed / 0 failed / 6 ignored，custody 45 passed / 0 failed / 1 ignored）。
- **报告更新**：`game/docs/I3_M5_CUSTODY_JOBS_BUILD_REPORT.md` v1.1 新增 §11 并更新 §8.2/8.8/8.9/8.13。
