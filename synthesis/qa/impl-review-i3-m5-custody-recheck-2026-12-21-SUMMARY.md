# I3 M5 `wb_sim::custody` 复审摘要（复审 `review-old-1`，2026-12-21）

**结论：修后可合（Conditional Pass）｜总评 8.1/10（旧 7.6）｜P0×0 / P1×1（新，P1-6）/ P2×6（新/重开）｜合并冲突：无。** 详版 `synthesis/qa/impl-review-i3-m5-custody-recheck-2026-12-21.md`。

**对象**：`feat/i3-m5-custody-jobs-build @ 35cec72`（父 `de6cc41` 合 main `ed70654`，未合入 main；merge-base `ed70654`；净 21 文件 +12,270/−1；修复提交相对旧审校 `256dbb5` 为 10 文件 +1,931/−137）。复审时 main `785dd4d`→`db43093`（未触 `wb_sim`/`wb_data`/`wb_core`/`wb_api` 契约）。

**合并面**：`git merge-tree --write-tree main A` 在 `785dd4d` / `cd4809f` / `3932014` / `1eb7c13` / `db43093` 均 **exit 0 零冲突**（`crates/wb_sim/src/lib.rs` 自动合并；旧审校所述单文件冲突已解）。

**实跑（`main@3932014 + A` 无提交合并树，`CARGO_TARGET_DIR=E:\rust\target-review-old1`，已删）**
- 分支 `35cec72`：`cargo test -p wb_sim --lib custody --locked` **45 passed / 0 failed / 1 ignored**（t01–t33 + t34–t45）。
- 合并树：`cargo test -p wb_sim --locked` 全绿（lib **501 passed / 0 failed / 6 ignored** + 14 个集成二进制全 ok）；`cargo fmt --all -- --check` exit 0；`cargo clippy -p wb_sim --all-targets --locked -- -D warnings` exit 0。
- release `custody_demo -- 600`：与报告逐项一致（13 Done、buildings=3、木 186+4/石 114/粮 300、reservations 0、invariants Ok）。
- release `custody_bench`（机器负载 96–100%，5 次）：安静样本 20×20×20 **248.6 µs**（报告 193.7–201.5）、transfer 249 ns/op、1000 规模 **avg 172.3 µs / p50 150.3 / p95 359.5 / p99 636.3 / max 861.7 µs**（修复前 max 17,352 µs）；其余 4 次高负载噪声大（p99 14.8–32.5 ms）。方向确认：周期尖峰消除、20×20 仍 ~1.3–1.9× 150 µs 目标（报告已披露）；具体数值需安静环境复跑刷新。

**旧 P0/P1 收敛（P0×0；P1×5 → 4 闭 + 1 部分→新 P1-6）**
| 旧项 | 状态 | 证据（`35cec72`） |
|---|---|---|
| P1-1 阻塞 Craft/Build 永不超时占工人 | **部分**：原两场景已闭（`t34/t35/t36`）；修法引入 P1-6 | `sim.rs:73, 2627-2645, 2715-2734, 2925-2927, 2293-2365` |
| P1-2 携货抢占/续接滞留 + try_preempt 回滚 | 闭合（极端回退路径见 P2-19） | `sim.rs:1846-1880, 1961-1988, 2038-2066, 2082-2180, 3514-3523`；`t37/t38` |
| P1-3 digest/events/终态工单无界 | 闭合（NONE 聚落不回收见 P2-17） | `items.rs:24, 499-504`；`sim.rs:79, 2959-2997, 3481-3499`；`jobs.rs:720`；`t41/t42` |
| P1-4 平行体系 | 按裁决落文档/注释（未接线） | `lib.rs:24-31`、`custody/mod.rs:34-44`、报告 §11.1；`session/` 无 custody 引用 |
| P1-5 周期尖峰/匹配超目标 | 基本闭合（数值待安静复跑） | `reserve.rs:412-436`；`sim.rs:2940, 3407-3414, 3454-3473`；`jobs.rs:1002-1073` |

**新 P1（合并前必改，1 条）**
- **P1-6 阶段运料单（Haul）取消/失败/等待超时后工地永久停滞 + 工人空转循环**：`finish_job_cancelled` 末尾 `ensure_stage_build_jobs`（`sim.rs:2269-2272, 2293-2365`）只补发**无 `pre_reqs`** 的 Build 单，不补发运料单，`hauls_posted` 仍为 true 致 `settlement_cycle`（`3003-3012`）不重发 → Build 单被认领后因材料未送达 Blocked 120 tick → 中断 → 3 次失败 → 再补发，无限循环，工地永停 `stage 0`。实测（外部集成探针，存档于 `tmp/recovery/review-old-1-repro/`）：取消 1 张 Haul 单后 **worker busy 1954/2000 tick**、`done=false`、`stage=(0,0)`；自然路径同样触发（`carry_cap=0` 或高优先级占工 + `job_wait_timeout` 超时 → 运料单 3 次失败，恢复后仍不自愈；8000 tick `posted=26, failed=20`）。修法：`ensure_stage_build_jobs` 仅在 `stage_hauls` 全 `Done` 时补发且带 `pre_reqs=stage_hauls`；Haul 被取消/失败时把该 site `hauls_posted/builds_posted` 复位 `false` 并清 `stage_hauls/stage_builds`，由 `SETTLEMENT` 重走 `post_stage_jobs`；补回归测试。

**旧 P2×14**：9 完整、3 部分（P2-8/10/14 已登记）、2 延后（P2-3/13 已登记）；**P2-5 部分回退** → 新 P2-15（`state_hash` 漏 `custody.stats.{imported,eaten,exported,wear}`、`next_person`、reservation `target`；实测改之哈希不变）。其他新 P2：P2-16（§11.3 计数口径「9+2 部分+3 延后」应为「9+3 部分+2 延后」）、P2-17（`SettlementId::NONE` 工单不回收/不超时）、P2-18（`free_capacity` 仅扣当前 kind `reserved`）、P2-19（携货抢占后 `claim_job` 事后失败不回滚）、P2-20（`cancel_build` Retrieve 半径 12 vs 溢出半径 6）、P2-21（20×20 仍超目标；安静环境复跑 bench）。

**合并前必改项**：① P1-6（+回归测试）；建议同批 P2-15/P2-16。**冲突文件**：无。合入后重跑 fmt/clippy/`cargo test -p wb_sim --locked` 并安静环境刷新 `custody_bench` 结果。接线另起 `i3-m5-custody-wire`。

**证据**：`impl-review-i3-m5-custody-recheck-2026-12-21.md` §0–§10；日志 `tmp/recovery/review-old-1-*.log`；复现测试存档 `tmp/recovery/review-old-1-repro/`；临时 worktree 与 `E:\rust\target-review-old1` 已清理；未改分支/main 文件、未 commit/push。
