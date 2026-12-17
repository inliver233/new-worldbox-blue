# I6 真实驱动（`wb_headless::RealDriver`）实现审校报告

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i6-realdriver`，分支 `feat/i6-realdriver`，commit `85b060b`（`impl(I6): wb_headless RealDriver wiring wb_world::gen+wb_sim+wb_save+hash + CLI --driver real + tests/benches`，父 `e557e4f`）；`git show --stat 85b060b`：13 文件 / **+3089 −56**（仅 `crates/wb_headless/**` 与 `docs/I6_REALDRIVER_REPORT.md`；未改 `Cargo.toml`/`Cargo.lock`/其他 crate）。
> 权威依据：`synthesis/blueprint/CONTRACTS-R0.md` v0.3.2（`C-02/SYS-0086 HASH`、`C-03/SAVE-16/18`、`C-03/TYPE-17`、`C-03/CRATE-14`、`C-04/GATE-09`、M-08-2/M-14）、草案 `26-Demo与逻辑验证用例集.md` §1.1/§8.2、`14-测试与验证策略.md` §4.3/§4.4、`27` T-*/D-*、`SHARED_CONTEXT.md` §11/§15（M-08-2、M-14）、`PERF_BUDGET.md`/`13-性能工程与基准.md` §1.3、`I-07-world-seed-dsl/verdict.md`（SeedShare v2 P0）、`docs/I4_WBHEADLESS_REPORT.md`、`docs/I6_WORLDGEN_REPORT.md`、主进程任务书。
> 审校方式：只读审查全部改动文件与所依赖的 `wb_world`/`wb_sim`/`wb_save`/`wb_core` 公开 API；在**临时 detached worktree**（`review-i6-realdriver-tmp` @ `85b060b`，审校后已 `git worktree remove --force` 清理）内以 `CARGO_TARGET_DIR=E:\rust\target-review-realdriver` 复跑 fmt/clippy/test、`examples/bench_real` ×3、CLI 边界用例、1024²/2048² 冒烟与临时探针（`examples/review_probe.rs`，仅存在于临时 worktree，已随清理删除）；只读检查 `game` 仓库当前 `main`（审校期间已推进到 `6164961`）的合并面。未修改 `feat/i6-realdriver` worktree 或 `game` 仓库任何文件；复核后 `i6-realdriver` worktree `git status --short` 为空。
> 环境：`rustc/cargo 1.100.1`（Win11 x86_64，20 logical cores，release `opt-level=3, lto=thin, codegen-units=1`，`wb_world/wb_sim/wb_save` `overflow-checks=true`）；审校期间开发机有大量并发构建负载（部分墙钟数字偏高，已在 §4 标明）。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass），建议合并；无 P0。** `RealDriver` 把 `wb_world::gen`（512²/135/Continent，金值 `content_hash=5fc84003…72ac`、`data_hash=5514cfc8…2e64`、`gen_version=2`）→ `wb_sim`（`CommandQueue`/`DefaultTimingWheel`/`Scheduler::from_builtin` 69 条 FreqSpec 8 阶段/`BudgetGuard`）→ `wb_save`（每 tick `state_hash_light` 链式折叠 u64、`HashCadence::Every(400)` 全图 `world_hash`、WBSV 存档往返）串成**真实可执行链路**，不是只打日志：本审校以全新独立构建复跑 `bench_real` 三次，全部确定性金值（`content_hash`/`data_hash`/10k `state_hash=0x0965f505d9d220df`/`world_hash=e7669459…c5eb`/`state_hash_light=da58a2bc…190f`/`scheduler_due_total=572075`/`wheel_popped_total=399`/`active_chunks_total=3283`/`deferred=0`/save 1,319,587 B）与提交 `results/realdriver_run1..3.txt` 逐字段一致；`fmt`/`clippy -D warnings`/`cargo test --workspace --locked` 全绿（wb_headless 56 lib + 30 cli + 10 real_driver + 1 doctest；其余 crate 无回归）；toy 默认行为与既有 30 项 CLI 测试零回归；范围克制（仅 `wb_headless` + 报告）、`#![forbid(unsafe_code)]`、零新增外部依赖、仅调用公开 API。

**3 条 P1（均非编译/门禁阻断，但涉及 save/load 续跑正确性与 hash 语义，建议合并时/合并后立即处理并更正报告措辞）**：

- **P1-1 `--load` + `--commands` 续跑与连续运行世界状态分叉**：`pick_cell` 的命令序号取 `commands_applied + 1`（`real_driver.rs:492`），而 `commands_applied`/`next_seq`/`meta.seq` 不入档、载入后归零 → 若存档前已执行过命令，载入后同 tick 命令落点不同，`world_hash` 实测不等（探针：连续 tick 10 `set_fire(458,207)` vs 载入续跑 `set_fire(498,244)`，`world_hash_eq=false`）。报告 open #9 仅称“累计计数自起点重启”，未披露世界状态会分叉；`--load`+`--commands` 目前静默给出不同世界。
- **P1-2 时间轮脉冲续排以 `start_tick+25` 重锚 → 跨脉冲 tick 的续跑与连续运行 active/wake 调度分叉；`real_load_then_step_equals_continuous_run` 窗口恰好避开 tick 50 脉冲**：连续运行脉冲在 25/50/75…，载入（`real_driver.rs:199-202,553-556`）从 `start_tick+25` 重排（load@40 → 65/90…）。实测 load@40 续跑 20 tick vs 连续 60 tick：`world_hash`/light `state_hash` 仍相等（`wake_chunk` 不改格值），但自 tick 50 起 active/wake 调度分叉（tick 59：载入 `active_chunks_total=0`/`wheel_popped=0` vs 连续 `18`/`2`）；报告 §4-4/§5 #6“40 tick 存档 + 6 tick 续跑 == 46 tick 连续/其余一致”只在 6-tick 窗口（40..45，未跨 50）且无命令时成立，实测 40+6 vs 46 的 `active_chunks_peak`（0 vs 9）、`active_chunks_total`（0 vs 9）、`wheel_popped_total`（0 vs 1）、`world_hash_count`（0 vs 1）、`world_hash_fold`、`state_hash`（u64）均不同，测试只比较 8 个指标且注释“其余一致”不实。
- **P1-3 `fold_tick_state` 的“触碰块 mask”空转、u64 `state_hash` 仅块级敏感，报告“解决每 tick state_hash 反映编辑”过强**：`gen`/读档均经 `write_cell` 逐格写 → 所有块 `revision=1024`（探针：256 块 min=max=1024），`clear_all_dirty()` 不清 revision（`wb_world/src/grid.rs:620-630`），故 `chunk.revision() != 0` 恒为全部块、`touched_acc` 恒定（`real_driver.rs:111-121`）；`active_chunks()` 列表是 3×3 块粒度，同一块内不同格编辑得到相同 u64 `state_hash`（探针 G：两不同编辑 `world_eq=false`、`light_eq=true`、`u64_eq=true`；40 次单格编辑 `light_changed=0/40`、`world_changed=40/40`、`u64_changed=40/40` 仅因有无编辑导致活跃块集合不同）。权威 `world_hash`（keyframe/终态）仍正确，但每 tick u64 轨迹的抗碰撞性弱于报告描述，`hash_equals` 用于失步定位有盲区。

**P2×15** 见 §9（save/load 的 `style_id` 不往返、载入后 `data_hash` 占位未在 notes 披露、`BenchReport.gen_ms` toy 非零、`bench --driver toy --save` 静默成功并污染 `fixture_path`、`active_chunks_p50` 实为终态快照、`save_hash` 仍占位、`DriverExtras.save_bytes` 死字段、`invariants` 七项全 true 无实体账本校验、`extras()` 每次重算全图 `world_hash`、`--load` 命令/断言 tick 相对语义、错误路径 fallback、schema/docs 未更新、直接 `set_*` 编辑路径与 `SimDriver` 分层（`wb_app` 复用）、报告若干数字/表述不一致、M-14 单源待切换）。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 正确性（gen→sim→hash 链、load/save、hash 语义、cadence、suite 兼容） | 7.6 | 真实链路与确定性金值成立；但 load+commands 分叉、脉冲续排分叉、u64 轨迹块粒度/空转 touched mask 三处 P1；cadence 与 `suite` 兼容基本合规。 |
| 2. toy 默认行为兼容 | 9.0 | 默认仍 toy，30 项旧 CLI 测试零改动全过；仅新增字段（`suite`/`gen_ms`/manifest 4 字段）；toy 文案/notes 保持；仅 `bench --driver toy --save` 行为与 `gen_ms` 注释小瑕疵。 |
| 3. 边界与错误路径 | 8.2 | 非法 driver/size/style/seed(u64::MAX)/ticks 0/缺档/坏档/toy 不支持 save/load/`..` 路径均正确退出 1 或回退带 note；1024²/2048²/`--profile all` 冒烟通过；遗留 `style_id` 不往返、`data_hash` 占位未披露、`--save==--out` 报错不清、gen 失败 fallback 零哈希等 P2。 |
| 4. 性能基准复核 | 8.6 | 三次独立复跑与提交数字在负载噪声内一致（安静轮 gen 158.8–172.8 ms、1000 tick 29.1 ms、10000 tick 262.2 ms、`world_hash` 4.62 ms、`state_hash_light` 12.0 µs、save 1,319,587 B/13.5 ms）；确定性金值逐字段一致；keyframe 成本需裁决（§4.4 建议：不计入 GATE-09 P95/P99，单列并分帧/后台化）。 |
| 5. API/分层可维护性 | 8.3 | 仅公开 API、无 unsafe、无新外部依赖；`SimDriver` 默认方法扩展不破坏 toy；`RealDriver` 文档齐全；但直接 `set_fire`/`set_moist` 绕开命令执行器/`wb_world::edit`（main 已合入），`SimDriver` 位于 L4 `wb_headless` 不便 `wb_app` 复用（CRATE-13 不允许依赖 wb_headless），`DriverExtras.save_bytes` 死字段、`extras()` 无缓存。 |
| 6. 测试质量 | 8.2 | 10 项子进程集成 + 6 单测含双进程 trace 逐字节、金值 `content_hash`、存档往返、断言/退出码、bench、10k tick，实质断言扎实；但 load 续跑测试窗口避开脉冲、无“存档前有命令”用例、无跨脉冲/不同 `style_id`/`--save==--out` 用例，部分注释/名称过强。 |
| 7. 报告与实现一致性 | 8.0 | 报告结构清晰、金值/基准/门禁/open 基本如实；但“~880 行”实为 1044、§4-4/§5 #6 连续性表述过强、§4-6 触碰块 mask 描述与代码事实不符、测试 #1 注释“16 次”与断言 15 不符、P2 多处待补。 |
| **总评** | **8.3 / 10** | **有条件通过，建议合并**；P1-1/P1-2/P1-3 建议随合并补丁或紧随的 `wb_save`/`wb_headless` 小任务修复并更正报告；P2 登记跟踪。 |

---

## 1. 检查项 1：正确性 — **PARTIAL（P1-1 / P1-2 / P1-3）**

### 1.1 端到端链路是否真实（逐段核对）

| 链路环节 | 代码位置 | 核对结果 |
|---|---|---|
| `init` 生成真实 512² 世界 | `real_driver.rs:380-453`（`GenParams::new(size, seed, style)` → `generate`；`meta.content_hash = header.content_hash`） | **真实**。`content_hash=5fc84003…72ac` 与 `crates/wb_world/results/gen_check.txt` 512²/continent/135 金值一致；`land_cells=121736`/`sea_cells=125825` 与 `I6_WORLDGEN_REPORT` §6 统计一致；`gen_version=2`、`gen_t=453`、`chunks_total=256`。`data_hash=5514cfc8…2e64` 不含 seed（seed 135/136/`u64::MAX` 三者相同，本审校 CLI 实测）。 |
| `step` 命令阶段 | `real_driver.rs:463-522`（`map_command` 320-338 → `power_command` → `CommandQueue::submit` → `drain_into` → `apply_command` 342-376） | 真实走 `wb_sim::CommandQueue`（按 seq 去重/排序）并施加编辑（`set_fire`/`set_moist`）；但 `apply_command` 的 `seq` 用 `commands_applied + 1`（:492）而非队列 `api.seq`，且 `drained.zip(cmds)` 假定一一对应（正常唯一 seq 下成立，重复提交时 `Duplicate` 分支会错位，见 P2-11）。 |
| 时间轮 | `real_driver.rs:525-557`（`DefaultTimingWheel::with_default_capacity`，初始 `WheelPulse@start_tick+25`；`pop_due(actual)` → `wake_chunk(pick_cell(actual,0,"wheel_pulse") % chunks)` → 续排 `actual+25`） | 真实走 `wb_sim::DefaultTimingWheel`，`wheel_popped_total` 1000 tick=39、10000 tick=399 与脉冲数吻合；`WheelEvent` 写 trace。续排/载入语义见 P1-2。 |
| 8 阶段调度 | `real_driver.rs:560-572`（`Scheduler::from_builtin()` 69 条，`run_tick(Tick::new(actual), &mut counting_executor, &mut NoopObserver)`） | 真实按 `(phase, sys, variant)` 全序派发；`scheduler_due_total` 1000 tick=57209、10000 tick=572075（`phase_due_counts[8]` 累计但未暴露）。当前 executor 只计数、不调用业务系统（已披露 open #1）。 |
| 预算 | `real_driver.rs:575-578`（`begin_tick` + 每到期系统 `consume_or_defer(1)`，`BUDGET_UNITS_PER_TICK=512`） | 真实调用 `wb_sim::BudgetGuard`，但每系统 1 单位是占位口径（非 C-04 `BUD-*` 成本），最大 due ≤69 < 512 → `deferred` 恒 0，不构成真实预算约束（已披露“当前 8 阶段无业务系统”）。 |
| 活跃块 | `real_driver.rs:581-584`（`refresh_active()` 3×3 块膨胀 → 计数 → `clear_all_dirty()`） | 真实；`active_chunks_peak=9`（内部块 3×3）、1000 tick `active_chunks_total=324`（36 次 9 + 3 次边/角裁剪）与报告/结果一致。 |
| 哈希 | `real_driver.rs:587-596, 598-679`（每 tick `state_hash_light` → `fold_into`+`fold_tick_state`；每 50 tick `StateHashLight` 事件；`HashCadence::default()==Every(400)` → `world_hash` + `Keyframe`） | 真实调用 `wb_save::state_hash_light`/`world_hash`（BLAKE3 `WBH1`/`WBL1` 域）；`Keyframe` tick 0/400/800…、1000 tick=3、10000 tick=25 与报告一致；终态 `suite.world_hash` 在 `extras()` 按需重算。语义问题见 1.3/1.4。 |
| 存档 | `real_driver.rs:776-784`（`SaveBuilder::new(&meta,&world).generation(gen_version,gen_t).entities(&[]).events(&[]).build()`） | 真实 WBSV（magic `WBSV`，512² 1,319,587 B）；`--load` 经 `SaveReader::open`+`snapshot()`（段 2–7/14/18 校验）恢复 `WorldMap`+`WorldMeta`；`content_hash`/`world_hash`/light `state_hash`/`land/sea` 往返相等（测试 #5 + 本审校 CLI 复验）。 |

### 1.2 独立复跑的确定性金值

本审校以独立 `CARGO_TARGET_DIR` 全新 release 构建运行 `examples/bench_real.rs` 3 次（`results` 对照提交 `realdriver_run1..3.txt`），3 次输出**逐字段一致**：`content_hash=5fc840035ea78957cc248daf7d5fbe8c59895e7f498803fea59b8551a34772ac`、`data_hash=5514cfc82462c89bf5a9c896341c59db02697b92259ca6997dcfe8b35b382e64`、1000 tick `state_hash=0x542396b6ceee42c6`、10000 tick `state_hash=0x0965f505d9d220df`、`world_hash=e766945940469e30e830d35977d3b09e5a31bcdafaaa200a5f7b89f46b00c5eb`、`state_hash_light=da58a2bcfc7ea5cc4e39c775c0c0dbb5653d97460b44d05714e1e165feea190f`、`scheduler_due_total=572075`、`wheel_popped_total=399`、`active_chunks_total=3283`、`deferred=0`、`save bytes=1319587`。`tests/real_driver.rs` 10 项子进程集成测试（含双进程 400 tick `trace.jsonl`/`events.log` 逐字节一致、`StateHash` 400 条逐 tick 覆盖 0..399、末条 == `metrics.hash`）全过；L1 确定性成立（全整数、无墙钟入哈希、无 HashMap 迭代序、单线程；`gen_ms`/`elapsed_ms` 仅遥测）。

### 1.3 `state_hash_light` 每 tick 链式折叠的语义与抗碰撞性（P1-3）

- `fold_into`（`real_driver.rs:81-92`）完整折叠 `StateHash{tick, world_hash, parts×8}`，`fold_tick_state`（:101-128）再折叠 `tick`、触碰块计数/索引混洗、`active_chunks` 数+列表、当 tick 调度到期数、时间轮弹出数，链式 `StateHasher`（`STATE_HASH_FOLD_SEED="WBHDL1"`）→ `state_hash()` u64。**链式绑定成立**：任一 tick 的输入变化都会改变后续所有 tick 的 u64。
- **但“触碰块集合”空转**：`gen`（step 15 逐格 `write_cell`）与读档（`wb_save/src/terrain.rs:416-471` 逐格 `write_cell`）使每块 `revision=1024`（1024 格/块各写一次），`clear_all_dirty()` 明确“不改变 revision”（`wb_world/src/grid.rs:620-630`）；探针实测 init 与 load 后 256 块 `min_rev=max_rev=1024`。因此 `chunk.revision() != 0` 恒为全部块、`touched=256`、`touched_acc` 恒定，`fold_tick_state` 中该两字段不提供任何逐 tick 信息。报告 §2.2/模块文档称其“使每 tick state_hash 反映本 tick 的编辑”与事实不符。
- **u64 仅块级敏感**：真正随编辑变化的是 `active_chunks()` 列表（编辑块的 3×3 邻域）。探针（64²，2×2 块）：两次不同格编辑 → `world_hash_eq=false`、`light_eq=true`、`u64_eq=true`（active 列表同为 `[0,1,2,3]`）；40 次单格编辑 → `light_changed=0/40`（71 格采样命中率 ≈0，与报告 §4-6 披露的 ≈1.7% 一致）、`world_changed=40/40`、`u64_changed=40/40`（仅因“有编辑 vs 无编辑”导致 active 列表不同）。即同一块内不同格编辑可得到相同 u64 `state_hash`；`hash_equals` 用作逐 tick 失步定位时有块级盲区（权威校验靠 keyframe/终态 `world_hash` 与 `suite.state_hash`）。
- 建议（非阻断）：在 `refresh_active()` 之后、`clear_all_dirty()` 之前折叠**本 tick dirty 格集合**（`chunk.has_dirty()`/dirty 位图或逐 dirty 格 `(x,y,cell)` 的轻量摘要；读档后 dirty 已在 `assemble` 清零，后续 tick 的 dirty 即本 tick 编辑，天然 load 一致）；或至少把 `fold_tick_state` 的“touched”改为按 tick 的 revision 增量/脏位，并把报告 §2.2/§4-6 改为“块级活动轨迹 + 采样轻量摘要；全图事实以 `world_hash` 为准”。

### 1.4 `HashCadence::Every(400)` 与 `Keyframe`（tick 0 等）— **合规**

- `wb_save::HashCadence::default() == Every(DEFAULT_WORLD_HASH_INTERVAL=400)`（`world_hash.rs:111,133-149`）；`due(tick, _)` 为 `tick % 400 == 0`，故 tick 0 是 keyframe（`real_driver.rs:659-679`）；实测 400 tick 场景 1 次（tick 0）、401 tick 2 次（0/400）、1000 tick 3 次、10000 tick 25 次（0..9600），与报告 §4-8 一致。符合 R0 `C-02/SYS-0086` / M-08-2“全图 `world_hash` 低频（默认 400 tick 或命令驱动），禁止每 50 tick 全图”的语义（`HashCadence::Every(50)` 未被使用）；tick 0 作为初始基线 keyframe 未被 R0 禁止（且报告已披露 tick-0 keyframe 与终态不同因 `meta.tick` 入 `world_hash`）。
- **口径备注（P2-15）**：R0 `SYS-0086`/`TYPE-17` 规定轻量 `StateHash` 每 50 tick 或批次后；本驱动**每 tick**调用 `state_hash_light` 构造逐 tick 轨迹（10.8–12 µs/次），每 50 tick 才写 `StateHashLight` 事件；`Scheduler` 中 `SYS-0086 HASH`（50 tick）仍只被计数未执行。作为驱动级确定性轨迹扩展可接受，但应在报告/注释明确“每 tick 轻量采样是 RealDriver 诊断轨迹，不是 `HASH` 系统替代；接业务系统后 `HASH` 仍按 50 tick”，避免后续误读。
- **M-14 单源（P2-15）**：`SHARED_CONTEXT` §15（M-14）规定哈希纯类型单源 `wb_api`、实现单源 `wb_world::hash`，`wb_save` 不再自建同名 `HashCadence`/`StateHash`。本分支基线 `e557e4f` 尚未迁移（`wb_save` 自持 `HashCadence`/`StateHash`/`world_hash`/`state_hash_light`），`real_driver.rs:42-45` 从 `wb_save` 导入；M-14 落地时需把导入切到 `wb_api`/`wb_world::hash`（属迁移任务，不阻塞本分支）。

### 1.5 `--save` / `--load` 续跑一致性（P1-1 / P1-2）

- **能证明的部分**：`--save` 后 `--load --ticks 0` 的 `suite.world_hash`、`suite.state_hash`（light 32 B）、`content_hash`、`land_cells`/`sea_cells`、`tick=39`、`gen_version=2` 与存档前相等；二次写档→载入仍等（测试 #5 通过，本审校 CLI 复验）；`world_hash` 相等因存档往返保留 `WorldMeta`（`world_id`/tick/epoch/seq/seed/highwater/content_hash）与热层/暖层；`state_hash_light` 相等因 `meta.tick` 恢复一致。
- **P1-1（load + commands 分叉）**：`apply_command` 用 `self.commands_applied + 1` 作为 `pick_cell` 的 `seq`（`real_driver.rs:492` 调用、:307-317 `pick_cell`），`commands_applied` 是运行期计数、载入后从 0 起；`meta.seq` 从未随命令更新（恒 0，`--load` 后 `next_seq = meta.seq+1 = 1`）。探针（512²/135）：连续运行在 tick 2/10/20 发 `Power{Lightning}`，tick 5 存档后续跑：
  - 连续：tick 10 `edit=set_fire(458,207,Burning)`；载入续跑：tick 10 `edit=set_fire(498,244,Burning)` → `world_hash_eq=false`、`light_eq=true`（采样未命中）、`u64_eq=false`。
  - 即存档前有命令时，载入后同 tick 命令落在不同格，**世界状态真实分叉**；无存档前命令时（`commands_applied` 两边同为 0）才一致。报告 §4-4 称“连续运行与载入续跑的世界哈希与轻量 StateHash 一致”仅对无命令场景成立；open #9 仅写“轮子/命令累计计数为载入后自起点计数”，低估为“计数”问题。
  - 修法：① `apply_command` 使用队列返回的 `api.seq`（`drained` 的 `Command.seq`）作 `pick_cell` 的 seq，并去掉 `commands_applied+1` 依赖；② 提交命令时推进 `meta.seq`（或新增持久化计数），`--save` 随段 5 `clock_rng_root.seq` 入档、`init_from_save` 恢复 `next_seq`/已用序号；③ 若短期不做，至少在 `--load` + `--commands` 组合时于 stderr/notes 明确警告“命令落点按载入后序号重算，不保证与连续运行一致”，并加测试锁定现状。
- **P1-2（时间轮脉冲续排 + 测试窗口）**：`fresh_sim_parts(start_tick)` 在 `start_tick + 25` 排首个脉冲（`real_driver.rs:199-202`）；`init_from_save` 传 `start_tick = meta.tick + 1`（:797）→ load@40 首脉冲 65，而连续运行脉冲在 25/50/75…。探针：
  - load@40 续跑 20 tick（实际 40..59）vs 连续 60 tick：`world_hash_div=None`、`light_div=None`（`wake_chunk` 只改 active 标志，不改格值/暖层），但 `active_chunks_total`/`wheel_popped_total` 自 tick 40 起不同（累计起点差），且自 tick 50 起连续有脉冲而载入无（tick 59：载入 `active_total=0`/`wheel=0` vs 连续 `18`/`2`）；load@10 续跑 20 tick 同样在 tick 25 后 active/wheel 分叉。
  - CLI 实测 load@40+6 vs 连续 46：`suite.world_hash` 与 `suite.state_hash` 相等、`tick=45` 相等，但 `active_chunks_peak` 0 vs 9、`active_chunks_total` 0 vs 9、`wheel_popped_total` 0 vs 1、`world_hash_count` 0 vs 1、`world_hash_fold` 0 vs 5452333930602032519、`scheduler_due_total` 344 vs 2637、`state_hash`（u64）不同。测试 `tests/real_driver.rs:729-800` 只比较 `world_hash`/`suite.state_hash`/`tick` 与 8 个指标（seed/size/gen_version/gen_t/cells/land/sea/deferred），其注释 :784“其余一致”不实，报告 §5 #6“全部非起点累计指标相等”不实。
  - 修法：① 让脉冲按绝对 tick 对齐：`next_pulse = ((actual / PULSE_PERIOD_TICKS) + 1) * PULSE_PERIOD_TICKS`（fresh/load 同一公式；初始脉冲可直接由 `step` 首次需要时按绝对 tick 派生，或 `assemble` 排 `((start_tick-1)/25+1)*25`），使 load 后续跑与连续运行在脉冲 tick 上一致；② 长期按 R0 `C-03/SAVE-16` 把时间轮在途 `ScheduledOp` 持久化并在读档重建（段 16C，`wb_save`/`wb_sim` 范围）；③ 测试改为跨脉冲窗口（如 load@40 + 20 tick，或 load@10 + 30 tick）并比较 `active_chunks_total`/`active_chunks_peak`/`wheel_popped_total`/`WheelEvent` 序列与逐 tick u64 轨迹（在 ①/② 修复后），同时新增“存档前有命令 + 载入后继续命令”的连续等价用例；④ 在修复前把报告 §4-4/§5 #6 的结论限定为“无命令、且续跑窗口不跨脉冲 tick 时，`world_hash`/轻量 `StateHash` 相等；active/wake 调度与命令落点不保证等价”。

### 1.6 `suite` / `BenchReport.gen_ms` 扩展与旧 JSON schema 兼容性

- `MetricsReport.suite: SuiteInfo`（`report.rs:570-571, 578-640`）与 `BenchReport.gen_ms`（`report.rs:1229-1231, 1344`）均为**追加字段**；`check_required_report_fields` 未改（不要求 `suite`/`gen_ms`）；旧 `tests/cli.rs` 30 项全部通过（含 `version` 含 `driver=toy`/`schema_version=1`、`metrics.json` 必填键、toy 文案）；`SCHEMA_VERSION` 保持 1。对“忽略未知字段”的旧读者向后兼容；对严格 schema 校验器（`additionalProperties:false`）或按 I4 报告 §6.2 字段清单逐键比对的工具会多出字段。**建议（P2-13）**：在 `docs/I4_WBHEADLESS_REPORT.md` §6.2 / `14` §4.4 或本报告登记 `suite`、`BenchReport.gen_ms`、manifest `suite/save_bytes/save_path/load_path` 为 v1 追加字段（或待 R0/14 确认后升 `schema_version`）；`manifest.files` 在 `--save` 指向 out 目录外时把绝对路径加入 `files`（`runner.rs:432-441`），建议 `files` 只列 out 目录内文件、外部路径单列 `save_path`。
- toy 驱动下 `suite` 为零值对象（driver `"toy"`、hash 空串等），`MetricsReport` 字段齐全；`BenchReport.gen_ms` 在 toy 下为 `D::init` 墙钟实测非零（本审校 `bench --driver toy --profile small --size 512 --ticks 5 --warmup 1` 得 `gen_ms=0.0035`），与 `report.rs:1229` 注释“toy 恒 0”及报告 §2.1 不一致（P2-3）。

---

## 2. 检查项 2：toy 默认行为兼容 — **PASS（附 P2）**

- `parse_scenario_args`/`parse_bench_args` 默认 `driver="toy"`（`cli.rs:312, bench.rs:99`）；`--driver` 仅接受 `toy|real`（大小写不敏感、trim；`cli.rs:191-199`），非法值 `--driver bogus` 在 scenario/bench 均退出 1（测试 #8 + 本审校 CLI 实测 `exit=1`、stderr 含 `expected toy or real`）。
- 既有 `tests/cli.rs` 30 项零改动全过（本审校复跑 30 passed）。`version` 输出保留 `schema_version=1`、`driver=toy` 子串并追加 `drivers=toy,real`；`list` 的 drivers 行更新（旧精确字符串若被外部脚本匹配会变化，属可接受文案更新）；`USAGE` 增 `--driver/--save/--load`（scenario）与 `--driver/--save`（bench）。
- toy 的 `notes`（`runner.rs:639-...` toy 分支与原 3 条逐字一致）、`invariants`（`build_invariants` toy 走 `Invariants::placeholder` 不变）、`data_hash/content_hash/rule_hash`（`extras` 默认空 → 原 FNV-1a 占位公式不变）、`manifest` 原字段不变（仅追加 4 字段）、`metrics.json` 原字段不变（仅追加 `suite`）。`--dual`、`--commands`、`--asserts`、checkpoints、退出码 0/1/2 均未变。
- 小瑕疵：`bench --driver toy --save <file>` 不报错（exit 0）、不写文件，把错误文本塞进 `fixture_path`（`bench.rs:296-335`），与 `scenario` toy `--save` 退出 1 不一致（P2-4）；`BenchReport.gen_ms` toy 非零（P2-3）。

---

## 3. 检查项 3：边界与错误路径 — **PASS（附 P2）**

本审校以 release 二进制实测（临时目录，已清理）：

| 用例 | 命令要点 | 结果 |
|---|---|---|
| 基本真实运行 | `scenario t1 --driver real --seed 135 --size 512 --ticks 10 --json` | exit 0；`status=pass`、`driver=real`、`hash=0x9def09c6fa65a6bd`、`suite.gen_ms=172.09`、`world_hash_count=1`（tick 0）、`metrics` 24 键、`data_hash=5514cfc8…`、`content_hash=5fc84003…`、`land=121736/sea=125825`；`trace_events=13`（1 Keyframe + 1 TickMilestone + 10 StateHash + 1 StateHashLight） |
| `--ticks 0` | 同上去掉 tick | exit 0；`tick=0`、`trace_events=0`、`step_ms` 全 0、`elapsed_ms=0`、`world_hash_count=0`、`hash=0x5506f0996a64482e`（init 轨迹） |
| 1024² 冒烟 | `--size 1024 --ticks 1` | exit 0；`chunks_total=1024`、`gen_ms=1033.5`（高负载）、`world_hash_count=1`；tick 0 step **39.29 ms**（keyframe `world_hash` 主导） |
| 2048² 冒烟 | `--size 2048 --ticks 2` | exit 0；`chunks_total=4096`、`gen_ms=3533.4`（高负载；worldgen 报告 OC 中位 2971 ms 量级一致）、tick 0 step **81.51 ms**（keyframe），tick 1 0.135 ms；`content_hash=c9dc1cce…`；总墙钟 3.86 s |
| 未知风格 | `--style Bogus` | exit 0；回退 Watershed（`style_id=1`、`land=137824/sea=109408`），`notes` 末条 `driver note: unknown style \`Bogus\`; fell back to watershed` |
| `u64::MAX` 种子 | `--seed 18446744073709551615` | exit 0；顶层 `seed=18446744073709551615`（u64），但 `metrics[].seed = -1`（`seed as i64`，`real_driver.rs:696`）——与顶层不一致（P2-11，pre-existing i64 指标口径）；`data_hash` 仍 `5514cfc8…` |
| 非法尺寸 | `--size 100` / `--size 64` | CLI 解析即拒：exit 1 `invalid value ... expected 512, 1024 or 2048`；`ScenarioFile::validate` 同样只允许 512/1024/2048（`scenario_file.rs:256-260`）→ `RealDriver::init` 的非法尺寸回退分支（`real_driver.rs:391-399`）从 CLI/场景文件不可达（仅库调用） |
| `--load` 缺文件 | `--load nope.wbs` | exit 1；`error: failed to read load file ... (os error 2)`，stderr 明确 |
| `--load` 坏档 | 非 WBSV 字节（测试 #8） | exit 1 |
| toy + `--save` | `scenario ... --save s.wbs`（默认 toy） | exit 1；`driver \`toy\` does not support --save (use --driver real)`；不生成文件 |
| toy + `--load` | `scenario t11 --load <real save>`（默认 toy） | exit 1；`driver \`toy\` does not support --load (use --driver real)` |
| `--save` 含 `..` | `--save <dir>/../x.wbs` | exit 1；`path ... contains \`..\` and escapes its root` |
| `--save` == `--out` | `--out D/t9 --save D/t9`（目录不存在） | exit 1，但报错为 `failed to create out dir ... (os error 183)`：先因 `--save` 在 out 路径写了**文件**，随后 `write_outputs` 建目录失败——应在运行前拒绝 `save_path == out_dir`（P2-11） |
| `bench --driver real --profile all --size 512 --ticks 10 --warmup 2` | 四档包装 | exit 0；`{"schema_version":1,"reports":[4]}`，四份均 `driver=real`、`gen_ms>0`、`tick=11`、`world_hash_count=1` |
| `bench --driver toy --save` | toy + save | exit 0；不写文件；`fixture_path=<save-error:driver \`toy\` does not support --save (use --driver real)>`（P2-4） |
| 未知 `--driver`（bench） | `bench --driver bogus` | exit 1（测试 #8） |

其他边界观察（P2-11）：`init` 的 worldgen 失败回退（`real_driver.rs:408-424`）把 `data_hash_known` 置 `true`、`data_hash`/`content_hash` 为 32 字节全零 → 报告会输出 64 个 `0` 而非占位/空；`--load` 忽略 `--seed`（用存档 `world_seed`，合理但未在 notes/报告说明）；`--load` 时命令 `tick` 按续跑**局部** tick 匹配（`runner.rs:391-397`），与 `TraceEvent.tick`/`StepReport` 的绝对 tick（`tick_offset+tick`）不同口径，断言 `FirstDivergence.tick` 用 `params.ticks`（局部）——见 P2-10；`--ticks` 上限 `MAX_TICKS=10_000_000`（`scenario_file.rs:14`，pre-existing），10M tick 真实驱动约 250 s+ 无进度/上限提示；`set_fire` 不校验格是否为水/合法性（最小占位语义）。

---

## 4. 检查项 4：性能基准复核与 keyframe P95 裁决建议 — **PASS（附 P2）**

### 4.1 本审校复跑（Win11 x86_64 / rustc 1.100.1 / release+D-10 overflow-checks / 单线程）

审校期间机器有并发构建负载；run1 在刚完成编译后（噪声最大），run2/run3 较安静。提交 `results/realdriver_run{1,2,3}.txt` 与报告 §6 表逐值吻合（本审校已核：gen 147.71/157.56/157.63 ms、1000 tick 25.954/28.858/29.002 ms、10000 tick 228.810/255.729/306.615 ms、`world_hash` 4475.60/4781.30/4941.00 µs、`state_hash_light` 10.80/20.40/18.90 µs、save 12.46/13.85/13.69 ms）。

| 项 | 提交中位（run1/2/3） | 本审校 run1（高负载） | 本审校 run2（较静） | 本审校 run3 | 结论 |
|---|---:|---:|---:|---:|---|
| gen 中位 ms | 147.71 / 157.56 / 157.63 | 292.45（[227.2, 292.5, 364.1]） | **172.75**（[167.2, 172.8, 181.4]） | **158.77**（[157.8, 158.8, 178.2]） | 安静轮与提交差 +1%～+10%，与 worldgen 报告 512² OC 中位 180.4 ms 同量级；可复现 |
| 1000 tick total ms | 25.954 / 28.858 / 29.002 | 64.175 | **29.080** | 35.857 | run2 与提交 run2 差 +0.8%；可复现 |
| 10000 tick total ms | 228.810 / 255.729 / 306.615 | 426.888 | **262.211** | 416.726 | run2 与提交 run2 差 +2.5%；可复现 |
| 空转 µs/tick（10000 mean / p50 / p95 / p99） | 22.50/11.30/13.40/21.30（run1） | 40.25/23.8/32.5/47.4 | **25.86/13.0/16.9/23.6** | 42.26/25.2/36.6/57.0 | run2 一致；负载下最高约 2× |
| `world_hash` 单次 µs | 4475.60 / 4781.30 / 4941.00 | 7794.00 | **4621.80** | 8546.00 | run2 与提交差 +3.3%；可复现 |
| `state_hash_light` 单次 µs | 10.80 / 20.40 / 18.90 | 29.70 | **12.00** | 37.60 | run2 一致；可复现 |
| 写档 B / ms | 1319587 / 12.46, 13.85, 13.69 | 1319587 / 13.92 | **1319587 / 13.46** | 1319587 / 23.15 | 字节数逐字节同；耗时一致 |
| 确定性金值 | 3 次同值 | 同 | 同 | 同 | **逐字段一致**（见 §1.2） |

**结论**：提交基准数字可复现（安静条件下差 ≤10%，噪声内）；报告未夸称达标（“仅记账，不判超”），对“当前无业务系统 ≠ 满负载达标”有明示。审校补充 1024²/2048² 冒烟（§3）：gen 1.03 s / 3.53 s（高负载）、tick 0 keyframe 39.3 ms / 81.5 ms、2048² 2 tick 总 81.6 ms（几乎全为 keyframe）——把报告 open #6“1024²/2048² 未测”至少推进为“可运行、成本量级已知”。

### 4.2 基准口径小项（P2）

- `bench_real.rs:115-140` 的 1000 tick `per_tick_us` 含 tick 0/400/800 三个 keyframe（约 13.5 ms 占 1000 tick 总 29 ms 的近一半）；`idle_1000` 均值 25.9–29.0 µs/tick 是“含 keyframe 摊薄”口径，非 keyframe tick 均值约 13 µs（≈ `state_hash_light` 11–12 µs + 调度/时间轮/预算 ~2 µs）。报告 §6 对 P99 不含 keyframe 有说明，但建议在表中加注“1000/10000 tick 均值含 keyframe 摊薄；非 keyframe tick 均值 ≈13–15 µs”。
- 报告 §6 “10000 tick ... P99 21.3/22.8/53.7 µs（含 25 次 keyframe 的均值摊薄）”：均值含 25 次 keyframe 正确；9000 样本中 keyframe 22 次（0.24% < 1%），P99 实际不含 keyframe，措辞宜分开（P2-14）。
- `stats()` 最近秩分位（`ceil(p/100*n)`）与 13 §8.3 一致；`gen` 取 3 次中位；`world_hash`/`state_hash_light` 3 次中位无预热（run1 偏慢）；`save` 仅 1 次计时；均为记账口径，可接受。

### 4.3 keyframe tick 4.48 ms 是否计入 P95 — **裁决建议**

**建议：keyframe tick 不计入 `GATE-09` 的单步 P95/P99 门禁，但必须单列报告并按 400 tick 摊薄记账；1024²/2048² 在实时游玩前必须分帧/后台化/增量。**

依据与数据：
1. R0 `C-02/SYS-0086`（v0.3.1 M-08-2）已明确：全图 `world_hash` 低频（默认 400 tick 或命令驱动），禁止每 50 tick 全图（实测 1024²≈23.2 ms、2048²≈93.7 ms，会致帧尖峰），并写明“**不计入 GATE-09 P99**”。本审校实测 512² 4.48–4.62 ms、1024² 39.3 ms（高负载）、2048² 81.5 ms（高负载）与 R0 量级一致。
2. 512² 单次 `world_hash` ≈4.5 ms 已超 `PB-01` 单步 P95 ≤2 ms（P99 ≤4 ms）设计目标；但每 400 tick 一次，摊薄 11.2 µs/tick（占 0.25% 样本）。在 1000/10000 tick 场景 P99 自然不含它（top 0.3%/0.24%），在**短场景**（如 10 tick 实测 `step_ms.p95=5.0069 ms`、401 tick 含 tick 400）会直接进入 P95/P99；若不排除，短场景/基准口径会被单次 keyframe 主导，无法反映真实每 tick 成本。
3. 但**不能因此当它不存在**：10 Hz 墙钟 100 ms/tick 下，512² 4.5 ms 尚可；1024² 23–39 ms 占 23–39%；2048² 82–94 ms 已接近/超过单 tick 墙钟预算，且是 2048² 单步 P95 ≤8 ms 的 10×。`wb_app` 实时游玩/锁步/回放若在同一模拟线程同步做 keyframe，会造成明显卡顿与（联机）超时。
4. 落地建议：① `bench`/`scenario` 报告把 keyframe tick 的 step 时间单列为 `keyframe_ms`（或 `world_hash_ms`）并注明 `world_hash_count`、摊薄 µs/tick；P95/P99 统计剔除 `HashCadence` 到期 tick（并在报告注明剔除规则与样本数）；② 保留“全图 `world_hash` 平均摊薄成本 + 单次成本”两项预算检查（如单次 `world_hash` 预算 512² ≤5 ms / 1024² ≤25 ms / 2048² ≤100 ms 或按分帧预算）；③ 1024²/2048² 接入 `wb_app` 前，把 `world_hash` 改为分帧/增量（例如按块哈希缓存 + 每 tick 预算 0.5–1 ms 分片，或放到独立哈希线程/阶段 8 `Publish` 子步，按 `C-04` 预算与 `DEG` 规则），并评估 `wb_core::blake3`（main 已合入 `i1-wbblake3`，~900 MiB/s）替换 `wb_save` 自写标量 BLAKE3 的收益（M-14 单源）；④ 评估 tick 0 keyframe 是否必要（gen 已有 `content_hash`，512² 4.5 ms / 1024² 23 ms / 2048² 94 ms 的启动尖峰）；若保留，基准同样按 keyframe 单列。

---

## 5. 检查项 5：API / 分层可维护性 — **PASS（附 P2）**

- **只读公开 API、无越权**：`real_driver.rs` 仅使用 `wb_world::{WorldMap, chunks/chunk.revision/active_chunks/clear_all_dirty/refresh_active/wake_chunk/set_fire/set_moist/cell/cells_row_major/width/height/chunk_count/chunks_x/chunks_y}`、`wb_sim::{Scheduler/DefaultTimingWheel/CommandQueue/BudgetGuard/power_command/...}`、`wb_save::{world_hash/state_hash_light/SaveBuilder/SaveReader/HashCadence/STATE_HASH_INTERVAL/DOMAIN_SIM/WorldMeta}`、`wb_core::{StateHasher/Tick/fnv1a_64/mix64}` 的公开接口；无 `pub(crate)`/私有字段访问。`#![forbid(unsafe_code)]`（`lib.rs:57`，`main.rs:6`）；改动文件 `unsafe` 扫描仅命中该属性；零新增外部 crate（`wb_headless/Cargo.toml` 未改，仍 7 个 workspace 内部依赖）。
- **pub 面与文档**：`pub mod real_driver` + `pub use RealDriver`；`RealDriver::{width,height,tick,world,meta,note}` 与 `parse_style`、`DriverExtras` 全部字段、`SuiteInfo`、`SimDriver::{extras,write_save,init_from_save}` 默认方法均有文档注释；`parse_style` 未在 crate 根再导出（可从 `wb_headless::real_driver::parse_style` 访问，nit）；`lib.rs:89-95` 的“其余为 I0 占位 crate 的编译边，待 wb_sim/wb_save 合并后接入”注释已过时（`wb_sim`/`wb_save` 已实际使用，`wb_data`/`wb_path` 仍 `use … as _`）；`phase_due_counts` 只累加未暴露（可入 `metrics` 作为 8 阶段证据）。
- **SimDriver trait 与 `wb_app` 复用/替换**：trait 设计干净（`init/step/state_hash/metrics/driver_name` + 带默认实现的 `extras/write_save/init_from_save`），toy 无需改动；`RealDriver` 与 trait 位于 L4 `wb_headless`。按 R0 `C-03/CRATE-13/14`，`wb_app` 允许依赖 `wb_core/wb_api/wb_sim/wb_save/wb_render`（+可选 mod/net/narrative），**不含 `wb_headless`** → `wb_app` 不能直接依赖 `wb_headless::RealDriver`/`SimDriver` 复用。若 `wb_app` 要复用同一真实驱动，需把“世界+调度件+哈希/存档”的装配（或 `SimDriver`/`RealDriver` 本体）下沉到 `wb_sim`（或新建 `wb_sim::Simulation` facade），`wb_headless` 只保留 CLI/报告；否则 `wb_app` 会重复一套逻辑（正如 `feat/i6-pipeline-roundtrip` 审校 INBOX 已指出的“重复实现”风险）。建议主进程裁决归属（`wb_sim` 新增 `Simulation` 组装 + `wb_headless`/`wb_app` 共用）。
- **编辑路径**：`apply_command` 直接 `WorldMap::set_fire`/`set_moist`（合法唯一写入口，bump revision/dirty/active），但绕开了命令执行器/业务系统；当前 `main`（`d422a0c` 起）已合入 `wb_world::edit`（`WorldMap::edit`/`EditState`/19 种 `EditOp`/`EditLog`/`pending_hydro`）→ 合并后应把命令/脉冲的编辑改走 `wb_world::edit::apply`（获得不变量强制、`EditLog`、`EditEffect`，并为将来 `undo`/`rehydro` 铺路），或等 `wb_sim` 统一命令执行器接入（open #1/#3 的归属应更新：`wb_world::edit` 已在 main，不再是“缺失”）。
- **`DriverExtras.save_bytes` 死字段（P2-7）**：`driver.rs:218` 定义“本次运行写出的存档字节数”，`RealDriver::extras()` 恒填 0（`real_driver.rs:771`）；`runner.rs:542` 与 `bench.rs` 均用局部 `saved_bytes`，该字段从未被消费。应删除或由 runner 回填。
- **`extras()` 成本（P2-9）**：`real_driver.rs:754` 每次调用都重算全图 `world_hash`（实测 512² 5.06 ms、`extras()` 总 5.06 ms；按 M-08-2 量级 1024²≈23 ms、2048²≈94 ms），`runner`/`bench` 各调用一次（在计时区间外，不影响 `step_ms`/`elapsed_ms`，但 `bench --profile all` 会在每档尾部叠加一次全图哈希，2048² 两档约 +0.2 s）。可缓存 `(tick, world_hash)`（`last_world_hash` 已有但仅 keyframe 时写入）或仅在需要终态 `world_hash` 时计算；至少文档注明。
- **toy/real 分支风格**：`runner.rs`/`bench.rs` 以 `driver_name == "real" || !extras.world_hash.is_empty()` 判分支、`cli.rs` 以 `args.driver.as_str()` 分发，简单直接；`SimDriver` 增加方法用默认实现，兼容性好。

---

## 6. 检查项 6：open 事项评估（优先级与归属）

| open 项 | 本审校评估 | 优先级（V0 视角） | 建议归属 |
|---|---|---|---|
| 1. 业务系统未接入 8 阶段（Scheduler 仅计数；命令语义占位） | **真实但属本任务“最小驱动”范围外**；main 已有 `wb_sim::{life,econ,ai,poli,story}`，缺统一 `Simulation`/`SystemExecutor` 组装与 `wb_api::CommandKind` 扩展。 | **V0 关键路径阻塞**（没有它真实驱动不产生世界演化） | `wb_sim`（`Simulation` 组装 + 命令执行器）+ `wb_headless` 接入；另立任务，不应塞回本分支 |
| 2. `wb_data`/内容未加载 → `rule_hash` 占位；命令字符串名 | `wb_data` 已在 main（I2）合入；`rule_hash` 应由 `wb_data::hash` 提供；`ScenarioFile::Command` 仍字符串占位（14 §4.3 既有）。 | V0/V1（`rule_hash` 为 `MetricsReport` 必填，现为占位） | `wb_data` + `wb_headless` 后续集成任务 |
| 3. `wb_world::edit` 统一入口缺失；`WorldMap::clear_active()` 缺失 | **`wb_world::edit` 已在 main（`d422a0c`，`WorldMap::edit`/`EditState`/19 `EditOp`）**——合并后本项只剩 `clear_active()`（二段刷新规避可用，但建议 `wb_world` 暴露 `clear_active()` 或 `refresh_active` 文档化）。 | P2（非阻塞；编辑迁移属 V0 质量） | `wb_world`（`clear_active`）+ `wb_headless` 合并后迁移到 `wb_world::edit` |
| 4. `wb_save` 18D 无 `data_hash`/`style`；段 11/16 无时间轮在途项/命令 seq | **含 P1-1/P1-2 根因**；R0 v0.3.1 T-12 已定 18D `gen_meta`（`WorldHeader` 生成参数，入 `data_hash`）与 `resources`，R0 `SAVE-16C` 已定 `ScheduledOp` 入档并由其重建时间轮。`wb_save` 落后于 R0。 | **V0 关键路径**（save/load 续跑等价/回放依赖） | `wb_save`（段 18D `gen_meta`/`data_hash`/`style`、段 16C `ScheduledOp`、段 5 `seq`）+ `wb_sim`（CommandQueue 恢复接口）+ `wb_headless`（使用 `api.seq`、恢复 `next_seq`/`commands_applied`） |
| 5. `world_hash` keyframe 成本（4.48 ms@512²；1024²/2048² 更大） | 见 §4.3 裁决建议：不计入 GATE-09 P95/P99（R0 `SYS-0086` 已述），单列；大图实时前需分帧/增量/后台化；`wb_save` 自写 BLAKE3 切 `wb_core::blake3`（M-14 单源）待评估。 | 512² 非阻塞；**1024²/2048² 接入 `wb_app` 实时前为阻塞** | 主进程裁决 + `wb_save`/`wb_headless`（指标口径）+ `wb_sim`/`wb_app`（调度分帧） |
| 6. 未测档位（1024²/2048²、8 线程、`--profile all`、RSS、`phase_ms_p95`、`alloc_per_step`） | 本审校已冒烟 1024²/2048²/`--profile all --size 512`（可运行，数字见 §3/§4）；8 线程/长时间 RSS/阶段计时/分配采样仍缺。 | P2（性能台账） | `i6-perf-regress` / `wb_headless` 基准任务 |
| 7. `wb_app` 截图 | 无头运行器无截图能力，`screenshots[]` 仍 `screenshot_missing` fail（既有守卫）。 | 非本分支；V0/V1 视图任务 | `wb_app` |
| 8. L2 跨平台 | 仅 Windows x86_64；worldgen 用 `f64`、`wb_save` 自写 BLAKE3。 | P2（CI 双平台） | CI/确定性任务 |
| 9. `--load` + `--commands`（seq 重启） | **实际导致世界分叉（P1-1）**，不止“计数自起点”；且命令 `tick` 为续跑局部口径（P2-10）。 | **V0 正确性**（回放/续跑） | `wb_headless`（用 `api.seq` + 恢复计数）+ `wb_save`（段 5 seq）+ 测试 |
| 新增：`--load` 后 `style_id` 不往返、`data_hash` 占位未披露 | 见 P2-1/P2-2 | P2（V0 报告可信度） | `wb_headless`（notes/样式来源）+ `wb_save`（18D `gen_meta`） |
| 新增：M-14 哈希单源迁移 | `real_driver.rs` 从 `wb_save` 导入 `HashCadence/StateHash/world_hash/state_hash_light` | P2（随 M-14 迁移） | `wb_save`/`wb_world::hash`/`wb_api` + `wb_headless` 改导入 |

---

## 7. 门禁复跑与复核命令（临时 detached worktree @ `85b060b`，已清理）

```bash
export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' \
       CARGO_TARGET_DIR='E:\rust\target-review-realdriver'
cd E:/新worldbox项目调查/game-worktrees/review-i6-realdriver-tmp   # 临时 detached worktree，审校后已 remove
cargo fmt --all -- --check                                      # 退出 0（FMT_OK）
cargo clippy --workspace --all-targets --locked -- -D warnings  # 退出 0，0 warning（含 examples/tests）
cargo test --workspace --locked                                 # 全绿：见下
```

1. `cargo test --workspace --locked`：`wb_headless` lib **56**、`tests/cli` **30**、`tests/real_driver` **10**、doctest **1**；其余：`wb_core` 120 + 4+3+2+5 属性 + doctest 6；`wb_world` 134 + 5 + 10 + doctest 2；`wb_sim` 164（1 ignored）+ 1；`wb_save` 53 + 10 + doctest 2；`wb_path` 64；`wb_api` 12 + 1；`wb_data`/`wb_mod`/`wb_net`/`wb_narrative`/`wb_render`/`wb_app` 0；**0 failed**。
2. `cargo build --release -p wb_headless --locked --examples` + `bench_real.exe` ×3（输出至 `E:\rust\target-review-realdriver\review_runs\run{1,2,3}.txt`，已清理）：数字见 §4.1；确定性金值三次一致且与提交 `results/realdriver_run1..3.txt` 逐字段一致。
3. CLI 冒烟/边界（release 二进制，`review_cli` 临时目录已清理）：见 §3 表（基本/ticks 0/1024²/2048²/style bogus/seed u64::MAX/缺档/坏档/toy save/load/`..`/save==out/bench profile all/toy bench save）。
4. 临时探针 `examples/review_probe.rs`（仅存在于临时 worktree，已删除）：init/load 后 `revision=1024`（256 块）；load@40+20 vs 连续 60（`world_hash_div=None`、`light_div=None`，`active_total`/`wheel` 自 tick 50 分叉）；load@5+命令 vs 连续（`world_hash_eq=false`，落点 458,207 vs 498,244）；40 次单格编辑（`light_changed=0`、`world_changed=40`、`u64_changed=40`）；同块两不同编辑（`world_eq=false`、`u64_eq=true`）；`extras()` 成本 5.06 ms（512²）。
5. 清理与只读核验：`git worktree remove --force review-i6-realdriver-tmp` → `git worktree list` 无残留；`i6-realdriver` worktree `git status --short` 为空、HEAD `85b060b`；`game` 仓库 `main` 未被改动（审校期间推进到 `6164961`）。

---

## 8. 检查项 8：报告与实现/结果一致性

| 报告条目 | 核对结果 |
|---|---|
| §1 交付物表（文件/内容） | 13 文件与 `git show --stat` 一致；`real_driver.rs` 写“~880 行含 6 单测”，实际 **1044 行**（含 6 单测 225 行，非测试 ~819 行）→ 小笔误（P2-14） |
| §2 链路/§2.1 字段映射/§2.2 哈希口径 | 流程、字段来源、`metrics[]` 24 键、`suite` 12 字段与代码一致；§2.2“触碰块集合（`revision()!=0`）”描述的是代码，但未说明其恒为全部块（见 P1-3）；§2.2“不含命令序号…保证 `--load` 后同起点确定性一致”对无命令场景成立，对“存档前有命令”不成立（P1-1） |
| §3 CLI 表 | 与 `cli.rs` 一致；实测 `--save`/`--load`/`--driver` 行为、退出码、`toy` 拒绝与报告一致 |
| §4-1…§4-9 适配点 | §4-1（无 `WorldMap::edit`）在分支基线 `e557e4f` 属实，但当前 main 已有 `wb_world::edit`（合并后更新）；§4-2（无 `clear_active()`）属实；§4-3（18D 无 `data_hash`）属实；§4-4（时间轮重排/续跑一致）**过强**（P1-2）；§4-5（业务系统未接入）属实；§4-6（采样盲区 + u64 折叠解决）**过强**（P1-3）；§4-7（`data_hash` 不含 seed）实测属实（seed 135/136/`u64::MAX` 同值）；§4-8（tick 0 keyframe）实测属实；§4-9（rule_hash 默认/highwater 全零/往返相等）属实 |
| §5 测试列表 | 6 单测 + 10 CLI 集成名称/断言与 `tests/real_driver.rs` 一致；但 #6 称“全部非起点累计指标相等”不实（`active_chunks_peak/total` 等不同，§1.5）；#1 注释 `tests/real_driver.rs:229` 写“0,25,…,375 = 16 次”，断言 `:234` 为 15（实际脉冲 25..=375 共 15 次）→ 注释错（P2-14）；单测名 `real_driver_unknown_style_and_small_size_fallback_note` 的 size 回退未真正测试（`real_driver.rs:1032` `let _ = params`） |
| §6 基准表 | 与 `results/realdriver_run{1,2,3}.txt` 逐值一致（本审校核对）；“对照 I6_WORLDGEN_REPORT ~180 ms 量级一致”与当前 worldgen 报告 512² 中位 180.4 ms 吻合；P99/均值措辞小瑕（§4.2）；keyframe 裁决建议见 §4.3 |
| §7 门禁 | 本审校复跑一致（fmt/clippy/test 全绿；56/30/10/1） |
| §8 open | 9 项基本覆盖；需补：load+commands 世界分叉（P1-1）、脉冲续排分叉（P1-2）、`touched` mask 空转（P1-3）、`style_id`/`data_hash` 占位未披露、`active_chunks_p50`/`save_hash`/`extras()` 成本等 |

---

## 9. 问题清单（P0×0 / P1×3 / P2×15）

### P0（阻断）— 0 条

无。

### P1（合并时/合并后立即处理；不阻断编译与门禁）

**P1-1　`--load` + `--commands` 续跑与连续运行世界状态分叉（命令落点依赖未持久化计数）**
- 文件:行：`crates/wb_headless/src/real_driver.rs:307-317`（`pick_cell` 用 `seq`）、`:342-376`（`apply_command`）、`:490-492`（`apply_command(cmd, actual, self.commands_applied + 1)`）、`:239`（`next_seq = meta.seq+1`，`meta.seq` 恒 0）、`:786-817`（`init_from_save` 不恢复计数）；`runner.rs:391-397`（命令按局部 tick 匹配）。
- 证据：探针 512²/135，连续命令 tick 2/10/20 均 `Power{Lightning}`；tick 5 存档后续跑：连续 tick 10 `set_fire(458,207,Burning)`，载入续跑 tick 10 `set_fire(498,244,Burning)`，`world_hash_eq=false`。`--load --commands` 目前静默产出不同世界；报告 open #9 仅称计数重启。
- 修法：`apply_command` 的 seq 改用队列 `api.seq`（或 `meta.seq` 持久化后统一用 `meta.seq`）；提交命令时推进 `meta.seq` 并入段 5 `clock_rng_root.seq`；`init_from_save` 恢复 `next_seq` 与命令计数；补“存档前有命令 + 载入后继续命令 == 连续运行”测试；短期至少在 `--load`+`--commands` 时 stderr/notes 警告并更新报告 open #9。

**P1-2　时间轮脉冲续排以 `start_tick+25` 重锚；续跑测试窗口避开 tick 50 脉冲，报告“== 连续运行/其余一致”过强**
- 文件:行：`crates/wb_headless/src/real_driver.rs:194-206`（`start_tick + PULSE_PERIOD_TICKS`）、`:549-557`（`actual + PULSE_PERIOD_TICKS` 续排）、`:786-817`（load 传 `start_tick = meta.tick+1`）；`tests/real_driver.rs:729-800`（40+6 测试，只比 world_hash/light/8 指标；`:784` 注释“其余一致”）；`docs/I6_REALDRIVER_REPORT.md:107,123`（§4-4/§5 #6）。
- 证据：load@40+20 vs 连续 60：`world_hash`/light 相等但自 tick 50 起 active/wake 分叉（tick 59：载入 `active_chunks_total=0`/`wheel_popped=0` vs 连续 `18`/`2`）；CLI 40+6 vs 46 实测 `active_chunks_peak` 0 vs 9、`active_chunks_total` 0 vs 9、`wheel_popped_total` 0 vs 1、`world_hash_count` 0 vs 1、`world_hash_fold` 0 vs 5452333930602032519、`scheduler_due_total` 344 vs 2637、`state_hash` 不同；load@10+20 同样在 tick 25 后分叉。
- 修法：脉冲按绝对 tick 对齐（如 `next = ((actual / PULSE_PERIOD_TICKS) + 1) * PULSE_PERIOD_TICKS`，fresh/load 同式；初始脉冲按同一公式排），或按 R0 `C-03/SAVE-16` 持久化在途 `ScheduledOp`（段 16C）并在读档重建；测试改为跨脉冲窗口（load@40+20 或 load@10+30）并比较 active/wheel 指标与 `WheelEvent` 序列（及逐 tick u64 轨迹在修复后）；报告 §4-4/§5 #6 限定范围并更正“其余一致”。

**P1-3　`fold_tick_state` 触碰块 mask 空转；u64 `state_hash` 仅块级敏感，报告“解决每 tick state_hash 反映编辑”过强**
- 文件:行：`crates/wb_headless/src/real_driver.rs:101-128`（`:111-121` 遍历 `chunk.revision()!=0`）；`crates/wb_world/src/grid.rs:620-630`（`clear_all_dirty` 不清 revision）；`crates/wb_save/src/terrain.rs:416-471`（读档逐格 `write_cell`）；`docs/I6_REALDRIVER_REPORT.md:82,87,109`（§2.2/§4-6）。
- 证据：init/load 后 256 块 `revision=1024`（恒定）；40 次单格编辑 `light_changed=0/40`、`u64_changed=40/40`（仅有无编辑之差）；同块两次不同编辑 `world_eq=false`、`u64_eq=true`。
- 修法：在 `refresh_active()` 后、`clear_all_dirty()` 前折叠本 tick dirty 格集合（dirty 位图/逐 dirty 格摘要；读档后 dirty 已清零，天然 load 一致）；或把 touched 改为每 tick revision 增量/脏位并重命名；报告改为“块级活动轨迹 + 采样轻量摘要，全图事实以 `world_hash` 为准”。

### P2（记录/后续清理；建议合并前后收尾或登记跟踪）

**P2-1　`--load` 后 `style_id` 不往返（样式未持久化/未从存档恢复）**
- 文件:行：`real_driver.rs:786-817`（`style: params.style.clone()`，`:801`）；`runner.rs:505-543`（`SuiteInfo`）；`metrics` `style_id`（`:698-701`）。
- 证据：`--style Watershed` 存档（`style_id=1`）→ `--load`（默认 `--style Continent`）得 `style_id=0`，notes 未提示；世界本身不变（`content_hash`/`world_hash` 相等）。
- 修法：按 R0 T-12 把 `WorldHeader`/`gen_meta`（含 style）入 18D 并在 `init_from_save` 取用；或 `--load` 时要求/记录 `--style` 并在 notes 注明默认值不代表存档样式。

**P2-2　`--load` 后 `data_hash` 回退占位但 notes 未披露；占位串仍带 `toy:` 前缀**
- 文件:行：`real_driver.rs:758-762`（`data_hash_known=false` → 空串）；`runner.rs:510-513`（空串回退 `placeholder_hash("data", format!("toy:{content_tier}"))`）；`runner.rs:639-...`（real notes 未提 data_hash 占位）。
- 证据：`--load` 输出 `data_hash=e5fc11f5c30d5cd9…`（32 hex FNV-1a 占位，`toy:C1` 派生），notes 无说明；报告 §4-3 有披露但 metrics 消费者看不到。
- 修法：载入时在 notes 追加“data_hash unavailable from WBSV 18D; FNV-1a placeholder”；占位标签按 `driver_name` 生成；随 18D `gen_meta` 持久化后消除。

**P2-3　`BenchReport.gen_ms` 对 toy 非零，与字段注释/报告“toy 恒 0”不符**
- 文件:行：`report.rs:1229-1231`（注释“toy 恒 0”）；`bench.rs:251-253`（对 toy 也 `Instant` 计时）。
- 证据：`bench --driver toy --profile small --size 512 --ticks 5 --warmup 1` → `gen_ms=0.0035`。
- 修法：toy 分支跳过计时置 0，或改注释/报告为“toy 为 init 墙钟（微秒级）”。

**P2-4　`bench --driver toy --save` 静默成功并把错误写入 `fixture_path`**
- 文件:行：`bench.rs:296-335`（`write_save()` Err → `save_error` → `fixture_path = "<save-error:...>"`；exit 0、不写文件）；对照 `runner.rs:424-445`（scenario toy `--save` → Err → exit 1）。
- 修法：bench 的 `--save` 对不支持驱动直接返回 `Err`（exit 1），与 scenario 一致；`fixture_path` 保持输入夹具语义。

**P2-5　`BenchReport.active_chunks_p50` 实为终态快照，不是 p50**
- 文件:行：`bench.rs:370`（`active_chunks_p50: extras.active_chunks as u32`）；对照 13 §8.3 `active_chunks_p50`。
- 修法：驱动/bench 采集每 tick `active_chunks` 并取中位，或改名/在报告注明“终态 active_chunks”。

**P2-6　`bench --driver real --save` 的 `save_hash` 仍是占位（按长度派生，非内容哈希）**
- 文件:行：`bench.rs:312-316`（`placeholder_hash("save", "wbsv:{driver}:{profile}:{len}")`）。
- 修法：对 WBSV 字节做 BLAKE3（`wb_core::blake3`/`wb_save`）或明确标占位并在 notes/report 说明。

**P2-7　`DriverExtras.save_bytes` 死字段（恒 0）**
- 文件:行：`driver.rs:218`；`real_driver.rs:771`；`runner.rs:542`/`bench.rs` 用局部 `saved_bytes`。
- 修法：删除字段或由 runner 回填，避免误用。

**P2-8　`invariants` 对 real 驱动七项全 true 但无实体账本校验；gen 仅 `check_and_repair_cols`+逐格 `write_cell`，未调用 `WorldMap::validate_all()`**
- 文件:行：`runner.rs:614-636`（`build_invariants` 全 true + “entity ledger checks pending”）；`bench.rs:321-331`（只改 details，flags 沿用 placeholder）；`real_driver.rs:401-424`（`generate` 返回后未 `validate_all`）。
- 修法：`init` 后调用一次 `world.validate_all()`（或至少注释说明生成期修复已验证不变量）并把实体/事件账本为空的“空真”写明；否则不要用 `true` 冒充已校验。

**P2-9　`extras()` 每次重算全图 `world_hash`（5 ms@512²，~23/94 ms@1024²/2048²）且无缓存**
- 文件:行：`real_driver.rs:753-774`（`:754` 无条件 `world_hash`）；`runner.rs:420`、`bench.rs:283` 调用一次（计时区间外，但 `bench --profile all` 2048² 两档叠加约 +0.2 s）。
- 修法：按 `(meta.tick, …)` 缓存（复用 `last_world_hash`）或仅在需要时计算；文档注明成本。

**P2-10　`--load` 下命令/断言/checkpoint 的 tick 口径不一致（局部 vs 绝对）**
- 文件:行：`runner.rs:391-397`（命令按局部 `tick` 匹配）、`:447-460`（`evaluate_assertions(..., params.ticks)`/`evaluate_expect_events(..., params.ticks)` 用局部 tick）、`:482-485`（checkpoint 局部）；而 `StepReport`/`TraceEvent.tick` 与 `TraceEvent` 为绝对 tick（`real_driver.rs:456`）。
- 修法：明确并文档化 `--load` 后命令/checkpoint 为“续跑相对 tick”；或按绝对 tick（`tick_offset+tick`）匹配命令与断言；`FirstDivergence.tick` 与事件同口径。

**P2-11　错误路径/边界小项**
- `real_driver.rs:391-399`：非法尺寸回退 1024 在 CLI/ScenarioFile 不可达（两者限 512/1024/2048）；单测 `:1021-1043` 名含 small_size_fallback 但 `:1032 let _ = params` 未测；可删或改为直接调用 `RealDriver::init` 测 64/100。
- `real_driver.rs:408-424`：gen 失败回退时 `data_hash_known=true`、`data_hash/content_hash` 为 32 字节全零 → 报告显示 64 个 0；应置 `false`/空。
- `real_driver.rs:696`：`seed` 以 `as i64` 入 `metrics[]`，`--seed u64::MAX` 得 `-1`，与顶层 `seed`（u64）不一致（pre-existing 指标 i64 口径，宜注明或用十进制字符串）。
- `runner.rs:419-445`：`--save` 路径等于 `--out` 时先写文件后建目录失败，报错为 `failed to create out dir`（os error 183）；应在运行前拒绝 `save_path == out_dir`。
- `real_driver.rs:490-492`：`drained.zip(cmds)` 在 `SubmitOutcome::Duplicate` 时不一一对应（当前单调 `next_seq` 不触发）；按实际 `api.seq`/`api` 匹配更稳。
- `real_driver.rs:355,362,370`：`set_fire`/`set_moist` 不校验目标格类型/值（水格点火等）；最小占位可接受，宜注释或校验。

**P2-12　`SuiteInfo`/`BenchReport.gen_ms`/manifest 追加字段未同步文档；`manifest.files` 外部 save 路径口径**
- 文件:行：`report.rs:570-571,1229-1231`；`runner.rs:432-441,825,947-965`；对照 `docs/I4_WBHEADLESS_REPORT.md` §6.2 字段清单、`14` §4.4/`26` §1.1。
- 修法：在文档登记 v1 追加字段（或待主进程确认后升 `schema_version`）；`manifest.files` 仅列 out 目录内文件，外部 save 路径用 `save_path` 字段表达。

**P2-13　分层/编辑路径：直接 `set_fire`/`set_moist` 绕开 `wb_world::edit`；`SimDriver` 在 `wb_headless` 不便 `wb_app` 复用；`lib.rs` 过时注释**
- 文件:行：`real_driver.rs:342-376`；`lib.rs:89-95`；R0 `C-03/CRATE-13/14`；main `d422a0c` 的 `wb_world::edit`。
- 修法：合并后迁移到 `wb_world::edit::apply`（19 `EditOp`/`EditLog`/`EditEffect`）或等 `wb_sim` 统一命令执行器；评估把 `SimDriver`/`RealDriver` 装配下沉 `wb_sim` 供 `wb_app`/`wb_headless` 共用；更新 `lib.rs` 注释。

**P2-14　报告/测试注释与实现不一致小项**
- `docs/I6_REALDRIVER_REPORT.md:15` “~880 行”实为 1044 行；`:107` §4-4、`:123` §5 #6 连续性表述过强（见 P1-2）；`:109` §4-6 触碰块 mask 描述与事实不符（P1-3）；`:139` P99/均值措辞；`tests/real_driver.rs:229` 注释“16 次”与断言 15 不符；`docs/I4_WBHEADLESS_REPORT.md:39` version 行未含 `drivers=toy,real`；commit 信息 `impl(I6): …` 非 Conventional Commits（DEV_STANDARDS §9）。

**P2-15　R0/M-14 口径备注：每 tick 轻量 `state_hash_light` 与 `SYS-0086` 50 tick 节奏；`wb_save` 自建 `HashCadence`/`StateHash` 待 M-14 单源迁移**
- 文件:行：`real_driver.rs:587-596,637-656`（每 tick light + 每 50 tick 事件）；`:42-45`（从 `wb_save` 导入）；`SHARED_CONTEXT` §15 M-14；R0 `C-02/SYS-0086`/`C-03/TYPE-17`。
- 修法：报告/注释明确“每 tick light 采样是驱动诊断轨迹，`HASH` 系统（50 tick）接业务系统后仍按 R0 执行”；M-14 迁移时把导入切到 `wb_api`/`wb_world::hash`（`wb_core::blake3` 已在 main）。

---

## 10. 合并建议

**建议合并（有条件通过，8.3/10；P0×0）。** 合并面与当前 `main`（审校时 `6164961`）零文本冲突：分支仅改 `crates/wb_headless/**` + `docs/I6_REALDRIVER_REPORT.md`，`main` 自基线 `e557e4f` 以来未触碰 `crates/wb_headless`（`git diff --stat e557e4f..main -- crates/wb_headless` 为空）；`main` 对 `wb_core::hash` 的改动为追加（`StateHasher::finish`/`mix64`/`fnv1a_64` 不变，金值不受影响），`wb_world`/`wb_sim`/`wb_save` 被本驱动使用的 API 未破坏；`feat/i6-pipeline-roundtrip`（`6a2f4dd`）仅新增 `crates/wb_headless/tests/full_stack.rs` 与报告，与本分支文件零重叠。合并步骤建议：① `git merge main` → 重跑 `cargo fmt --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked`（确认 `wb_data` 引入 serde/ron 后 `wb_headless` 仍编译/测试通过；`wb_headless` 直接依赖表仍零第三方，但传递依赖随 `wb_data` 变化，报告“零外部 crate”措辞宜注明“直接依赖”）；② 合并前/紧随修 **P1-1（`api.seq`/持久化 seq）**、**P1-2（绝对 tick 脉冲对齐或 16C `ScheduledOp` + 跨脉冲测试）**、**P1-3（dirty 格折叠或更正语义描述）**，并更正报告 §4-4/§5 #6/§4-6 与测试注释；③ 低成本 P2 同批修：P2-2（notes 披露 data_hash 占位）、P2-3（toy gen_ms）、P2-4（bench toy --save 报错）、P2-7（死字段）、P2-11（save==out/gen 失败零哈希/单测名）、P2-14（报告行数/注释）；④ 其余 P2 登记到 `wb_save`（18D `gen_meta`/`data_hash`/`style`、16C `ScheduledOp`、段 5 seq）、`wb_headless` 后续（`wb_world::edit` 迁移、`extras()` 缓存、`active_chunks_p50`/`save_hash`、文档追加字段）、`wb_sim`（`Simulation` 组装 + 业务系统接入）与性能任务；⑤ 主进程裁决 keyframe P95 口径（§4.3 建议：不计入 GATE-09 P95/P99，单列 `keyframe_ms` 与摊薄，1024²/2048² 实时前分帧/后台化）。

---

## 11. 修复复验（任务 `i6-realdriver-fix`，commit `06f570d`，分支 `feat/i6-realdriver`）

> 修复提交：`06f570d`（`fix(I6): realdriver P1 (load+commands equivalence, timewheel resume, hash sensitivity) + P2 quick fixes + merge main`），已合入最新 `main`（`46f4fda`，含 `WBH2`/`wb_world::hash`、`wb_world::edit`、`wb_save::timeline`、`wb_sim::wx`、content batch、pipeline roundtrip、patrol-D）。复验环境：`CARGO_TARGET_DIR=E:\rust\target-realdriver`，rustc/cargo 1.100.1（Win11 x86_64，20 logical cores）。

### 11.1 P1 复验（3/3 关闭）

| P1 | 修法（已落地） | 回归测试（全过） | 结论 |
|---|---|---|---|
| **P1-1** load+commands 分叉 | `apply_command` 改用队列返回 `api.seq` 作 `pick_cell` seq；提交命令分配单调 seq 并推进 `meta.seq`（随段 5 `clock_rng_root.seq` 入档，`next_seq = meta.seq+1`）；`CommandQueue::with_applied_through(meta.epoch, meta.seq)`（`wb_sim` 纯增量）；`drained` 按 `api.seq` 匹配提交命令（修复 Duplicate 错位）；`commands_*` 入 16C | 单测 `real_driver_load_plus_commands_equals_continuous_run`：混合命令流（tick 2 同 tick 两条、5、10 同 tick 两条、25、50、51、60、61、75；含空命令 tick），6 个存档点（0/4/10/24/49/74，含存档前已命令）载入续跑 80 tick → 逐 tick u64 `state_hash`、trace 事件、全量 metrics、`world_hash`、`state_hash_light` 与连续运行逐项相等。集成 #11 `real_load_with_commands_equals_continuous_across_keyframe`：CLI save@390（存档前命令 385/388）+ `--load --ticks 25` + 续跑命令（local 9 两条同 tick、14、18、21；跨 tick 400 脉冲+keyframe）≡ 连续 416 tick：`hash`/`world_hash`/`state_hash`/全量 metrics/trace 尾段（tick≥391）逐事件一致（`commands_applied=7`、`world_hash_count=2`） | **关闭** |
| **P1-2** 时间轮脉冲续排分叉 | 脉冲按绝对 tick 对齐：`next_pulse_tick(t)= (t/25+1)*25`（fresh/load/续排同式）；在途 `ScheduledOp`/`next_serial`/`popped_through`/取消集随 WBSV 段 16 子区 16C（`wb_save::resume`，R0 `C-03/SAVE-16C`）入档，载入经新增 `TimingWheel::{snapshot,restore}`（`wb_sim` 纯增量，含不变量校验）重建；旧档无 16C → 绝对 tick 重排 + legacy 附注 | 单测 `real_driver_save_load_across_keyframe_and_pulse_window`：save@10 续跑 430（跨脉冲 25..425=17 次、keyframe 400）→ 逐 tick `state_hash`、脉冲 tick/serial 明细（tick 25 serial=1、50 serial=2、400 serial=16）、全量 metrics、`world_hash` 与连续运行全等；集成 #6 改 save@40+20（跨 tick 50）vs 连续 60：全量 metrics 相等（含 `wheel_popped_total=2`、`active_chunks_peak=9`、`world_hash_count`/`world_hash_fold`、u64 `hash`）、trace 尾段逐事件相等；`wb_sim` 新增 `t0_wheel_snapshot_restore_matches_original_continuation`（含溢出/取消/跨 9000 tick）与 `t0_wheel_restore_rejects_invalid_snapshots` | **关闭** |
| **P1-3** u64 `state_hash` 仅块级敏感 / 触碰 mask 空转 | 移除 `chunk.revision()!=0` 触碰 mask；在 `clear_all_dirty()` **之前**折叠**本 tick dirty 格集合**（逐 dirty 格 `(x,y,biome,resource,elev,water,moist,temp,veg,tree,flags,flow_dir,state,owner)` 全量吸收）+ dirty 数 + 活跃块列表 + due/popped；`state_chain` 改为单 u64 链式状态（`next_state_chain(prev, light, tick_state)`）并随 16C 入档（读档后与连续运行逐 tick 相等）；报告/注释语义更正为“dirty 格 + 活跃块链式轨迹；全图事实以 `world_hash` 为准” | 单测 `real_driver_state_hash_sensitive_to_single_cell_and_single_command`：同 32×32 块内两不同单格编辑 → 不同 u64 `state_hash`；单格编辑 vs 空转 → 不同；同 tick 两条不同命令 → 不同；`world_hash` 同步不同。连续 vs 载入逐 tick `state_hash` 相等见 P1-1/P1-2 测试 | **关闭** |

### 11.2 P2 复验（15 项：10 已修 + 5 部分修/登记）

- **已修（并加/改测试）**：P2-1（新档 16C 往返 `style_id`；旧档附注；单测 `real_driver_new_save_roundtrips_style_and_data_hash`）、P2-2（新档 16C 往返 `data_hash`；旧档 notes 披露占位；占位标签 `{driver_name}:{tier}`，toy 值不变；单测 legacy）、P2-3（toy `gen_ms=0` + 单测断言）、P2-4（`bench --driver toy --save` → Err/exit 1；单测 `bench_toy_save_is_rejected` + 集成 #8）、P2-5（`SimDriver::active_chunks_now()` 逐 tick 观测 + 最近秩中位；toy 回退终态）、P2-6（real `save_hash = BLAKE3(WBSV bytes)`；集成 #9 断言）、P2-7（删除 `DriverExtras.save_bytes`）、P2-8（`world.validate_all()` at init + invariants details 说明空账本）、P2-9（`extras()` 全图 `world_hash` `Cell` 懒缓存、step 失效/keyframe 填充）、P2-10（notes 文档化 `--load` 相对 tick 语义 + `CommandApplied` detail `cmd_tick` 记绝对 tick，载入 trace 与连续一致）、P2-14（报告/注释更正；`docs/I4_WBHEADLESS_REPORT.md` version 行补 `drivers=toy,real`）。
- **部分修 / 登记**：P2-11（已修：`resolve_size` 抽出并单测非法尺寸回退、gen 失败 `data_hash_known=false`/`content_hash_known=false`、`--save==--out` 运行前拒绝、`drained` 按 `api.seq` 匹配；保留：`metrics.seed as i64` pre-existing 口径、`set_fire` 不校验水格最小占位）、P2-12（已修 `manifest.files` 仅列 out 内文件，集成 #8 断言；schema 追加字段文档登记留后续）、P2-13（已修 `lib.rs` 过时注释；`wb_world::edit::apply` 迁移与 `SimDriver` 下沉 `wb_sim` 登记后续）、P2-15（notes 已写明每 tick 轻量采样为驱动诊断轨迹、`SYS-0086 HASH` 50 tick 仍按 R0；M-14 单源迁移登记后续）。

### 11.3 存档格式与兼容性说明

- **容器格式/版本不变**（WBSV v1，`FORMAT_MAJOR=1`/`FORMAT_MINOR=0`，段 0–22 与 TOC 不变；未改 `wb_save` 既有段编码，原有 113+ 测试与 main 合入的 timeline 测试全过）。
- 新档把续跑状态写入 **段 16 `world_state` 子区 16C（`SUB_16C_WEATHER` tag=3）**，载荷 `magic "WBRV" + version 1` + 时间轮 `ScheduledOp`/`next_serial`/`popped_through`/取消集 + `commands_*`/`scheduler_due_total`/`wheel_popped_total`/`phase_due_counts`/`active_chunks*`/`world_hash_count`/`state_chain`/`last_world_hash`/`style_id`/`data_hash`；段 5 `clock_rng_root.seq` 随命令推进（`style_id`/`data_hash` 暂存 16C，待 R0 T-12 18D `gen_meta` 落地后迁移）。
- **旧档兼容**：无段 16 或 16 内无 16C 子区 → `decode_resume_section` 返回 `Ok(None)`，驱动走 legacy-rebased 路径（脉冲按绝对 tick 重排、seq 取 `clock.seq`、累计量/轨迹链重启、`data_hash`/`style_id` 回退并在 notes 附注）；损坏/截断/未知版本 16C → `LoadError::Invalid(BadSubzone)`（载入失败）。新档 512² 体积 1,319,852 B（原 1,319,587 B，+265 B）。

### 11.4 门禁与基准复跑（`06f570d`，合并 `main` `46f4fda` 后）

- `cargo fmt --all -- --check` → 通过（FMT_OK）。
- `cargo clippy --workspace --all-targets --locked -- -D warnings` → 通过（0 warning）。
- `cargo test --workspace --locked` → **0 failed**：`wb_headless` lib **66**（本分支 62 = 原 56 + 新 6；+main patrol-D 4）、`tests/cli.rs` **33**、`tests/full_stack.rs` **16**（2 ignored，main 合入）、`tests/real_driver.rs` **11**（原 10 + 新 1）、doctest 1；`wb_save` lib **118 passed + 1 ignored**（含 `resume` 3 新测）、`save_contract` 10、doctest 3；`wb_sim` lib **374 passed + 4 ignored**（含 `timewheel` +2、`command` +1）、`pipeline_smoke` 1；`wb_world` 239+1ign + 5 + 10；其余 crate 0 failed。
- `bench_real`×3（512²，seed=135，Continent，release+D-10，单线程，较安静环境）：确定性金值 3 次一致：`content_hash=5fc84003…72ac`、`data_hash=5514cfc8…2e64`、10k `state_hash=0x2fd26758edf939f0`、`world_hash=78967a6a…8c04`、`state_hash_light=f698a239…f536`、`world_hash_count=25`、`scheduler_due_total=572075`、`wheel_popped_total=399`、`active_chunks_total=3283`、`deferred=0`、save 1,319,852 B。run1/2/3：gen 156.16/150.69/148.05 ms；1000 tick 总 26.195/29.361/26.682 ms（p95 13.6/17.5/13.4 µs）；10000 tick 总 238.197/257.669/243.218 ms（mean 23.52/25.33/24.02 µs/tick）；`world_hash` 4,781.40/4,813.40/4,944.00 µs；`state_hash_light` 12.20/13.50/12.40 µs；写档 12.87/12.93/12.75 ms。冒烟：1024² ticks=1 exit 0（gen≈957 ms、`hash=0x2e3de63e75eb9aec`）、2048² ticks=2 exit 0（gen≈2971 ms、`chunks_total=4096`）。
- 金值相对原提交变化来源：`state_hash`（P1-3 + 链式 redesign）、`world_hash`（main `WBH2`/`wb_world::hash::world_layer_hash`）、`state_hash_light`（main 合并后的 world/eco/gen 状态；`content_hash` 不变）；`scheduler_due_total`/`wheel_popped_total`/`active_chunks_total`/`deferred` 与修复前一致。

### 11.5 复验结论

**P1×3 全部关闭，P2 快速项 10/15 已修（另 5 项部分修/登记）；门禁全绿、基准可复现、新档旧档兼容、无 P0。建议合并 `feat/i6-realdriver`（`06f570d`）。** 遗留（登记后续任务）：业务系统接入 8 阶段、`wb_world::edit` 迁移、`SimDriver` 下沉 `wb_sim` 供 `wb_app` 复用、18D `gen_meta`/M-14 哈希单源、keyframe tick 单列与 GATE-09 口径裁决、schema 追加字段文档登记、`seed as i64` 与 `set_fire` 水格校验。
