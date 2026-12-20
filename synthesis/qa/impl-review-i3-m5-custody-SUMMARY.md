# I3 M5 `wb_sim::custody` 独立审校摘要（任务 `review-i3-m5-custody`）

**结论：有条件通过（Conditional Pass），总评 7.6/10｜P0×0 / P1×5 / P2×14｜可合入 main 作为独立模块（V1 属性，接线可延后），需 rebase 解 `crates/wb_sim/src/lib.rs` 单文件冲突；接线到 `SimSession`/玩法前应先修 P1-1/P1-2 并裁决 P1-4。** 详版 `synthesis/qa/impl-review-i3-m5-custody.md`。

**对象**：`feat/i3-m5-custody-jobs-build @ 256dbb5`（worktree `game-worktrees/i3-m5-custody-jobs-build`，父 `6164961`；未合）；审校时 `main=4f5525d`。新增 `wb_sim::custody` 9,895 行（types/items/reserve/jobs/works/vessel/stockpile/sim/tests/bench）+ 2 examples + 3 results + 报告；仅 `wb_sim/src/lib.rs` +8；零新依赖、`Cargo.lock` 未变。

**实跑复核（`CARGO_TARGET_DIR=E:\rust\target-review-custody`）**
- `fmt --check` exit 0；`clippy -p wb_sim --all-targets --locked -- -D warnings` exit 0（3m24s）；`test -p wb_sim --lib custody --locked` **33 passed / 1 ignored / 0 failed**（0.85 s）。
- release `custody_bench` 自跑：20×20×20 **396.7 µs**（19.8/组）；transfer **292.9 ns/op**；100/100 avg 13.0 µs p99 36.9 µs max 182.9 µs；1000/1000 avg **208.5 µs** p50 112.9 p95 270.2 p99 **891.9 µs** max **17,352 µs**；demo 0.7 µs。量级与报告一致；max 尖峰比报告 3 次（1.9–7.1 ms）更大；p95–p99 尖峰经定量归因主要为 16 tick 周期全表扫描（非纯 OS 抖动）。
- `custody_demo -- 600`：**逐项复现报告**（13 jobs 全 Done、buildings=3、Site1 木 186+4 / 石 114 / 粮 300、sites 0、reservations 0、audit_errors 0、invariants Ok）。
- 报告口径小差：`--lib --list` 共 369 项（33 custody + 1 ignored + 335 其他），报告写「365 passed（33+332）」。
- 合并面：`git merge-tree --write-tree 4f5525d 256dbb5` **仅 `crates/wb_sim/src/lib.rs` 冲突**；对 main 的 `Cell::rowmajor_key`/`StateHasher`/`PersonId::raw/NONE`/`stream`/`TargetRef`/`LodTier`/`VesselId`/`BudgetGuard`/`freq::due`/`wb_data::ContentDefs` API 逐项兼容，无需改 Cargo。

**实测复现的缺陷（临时 detached worktree，已清理）**
1. **P1-1 阻塞的 Craft/Build 工单永不超时**：`advance_working` 忽略 `CraftEvent::Blocked`/`StageOutcome::Blocked`，`job_cycle` 只对 `Open` 超时 → 缺料 Craft 工单 3000 tick 仍 `Working/work_done=0/attempts=0`，工人 `busy_job` 永久占用；`min_workers=2` 阶段一张 Build 单被取消后余单永久卡住且 `builds_posted=true` 不补发。
2. **P1-2 携货抢占 + 他工人续接**：抢占保留 `carried`（货在旧工人 `Person`），`is_claimable` 允许任意工人续接，新工人 HandOver 得 `Empty` → 中断清 `carried=0` → 旧工人手上货无人引用；工单重试从仓库另取一份。复现实测：`stone on_a=5 on_b=5 store=190 sum=200`（守恒 200、不变量 Ok，但不变量不查 Person 滞留货；旧工人单货种被卡死）；`try_preempt` 失败亦不回滚旧单。
3. **P1-3** `OpsWindow.digest` 只插不裁（长跑内存线性增长），`events`/终态工单无回收。
4. **P1-4 平行体系**：`custody` 自建 `JobSystem/ReserveTable/ItemRegistry/RecipeRegistry/Worker`，与 main `ai::claim::JobBoard`（注释明确等 07 Reservation 接入）、`econ`（16 商品/14 配方/Worker）、`life::Roster` 并行；`JOB_CLAIM(0x0034)` 在 `ai::planning_phase_step` 与 `custody::step_custody` 双重派发风险；未注册 `session::systems`、未写存档段 9/11。
5. **P1-5 性能**：1000 规模周期 tick ~1 ms，超 07 §12 子预算（`SETTLEMENT ≤0.05 ms/聚落`、`JOB_CYCLE ≤0.02 ms`）约 20×；20×20×20 396.7 µs 为 07 §16 目标 150 µs 的 2.6×；`held/free_capacity` 全表 O(lots) 扫描。

**正确性亮点**：`transfer` 七步/幂等/阻塞+Wake/部分移动不携预留/守恒与期间增量年度对账；六 target 预留 + `(owner,job)` 对称释放 + TTL/续期 + 不变量；11 态迁移表逐行对齐 07 §3.1；先匹配后移除 ≤20×20 匈牙利与暴力最优 100 组对拍；四阶段建造三条件/协作/取消落地/依赖/残料；两级效率 `craft_tick` + 可复现副产物；三船型/撤港/沉没四分类（失踪不推定死亡符合 F-181）；无 HashMap/浮点/墙钟，RNG 走 `wb_core::stream`；33 项测试全部实跑通过、多数断言有真实金值（t14/t16/t17/t19/t23/t24/t27/t28/t30/t31）。

**P2 要点（14 条，详见报告 §8）**：`PickUp` 先释放预留再 transfer（失败丢预留）；`delivered` 在 PickUp 累加而非 HandOver；`Destination` 完成即释放且 `obsolete_destination` 未用；容量按 `(loc,kind)` 分算使容器/地面堆总容量按物类放大且 `free` 未扣 `reserved/earmarked`；`state_hash` 漏 `craft_progress`/堆/stockpiles/统计快照/事件/config/船货明细；窗口外 `op` 重放会再执行；`cancel_build` 占格堆满致悬空物品、`drop_carried` 堆+格满滞留、acceptance 重置 `carried`；`from_content` 忽略 `tool/quality_from_skill/conditions/good_equiv/tags` 且 `skill` 未用；匹配失败 `attempts+=1`、空组前扣预算；07 §16 缺 L05/L11/H-21/H-22/M07-06/M07-08 全量/WorkOrderDef；报告口径与 `world_size=512` 默认；测试弱点（t13 仅顺序 transfer、t26 同进程、缺 P1 用例、单元测试非 `tests/*.rs` 外部 API）；pub 面偏宽；拆除/腐败/`location_exists` 忽略 layer 等边界。

**建议（请主进程裁决/转交）**：① 可合入 main（rebase 解 `lib.rs` 单冲突，追加 `pub mod custody;` + 4 re-export，重跑 fmt/clippy/workspace test）；② 接线前修 P1-1/P1-2（+P2-1/2/3）并补回归/外部集成测试；③ 主进程裁决 P1-4：custody 为 07 权威、`ai::claim::JobBoard` 映射或退役、`econ` 库存/配方/Worker 边界、`JOB_CLAIM` 只派发一次、`CustodySystem` 接入 `SimSession` 与段 9/11；④ 性能任务（索引/分片/匹配优化，1024²/2048² 复测）；⑤ 功能后续：`wb_path`、B0/B1、Repair/部件、WorkOrderDef、`buildings.ron/stockpiles.ron`、`CRAFT` SystemId、航线、UI 视图接线。

**证据**：`synthesis/qa/impl-review-i3-m5-custody.md` §0–§10；分支 `256dbb5`、main `4f5525d`、base `6164961`；`E:\rust\target-review-custody` 保留；临时 detached worktree 已清理；未改分支/worktree 跟踪文件、未合并、未做分支 git 写、未访问 `repos/`。

---

**修复复验（2026-12-18，`i3-m5-custody-fix`）**：分支 `feat/i3-m5-custody-jobs-build` 已合并 `main` `ed70654`（仅 `wb_sim/src/lib.rs` 3 处冲突按并集解决）；**P1×5 全部处理**（P1-1 阻塞 Craft/Build 超时重排 + Build 协作补发、P1-2 携货抢占按非抢占口径落地回 Open + `try_preempt` 前置校验/回滚、P1-3 digest≤64/事件上限 4096/终态工单回收、P1-4 主进程裁决写入 `lib.rs`/`custody/mod.rs`/报告且 V0 不接线、P1-5 `refresh_jobs` 单次遍历/相位门/economy 去重/匈牙利快路径）；**P2×14 修 11 项（9 完整 + 部分项），延后 P2-3/P2-13**。新增 `t34–t45` 12 项回归：custody **45 passed / 1 ignored**；两 bug 复测通过（`t34/t36` 不再永久占工；`t37` 携货抢占后旧单回 Open、货物落地回收、恰交付 5 石一次、守恒 200、不变量 Ok）。release bench（3 次）：20×20×20 396.7→**193.7–201.5 µs**（仍 ~1.3× 目标）；1000 规模 avg 208.5→**91.1–96.7 µs**、p99 891.9→**236.8–268.0 µs**、max 17,352→**257.9–324.3 µs**；transfer 292.9→137.6–140.5 ns/op；demo 0.7→0.3–0.4 µs。门禁：fmt 通过、wb_sim clippy 0、workspace test 全绿（wb_sim 456 passed / 0 failed / 6 ignored）；workspace clippy 通过（exit 0，0 warning）。**建议：可合入 main（V1 独立模块）**，接线另起 `i3-m5-custody-wire`。详版 `impl-review-i3-m5-custody.md` §11。
