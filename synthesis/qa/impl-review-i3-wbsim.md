# I3 `wb_sim` 调度内核实现审校报告（task `i3-wbsim`，commit `284505e`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i3-wbsim`，分支 `feat/i3-wbsim`，commit `284505e`（父 `393da1a` = 当前 `main`）。`git diff main..feat/i3-wbsim --stat`：10 文件 / +6217 −10 —— `crates/wb_sim/src/{lib,phase,freq,schedule,timewheel,command,budget}.rs`、`crates/wb_sim/examples/bench.rs`、`crates/wb_sim/results/run1.txt`、`docs/I3_WBSIM_REPORT.md`；未触碰 `Cargo.toml`/`Cargo.lock`/`wb_core`/`wb_api`/`wb_world` 及根配置。
> 权威依据：`E:/新worldbox项目调查/参考项目/synthesis/blueprint/CONTRACTS-R0.md` **v0.3**（§2.1 STAGE、§2.2 SYS 74 行、§2.3 FreqSpec/69 条 draft/相位错峰、§2.4、§4.2/§4.6/§4.7、§5.1）、草案 `从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md`（R1/R2 修订：§2 两列预算、§5.1 FD 表、§6.5 `poll_flow`、4096 桶时间轮）、`12-确定性存档与重放.md` §5.3/§10、`23-多人联机与Mod架构.md`、`game/docs/DEV_STANDARDS.md`、`docs/TESTING.md`、`synthesis/qa/impl-review-i1-wbapi.md`。
> 审校方式：只读审查全部源码/测试/示例/报告与全量 diff；在 worktree 内独立运行 `cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`、`cargo test -p wb_sim`，并重跑 release 基准；未修改 game 仓库任何文件、未做 git 写操作（复核后 `git status --short` 为空）；未访问 `repos/`。
> 环境：`rustc 1.100.1`；`CARGO_TARGET_DIR=E:\rust\target-review-wbsim`（未写 C 盘）。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass）。** 基础件实现质量高、范围克制（只改 `crates/wb_sim/**` 与报告，不越界），结构与确定性意识好：`Phase` 8 阶段、73 个 `SystemId` 十六进制常量、69 条条目、`(phase, sys, variant)` 规范派发序、4096 桶时间轮 + 溢出 BTreeMap、`seq` 排序去重 + `epoch` 作废、固定工作量 `BudgetGuard`/`poll_flow` 与 DEG 钩子均与 R0/13 章口径基本一致；`fmt`/`clippy -D warnings`/`test --workspace` 全绿（`wb_sim` 65 单测 0 失败），零外部依赖、`#![forbid(unsafe_code)]`、库代码无 `unwrap/expect/HashMap/浮点/墙钟`。**无 P0。** 需处理 **2 条 P1**：
1. **P1-1（v0.3 契约漂移）**：实现与报告仍按 **R0 v0.2** 编写，而审校时点权威已是 v0.3（提交 19:41 时盘上已为 v0.3，19:35）：`INTEGRATE` 仍为 `enabled = true`（v0.3 `SYS-0018`/D-02r 要求显式 `enabled=false` 默认关闭），`FREQ_TABLE_VERSION = 2` 而 v0.3 draft 是 `version: 3`，`load_ron`/`validate` 会直接拒绝权威 v0.3 草案。
2. **P1-2（时间轮取消过滤越界）**：`pop_due` 的惰性取消过滤作用于**整个调用方 `out` 缓冲**而非本次追加切片；对已弹出的 `WheelId` 再调用 `cancel()` 会写入残留键，后续 `pop_due(tick, &mut out)`（文档允许且测试使用的累积式 `out`）会把先前已交付的事件从调用方输出里静默删掉。

另 15 条 P2（文档/测试严谨性/占位接口命名与校验/与并行分支重复定义等），均不阻塞合并。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 阶段与调度 | 8.0 | `Phase`/`Scheduler` 序与钩子正确；v0.3 `INTEGRATE enabled=false` 与 `version: 3` 未跟上（P1-1）；`EVO` 关闭生效。 |
| 2. 4096 时间轮 | 8.0 | 环+溢出、跨圈/跳 tick/过期钳制/容量/FIFO 全序正确（2000 随机 vs 暴力全序通过）；取消过滤作用于整个 `out` 的边界缺陷（P1-2）。 |
| 3. 命令队列 | 8.5 | `seq` 排序/去重、epoch 作废、批次门控与拒绝零变化均正确且顺序无关；占位字段名/批次校验/invalidate seq 语义待与 12/23 对齐。 |
| 4. 预算状态机 | 9.0 | 固定工作量 + `poll_flow` 跨 tick 状态机、阶段预算 2320/4000 µs、DEG-01..07 钩子均对齐；墙钟仅遥测/背压且默认关闭；`deferred` 仅累计值。 |
| 5. 测试/基准/规范 | 8.5 | 65 测试有正/反/边界/确定性（双实例 10,000 tick、累计速率不变性、Hash 分布、随机 vs 暴力）；基准可复现（量级一致）；少量装饰性/自指断言，1k 时间轮复跑波动大。 |
| 6. 可合并性 | 9.0 | 与 `main` 无任何文件冲突（`main` 未动，分支仅动 `wb_sim/**`+报告）；与并行分支无文本冲突；语义上与 `feat/i1-wbapi` 的 `FreqSpec`/69 条表重复，合并后需统一。 |
| **总评** | **8.4 / 10** | 可合并；P1-1/P1-2 为小改（<1 h），建议合并前修复或在紧随补丁修复并重跑门禁。 |

复核结果（本地实跑，只读）：
- `cargo fmt --check` → OK。
- `cargo clippy --workspace --all-targets -- -D warnings` → OK（全部 workspace crate 0 warning）。
- `cargo test --workspace` → 退出码 0；`cargo test -p wb_sim` → **65 passed, 0 failed**，0 doc-test（与报告 §8.1 一致）。
- 重跑 `cargo build --release -p wb_sim --example bench`（reps=3 中位）：pop_due 1k/100k = **67.50 / 970.40 µs**（报告 40.20 / 927.70）；溢出 1k/100k = **95.00 / 2071.80 µs**（报告 104.70 / 2063.00）；dispatch 20 系统 1k/10k = 26.40 / 281.20 µs、64 系统 = 75.50 / 774.60 µs（报告 29.00/289.00、76.90/859.00）；命令 10k/100k = 2.000 / 26.263 ms（报告 1.984 / 23.786）；6.4M `due()` = 2.7 ns/次（报告 2.5）、1M `phase_of()` = 3.9 ns/次（报告 3.9）。100k/溢出/命令/纯函数均与 `run1.txt` 同量级；1k 时间轮与 dispatch 因共享机波动偏高，结论不变（报告已诚实标注“共享开发机非空闲、数字仅作量级”）。

---

## 1. 阶段与调度（检查项 1）— **PARTIAL（P1-1；其余 PASS）**

### 1.1 `Phase` 8 阶段（PASS）
- `E:/新worldbox项目调查/game-worktrees/i3-wbsim/crates/wb_sim/src/phase.rs:36-53`：`#[repr(u8)]` 判别值 `1..=8`，名称/顺序 `Command / Environment / Perception / Planning / Adjudicate / Move / Cycle / Event` 与 R0 v0.3 §2.1 `C-02/STAGE-01..08` 表逐字一致；`ALL`（`:57-66`）按序；`from_number` 越界 `None`（`:82-94`）；`is_parallel_allowed` 仅 2/3/4（`:115-120`）、`is_serial_writer` 其余 5 个阶段（`:124-126`），与 R0 并行性列一致；`Publish` 不作为第 9 阶段（`:5` 注释与 `C-02/STAGE-IO` 一致）。
- 时间常量：`TICKS_PER_SECOND=10`、`DT_MS=100`、`DT_US=100_000`（`:13-19`）对齐 R0 §2.1/`C-04/TIME-01`；不读墙钟。附注：R0 §2.1 的 `DAY_TICKS=240`、`TICKS_PER_YEAR=400`、`TICKS_PER_SEASON=100` 未提供（见 P2-14）。

### 1.2 `FreqSpec` 与 v0.3 字段（PARTIAL → P1-1）
- `freq.rs:650-667` 的 `FreqSpec` 字段为 `sym, sys, variant, period, stagger, phase_in_step, budget_key, enabled`（**8 字段与 R0 v0.3 §2.3 结构逐字一致**，并非旧 6 字段；报告与测试均按 8 字段）。`Stagger::{None, IdMod, Hash(u32)}`（`:619-626`）一致；`phase()`/`stage()` 别名与 `phase_in_step` 一致。
- **P1-1：内置表/草案仍是 v0.2 内容，未落实 v0.3 两项变更**：
  - `INTEGRATE`（`sys::INTEGRATE`=0x0018）在 `FREQ_TABLE` 中 `enabled = true`（`freq.rs:804-813`，第 **812** 行 `true`），`FREQ_RON_DRAFT` 行也无 `enabled: false`（`freq.rs:1333`）。R0 v0.3 `C-02/SYS-0018`（`CONTRACTS-R0.md:207`）与 §2.3 草案（`:364`）明确 `INTEGRATE` **默认关闭 `enabled=false`**（D-02r：仅 DA-11 严格等价通过才启用，fallback=`DeferredSettlement`）。因 `Stagger::Hash` 条目按“每 tick 派发”处理（`system_due`，`freq.rs:1757-1768`），`Scheduler::from_builtin()` 默认会**每 tick 派发 `INTEGRATE`**，违反默认关闭裁决。
  - `FREQ_TABLE_VERSION = 2`（`freq.rs:610-611`）、草案 `version: 2`（`freq.rs:1317`）、`FreqTable::validate` 严格 `!= 2` 即报错（`freq.rs:1573-1582`），而 R0 v0.3 §2.3 草案是 `version: 3`（`CONTRACTS-R0.md:348`）。把权威 v0.3 draft 交给 `FreqTable::load_ron` 会因版本不匹配失败（其余 69 条解析与字段均兼容：`enabled: false` 字段与注释标记都支持）。
  - 报告（`docs/I3_WBSIM_REPORT.md:5`）自述上游为 “CONTRACTS-R0.md **v0.2**”，§8.1 测试名 `t0_freq_table_matches_r0_v02_draft_ron`、§9 open 未列 v0.3 漂移；提交时间 19:41 晚于盘上 v0.3 落盘时间 19:35，属应发现未发现的契约漂移。
  - **修法**：① `freq.rs:812` 改 `false`；② `FREQ_RON_DRAFT:1333` 该行补 `enabled: false`，`1378` 行把注释标记改为显式 `enabled: false`（可选保留注释）；③ `FREQ_TABLE_VERSION = 3`、草案 `version: 3`、全部 `load_ron` 测试夹具 `version: 2 → 3`（`freq.rs:2314,2348,2370,2382` 及 `2365` 的坏版本用例可保留 `99`）；④ 新增断言：仅 `EVO`/`INTEGRATE` 两条 `enabled == false`，且 `system_due(INTEGRATE, any tick) == false`、`Scheduler::from_builtin()` 调度计数不含 INTEGRATE；⑤ 模块头/报告版本口径 `v0.2 → v0.3`，报告补记本次漂移，并把测试改名去掉 `v02`。

### 1.3 `EVO`/`INTEGRATE` `enabled=false` 生效性
- `EVO`：`FREQ_TABLE:1184-1195` 第 1191 行 `false`，草案 `1378` 行经 `has_disabled_marker` 解析为 `enabled=false`；`system_due`/`due` 对 `enabled==false` 恒 `false`（`freq.rs:1757-1760,1819-1822`）；`Scheduler::for_each_due`/`run_tick` 跳过（`schedule.rs:235,256`）。测试 `t0_scheduler_skips_period_zero_and_disabled`（`schedule.rs:411-432`）、`t0_freq_table_key_rows_match_r0`（`freq.rs:2238-2239`）覆盖。**生效**。
- `INTEGRATE`：**不生效**（见 P1-1）。

### 1.4 固定遍历顺序 / 确定性（PASS）
- `Scheduler::new` 排序键 `(phase_in_step, sys.raw(), variant)`（`schedule.rs:268-284`），与注册顺序无关（测试 `t0_scheduler_dispatch_order_is_phase_then_sys_variant` `:355-408` 反向注册仍同序；`register` 重排 `:181-201`）。
- `for_each_due`/`run_tick` 按 `Phase::ALL` 顺序（`schedule.rs:231-264`）；`IdMod`/`Hash` 容器每 tick 派发、实体由 `due()` 选 `1/period`（`freq.rs:1757-1768`，与 R0 §2.3 “`due` 实体相位”一致）；`None` 周期系统 `tick % p == 0`。
- 只用 `BTreeMap`/`BTreeSet`/排序 `Vec`；库代码无 `HashMap`/浮点/墙钟/`unwrap`/`expect`（以 `#[cfg(test)]` 前代码扫描，6 个源文件均零命中）。

### 1.5 阶段 checksum 钩子（PASS）
- `PhaseObserver::{phase_begin, phase_end}`（`schedule.rs:35-47`）在 `run_tick` 每阶段前后调用（`:253-262`）；`ChecksumObserver` 记录 `PhaseChecksumRecord{tick, phase, boundary, checksum}`（`:65-139`）；`NoopObserver` 零开销。测试 `t0_scheduler_phase_observer_hooks_fire_before_and_after_each_phase`（16 次/单 tick，`:461-500`）与 `t0_scheduler_checksum_observer_records_phase_boundaries`（2 tick × 16 = 32 条、双实例逐项一致，`:671-720`）。

### 1.6 `SystemId` 表与 69 条（PASS，除 P1-1）
- `freq::sys` 73 个常量十六进制值逐一核对与 R0 §2.2 `C-02/SYS-0001..0094` 表一致（`0x0001-0x0004`、`0x0010-0x0019`、`0x0020/21`、`0x0030-0x0034`、`0x0040`、`0x0050-0x0054`、`0x0060-0x0078`、`0x0080-0x008A`、`0x008B-0x0094`，无缺号/重号）；`SYSTEM_TABLE` 73 行 `name/stage` 与 R0 归属阶段一致（`WORLDGEN/SCRIPT/STATS/CONTENT_GEN/DIAGNOSTIC` stage=0，`SPAWN`=6，`EVO`=7，`INTEGRATE`=2，`STORY_SIFT`=8 等）；Mod 区间以 `MOD_MIN_RAW=0x8000`/`is_mod` 表达（`freq.rs:216-222`），与“74 行=73 核心+Mod 区间 1”口径一致。
- 69 条条目与 R0 v0.3 draft 逐条比对（除 P1-1 的 INTEGRATE enabled 与 version）：条数/分组 2+12+4+7+1+5+30+8=69、周期/相位/错峰 salt（`0x494E5445`/`0x57494E44`/`0x50455243`/`0x434F4D4D`/`0x53544545`/`0x48544E00`/`0x52545349`/`0x45564F00`/`0x4D494752`/`0x52554D52`）、预算键、`STORY_SIFT` 两档（0+400）全部一致；62 个周期系统与 11 个例外（`SCRIPT/HAZARD/REHYDRO/SPAWN/SAVE/NAMING/NARRATIVE/DIAGNOSTIC/WORLDGEN/CONTENT_GEN/STATS` 无 `FreqSpec`）一致。
- `FreqTable::validate` 覆盖 R0 §2.2.2 ①–⑤（版本、规范 `sym`=表名、`phase`=归属阶段、`period` 允许表、`budget_key ∈ BUDGET_KEYS`、`(sys, variant)` 唯一），一次收集全部问题（`freq.rs:1571-1644`、`E_*` 错误码 `:1399-1410`）。`ALLOWED_PERIODS` 12 值（`:608`）与 R0 §2.2.2 ③ 一致。

---

## 2. 4096 时间轮（检查项 2）— **PARTIAL（P1-2；P2-1/P2-2）**

### 2.1 结构与 4096 桶（PASS）
- `timewheel.rs:142-158`：`TimingWheel<const N: usize = 4096>`，`Vec<Vec<ScheduledOp>>` 桶 + `overflow: BTreeMap<u64, Vec<ScheduledOp>>` + `cancelled: BTreeSet<(u64,u64)>` + 单调 `next_serial`（从 1）+ `capacity`（默认 `1<<20`）+ `popped_through`；`DEFAULT_WHEEL_BUCKETS=4096`（`:35`）、`DefaultTimingWheel`（`:388`）与 R0 `C-02/WHEEL-01` 一致（覆盖 4096 tick＝10.24 游戏年）；桶数组不存档、`ScheduledOp` 字段为段 16C 重建预留（`:47-62`、报告 open #5）。
- 入桶判据 `effective_due < base + N`（`base = popped_through + 1`，首次 0），否则溢出（`:265-284`）；`schedule_after` 饱和加（`:293-300`）；失败不消耗 serial、不改状态（`:260-264`，测试 `:597-613`）。
- 弹出：先迁回 `due < tick + N` 的溢出项（每一步 `BTreeMap` 最小键，`:319-332`），再按 `popped_through` 三种情形弹出：首次/`tick - last >= N` 全桶扫描、逐 tick 区间 `(last+1)..=tick`、`tick <= last` 幂等（`:333-356`）；`drain_due` 用 `partition_point` 取 `due_tick <= tick` 前缀（`:397-404`）。
- 跨圈/跳 tick/过期钳制/幂等：测试 `t0_wheel_overflow_entries_migrate_and_pop_on_due_tick`（:475-501，N=8）、`t0_wheel_survives_multiple_ring_wraps_and_large_tick_jumps`（:504-533，逐 tick vs 一次大跳 1900）、`t0_wheel_schedule_in_past_clamps_to_next_tick`（:553-564，过期钳到 `last+1` 且 `WheelId.due_tick` 返回实际值）、`t0_wheel_pop_due_is_idempotent_for_same_tick`（:536-550）、`t0_wheel_first_pop_drains_all_past_entries_sorted`（:616-630）。逻辑复核未发现跨圈/过期/窗口边界漏项（`tick-last<N` 时每个桶号在区间内恰访问一次；桶内 `due ≡ idx (mod N)` 在窗口内唯一；溢出迁回先于弹出）。
- 全序/FIFO：`ScheduledOp` 派生 `Ord` 字段序 `(due_tick, category, serial, kind, payload)`（`:49-62`），同刻 `0 非逻辑 < 1 逻辑 < 2 玩家命令`、同类按 `serial` 升序＝FIFO（`insert_sorted` 二分+`Vec::insert`，`:391-394`）；不使用 LIFO。比 R0 的 `(due_tick, category, serial)` 多出 `kind/payload` 尾键，因 `serial` 唯一无实际影响。测试 `t0_wheel_same_tick_fifo_by_serial_and_category_order`（:450-472）、`t0_wheel_sequential_random_schedule_matches_bruteforce`（2000 项跨窗随机 vs 排序全序，:654-688）。
- 不读墙钟：文件仅用 `std::collections`/`fmt`；`AUTO_SAVE` 周期测试用固定游戏时间排程（`:633-651`）。PASS。

### 2.2 P1-2：惰性取消过滤作用于整个 `out`（边界缺陷）
- `timewheel.rs:357-360`：
  ```rust
  if !self.cancelled.is_empty() {
      out.retain(|op| !self.cancelled.remove(&(op.due_tick, op.serial)));
  }
  ```
  `pop_due` 文档（`:313-315`）明确“追加到 `out`（不清理 `out` 原有内容）”，测试也复用同一个 `out` 跨 tick 累积（如 `:489-492`）。`cancel()`（`:306-311`）对**已弹出**的句柄仍返回 `true` 并向 `cancelled` 插入 `(due_tick, serial)`（其文档称“已弹出的句柄调用返回 true 但无副作用（取消集合中残留一条，可忽略）”）。若调用方随后调用 `pop_due(next_tick, &mut out)` 且 `out` 仍含先前已交付的事件，则 `out.retain(...)` 会把那条**已交付**的旧事件从调用方缓冲中删除——静默数据丢失；且该残留键永不匹配新事件，`cancelled` 集合会随重复取消已弹出句柄无界增长。
- 触发条件：① 复用 `out` 累积；② 对已弹出 `WheelId` 再 `cancel`（常见于定时器已触发后清理旧句柄）。单元测试未覆盖此组合。
- **修法**：① 第 3 步只过滤本次追加切片：`let before_cancel = before; ... out[before..].retain(|op| !self.cancelled.remove(&(op.due_tick, op.serial)));`（注意保持 `appended = out.len() - before` 在过滤后计算）；② `cancel` 中若 `self.popped_through.is_some_and(|last| id.due_tick <= last)` 直接返回 `true`（或 `false`）且**不插入** `cancelled`；③ 修正 `cancel` 文档；④ 新增回归测试：排 2 项 → `pop_due(5,&mut out)` → 对已弹出 id 调 `cancel` → 再 `pop_due(6,&mut out)`，断言 `out` 仍含旧项且 `cancelled` 不增长。

### 2.3 复杂度与基准复核（P2-2）
- 空轮：`pop_due` 每 tick 迁移检查为 `BTreeMap::first_key_value` O(1)（空溢出）＋桶扫描；`Some(last)` 且 `tick-last<N` 时只访问 `tick-last` 个桶，均摊 O(1)/tick（每桶 `partition_point` + 可能 `extend`）。满载：每桶 O(log k) 查找 + O(k) 搬移；100k 事件/4096 tick ≈24 项/桶，`schedule` 为 O(k) 插入、`pop_due` 仅排序追加段。逻辑成立。
- 基准与报告数字：`results/run1.txt` 与报告 §7.1 一致，本次复跑同量级（见 §0）；100k 窗口内 927.7 µs/4096 tick = 0.227 µs/tick，摊到 24.4 项/tick ≈9.3 ns/项，包含逐 tick 循环/容器搬运，合理；溢出路径 2063 µs（多 2.2×，因 BTreeMap 迁移 + 8192 tick 循环），合理。**注意**：`time_pop_due`/`time_pop_due_overflow` 只在 `Instant::now()` 之前完成 `schedule` 循环（`examples/bench.rs:48-66,80-93`），**只测 `pop_due` 不含插入成本**；报告 §4/§7.1 标题已写 `pop_due`，但 §7.5 的“9.3 ns/事件含排序与容器开销”应再注明“不含 schedule 插入”。
- 1k 复跑差异 40.2→67.5 µs（重复值 [65.5,67.5,74.3] 一致偏高）：共享机状态差异，绝对差 27 µs 不影响结论；建议报告注明“1k 档对主机噪声敏感”。

---

## 3. 命令队列（检查项 3）— **PASS（P2-8/9/10；P2-11）**

- **排序/去重**（`command.rs:202-297`）：`pending: BTreeMap<seq, CommandEnvelope>`；`submit` 对 `seq <= applied_through` 或已 pending 返 `Duplicate { seq }`，先到者胜（`drain_ordered`/`drain_into` 恒按 `seq` 升序）。`drain_into` 用 `BTreeMap::pop_first` 原地移出、推入调用方 `out`，不新建 `Vec`（零分配，`:290-297`）。测试：乱序排序（`:429-440`）、双排列输出一致（`:443-462`）、pending/已应用去重（`:465-481`）、`submit_all`（`:484-497`）。与 12 章 §5.3“单机 `seq <= last_seq` 丢弃并回执 `Duplicate(seq)`”一致。
- **epoch 作废**（`:299-313`）：`invalidate(new_epoch)` 仅 `new_epoch > epoch` 生效：清空 pending（返作废条数）、重置 `applied_through`/`last_batch_seq`、`epoch = new_epoch`、`invalidations += 1`；非递増返回 0 无副作用。旧 epoch 批次被 `EpochMismatch` 拒绝（`t0_queue_batch_after_invalidate_rejects_old_epoch` `:610-654`）。语义注意点见 P2-10。
- **批次框架**（`:87-126,315-396`）：`BatchHeader { world_id, epoch, seq, prev_seq, from_tick, to_tick, data_hash }` 与 `C-03/TYPE-16` 字段一致；`apply_batch` 校验 `epoch`、`prev_seq == last_batch_seq`、`seq == prev_seq + 1`、`from_tick <= to_tick`，任一失败返回 `Rejected(..)` 且队列/`out` 零变化（测试 `t0_queue_batch_rejects_epoch_gap_and_ticks` `:561-607`）；通过后批内按 `seq` 稳定排序去重（同 `seq` 先到者胜）、推进 `applied_through`/`last_batch_seq`（测试 `:527-558`）。与 12/23 章批次门控方向一致；缺项见 P2-9。
- **占位边界清晰度**：模块头（`:1-26`）与报告 §5/§9 open #3 明确说明 `Issuer/CommandPayload/CommandEnvelope/BatchHeader/CommandBatch` 为 `wb_api` I1 合并前占位、仅按 `seq` 排序，`(commit_tick, phase, priority, seq)` 全序/`Receipt`/`RefuseReason` 待切换；足够清楚。字段命名差异见 P2-8。
- **确定性**：仅 `BTreeMap` 与稳定排序；无随机/浮点/墙钟。

---

## 4. 预算状态机（检查项 4）— **PASS（P2-5/6/7）**

- **固定工作量**（`budget.rs:81-242`）：`BudgetGuard::new(max_units)` / `with_wall_guard(max_units, wall_budget_us)`；`begin_tick()` 清零本 tick `done_units`、解除墙钟停止、`ticks += 1`，`deferred` 跨 tick 保留；`try_consume` 超限返 `false` 且不改状态；`consume_or_defer` 失败时记欠账不静默丢；`defer` 累计 `deferred`/`deferred_events`；`is_exhausted` 同时考虑固定工作量与墙钟停止。测试 `:500-552` 覆盖正/反/边界。
- **`poll_flow`**（`:252-264`）：与 13 章 §6.5 C-06 伪代码同构（每轮消费 1 个固定工作量单位→推进一个工作单位；预算耗尽返 `Pending`、完成返 `Done`；无墙钟、无后台线程）。调用方在 `Pending` 时 `defer(remaining)` 并在下一 tick 续跑。测试 `t0_poll_flow_completes_within_budget`（:554-567）、`t0_poll_flow_cross_tick_state_machine_accumulates_deferred`（25 单位/每 tick 10 → 10+10+5，欠账 15+5=20，总消费 25，:569-599）、`t0_poll_flow_result_independent_of_budget_splitting`（预算 5/11/100 产出序列相同、完成 tick 8/4/1，:601-633）。**符合 C-06“逻辑预算=固定工作量”。**
- **墙钟仅遥测/守卫**（`:220-241`）：`check_wall(elapsed_us)` 仅在显式配置 `wall_budget_us` 时生效，达到上限置 `tick_stopped_by_wall` 并阻止本 tick 后续 `try_consume`（同 tick 只计一次 `wall_guard_trips`），`begin_tick` 解除；默认 `new()` 关闭恒 `false`。该路径是**背压停止本 tick 消费**（配合调用方 `defer` 续跑），不是跳过/改变工作项；最终结果仍由固定工作量游标与调用方续跑决定，与 13 §6.5“墙钟切片只可触发本 tick 停止继续处理，不得让结果依赖机器快慢”一致，未违反“墙钟不作逻辑输入”（但要求 L1 回放/L1 门禁保持 `wall_budget_us = None`，报告已写明）。测试：`t0_guard_wall_guard_is_telemetry_only_and_stops_tick`（:635-667）、`t0_guard_wall_not_tripped_equals_fixed_budget_result`（:669-692）。测试缺口见 P2-7。
- **阶段预算常量**（`:43-58`）：`STAGE_BUDGET_1024_US = [(20,50),(550,1100),(400,700),(500,800),(150,250),(250,400),(200,300),(100,150)]` + `PUBLISH_BUDGET_1024_US=(150,250)`，合计 `(2320, 4000) µs`，逐项对齐 R0 v0.3 §4.2 两列预算与 `STG-PUB`；测试 `t0_stage_budget_constants_sum_to_r0_totals`（:486-498）并锁定规划峰值 800=300+500。`BUDGET_KEYS` 14 项与 §4.3 一致（`:22-37`）。
- **DEG-01..07 钩子**（`:266-455`）：`DegradeAction` 7 变体一一对应、`deg_id()` 返回 `"DEG-01".."DEG-07"`、`stage()`（DEG-01/02→2、DEG-06→3、DEG-03/04/05→4、DEG-07→0 整步级）；`DEGRADE_TABLE` 顺序与 R0 §4.2.3/§4.7 一致；`DegradeHooks::on_degrade/fire/clear` + `fire_degrade` 回调点，不实现业务降级。测试 `:694-756` 覆盖表顺序/唯一性/回调。触发文本与 v0.3 的小差异见 P2-5。

---

## 5. 测试 / 基准 / 规范（检查项 5）— **PASS（P2-3/4/13/14/15）**

- **测试覆盖**：65 测试分模块 `phase` 4 / `freq` 15 / `schedule` 12 / `timewheel` 12 / `command` 10 / `budget` 12（报告 §8.1 与实跑一致）。含正/反/边界/确定性：`due` 四类 Stagger + `period=0/1` + 禁用（`freq.rs:2428-2480`）、Hash 公式手工 SplitMix64 展开对照（`:2509-2521`）、`load_ron` 全量错误收集/缺字段/坏语法/版本/Mod TODO/显式 enabled（`:2311-2390`）、累计速率不变性（全部周期条目 × 7 偏移 × 5 实体 × 4000 tick 落 floor/ceil，`schedule.rs:540-567`）、Hash 相位分布 ±8%（`:569-613`）、双实例 10,000 tick 哈希一致 + 命令逆序一致（`:615-669`）、2000 随机时间轮 vs 暴力全序（`timewheel.rs:653-688`）、批次四类拒绝零变化（`command.rs:560-607`）、跨 tick 预算状态机与预算切分无关（`budget.rs:569-633`）、墙钟守卫（`:635-692`）。总体有意义、可信。瑕疵见 P2-3。
- **基准可复现**：`examples/bench.rs` 手写 `Instant` + 3 reps 中位，输出固定格式；`results/run1.txt` 已入库；复跑同量级（见 §0）。`Instant`/`f64` 仅出现在示例，库代码零命中。
- **规范**：`#![forbid(unsafe_code)]`（`lib.rs:32`、`examples/bench.rs:13`）；`crates/wb_sim/Cargo.toml` 未新增依赖、`Cargo.lock` 未变（零外部依赖）；仅 `wb_core` 实际被使用，其余 `use wb_* as _;` 保留编译边（`lib.rs:66-71`）；库代码无 `unwrap/expect/panic!`（仅 `TimingWheel::new` 的 `assert!(N > 0)` 有 `# Panics` 文档，`timewheel.rs:163-167`，构造期编程错误）；除法/取模均先守卫 `period`（`hash_phase`/`due`/`phase_of_spec` 的 `p<=1`、`system_due` 的 `period==0`），无除零；解析器切片均按 `char_indices`/ASCII 逗号边界，未发现 panic 路径；`serial` 用 `wrapping_add`、`tick` 运算用 `saturating_*`/`checked` 思路，无溢出 panic。
- **报告诚实性**：报告结构完整、数字与实跑一致、§9 open 10 项如实列出未接项（wb_core v0.2 切换、derive_seed 新口径、wb_api 命令类型、freq.ron 正式解析/Mod overlay、时间轮入档、实体 SoA EV-P15、poll_flow 业务游标、墙钟硬守卫、13 章 1024 冲突、Publish 子步）。缺失：未披露 v0.3 漂移（P1-1）、未列与 i1-wbapi 的 FreqSpec/69 条表重复（P2-12）、未记录 `due` 对 `period=0` 与 R0 伪代码的差异（P2-4）。

---

## 6. 可合并性（检查项 6）— **PASS（P2-12）**

- `main` 仍为 `393da1a`；`git diff main..feat/i3-wbsim --stat` 仅 10 文件：`crates/wb_sim/**` 9 文件 + `docs/I3_WBSIM_REPORT.md`；**未触碰**根 `Cargo.toml`/`Cargo.lock`/`rust-toolchain.toml`/`rustfmt.toml` 与任何其他 crate → 与 `main` 无任何冲突。
- 并行分支文件级核对（只读 `git diff --stat 393da1a..<branch>`）：`feat/i1-wbapi` 改 `crates/wb_api/src/**` + `crates/wb_core/src/{hash,ids,lib,rng,sys}.rs`；`feat/i1-wbworld` / `feat/i1-wbelem` / `feat/i4-wbsave` 改 `crates/wb_world/**`；`fix/i0-contract` 改 `crates/wb_core/{src/*,benches,tests}`、`crates/wb_{mod,narrative,net}`、`docs/*`、`rust-toolchain.toml`；`feat/i2-wbdata`、`feat/i3-wbpath` 尚无提交（停留 `393da1a`）。**所有分支均不触碰 `crates/wb_sim/**`**，无文本冲突。
- 语义重复（P2-12）：`feat/i1-wbapi` 在 `wb_core::sys` 已有 `SystemId` 73 常量、`FreqSpec`（6 字段 v0.2）、`DEFAULT_FREQ_SPECS`（69 条）、`due`、`Stagger`（见 `impl-review-i1-wbapi.md` P1-1），`wb_core::rng` 有 5 参数 `derive_seed/stream`；`wb_sim::freq` 另起一套 `sys`/`SYSTEM_TABLE`/`FreqSpec`（8 字段）/`FREQ_TABLE`/`due`/`hash_phase`。两分支合并后会产生两套并存的 `FreqSpec`/69 条表/`due`。报告 open #1/#2 只列了 `SystemId` 与 `derive_seed`，未列 `FreqSpec`/`FREQ_TABLE`/`due`。
- 建议合并顺序/方式：① 先修 P1-1/P1-2（局部改动 + 回归测试 + `fmt/clippy/test` 重跑）；② 合入 `main` 无冲突；③ 若先合 `feat/i1-wbapi`，随后在 `wb_sim` 侧加迁移任务：`wb_core::sys::FreqSpec` 升到 v0.3（8 字段含 `sym/enabled`，仅 `EVO/INTEGRATE` 为 `false`）后，`wb_sim::freq` 改为 `pub use wb_core::sys::{...}`（数值不变，`FREQ_TABLE`/`SYSTEM_TABLE`/`due` 去重），并保留 `wb_sim` 的 `Scheduler`/`TimingWheel`/`CommandQueue`/`BudgetGuard`。

---

## 7. 问题清单

| ID | 级别 | 位置（绝对路径） | 问题 | 修法 |
|---|---|---|---|---|
| P1-1 | P1 | `E:/新worldbox项目调查/game-worktrees/i3-wbsim/crates/wb_sim/src/freq.rs:812,1333,610-611,1317,1573-1582`；`docs/I3_WBSIM_REPORT.md:5` | R0 v0.2→v0.3 漂移：`INTEGRATE` `enabled=true`（v0.3 要求默认 `false`，违反 D-02r），`Scheduler::from_builtin()` 默认每 tick 派发；`FREQ_TABLE_VERSION=2` 拒绝权威 v0.3 draft `version: 3`；报告/open 未披露 | `FREQ_TABLE` INTEGRATE 改 `false`；draft 第 1333/1378 行显式 `enabled: false`；版本与测试夹具升 3；加断言仅 EVO/INTEGRATE 为 false 且默认调度不含 INTEGRATE；报告口径改 v0.3 |
| P1-2 | P1 | `.../crates/wb_sim/src/timewheel.rs:302-311,357-360` | `pop_due` 取消过滤对**整个 `out`** 执行；对已弹出 `WheelId` 调 `cancel` 后，后续复用同一 `out` 的 `pop_due` 会删掉早先已交付的事件；`cancelled` 残留键无界增长 | 仅过滤 `out[before..]`；`cancel` 对 `due_tick <= popped_through` 不插入直接返回；修正文档；补回归测试（累积 `out` + 取消已弹出 id） |
| P2-1 | P2 | `.../timewheel.rs:313-315,302-306` | `pop_due` 返回数文档残留“（含被取消过滤掉之前的数量？——返回实际追加到 out 的数量）”问句；`cancel` 文档“已弹出调用无副作用”不实 | 清理文档为确定表述（返回实际追加数），随 P1-2 改 |
| P2-2 | P2 | `.../examples/bench.rs:48-66,80-93`；`docs/I3_WBSIM_REPORT.md` §7.5 | 时间轮基准只计 `pop_due`，不含 `schedule`/`insert_sorted` 插入成本；1k 档复跑波动 40.2→67.5 µs | 报告注明“不含排程插入”；可加 schedule 段基准；1k 档注明主机噪声 |
| P2-3 | P2 | `.../schedule.rs:576-580`；`.../freq.rs:2183,2192-2198` | 装饰/自指断言：IdMod “均匀”循环自算 `entity % 40` 未调用库；`assert!(FREQ_TABLE.len() >= 60)` 被同函数 `==69` 覆盖为恒真；内置表只与内嵌草案副本比对，未与权威 `CONTRACTS-R0.md` §2.3 校验 | 删弱断言；改测 `phase_of_spec`/`due` 的 IdMod 映射；加 CI 脚本解析 R0 §2.3 draft 比对（R0 §2.2.2 ⑥ `check_contracts.py`） |
| P2-4 | P2 | `.../freq.rs:1819-1828,1757-1760`；`CONTRACTS-R0.md:330-339` | R0 §2.3 `due` 伪代码 `p<=1 → true` 对 `period=0` 会返回 true；实现按 §2.2.2③/v0.3 `enabled` 语义返回 false（正确），但与字面伪代码不一致 | 主进程在 R0 §2.3 伪代码补 `if !enabled || period==0 { return false; }` 脚注；报告记录该解释 |
| P2-5 | P2 | `.../budget.rs:342-360` | `DEGRADE_TABLE` DEG-03/04 触发文本缺 v0.3 固定工作量条件（`C-04/PATH-01` 配额耗尽；DEG-04 “固定工作量持续欠账超 N tick”）；DEG-05 `metric` 仅 `rules_evaluated_per_tick` | 触发串同步 R0 v0.3 §4.2.3 原文；`metric` 可补 `ai_evals_per_tick`/`deferred_evals` 说明 |
| P2-6 | P2 | `.../budget.rs:79-80,147-157,207-218` | `deferred` 仅单调累加，无“当前未结欠账 gauge”与还款/结转接口（`clear_deferred` 直接清零值不重置 `deferred_events`）；DEG-04 需“持续欠账超 N tick”判据 | 增加 `outstanding`（可减）与 `settle_deferred(n)` 或 backlog 游标，保留累计计数器 |
| P2-7 | P2 | `.../budget.rs:669-692` | 墙钟守卫仅验证“未触发等价”；缺“触发→停止→defer→续跑后最终产出序列与无墙钟一致”的测试 | 增测试：`with_wall_guard` 触发后跨 tick 续跑，断言元素序列与预算切分无关；文档强调 L1 回放 `None` |
| P2-8 | P2 | `.../command.rs:59-72,87-104` | 占位字段名与 `C-03/TYPE-15` 不一致：`CommandEnvelope.tick/payload` vs `Command.commit_tick/kind`；`world_id: u128` vs `WorldId`；`data_hash:[u8;32]` vs `Digest32`（报告已声明占位） | 切换 `wb_api` 时统一；当前可在字段 `///` 注明对应 R0 字段名 |
| P2-9 | P2 | `.../command.rs:323-376` | `apply_batch` 未校验 `commit_tick ∈ [from_tick, to_tick]`、`world_id` 一致、批内命令 `seq` 连续/非空；12/23 章要求阶段 1 应用条件含 `commit_tick == current_tick && seq == last_seq + 1` | 在占位实现补上述校验或在文档/报告 open 明确列为 I2/wb_api 切换 TODO |
| P2-10 | P2 | `.../command.rs:302-313` | `invalidate` 重置 `applied_through`/`last_batch_seq`（seq 空间随 epoch 重置）；12 章 §5.3 `invalidate` 只清 pending+`epoch+1`，未提 seq 重置；若 `seq` 为会话单调，旧纪元迟到命令可能被当新命令接受 | 与 12/23 owner 确认：保留重置需在章节/契约明示；否则新 epoch 保持 `applied_through` 单调 |
| P2-11 | P2 | `.../schedule.rs:246-264`、`.../timewheel.rs:317`、`.../command.rs:284`、`.../budget.rs:252` | 缺端到端单 tick 管线集成（阶段 1 `pop_due` → `drain_into` → `run_tick` → `begin_tick`）与集成测试；各组件目前独立单测 | 后续 I3 任务加 `StepDriver`/最小 `SimKernel` 冒烟：一个 tick 内 8 阶段顺序 + 时间轮/命令消费 + 预算重置，双实例哈希一致 |
| P2-12 | P2 | `.../freq.rs:53-223,735-1308,1757-1828`；`docs/I3_WBSIM_REPORT.md` §9 #1–#2 | 与 `feat/i1-wbapi` 的 `wb_core::sys::{FreqSpec, DEFAULT_FREQ_SPECS, due, Stagger}`/`rng::derive_seed` 重复定义；报告 open 只列 SystemId/derive_seed，未列 FreqSpec/69 条表/due；`phase_of` 未登记系统回退返回 64 位哈希非取模 period | 合并后统一：`wb_core` FreqSpec 升 v0.3 后 `wb_sim::freq` 改 re-export + 保留 Scheduler 索引；`phase_of` 回退语义写清或改返回 `0` |
| P2-13 | P2 | `.../freq.rs:1834-1837,1646-1730` | `load_ron` 用行注释 `// enabled=false` 启发式判定禁用（任意含该串的注释都会翻转）；解析按行进行，不支持多行 `FreqSpec(...)`；Mod overlay 报 TODO | v0.3 草案改显式 `enabled: false` 字段并移除注释启发式（或仅兼容 v0.2）；文档注明单行限制；正式解析归 `wb_data` |
| P2-14 | P2 | `.../freq.rs:3`、`.../lib.rs:6`、`.../schedule.rs:1` 等模块头；`.../phase.rs` | 模块文档多处仍写 “R0 v0.2”（权威 v0.3）；缺 R0 §2.1 的 `DAY_TICKS=240`/`TICKS_PER_YEAR=400`/季节 100 常量 | 统一版本口径为 v0.3；在 `phase.rs` 补日历常量（带 `〔R0:C-02/STAGE-01〕` 注） |
| P2-15 | P2 | `.../budget.rs:43-58`、`.../schedule.rs:146-151` | 阶段预算/`budget_key` 目前只是常量与元数据，调度器未把 `spec.budget_key` 关联到预算守卫或分阶段检查（本任务范围可接受） | 在 I3 系统接入任务中加 `phase_budget_guard(phase)` 映射与阶段耗时遥测钩子，避免常量与消费端脱节 |

**最严重项**：P1-1（`INTEGRATE` 默认未关闭 + version 2/3，违反 R0 v0.3/D-02r 且会拒绝权威 freq.ron 草案）；其次是 P1-2（时间轮取消过滤越界删除调用方已交付事件）。

---

## 8. 合并建议

1. **建议合并**（可合并性 PASS：与 `main` 及并行分支零文件冲突、零外部依赖、门禁全绿）。在合并前或合并后 24h 内以补丁修完 **P1-1** 与 **P1-2**（均为局部小改 + 回归测试），并重跑 `cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`、重跑 bench 更新 `results/run1.txt`（若改版本/表后 bench 数字不变）。
2. P1-1 修复时同步修正报告 `docs/I3_WBSIM_REPORT.md` 的上游版本（v0.3）、§3 表格 `INTEGRATE` 行注明 `enabled=false`、§9 open 增列“与 feat/i1-wbapi FreqSpec/69 条表统一”（P2-12）；测试改名去掉 `v02`。
3. P2-4/P2-10 属主进程/契约 owner 裁决项：请主进程在 R0 §2.3 伪代码补 `enabled/period==0` 语义脚注，并指令 12/23 owner 确认 `invalidate` 是否重置 `seq` 高水位；其余 P2 可在 I3 系统接入与 `wb_api`/`wb_data` 合并任务中处理。
4. 建议合并顺序：`fix/i0-contract` → `feat/i1-wbapi`（含其 P1-1 v0.3 `FreqSpec` 升级）→ `feat/i3-wbsim`（或先合 i3 再随 i1 迁移）；`main` 当前未动，`feat/i3-wbsim` 可随时 fast-forward 合并，无 `Cargo.lock` 冲突。
