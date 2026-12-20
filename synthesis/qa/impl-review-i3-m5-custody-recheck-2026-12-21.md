# I3 M5 `wb_sim::custody` 修复复验报告（复审 `review-old-1`，2026-12-21）

> 复验对象：`feat/i3-m5-custody-jobs-build @ 35cec72`（`feat/i3-m5-custody-jobs-build`，tip = 修复提交 `35cec72`「fix(custody): P1×5 … + P2 + merge main + adjudication notes」，父 `de6cc41` = 合并 main `ed70654`）。旧审校对象 `256dbb5`（`synthesis/qa/impl-review-i3-m5-custody.md`，有条件通过 7.6/10，P0×0 / P1×5 / P2×14）+ 修复记录 §11（`i3-m5-custody-fix`，2026-12-18）。
> 净改动（`git diff ed70654 35cec72`，即 merge-base..tip）：21 文件 +12,270/−1；修复提交相对 `256dbb5` 的增量：10 文件 +1,931/−137（`custody/{items,jobs,mod,reserve,sim,tests}.rs`、`results/custody_fix_run1..3.txt`、`docs/I3_M5_CUSTODY_JOBS_BUILD_REPORT.md` §11 v1.1）。
> 复审时 `main`：`785dd4d` → 期间推进至 `cd4809f`/`e8ee520`/`01bda43`/`3932014`/`81a9918`/`c36aebb`/`fe52f15`/`1eb7c13`/`db43093`（A 的 `merge-base main A = ed70654`；A 相对 main 为 ahead 3 / behind 21–22，未合入）。
> 方法：只读分支对象 + 临时 detached worktree（`git worktree add --detach ../game-worktrees/review-old-1 @35cec72` 先跑分支自身测试；再 `main + feat/i3-m5-custody-jobs-build` 无提交合并树跑全量 `wb_sim` 测试、fmt、clippy、release `custody_bench`/`custody_demo`；另在 `main@3932014 + A` 临时 worktree 写 8 个外部集成探针复现测试）。`CARGO_TARGET_DIR=E:\rust\target-review-old1`（用完已删）。未改分支源码、未提交、未合并、未 push。

---

## 0. 复验结论

**结论：修后可合（Conditional Pass）｜总评 8.1/10（旧 7.6）｜P0×0 / P1×1（新，P1-1 修法残留）/ P2×6（新/重开）｜无合并冲突。**

- 旧审校 **P0×0**、**P1×5**：P1-2 / P1-3 / P1-4 / P1-5 已闭合；**P1-1 原两个复现场景已闭合，但修法本身引入 1 条新 P1（本报告 P1-6）**——阶段运料单（Haul）被取消/失败/等待超时后，新加的 `ensure_stage_build_jobs` 只补发**无 `pre_reqs` 的 Build 单**、不补发运料单、也不中止工地 → 工地**永久停在 stage 0**，工人以 **~98% 占空比**陷入「认领无料 Build 单 → 阻塞 120 tick → 中断 → 3 次失败 → 再补发」的无限循环（自然路径即可触发：高优先级采集单占住工人致运料单 `job_wait_timeout` 超时；或手容量为 0；或外部取消）。
- 旧审校 **P2×14**：9 项完整修复（P2-1/2/4/6/7/9/11/12 + P2-5 大部分）、3 项部分（P2-8/10/14，均已登记）、2 项按计划延后（P2-3/13，已登记）；其中 **P2-5 部分回退**（`custody.stats.{imported,eaten,exported,wear}` 与 `next_person` 实测未进 `state_hash`，与「覆盖全部权威状态」声明不符）；另 §11.3 标题计数口径有误（写「9 完整 + 2 部分；3 项延后」，实为 9 + 3 + 2）。
- **合并面**：`git merge-tree --write-tree main feat/i3-m5-custody-jobs-build` 在 main `785dd4d` / `cd4809f` / `3932014` / `1eb7c13` / `db43093` 均 **exit 0、零冲突文件**（`crates/wb_sim/src/lib.rs` 已自动合并）。在 `main@3932014 + A` 合并树上 `cargo test -p wb_sim --locked` 全绿（lib **501 passed / 0 failed / 6 ignored** + 14 个集成/示例二进制全 ok）；`cargo fmt --all -- --check` exit 0；`cargo clippy -p wb_sim --all-targets --locked -- -D warnings` exit 0。`main` 从 `3932014` 到 `db43093` 仅动 `wb_headless`/`tools/art`/`scripts`/docs/notes，未触 `wb_sim`/`wb_data`/`wb_core`/`wb_api`，故不改变合并结论。
- **合并前必改（1 条）**：修 **P1-6**（见 §6）。修法建议：`ensure_stage_build_jobs` 仅在该阶段全部运料单 `Done`（或至少 `hauls_posted && 所有 stage_hauls 均非终态失败且全部 Done`）时才补发 Build 单，且补发的 Build 单必须带 `pre_reqs = stage_hauls`；`finish_job_cancelled` 中若取消/失败的是 `JobKind::Haul && build == Some(site)`，把该 site 的 `hauls_posted/builds_posted` 复位为 `false` 并取消同阶段 Build 单（现有 `cancel_job` 已级联），让 `SETTLEMENT` 的 `!s.hauls_posted` 分支重走 `post_stage_jobs`；补 1 条回归测试（取消一张 phase Haul 单后工地可完工）。修完后可合入 main 作为 V1 独立模块（不接线）。

---

## 1. 被审对象与修复提交

| 项 | 值 |
|---|---|
| 旧审校被审 tip | `256dbb5`（2026-12-17 23:05，main 当时 `4f5525d`） |
| 新 tip（本次复验） | **`35cec72`**（2026-12-18 05:35，parents `de6cc41`） |
| 中间提交 | `de6cc41` Merge branch 'main' into feat/i3-m5-custody-jobs-build（合 `ed70654`）；其后 1 个修复提交 `35cec72` |
| merge-base(main, A) | `ed70654`（2026-12-18 04:05） |
| 分支 vs main | ahead 3 / behind 21–22；**未合入 main**（`git merge-base --is-ancestor 35cec72 main` = NO；主 worktree `game` 尚有他人未提交改动，未动） |
| 净改动 | 21 文件 +12,270/−1：`crates/wb_sim/src/custody/{mod,types,items,reserve,jobs,works,vessel,stockpile,sim,tests,bench}.rs`、`examples/custody_{demo,bench}.rs`、`results/custody_{run,fix_run}{1..3}.txt`、`docs/I3_M5_CUSTODY_JOBS_BUILD_REPORT.md`（v1.1 含 §11）、`crates/wb_sim/src/lib.rs`（+13） |
| 零新依赖 | `Cargo.toml`/`Cargo.lock` 不在 diff 内 |

---

## 2. 与 main 的合并面

| main tip | `git merge-tree --write-tree --name-only main A` | 冲突文件 |
|---|---|---|
| `785dd4d`（复审开始） | exit 0，tree `03cda8e…` | 无 |
| `cd4809f` | exit 0，tree `3f3ed51…` | 无 |
| `3932014` | exit 0 | 无 |
| `1eb7c13` | exit 0，tree `58597a5…` | 无 |
| `db43093`（复审收尾） | exit 0，tree `74eebe1…` | 无 |

- 旧审校所述 `crates/wb_sim/src/lib.rs` 单文件冲突已随 `de6cc41` 合 main 消解；现 `lib.rs` 为「main 模块列表 + `pub mod custody;`（L64）+ `pub use custody::{...}`（L117-119）+ 模块文档 L24-31 权威裁决」，`git merge-tree` 自动合并。
- 实测合并树（`main@3932014 + A`，无提交）：`crates/wb_sim/src/custody/**` 与 `examples/custody_*.rs` 与 `35cec72` 逐字节一致（`git diff 35cec72 -- crates/wb_sim/src/custody crates/wb_sim/examples/custody_*` 为空），`lib.rs` 仅多 main 的 `state_codec`/`powers` 行。
- 未接线：`session/` 中无 `custody` 引用，`ai::claim::JobBoard` 的 `TODO(merge)`（`crates/wb_sim/src/ai/claim.rs:24,31`）仍在——符合 §11.1 裁决「V0 期间不强接线，后续 `i3-m5-custody-wire`」。

---

## 3. 门禁与测试实跑

| 项 | 命令 / 环境 | 结果 |
|---|---|---|
| 分支自身 custody 测试 | `cargo test -p wb_sim --lib custody --locked` @ `35cec72` | **45 passed / 0 failed / 1 ignored**（0.22 s；33 原有 + t34–t45 新增 12） |
| 合并树 wb_sim 全量（`main@968c43b` 代 `cd4809f`） | `cargo test -p wb_sim --lib --locked` | **495 passed / 0 failed / 6 ignored** |
| 合并树 wb_sim 全量（`main@3932014 + A`） | `cargo test -p wb_sim --locked` | lib **501 passed / 0 failed / 6 ignored**；集成/其它二进制 8+38+24+25+6+26+16+2+1+9+12+2+47 passed / 0 failed（另 2 ignored） |
| fmt | `cargo fmt --all -- --check`（合并树） | exit 0 |
| clippy | `cargo clippy -p wb_sim --all-targets --locked -- -D warnings`（合并树） | exit 0，0 warning |
| release `custody_demo -- 600` | 合并树 release（`overflow-checks=true`） | **与报告逐项一致**：13 jobs 全 Done、buildings=3（2 storehouse + house_small）、Site1 木 186+4/石 114/粮 300、Site3 木 120/石 80/粮 200、sites 0、reservations 0、audit_errors 0、invariants `Ok(())` |
| release `custody_bench` | 合并树 release；审校机当时 CPU 负载 **96–100%**（另有 ~36 个 rustc/cargo/node 进程并发），5 次运行 | 见 §3.1 |

### 3.1 基准复测（高负载环境，仅作方向性证据）

| 项目 | 报告 run1–3（修复后，安静环境） | 旧审校 run4（修复前） | 本次最安静单次 | 本次其余 4 次（负载 96–100%） |
|---|---:|---:|---:|---:|
| 20×20 匈牙利 ×20 组 | 193.7–201.5 µs | 396.7 µs | **248.6 µs**（12.4/组） | 254–293 µs |
| transfer 200k ops | 137.6–140.5 ns/op | 292.9 ns/op | 249.2 ns/op | 319–589 ns/op |
| 100 工人/100 工单 | avg 6.4–6.5 µs，p99 19.7–20.2，max 20.9–21.7 | avg 13.0，p99 36.9，max 182.9 | avg 16.2，p99 137.4，max 231.9 | avg 11.4–19.5，p99 34.7–402.4 |
| 1000 工人/1000 工单 | avg 91.1–96.7，p99 236.8–268.0，max 257.9–324.3 | avg 208.5，p99 891.9，**max 17,352** | **avg 172.3，p50 150.3，p95 359.5，p99 636.3，max 861.7** | avg 405–623，p99 14.8–32.5 ms（时钟/调度噪声） |
| demo_world 600 tick | 0.3–0.4 µs | 0.7 µs | 0.7 µs | 0.6 µs |

- 方向性确认：相对修复前，20×20 匹配约 −30%，1000 规模在安静样本上 avg/p99 各约 −17%/−29%、**max 从 17 ms 级降到 <1 ms**（修复前 p95–p99 的 16 tick 周期尖峰在本次安静样本中不再出现于 p95 以下：p50 150 µs→p95 359 µs→p99 636 µs 平滑，无阶跃）；周期全表扫描尖峰消除成立。
- 限制：高负载下**不能**独立复现报告的具体数值（报告 91–97 µs vs 本次 172 µs）；20×20×20 仍为 07 §16 `<150 µs` 目标的 ~1.3–1.9×（报告已如实披露）。建议合入后在安静环境复跑一次 `custody_bench` 刷新 `results/`。

---

## 4. 旧审校 P0/P1 收敛表

| 旧 ID | 问题 | 复验状态 | 证据（`35cec72` 行号） |
|---|---|---|---|
| P0 | — | 0 条 | — |
| **P1-1** | 阻塞的 Craft/Build 工单永不超时占工人 | **部分闭合 → 新 P1-6**：原两复现场景已闭（缺料 Craft 超时重排/3 次失败释放工人；单工人 `min_workers=2` Build 阻塞超时不永久占工；Frame 取消一张 Build 单自动补发并完工）；**但补发函数 `ensure_stage_build_jobs` 无 `pre_reqs` 且不补运料单 → 运料单取消/失败/超时后工地永久停滞 + 工人空转循环（P1-6）** | `sim.rs:73`（`WORK_BLOCK_TIMEOUT_DEFAULT=120`）、`2627-2645`（`StageOutcome::Blocked` 累计 `stall_ticks` → `ensure_stage_build_jobs` → `interrupt_job`）、`2715-2731`（`CraftEvent::Blocked`）、`2732-2734`（`CraftEvent::Invalid → fail_job`）、`2925-2927`（`job_cycle` 兜底）、`2293-2365`（`ensure_stage_build_jobs`，新建 Job 无 `pre_reqs`：`2337-2365` 未 push `pre_reqs`）；测试 `t34/t35/t36`（`tests.rs:1891/1935/1995`）通过 |
| **P1-2** | 携货抢占 + 他工人续接导致货物滞留/重取；`try_preempt` 失败不回滚 | **闭合**（1 项 P2 备注） | `interrupt_job` 携货分支落入非抢占口径：`sim.rs:2038-2066`（`drop_carried` → 释放预留/工人 → `attempts+1` → `Open`，不再留无主 `Claimed`）；`drop_carried` 邻格溢出 `2082-2180`；`try_preempt` 先 `can_claim_precheck`（`1846-1880`）+ 快照回滚（`1961, 1980-1988`）；`check_invariants` 新增 `StrandedCargo`（`3514-3523`）；`t37`（5 石携货抢占后旧单 Done、`delivered=5`、目标格恰 5 石、守恒 200、工人手上 0、不变量 Ok）与 `t38`（前置失败旧单原样）通过。备注：携货抢占且 `claim_job(new)` 事后失败时 `snapshot.carried != 0` 不回滚（`1980`），旧单留在 `Open`+`attempts+1`、货物已落地（状态一致、不变量 Ok，仅极端回退路径，见 P2-19） |
| **P1-3** | `ops.digest` / `events` / 终态工单无界 | **闭合**（1 项 P2 备注） | `OPS_DIGEST_K=64`（`items.rs:24`）+ `compact` 裁剪（`499-504`）；`EVENT_LOG_CAP=4096`（`sim.rs:79`）+ `step` 裁剪（`3481-3486`）+ `JobSystem::trim_events`（`jobs.rs:720-726`）+ `drain_events/drain_job_events`（`3491-3499`）；`finished_at` 在 `finish_job_cancelled`（`2244`）与 `complete_job`（`2281`）写入；`prune_terminal_jobs`（`2959-2997`）在 `job_cycle` 起始调用并清悬空引用；`t41/t42` 通过。备注：`settlement_ids()` 跳过 `SettlementId::NONE`（`3373-3396`），故 NONE 聚落终态工单不会被 `prune_terminal_jobs` 回收（P2-17） |
| **P1-4** | 平行体系未统一（架构裁决） | **按裁决闭合（文档/注释；未接线）** | `lib.rs:24-31`、`custody/mod.rs:34-44`、报告 §11.1：custody 为唯一权威层；`ai` 仅保留效用打分；`econ` 以 custody 为权威或提供转换；V0 不接线，后续 `i3-m5-custody-wire`。已核对 `session/` 无 custody 引用、`ai/claim.rs` 仍留 `TODO(merge)`（留给 wire 任务） |
| **P1-5** | 周期扫描尖峰与匹配超目标 | **基本闭合**（代码到位；数值需安静环境复跑） | `ReserveTable::refresh_jobs` 单次遍历 `by_owner_job`（`reserve.rs:412-436`，`job_cycle` 调用于 `sim.rs:2940`）；`JOB_CLAIM` 相位门（`3407-3414`）；`economy_cycle` 每 tick 至多一次（`3454-3473`）；匈牙利 ≤20×20 栈上 `i32` 快路径（`jobs.rs:1002-1073`，通用路径保留，`t11` 暴力对拍仍过）；见 §3.1（周期尖峰消失；20×20 仍 ~1.3–1.9× 目标，报告已披露） |

### 4.1 旧 P2×14 处置核对（摘要）

| P2 | 处置 | 复验 |
|---|---|---|
| P2-1 PickUp 先释放预留失败丢预留 | 修 | `sim.rs:2434-2448` 只 `release_one` 本工单源批次预留、失败 `reserve` 恢复（`2485-2494`）、中断回 Open 后 `reserve_source_for_job`（`1882-1916`, `2075`）；`t39` 通过 |
| P2-2 delivered 在 PickUp 累加 | 修 | 改为 HandOver 累加（`2547`）；`t37/t39` 断言 `delivered==5` |
| P2-3 Destination 随 complete 释放 / obsolete 未用 | 延后（登记） | 报告 §11.3 已登记，代码未改 |
| P2-4 容量按物类分算 / free 未扣 reserved | 修 | `held_total`（`items.rs:659-667`）+ `free_capacity` 容器/地面/格总容量且扣 `reserved_at`（`692-725`）；`t40` 通过。备注：按物类求和再算总容量（见 P2-18） |
| P2-5 state_hash 漏字段 | **部分回退** | 补了 config/堆/堆区/`craft_progress`/年审计/船明细/工单扩展/统计/事件尾（`sim.rs:3636-3850`）；但**实测**改 `custody.stats.imported` 或 `next_person` 后 `state_hash` 不变（§6 P2-15） |
| P2-6 窗口外 op 重放会再执行 | 修 | `OpsWindow::is_stale`（`items.rs:467-469`）+ `transfer` 早期拒绝（`884-893`）；`t41` 通过 |
| P2-7 溢出边界（cancel_build 悬空 / drop_carried 滞留 / acceptance） | 修 | `cancel_build` 半径 6 邻格溢出、无法溢出则保持工地（`sim.rs:1143-1178`）；`drop_carried` 半径 4（`2118-2165`）；`advance_acceptance` 先落地（`2838-2846`）；`t43` 通过 |
| P2-8 from_content 丢字段 / skill 未用 | 部分（登记） | `RecipeSpec.skill` 参与第二级效率（`2673-2695`：技能达 `level*10` 1000‰ 否则 500‰）；tool/quality/conditions/good_equiv/tags 未映射（报告 §11.3 已记） |
| P2-9 空组前扣预算 / 认领失败 attempts+1 | 修 | `sim.rs:1765-1782` 先判空组再扣预算；`1834-1836` 认领失败只计 `match_failed`；`t27` 仍过 |
| P2-10 报告口径 / world_size=512 | 部分（登记） | 报告 §8/§11 更新；512 默认保留并登记 |
| P2-11 报告计数 / 不变量变体 | 修 | `ItemZeroAmount`/`OwnerIndexMismatch`/`StrandedCargo`；`t44` 通过 |
| P2-12 测试弱点 | 修 | 新增 t34–t45 12 条（含 t45 两单争抢）；外部 `wb_sim/tests/*.rs` 集成面仍留待接线（`crates/wb_sim/tests/` 无 custody 测试） |
| P2-13 pub 面收敛 | 延后（登记） | 未改 |
| P2-14 拆除/清理边界 | 部分（登记） | `demolish_building` 先查蓝图再移除、清 `craft_progress`（`1243-1253`）；残料堆容量/`validate` 引用/`port_removed` 未做（已登记）；`t44` 通过 |

> 计数更正：§11.3 标题写「9 完整 + 2 部分；3 项延后」，正文实为 9 完整（1/2/4/5/6/7/9/11/12）+ 3 部分（8/10/14）+ 2 延后（3/13）= 14。

---

## 5. 修复提交新增测试有效性（t34–t45）

12 项均实跑通过且断言非空转（`tests.rs:1891-2664`）：t34 缺料 Craft 60 tick 内 `attempts≥1`、600 tick 后 Cancelled 且工人 `busy_job=None`、补料后新单 Done；t35 取消 Frame 一张 Build 单后 `live_build==need` 且 1500 tick 内完工；t36 单工人超时重试后补第二工人完工；t37 携货抢占后旧单回 Open、`carried=0`、地面石 5、存在 Retrieve 单、最终 `delivered=5` 且目标格恰 5 石、守恒 200；t38 前置失败旧单原样；t39 手容量 0 时源预留保留、恢复后 `delivered=5`；t40 麻袋 40（30 斧 + 10 镐）、地面格 255 跨类合计、堆 `free=255-100-20=135`；t41 300 轮 `digest≤64`、旧 op 重放 `accepted=0/Invalid/outside_window=1`；t42 终态回收 + 事件裁剪 + drain；t43 占格全满时溢出邻格、旧位置无悬空物品；t44 三种不变量变体 + state_hash 对 `craft_progress/stockpiles/year_held/events` 敏感 + demolish 清理；t45 最后一根木两单仅一单获预留。

**未覆盖而本次复审发现**：无测试覆盖「阶段 Haul 单被取消/失败/等待超时」路径（t35 取消的是 Build 单且发生在运料完成后）。

---

## 6. 新发现问题

### P1（1 条，合并前必改）

- **P1-6 阶段运料单取消/失败/超时后工地永久停滞 + 工人空转循环（P1-1 修法残留）**
  - 缺陷链：`post_stage_jobs` 建 Build 单时 `pre_reqs = haul_ids`（`sim.rs:887`）、Haul 单 `children` 含 Build（`890`）、`hauls_posted = true`（`901`）；`finish_job_cancelled` 对被取消/失败的 Haul：先级联取消其 `children` 中的 Build 单（`2219-2223`），而 Build 单的 `finish_job_cancelled` 末尾调用 `ensure_stage_build_jobs`（`2269-2272`）**直接补发 `min_workers` 张无 `pre_reqs` 的 Build 单**（`2337-2365`，`pre_reqs` 留空）；`settlement_cycle` 只在 `!s.hauls_posted` 时重发阶段工单（`3003-3012`），而 `hauls_posted` 仍为 `true` → **运料单永不重发**。补发的 Build 单被立即认领 → 到工地 → `Working` → `advance_build_site` 因材料未送达 `Blocked` → `stall_ticks` 满 120 被 `interrupt_job(SourceEmpty)`（`2627-2645`）→ `attempts+1` 回 `Open` → 3 次后 `fail_job` → 再次补发 → 无限循环。工地停在 `stage_idx=0, progress=0` 永不完工；工人被反复占用。
  - 实测（`main@3932014 + A`，外部集成测试，见 §7）：
    - 取消 1 张 Haul 单后 2000 tick：`any_worker_busy=1954/2000`（97.7%），工地 `stage=(0,0)`、`done=false`、`build_failed=5`；8000 tick 后仍 `stage=(0,0)`，`posted=26, failed=20`，每 1000 tick 约 3 张 Build 单失败并补发（`jobs` 表因 `terminal_job_retention=2400` 回收稳定在 7–8 条，无内存泄漏）。
    - **自然路径**（非外部 cancel）：① 两名工人 `carry_cap=0` 致运料单 PickUp 失败 3 次 → 失败 → 同样进入循环，恢复手容量后再跑 4000 tick 仍 `done=false`（`posted=24, failed=22`）；② 6 张高优先级（200）采集单占住工人 + `job_wait_timeout=60`（合法配置）致运料单 `Open` 等待超时 3 次 → 失败 → 6000 tick 后 `done=false, active_haul=0, posted=26, failed=20`。默认 `job_wait_timeout=1200` 时繁忙聚落同样可达。
  - 修复建议（最小改动）：① `ensure_stage_build_jobs` 增加前置检查——仅当 `site.stage_hauls` 全部为 `Done` 才补发，且补发的 Build 单 `pre_reqs = site.stage_hauls.clone()`，并同步 `children`/`parent` 互链；② `finish_job_cancelled` 中若 `job.kind == JobKind::Haul` 且 `job.build == Some(site)`，将该 site 的 `hauls_posted=false`、`builds_posted=false`、`stage_hauls.clear()`、`stage_builds.clear()` 并返回（不要触发无前置补发），让 `SETTLEMENT` 下一周期 `post_stage_jobs` 整体重发（材料不足时按 `MaterialShort` 自然留在 `!hauls_posted` 等重试）；③ 补回归：`t46_stage_haul_cancelled_or_failed_recovers`（取消/失败一张 phase Haul 单后工地最终完工且守恒/不变量 Ok；再加一条 `job_wait_timeout` 超时路径）。

### P2（新/重开 6 条）

- **P2-15（重开，原 P2-5）`state_hash` 仍漏字段**：只写了 `custody.stats.{produced,processed,built,lost,spoiled}`（`sim.rs:3618-3640`），漏 `imported/eaten/exported/wear`（`MaterialStats` 9 表，`items.rs:247-266`）；漏 `next_person`；`reservations` 未写 `target`（`3577-3582`）；`Job` 未写 `last_preempt/work_need/steps/site/cell/settlement/pre_reqs/parent/children`；`events` 尾用 `format!("{ev:?}")` 调试串。实测：改 `custody.stats.add_imported(wood,1)` 或 `next_person=999` 后 `state_hash` 不变（`3884fb2c4c7e0f63` 前后相同）。与「覆盖全部权威状态」声明不符；读档/回放前补齐（`next_person` 影响 `spawn_worker` 的 ID 恢复）。
- **P2-16** §11.3 计数口径「9 完整 + 2 部分；3 项延后」与正文（9 + 3 + 2）不符；建议改为「9 完整 + 3 部分（P2-8/10/14）+ 2 延后（P2-3/13）」。
- **P2-17** `SettlementId::NONE` 的工单不进 `job_cycle`（`settlement_ids()` 跳过 NONE，`sim.rs:3373-3396`）→ 终态永不回收、`Open` 永不超时（`job_wait_timeout` 不生效）；接线时若允许 NONE 工单需处理（或入口拒绝 NONE）。
- **P2-18** `free_capacity` 对 `Container/Ground/Cell` 用 `held_total + reserved_at(loc, kind)`：同位置多物类都有 `reserved` 时 `reserved` 只加当前 `kind` 一份，若他类预留与实物同时存在，总量可能超过容量（不变量不查 `reserved<=free`）；且只用 `reserved_at` 而非全物类预留之和，属近似。另 `free_capacity` 每次 O(items)。
- **P2-19** `try_preempt` 携货路径若 `interrupt_job` 成功但 `claim_job(new)` 事后失败（`sim.rs:1975-1988`）：`snapshot.carried != 0` 不回滚，旧单留 `Open`+`attempts+1`、货物已落地、新单未认领——状态一致但调用方拿到 `false` 而世界已改变；建议 precheck 覆盖全部 `claim_job` 失败条件或统一回滚。
- **P2-20** `cancel_build` 溢出后对半径 12 内**所有**有未预留货的堆发 `Retrieve`（`sim.rs:1221-1236`），与溢出半径 6 不一致且可能把邻地无关堆纳入（`ensure_retrieve_for_pile` 自带去重，不会重复发单）；外围已有 `Retrieve/Haul` 单的格子会被 `already` 跳过，影响小。
- **P2-21** `custody_bench` 的 20×20×20 仍为 07 §16 目标 ~1.3–1.9×（报告已披露）；另 `bench` 中 1000 规模 5 次运行在高负载下 p99 14.8–32.5 ms，建议在寂静环境复跑并刷新 `results/custody_fix_run*.txt` 与报告 §11.4 数值（当前审校环境无法复核 91–97 µs 的具体值）。

---

## 7. 实测复现记录（临时 detached worktree `tmp/review-old-1-a2` = `main@3932014` + 无提交合并 A；审校后已删）

- 复现测试副本已存档于 `E:/新worldbox项目调查/tmp/recovery/review-old-1-repro/review_old1_repro{,2..8}.rs`（外部集成测试，仅用 `wb_sim::custody` 公开 API），日志 `E:/新worldbox项目调查/tmp/recovery/review-old-1-repro{,2..8}.log`。
- 关键输出：
  ```text
  # repro3（取消 1 张 Haul 单后 1500 tick）
  JJobId(1):Haul  ph=Cancelled att=0
  JJobId(2):Build ph=Cancelled att=1   (被级联取消)
  JJobId(3):Build ph=Open pre=[]       (ensure_stage_build_jobs 无前置补发)
  ... 1500 tick 后: site=Some((0, 0)) done=false; J3..J6 均 Cancelled att=3; J7 Build Open pre=[]
  invariants: Ok(())
  # repro8（2000 tick 占空比）
  2000 ticks after cancel: any_worker_busy=1954/2000 both_busy=0/2000 build_failed=5 done=false site=Some((0, 0))
  # repro6（自然路径：carry_cap=0）
  t=4000 posted=13 failed=11 cancelled=1 active_build=1 jobs=7 ; after restore+4000: done=false posted=24 failed=22
  # repro7（自然路径：高优先级占工 + job_wait_timeout=60）
  t=6000 posted=26 failed=20 cancelled=1 active_build=1 active_haul=0 jobs=7
  # repro2（state_hash 缺口）
  hash: base=3884fb2c4c7e0f63 after_imported=3884fb2c4c7e0f63 after_next_person=3884fb2c4c7e0f63
  # repro（t37/t38 等价路径正常；取消后长跑）repro2 repro_a2: 8000 tick 仍 site=(0,0) haul_jobs=0
  ```
- 旧 P1-1/P1-2 原复现场景在 `35cec72` 已被 `t34/t36/t37/t38` 覆盖并通过；本次未再复现旧两 bug。

---

## 8. 评分

| 维度 | 旧 | 新 | 简评 |
|---|---:|---:|---|
| 保管事务/守恒 | 8.5 | 8.5 | 未动，仍优 |
| 预留/工单状态机 | 7.5 | 8.0 | 携货抢占/回退/不变量补齐；P1-6 循环属建造派生路径 |
| 建造/制作 | 8.0 | 7.5 | 阻塞超时/协作补发/技能乘子到位，但补发缺前置与运料重发（P1-6） |
| 载具 | 7.5 | 7.5 | 未动 |
| 确定性 | 8.0 | 8.0 | `state_hash` 补齐大部分但仍有 P2-15 缺口 |
| 测试 | 7.5 | 8.5 | +12 条有效回归；仍缺 Haul 失败路径与外部集成测试 |
| 性能 | 7.0 | 7.5 | 周期尖峰消除、匹配/transfer 提升；20×20 仍 ~1.3–1.9× 目标，数值需安静复跑 |
| API/文档/分层 | 8.0 | 8.5 | 裁决入 `lib.rs`/`mod.rs`/报告；§11.3 计数小误 |
| 与 main 兼容 | 6.0 | 8.0 | 无冲突自动合并、合并树 wb_sim 全绿；仍未接线（按裁决） |
| **总评** | **7.6** | **8.1** | 修后可合（先修 P1-6） |

---

## 9. 合并前必改项与建议

1. **必改（1 条）**：P1-6（`ensure_stage_build_jobs` 前置/运料重发 + Haul 失败复位 `hauls_posted` + 回归测试），见 §6。
2. 建议同批：P2-15（`state_hash` 补 `imported/eaten/exported/wear`/`next_person`/reservation `target`）、P2-16（报告计数口径）。
3. 合并方式：`git merge feat/i3-m5-custody-jobs-build`（当前 main `db43093` 下自动合并、零冲突；无需解 `lib.rs`），合并后重跑 `cargo fmt --all -- --check`、`cargo clippy -p wb_sim --all-targets --locked -- -D warnings`、`cargo test -p wb_sim --locked`（本次已在 `main@3932014 + A` 实测全绿）、安静环境复跑 release `custody_bench`/`custody_demo`。
4. 接线另起 `i3-m5-custody-wire`（`session::systems` 注册、`JOB_CLAIM` 单一派发、`ai::claim` 映射/退役、`econ` 边界、存档段 9/11、外部 `wb_sim/tests/custody*.rs` 集成测试）。

---

## 10. 证据与清理

- 对象：`feat/i3-m5-custody-jobs-build @ 35cec72`（父 `de6cc41` → `ed70654`）；`main` 复审期间 `785dd4d`→`db43093`；`merge-base = ed70654`。
- 日志：`E:/新worldbox项目调查/tmp/recovery/review-old-1-{A-test,Amerged-test,A2-wbsim-test,A-clippy,A-bench,A-demo,B-*,repro*.log}`；复现测试存档 `tmp/recovery/review-old-1-repro/`；`tmp/recovery/REVIEW-old-1.md`。
- 清理：临时 worktree `game-worktrees/review-old-1`、`tmp/review-old-1-b`、`tmp/review-old-1-a2`、`tmp/review-old-1-b2` 已 `git worktree remove --force` + `prune`；`E:\rust\target-review-old1` 已删（`ls E:/rust | grep -c target-review-old1` = 0）；未改分支/main 跟踪文件、未 commit/push。
