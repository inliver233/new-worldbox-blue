# V0-06 `wb_sim::fauna` + V0-18 `wb_headless longrun` · 独立审校摘要（任务 `review-v0-06-18`）

**结论**：两分支均 **有条件通过（Conditional Pass）｜P0 = 0**；详版 `synthesis/qa/impl-review-v0-06-18.md`。

| 分支 | 结论 | 评分 | P0/P1/P2 | 可合并 | 合并前必修 |
|---|---|---:|---|---|---|
| `feat/v0-06-fauna-behavior @ 45d87ab`（基线 `096e541`） | 有条件通过 | **8.2/10** | 0 / 4 / 12 | **可合并**（对 main `b0eeaf6` 无冲突） | 无 P0；合并后立即排期 P1 适配 |
| `feat/v0-18-soak-longrun @ 5c7db0e`（基线 `b574f0c`） | 有条件通过 | **7.6/10** | 0 / 4 / 11 | **可合并（带合并提交适配）** | 冲突取并集 + `PanicDriver` 补 `type Command` + 接 RealDriver/非门禁标记 |

**复核（实跑，`CARGO_TARGET_DIR=E:\rust\target-review-v0618`，detached worktree）**
- **V0-06**：`fmt --check` exit 0；`cargo test -p wb_sim --test behaviors --locked` **26 passed / 0 failed**（0.25 s）；`clippy --workspace --all-targets --locked -D warnings` exit 0；`cargo test --workspace --locked` **1497 passed / 0 failed / 10 ignored**；release `fauna_bench` 确定性结果逐项一致（N=200 hash `0x3ff160f025d021d6`、N=1000 hash `0xc1bc5d85325ce40d`、moved/ate/births/deaths/predations/migrated 全同），耗时受并发负载偏高（N=1000 P95 1655 µs vs 报告 1094 µs；仍 < 4000 µs 预算）。`WorldPassGrid`/`append_fauna_events` 与 main 现行 `wb_path::PassGrid`、`wb_sim::story::EventLog` API 一致（`story/event.rs` 自 `096e541` 未变）。
- **V0-18**：`fmt --check` exit 0；`clippy --workspace --all-targets --locked -D warnings` 在 `cargo clean` 后 exit 0（首跑失败系共享 target 目录复用了 V0-06 更旧基线的 `wb_net`/`wb_data` 产物，非分支缺陷）；`cargo test --workspace --locked` **1598 passed / 0 failed / 10 ignored**；`wb_headless --lib` 68、`tests/longrun.rs` 7、`tests/cli.rs` 33、`tests/full_stack.rs` 16（2 ignored）均与报告一致；release 复跑 512²/2000t、1024²/2000t、512²/60000t、`soak.mjs --quick` 全部 PASS，**content_hash / final_state_hash / world_mem_bytes / land_cells / tree_cells / events_total 与报告逐项相同**（gen 166.2/700.1/259.2 ms vs 报告 281.3/1420.2/154.9 ms；step p95 0.0002 ms；hash `0x1bb5ba426067a825` / `0x7d2007686e4c02ff` / `0xeab04bc95b2bbdaa`）。

**V0-06 关键发现（P1×4）**
- **P1-1**：本地 `EntityExtView`（9 字段，`fauna/view.rs:76-101`）与已合入 main 的 `wb_api::EntityExtView`（13 字段，`wb_api/src/view.rs:198-225`）漂移：缺 `reason/target/sex/name_key`、`age`≠`age_years`；**`facing` 语义冲突**（V0-06 `DIR8 0..7` vs V0-01 4 向 `0=E,1=S,2=W,3=N`）。报告 §8.7「仅替换类型导入/映射逻辑不变」不成立；ACTION/REASON/ANIM 值一致但重复定义了一份常量。
- **P1-2**：内置 5 物种 id `2..6` 与名称 `rabbit`/`bird` 不对应 `content/` 101 物种（content 为字符串 id，只有 `hare`、`swallow/eagle/...`，无 `rabbit`/`bird`）；报告未写 LOD2 例外（content 审校 CP-P0-02/CP-P0-04/CP-P1-11）。
- **P1-3**：未接入 `SimSession` tick/存档/场景断言，V0-P06 端到端未成立；与在飞 V0-05 `InitialFauna`（8 物种 0-based 下标含 `sheep/boar/dragon`）id 空间不兼容，需显式桥接。
- **P1-4**：与排队中 `fix/arch-passgrid-cell-fix`（`f9c6a06`，**未合入 main**）合并会编译失败：`wb_api::Cell::new(x,y,layer: u8)` vs `habitat.rs:260-261,312` 传入 `Layer` 枚举；届时 `WorldMap` 自身已 `impl PassGrid`，`WorldPassGrid` 变冗余。
- **P2×12 要点**：LOD 例外未写；`FaunaTickStats.events` 实为未 drain 队列长度（`state.rs:495,1091`）；Hunt 目标丢失提前 return 致 `action` 残留 1 tick；地图 >46340 时 `dx*dx+dy*dy` i32 溢出（release overflow-checks panic）；`set_cost>255` 不可达；`spawn` 不校验可通行；报告 §1 误写 `impl PassGrid for &WorldMap`、§2.4 修订号表述、§8.10 P95 856 vs 表 1094；`state_hash` 省略部分统计/事件；空间索引 tick 内滞后 1 tick；`from_defs` 缺交叉校验。

**V0-18 关键发现（P1×4）**
- **P1-1（核心风险）**：**toy 驱动的 PASS 不是门禁资格**。`--driver auto` 回退 `toy`（`longrun.rs:427-471`），`step_ms≈0.0002 ms` 是 toy 整数驱动空转；报告/`notes`/`driver_fallback` 如实写明「非完整内核测量」，但机器可读 `verdict=PASS`、exit 0、`soak.mjs overall_verdict=PASS`、无 `gate_eligible` 字段 → 若 CI 直接采信会虚假通过。需 `PASS_TOY`/`PENDING`/`gate_eligible=false` + `soak.mjs` 默认对 toy 非 0（或 `--allow-toy`）。
- **P1-2**：main `b0eeaf6` 已有 `RealDriver`（包装 `SimSession`）+ `sim_save`，本分支仍 toy-only、`list`/fallback 文案过时（「not merged on main」）；合并后须接 `DriverKind::Sim`、`auto` 优先 sim、显式 `sim/real` 不静默回退。
- **P1-3**：对 main `b0eeaf6` 冲突于 `crates/wb_headless/src/cli.rs`、`crates/wb_headless/src/lib.rs`（与 `GenProgress`/新模块取并集）；`longrun.rs:1673-1698` `PanicDriver` 缺 `type Command = Command;`（main `wb_api::sim::SimDriver` 有关联类型）→ 合并后测试编译失败。
- **P1-4**：`feat/i0-verify-entry` `scripts/verify.mjs:859-864` 用旧草案参数（`--maps/--audit-every/--save-at/--compare-end/--genealogy`）调 `longrun`，本 CLI 会 unknown option exit 1 → 统一 verify 链合并后失败（报告 §8 已自述）。
- **P2×11 要点**：报告「单测 11 项」实为 12（+cli 2）；阈值用 R0 `TIER-02 4.0/8.0 ms` 而 `V0_PLAYABLE_SLICE.md:503` 写 1024² 常规 2.32/峰值 4.00（R0 权威但需注明）；`--ticks 0` 判 PASS exit 0 可绕过门禁；`mem_growth_proxy` 因 toy 不步进世界而平凡 0；`events_total` 是 toy 里程碑事件；`soak.mjs` 缺字段默认 0；真实 gen 路径无自动化测试；`command_line` 未引号；报告 §4 键序描述；`--persons` 等直接 API 未限界；单测写系统 `%TEMP%`（C 盘）。

**合并建议**：V0-06 可立即合并并排期 4 项 P1 follow-up（EntityExtView 13 字段、content 物种对齐、SimSession/V0-05 桥接、passgrid-fix 适配）；V0-18 合并提交必须含冲突并集 + `type Command` + RealDriver 接入/非门禁标记，**接入 RealDriver 前不得据此宣称 V0-18/V0-P15 性能门禁通过**；另建议 `COLLAB_WORKFLOW.md` 注明跨 worktree 共享 `CARGO_TARGET_DIR` 的旧产物复用坑。

**证据**：`synthesis/qa/impl-review-v0-06-18.md` §0–§4；分支 worktree `game-worktrees/review-v0-06-18-{fauna,longrun}`（detached `45d87ab`/`5c7db0e`，已清理）；日志 `/e/rust/review-v0618-{fauna-gates,longrun-clean,fauna-bench}.log`；复跑报告 `/e/rust/review-v0618-out/`；对照 main `b0eeaf6`、`fix/arch-passgrid-cell-fix@f9c6a06`、`feat/v0-05-session-bootstrap@ba5eaa0`、`feat/i0-verify-entry`。
