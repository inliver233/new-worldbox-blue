# Agent Note: 两条 2026-12-18 遗留分支的复审（feat/i3-m5-custody-jobs-build @ 35cec72 与 feat/content-registry-addendum @ 13b9df9）

Status: implemented

## Problem

两条 2026-12-18 遗留分支在旧审校后由实现方又推了新 tip，合并前必须复验「旧审校 P0/P1 是否已修、是否又引入回归、与当前 main 的合并面如何」：

- A）`feat/i3-m5-custody-jobs-build @ 35cec72`：旧审校对象 `256dbb5`（`synthesis/qa/impl-review-i3-m5-custody.md`，7.6/10，P0×0 / P1×5 / P2×14；两个实测复现缺陷：阻塞 Craft/Build 工单永不超时占工人、携货抢占后他工人续接致货物滞留重取）；修复提交 `35cec72` 声称 P1×5 全修 + P2×11 + 合 main `ed70654` + 架构建裁入文档。
- B）`feat/content-registry-addendum @ 13b9df9`：旧审校对象 `c5ac439`（`synthesis/qa/impl-review-content-registry-addendum.md`，7.5/10，P0×2 / P1×1 / P2×6；`content_bundle` t2 硬编码 12/12 失败、与 main 3 文件冲突、lang 缺 9 键）；修复提交 `13b9df9` 声称 rebase 到 main、重生成 manifest、同步计数与 lang 键。
- 复审时 main 为 `785dd4d`（期间推进到 `d2f0531`）；A 未合、B 在复审期间被另一进程合入（`cd4809f`）。若只看修复提交说明而不实测，会漏掉 P1-1 修法自身的副作用（A 的 `ensure_stage_build_jobs`）和 B 实际已合入 main 的既成事实。

## Decision

复审结论落盘 `synthesis/qa/impl-review-i3-m5-custody-recheck-2026-12-21.md`（+ `-SUMMARY.md`）与 `synthesis/qa/impl-review-content-registry-addendum-recheck-2026-12-21.md`（+ `-SUMMARY.md`）。两条分支的复验判定如下：

- **A `feat/i3-m5-custody-jobs-build @ 35cec72`：修后可合（Conditional Pass），8.1/10（旧 7.6），P0×0 / P1×1（新 P1-6）/ P2×6（新/重开），合并冲突无。**
  - 与 main 合并面：`git merge-tree --write-tree main A` 在 main `785dd4d` / `cd4809f` / `3932014` / `1eb7c13` / `db43093` 均 exit 0、零冲突（旧审校的 `crates/wb_sim/src/lib.rs` 单文件冲突已随 `de6cc41` 解掉，现为自动合并）。
  - 实跑（`main@3932014` + 无提交合并 A 的临时 worktree，`CARGO_TARGET_DIR=E:\rust\target-review-old1`）：`cargo test -p wb_sim --locked` 全绿（lib 501 passed / 0 failed / 6 ignored + 14 个集成二进制全 ok）；`cargo fmt --all -- --check` exit 0；`cargo clippy -p wb_sim --all-targets --locked -- -D warnings` exit 0；`custody_demo -- 600` 与报告逐项一致；分支自身 `--lib custody` 45 passed / 0 failed / 1 ignored（t34–t45 新增 12 条）。
  - 旧 P1 收敛：P1-2（携货抢占按非抢占口径落地回 `Open` + `try_preempt` 前置校验/回滚 + 不变量 `StrandedCargo`）、P1-3（`OPS_DIGEST_K=64`、`EVENT_LOG_CAP=4096`、终态工单 `terminal_job_retention` 回收）、P1-4（裁决定写入 `lib.rs:24-31`、`custody/mod.rs:34-44`、报告 §11.1；`session/` 无 custody 引用、未接线）、P1-5（`refresh_jobs` 单次遍历、`JOB_CLAIM` 相位门、`economy_cycle` 每 tick 至多一次、匈牙利 ≤20×20 栈上快路径）均闭合；P1-1 原两复现场景闭合（`t34/t35/t36`），但**修法引入新 P1-6**。
  - **新 P1-6（合并前必改）**：`finish_job_cancelled` 末尾调 `ensure_stage_build_jobs`（`sim.rs:2269-2272, 2293-2365`），后者只补发`无 pre_reqs` 的 Build 单、不补发运料单，`hauls_posted` 仍为 true 使 `settlement_cycle` 不重走 `post_stage_jobs`（`sim.rs:3003-3012`）→ 阶段 Haul 单被取消/失败/等待超时后工地永停 `stage 0`，工人被无料 Build 单反复占用。外部集成探针实测（`tmp/review-old-1-a2`，已删；存档 `tmp/recovery/review-old-1-repro/`）：取消 1 张 Haul 单后 2000 tick 内 **any_worker_busy=1954/2000**、`done=false`、`stage=(0,0)`；自然路径（`carry_cap=0` 或高优先级占工 + `job_wait_timeout` 超时）同样进入循环（6000 tick `posted=26, failed=20`，恢复后不自愈）。修法：`ensure_stage_build_jobs` 仅在 `stage_hauls` 全 `Done` 时补发且带 `pre_reqs=stage_hauls`；Haul 被取消/失败时复位该 site `hauls_posted/builds_posted=false` 并清 `stage_hauls/stage_builds`，由 `SETTLEMENT` 重发；补回归测试。
  - 旧 P2×14：9 完整、3 部分（P2-8/10/14 已登记）、2 延后（P2-3/13 已登记）；其中 **P2-5 部分回退 → P2-15**：`state_hash` 实测未覆盖 `custody.stats.{imported,eaten,exported,wear}`、`next_person`、reservation `target`（改之哈希不变）。其他新 P2：P2-16（§11.3 计数口径「9+2 部分+3 延后」应为「9+3 部分+2 延后」）、P2-17（`SettlementId::NONE` 工单不进 `job_cycle` 不回收）、P2-18（`free_capacity` 仅扣当前 kind 的 `reserved`）、P2-19（携货抢占后 `claim_job` 事后失败不回滚）、P2-20（`cancel_build` Retrieve 半径 12 vs 溢出半径 6）、P2-21（20×20×20 仍 ~1.3–1.9× 150 µs 目标；本次机负载 96–100% 下安静样本 248.6 µs / 1000 规模 avg 172.3 µs、p99 636.3 µs、max 861.7 µs，修复前 max 17,352 µs；具体数值需安静环境复跑刷新）。
- **B `feat/content-registry-addendum @ 13b9df9`：通过（Pass），8.6/10（旧 7.5），P0×0 / P1×0 / P2×1（文档小项）；已合入 main `cd4809f`，无冲突。**
  - 复审期间主进程/另一进程已 `merge(content)` 为 `cd4809f`（父 `968c43b` + `13b9df9`），分支 ref 已删；`13b9df9` 与当前 main 的 12 个 B 文件 blob 逐一相同（`content/{manifest,README,registry,buildings,jobs,lang/*}`、`check_content.mjs`、`content_pack.rs`/`lang_pack.rs`/`content_bundle.rs`、报告）。
  - 旧 P0-1：`content_bundle.rs:184/188` 改 20/13，实测 `content_bundle` 26 passed；P0-2：`check_content.mjs:1392,1516,1571-1573`（20/13 + `regExpect`）、`manifest.ron` 141 文件 / 841,919 B 真 sha256、README D-12/D-21..D-25；P1-1：`content/lang/{zh_cn,en}.ron:53-69,558` 补 9 键×2，1407 键/语言且 zh==en，`lang_pack.rs:224-233` t03 改 20/13，实测 13 passed、`content_pack` 9、`registry_auras` 4、`content_alignment` 6、`observatory_content` 2 全绿；node 四门禁 `check_content` OK（0 err / 37 warn）、`check_ron_balance` 141/841,919/0、`check_batch2` OK、`recompute_prey_of` 101/142/0。
  - 独立 Python：manifest 141 条 bytes/sha256 0 不符；registry tags 117（0 重、有序）/ status 94 / intents 29 / states 20 / events 60 / items 59 / auras 10；状态引用 36 unique miss 0；`BuildingDef(` 20 / `JobDef(` 13。
  - 旧 P2×6 全部处理；新 P2-B1 仅报告 §1 表「合入后」列仍为分支基线数（138 文件/642,451 B、`content_pack` 4），合 main 真实值在 §8，建议加指引行；D-25 可补 `locust`（batch2 手工改 `vector`）。

## Testing

- 临时 detached worktree 序列：`game-worktrees/review-old-1 @ 35cec72`（分支自身测试）→ 同 worktree `git reset --hard main && git merge --no-commit feat/i3-m5-custody-jobs-build`（`main@968c43b` 等效 `cd4809f`）跑 lib 测试与 clippy → `tmp/review-old-1-b @ cd4809f` 跑 B 套件与 node 门禁 → `tmp/review-old-1-a2 @ main 3932014 + 无提交合并 A` 跑 `cargo test -p wb_sim --locked` + 8 个外部集成复现探针 → `tmp/review-old-1-b2 @ main 81a9918` 复跑 node 四门禁。全部 worktree 与 `E:\rust\target-review-old1` 已删除（`git worktree list | grep -c review-old-1 = 0`）。
- 复现探针只用 `wb_sim::custody` 公开 API，存档于 `E:/新worldbox项目调查/tmp/recovery/review-old-1-repro/review_old1_repro{,2..8}.rs`，日志 `tmp/recovery/review-old-1-*.log`。
- `main` 复审期间从 `785dd4d` 移至 `d2f0531`；`cd4809f` 后未再改 `content/`（B 文件 blob 相同），`3932014` 到 `db43093` 未触 `wb_sim`/`wb_data`/`wb_core`/`wb_api`，A 的合并结论不因 main 漂移变化（收尾 `git merge-tree main A` 仍 exit 0）。

## Alternatives considered

### 只看 `git log old..branch` 与修复提交说明，不建 worktree 重跑
修复提交说明把 P1×5 全部标为已修并列出 t34–t45，静态阅读足以确认 P1-2/3/4/5 的代码到位；但不编译运行就无法确认 45 项测试在当前 main 合并树真实全绿，也无法发现 P1-1 修法的副作用（`ensure_stage_build_jobs` 无 `pre_reqs` 导致 Haul 失败后无限循环）。花费一次 wb_sim 合并树编译（约 3–4 分钟）换到 P1-6 实测证据，选择实跑。

### 把 P1-6 记为 P2（视作接线前问题）
`custody` 当前未接线、A 尚未合入 main，按理「未接线模块的停滞路径」可降级；但 P1-1 是旧审校点名的两个实测 bug 之一，其修法在**自然路径**（高优先级占工致运料单等待超时、工人手容量 0）即进入无限循环并让 90%+ 时段占用工人、工地永不完工，且新回归测试 t34–t45 无一条覆盖该路径，按「修法未闭合 P1-1」口径记新 P1-6 并在合并前必改项中列出，避免合入后被误判为 P1-1 已完全闭合。

### 把 A 判为「可合（不附条件）」
零冲突、合并树 wb_sim 全绿、属性为 V1 独立模块不接线，直接放过亦可；但 P1-6 的修法极小（`ensure_stage_build_jobs` 加 `pre_reqs` 门 + Haul 失败复位 `hauls_posted`），合并前顺手修掉比合入后开 follow-up 更省，且能避免 35cec72 的「P1×5 全修」陈述被无条件接收。故判「修后可合」并把 P1-6 列为唯一必改项。

### 把 B 按「旧审校 rev 未合」继续要求 rebase 解 3 文件冲突
复查发现分支 ref 已被删除且 `13b9df9` 已作为 `cd4809f` 的第二父进入 main，`rev-parse` 12 个 B 文件 blob 与 main 相同——冲突已在合入提交解得且没有二次改动。继续要求 rebase 是重复劳动，改为核对「合入内容与 13b9df9 逐字节一致 + 合并后门禁/测试全绿」，并如实记录「已合入」的状态变化。

### 在负载 96–100% 的机器上给出 A 的基准数值结论
本次复审期间同机有约 36 个 rustc/cargo/node 进程，`custody_bench` 5 次运行只有 1 次安静样本（20×20×20 248.6 µs、1000 规模 avg 172.3 µs / p99 636.3 µs / max 861.7 µs），其余 4 次 p99 14.8–32.5 ms 属调度噪声。报告如实标注「仅作方向性证据（周期尖峰消除、max 从 17 ms 级降到 <1 ms）、需安静环境复跑刷新」，不把高负载数值当作与报告对拍的失败依据。

## Consequences

- **收益**：主进程可直接据此裁决——B 无需任何动作（已合入 main `cd4809f`，通过）；A 合并前只需修 P1-6（+ 建议同批 P2-15/P2-16），修后 `git merge feat/i3-m5-custody-jobs-build` 可直接自动合并（main `db43093` 下零冲突），合并后重跑 `cargo fmt --all -- --check`、`cargo clippy -p wb_sim --all-targets --locked -- -D warnings`、`cargo test -p wb_sim --locked`（已在 `main@3932014 + A` 实测全绿）并在安静环境复跑 release `custody_bench`/`custody_demo` 刷新 `results/`。
- **代价与已知上限**：A 的性能数值未能在安静环境复现（高负载机），20×20 仍 ~1.3–1.9× 07 §16 目标；未重跑全 workspace `cargo test --workspace --locked`（A 只跑 `-p wb_sim`，B 只跑 6 个相关套件；main 其余 crate 从 `3932014` 到 `db43093` 未触契约）；未复核 `custody` 接线后行为（`session`/`ai::claim`/`econ` 统一留给 `i3-m5-custody-wire`）。若未来 wire 任务把 `ensure_stage_build_jobs` 替换/改写为按 `pre_reqs` 门控，必须重跑 `review_old1_repro*.rs` 存档探针确认 P1-6 闭合；若 `custody` 被接入 session 并允许 `SettlementId::NONE` 工单，需先处理 P2-17。
- **遗留**：A 的 P2-15/16/17/18/19/20/21、B 的 P2-B1 已记录在对应复审报告；临时探针与日志保留在 `E:/新worldbox项目调查/tmp/recovery/` 供实现方复跑；分支 A 在复审后仍停在 `35cec72`（未改）。
