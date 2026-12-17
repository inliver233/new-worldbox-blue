# `sim-tick-spike-investigate` — V0-18 soak 真实 sim 驱动 tick 尖峰定位与最小优化报告

- 任务：`sim-tick-spike-investigate`（V0-18 实测暴露的 perf gap：`v0-18-soak-longrun` 修复版 `3debb34` 在 512² / 2000 tick `--driver sim/auto` 下 p99 44.15 ms 超 4 ms 峰值预算）
- 日期：2026-12-18
- 工作根：`E:\新worldbox项目调查\参考项目`（本文档交付）；game 仓：`E:\新worldbox项目调查\game`
- 测量基线：detached worktree @ `3debb34`（`feat/v0-18-soak-longrun`，含 main `a84e261`）
- 优化分支（本地 commit，未 push / 未 merge main）：`perf/sim-tick-spike` @ `f9b6eb1`（worktree `game-worktrees/sim-tick-spike-investigate`，2 文件 +74 −1）
- 对照：`main@db4e4be`（V0-05/V0-17/V0-03 合并后）仍保留完全相同的 `refresh_cadence` → `compute_state_hash` → `terrain_digest` 路径（本结论同样适用于 main / `wb_app` 运行时）
- 环境：Windows 11 Home China 10.0.26100（x86_64-pc-windows-msvc），rustc 1.100.1，release（`opt-level=3, lto="thin", codegen-units=1`，核心 crate `overflow-checks=true`），共享开发机（非空闲，多子进程并发编译；波动已如实记录）；`CARGO_TARGET_DIR`：`E:\rust\target-spike-base`（基线，测完已清理）、`E:\rust\target-spike-investigate`（优化）
- 原始证据：`E:/rust/spike-out/`（每轮 `longrun_report.json`、`soak_summary.json`、instrumentation 追踪 `trace*.txt`）

---

## 0. 结论摘要（TL;DR）

1. **尖峰 100% 来自生产会话自身的周期性 StateHash@50 全图地形摘要，不是基准/soak 额外开销**：`SimSession::step()` 末尾 `refresh_cadence()` 在每 **50 tick** 调 `compute_state_hash()` → `terrain_digest(world)`，对全图每格做 **12 次 blake3 小 update**（逐格 `cells_row_major()` 迭代 + `cell(x,y)` 定位）。512² 实测单次 **34–38 ms**（262,144 格 ≈ 310 万次 update），1024² 实测 **138 ms**（1,048,576 格 ≈ 1260 万次 update）。
2. **尖峰规律与预算超限机理**：2000 tick 中恰好 **40 个** >2 ms tick（3 次基线 40/40/42），全部位于 `longrun tick k ≡ 49 (mod 50)`（即会话 tick 为 50 的倍数）；正常 tick p50 仅 **0.015–0.018 ms**（p95 0.031–0.041 ms）。40/2000 = 2% → p99（≈第 20 慢）落在 50 tick 哈希尖峰上，故基线 p99 **44.6–69.7 ms**（1024²：**205–242 ms**）→ FAIL。地图实体在 tick 300 前已全部死亡（`live 64→0`）而尖峰持续到 2000 tick，证明与实体/AI/经济/poli 工作量无关。
3. **契约层面**：`CONTRACTS-R0` `C-02/SYS-0086` / `C-03/TYPE-17`（M-08-2）明确要求 **StateHash@50 轻量增量、禁止每 50 tick 全图 `world_hash`**（会致帧尖峰）；当前实现恰是把全图地形摘要放进 50 tick 节奏 = 违反 M-08-2 的实现缺口（同时也是 `wb_app` 1×/10× 帧率的风险源）。
4. **真实 vs 测试开销**：`longrun` 只在 `driver.step` 外包 `Instant` + `catch_unwind`、记录样本；**不**每 tick 做 hash / metrics；`metrics()`、`sample_rss()`、`eprintln!` 仅在每 `progress_every`（默认 100）tick 且**在样本计时之外**；`final_state_hash` 仅循环结束后算一次。因此 `step_ms` 尖峰是真实内核成本，不是测试口径问题。另有两项**启动期**（不进 `step_ms`）非尖峰开销：longrun 外层 `wb_world::gen` 与 `RealDriver::init→SimSession::new` 内部**重复生成世界一次**；初始化 `rehash_now()` 冷算一次地形摘要（512² 37.9 ms / 1024² 139.0 ms）。
5. **最小优化（已落地到 `perf/sim-tick-spike` @ `f9b6eb1`，不改语义/金值）**：对 `terrain_digest` 按**逐块 `revision` 精确记忆化**（`C-01/INV-05` 保证任意热层写必然 bump 所属块 revision；`clear_all_dirty/wake` 不改 revision），缓存未命中才全图重算，命中只比较 256/1024 个块 revision（~1.6–2.6 µs）。**摘要字节逐位相同 → 金值不变**（512² `final_state_hash=0x6094ad35a6b073aa`、1024² `0x788e900a3121604e` 前后一致；`wb_sim` `session_root` 22 测试全绿，新增 cache hit/invalidation 测试；`fmt --check` / `clippy -p wb_sim -D warnings` 通过）。
6. **前后对比（release，3 次中位，`longrun --seed 3271 --size <512|1024> --ticks 2000 --driver auto`）**：
   - **512²**：p99 **58.36 → 0.937 ms**（−98.4%，≈62× 改善）；max **100.33 → 18.58 ms**（残余为共享机调度噪声）；超 2 ms tick **40 → 4**（均为噪声；确定性哈希 tick 0 个超预算）；wall **2468 → 143 ms**；verdict **FAIL（exit 2）→ PASS（exit 0）**。
   - **1024²**：p99 **230.21 → 0.946 ms**；max **348.39 → 11.45 ms**；超 2 ms tick **40 → 3**；wall **9557 → 110 ms**；verdict **FAIL → PASS**。
   - `soak.mjs --quick --driver auto`：基线 FAIL p99 47.5 ms / max 53.3 ms → 优化后 **PASS p99 0.96 ms / max 2.28 ms**（exit 0）。
7. **是否需要重裁预算？不需要改数值**。`C-04/TIER-01/02` 与 `GATE-09`（512² P95≤2/P99≤4 ms；1024² P95≤4/P99≤8 ms）在修复后真实内核下成立（p99≈0.94 ms，余量 >2×）。建议以 **R0 v0.4 候选（非改数字）** 方式补 3 条口径澄清（见 §5.3）：① StateHash@50 必须增量/缓存、禁止全图重扫（STG-8 0.10/0.15 ms 作为验收目标）；② `longrun`/soak 门禁按 `GATE-09`「3 次取中位」+ 空闲机/噪声注记；③ 全图 `world_hash` 仅 400 tick/存档/检查点（带宽外/非单步门禁）。
8. **残余风险（如实记录，列为 P1 后续）**：缓存只在“地形未变”时消除尖峰；**一旦神力/脚本写入地形（set_* bump revision）**，下一次 50 tick 刷新仍会全图重算（512² ≈38 ms / 1024² ≈139 ms）。彻底解需按 M-08-2 将全图地形摘要移出 50 tick 节奏（只在 400 tick/检查点）或改增量/分块 Merkle/分帧（会改哈希值须升版重录金值）。另：修复后剩下约 **0.9 ms/50 tick** 的 `AiState::state_hash`（其中 `MacroLife::state_hash` 对 **20,000 统计群体**逐字节 FNV 写 ≈0.87–0.99 ms）超 `STG-8`（0.10/0.15 ms）约 6×，但远低于 TIER 门禁 P95/P99，不阻塞 V0-18。

---

## 1. 复现

### 1.1 基线复现（3debb34，clean release）

```bash
# 基线 worktree（临时 detached @ 3debb34；已清理）+ 独立 target
export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup'
CARGO_TARGET_DIR='E:\rust\target-spike-base' cargo build -p wb_headless --release --locked
wb_headless.exe longrun --seed 3271 --size 512  --ticks 2000 --driver auto --out E:/rust/spike-out/clean-base512-1
wb_headless.exe longrun --seed 3271 --size 1024 --ticks 2000 --driver auto --out E:/rust/spike-out/clean-base1024-1
```

| 轮次（512² / 2000t） | verdict | p50 (ms) | p95 (ms) | p99 (ms) | max (ms) | 超 2ms tick | wall (ms) | max_debt_tick |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| base512-1 | FAIL (2) | 0.0155 | 0.0313 | 44.5946 | 71.0703 | 40 | 1876.5 | 1649 (=49 mod 50) |
| base512-2 | FAIL (2) | 0.0186 | 0.0411 | 69.6652 | 100.3348 | 40 | 2938.2 | 49 |
| base512-3 | FAIL (2) | 0.0178 | 0.0399 | 58.3610 | 115.4321 | 42 | 2468.1 | 1999 |
| **中位** | **FAIL** | **0.0178** | **0.0399** | **58.3610** | **100.3348** | **40** | **2468.1** | — |
| base1024-1 | FAIL (2) | 0.0188 | 0.0344 | 205.1057 | 288.2116 | 40 | 8528.1 | 599 |
| base1024-2 | FAIL (2) | 0.0176 | 0.0366 | 230.2054 | 348.3855 | 42 | 9557.2 | 999 |
| base1024-3 | FAIL (2) | 0.0188 | 0.0464 | 242.4905 | 370.8231 | 40 | 10266.1 | 349 |
| **中位** | **FAIL** | **0.0188** | **0.0366** | **230.2054** | **348.3855** | **40** | **9557.2** | — |

- 全部 `gate_eligible=true` / `ELIGIBLE` / `driver=sim` / `world_stepped=true`；`final_state_hash`：512² `0x6094ad35a6b073aa`、1024² `0x788e900a3121604e`；`events_total=20`；`panics=0/errors=0`。
- 早前另 3 轮（同一 3debb34 clean 构建，机器更忙）：512² p99 105.18 / 50.85 / 68.25 ms，max 186.28 / 81.32 / 86.10 ms，超预算 41 / 43 / 43，wall 4147 / 2145 / 2729 ms —— 与上表同构（p99 全部落在哈希尖峰上，波动来自共享机负载）。
- 与 `docs/V0_18_SOAK_LONGRUN_REPORT.md` 记录（p99 44.15 ms / max 95.15 ms @512；p99 279.89 / max 450.92 @1024）量级一致；1024² 本机本轮偏低（205–242 ms）属负载差异。

### 1.2 优化复现（`perf/sim-tick-spike @ f9b6eb1`）

| 轮次（512² / 2000t） | verdict | p50 | p95 | p99 | max | 超 2ms | wall | max_debt_tick |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| opt512-1 | PASS (0) | 0.0152 | 0.0391 | 0.9737 | 27.4780 | 5 | 205.1 | 560 |
| opt512-2 | PASS (0) | 0.0150 | 0.0342 | 0.9329 | 18.5754 | 4 | 142.8 | 348 |
| opt512-3 | PASS (0) | 0.0154 | 0.0313 | 0.9370 | 5.3042 | 4 | 85.2 | 49 |
| **中位** | **PASS** | **0.0152** | **0.0342** | **0.9370** | **18.5754** | **4** | **142.8** | — |
| opt1024-1 | PASS (0) | 0.0176 | 0.0476 | 0.9427 | 9.8510 | 3 | 107.2 | 956 |
| opt1024-2 | PASS (0) | 0.0208 | 0.0441 | 1.6772 | 14.7950 | 2 | 142.3 | 1799 |
| opt1024-3 | PASS (0) | 0.0176 | 0.0373 | 0.9457 | 11.4513 | 3 | 110.1 | 1149 |
| **中位** | **PASS** | **0.0176** | **0.0441** | **0.9457** | **11.4513** | **3** | **110.1** | — |

- 两次尺寸 `final_state_hash` / `events_total` / `live_entities` 与基线**逐项相同**（语义与金值未变）。
- `soak.mjs --quick --driver auto`（512²×300t）：基线 `FAIL p99=47.52 ms / max=53.34 ms / over=6 / exit 2` → 优化 `PASS p99=0.96 ms / max=2.28 ms / over=1`（`soak_summary.json` 双方均在 `E:/rust/spike-out/soak-quick-{base,opt}/`）。
- 残余的 2–5 个超 2 ms tick（max 5–27 ms）在 trace 中定位为**主机调度噪声**（见 §2.2：`sched` 段 6.4–8.8 ms，而各系统步进仅 0.01 ms；无任何确定性周期规律），共享开发机上不可复现性高；空闲机/独占机应更低。

---

## 2. 逐 tick 分布与代码级分段定位

### 2.1 Instrumentation 方法（仅临时 worktree，未进提交）

在 3debb34 临时副本上加环境变量开关的 trace（`WB_SPIKE_TRACE=<file>`，未设置时零 `Instant` 开销），记录：
- `longrun` 逐 tick 总耗时 `tick <k> <ns>`；
- `SimSession::step` 总耗时 `session_step`；`scheduler.run_tick` 包裹 `sched`；各系统 `sys.step` 分别 `ai/econ/life/poli/story`；脏块扫描 `scan`；`refresh_cadence` 的 `refresh/hash/hash_terrain/hash_systems` 及各系统 `state_hash`（`hs_ai/hs_life/hs_poli/hs_econ/hs_story`）。
- 原始追踪：`trace512.txt`、`trace512b.txt`（含 per-system hash）、`trace1024.txt`（600 tick）、`trace512opt.txt`（优化后）。

### 2.2 512² 基线逐 tick 归因（trace512b，2000 tick）

| 指标 | 值 |
|---|---|
| 全量 tick p50 / p95 / p99 / max | 0.0156 / 0.0289 / 35.1820 / 40.9155 ms |
| 正常 tick（排除哈希 tick）p50 / p95 / max | 0.0178 / 0.0262 / 0.234 ms |
| 正常 tick 分段中位 | `sched` 14.5–16.5 µs（`ai` 12.8–14.5 µs，`life` 0.1–1.1 µs，`econ` 0.2 µs，`poli` 0.1 µs，`story` 0.1 µs）；`scan` 0.4–0.5 µs；`refresh` 0（非哈希 tick 仅 0.0003 ms 上限）；`session_step`≈`tick` |
| >2 ms tick 数 | **40**，全部 `k mod 50 == 49`（tick 49, 99, …, 1999） |
| 慢 tick 内部（中位） | `hash` 35.274 ms（min 21.92 / max 40.90）；其中 **`hash_terrain` 34.056 ms**（min 21.0 / max 39.53）、`hash_systems` 0.907 ms |
| `hash_systems` 分解（40 次中位） | **`hs_ai` 0.871 ms**（min 0.841 / max 1.696）、`hs_life` 0.015、`hs_econ` 0.009、`hs_poli` 0.004、`hs_story` 0.001 ms |
| 慢 tick 占比 | `hash` ≥ 97%；其中 `hash_terrain` 占总耗时 ≈ 97%（34.1/35.3 ms）；`hs_ai` ≈ 2.5% |

- **全部** >2 ms tick 的 `k%50==49` 规律（`Counter({49: 40})`），且 40 次哈希 tick 全为慢 tick；无任何非哈希慢 tick（trace 中 `slow without refresh: 0`）。
- 慢 tick 与 `400` tick 周期无关：400 的倍数（会话 tick 400/800/…）与 50 重合时只算一次 `compute_state_hash`（`if state_due || world_due` 单次现算），实测 tick 399/799 与普通哈希 tick 耗时一致，**没有叠加**。
- 实体数指标 tick 200 时 31、tick 300 时 0，但 tick 349…1999 的哈希尖峰幅度不变 → 与人口/AI/经济/poli/story 无关。

### 2.3 1024² 基线（trace1024，600 tick，12 个哈希 tick）

| 指标 | 值 |
|---|---|
| 全量 tick p50 / p95 / p99 / max | 0.0199 / 0.0328 / 139.5315 / 191.7491 ms |
| 正常 tick p50 / p95 / max | 0.0198 / 0.0289 / 0.2597 ms |
| 哈希 tick `hash` 中位 / max | 138.79 / 191.73 ms |
| `hash_terrain` 中位 / max | **137.63 / 190.15 ms**（≈512² 的 4.04×，与格数 4× 吻合） |
| `hash_systems` 中位 / max | 1.05 / 2.01 ms（`hs_ai` 中位 0.99 / max 1.96 ms；其余合计 ≈0.06 ms） |

冷算成本（`SimSession::from_world_inner` 末尾 `rehash_now`，tick 0 追踪）：512² `hash_terrain 37.90 ms`、1024² `hash_terrain 138.99 ms`、`hs_ai 0.90–0.91 ms`。

### 2.4 代码定位（3debb34，main 同路径）

| 位置 | 作用 | 成本 |
|---|---|---|
| `crates/wb_sim/src/session/host.rs:62-64` | `STATE_HASH_PERIOD=50` / `WORLD_HASH_PERIOD=400` | — |
| `host.rs:821-836` `refresh_cadence()`（由 `step()` 末尾调用，`tick.rs:150`） | 每 50/400 tick 调 `compute_state_hash()` | 哈希 tick 总成本 |
| `host.rs:860-900` `compute_state_hash()` | `terrain_digest` + 各系统 `state_hash()` + blake3 骨架 | — |
| `host.rs:1029-1054` `terrain_digest()` + `hash_terrain_cell()` | `for cell in world.cells_row_major() { 12× h.update_* }`：每格 `cell(x,y)` 定位 + 12 次 blake3 update（共计 16 B 序列） | **512² 34–38 ms；1024² 138 ms** |
| `crates/wb_sim/src/ai/step.rs:370-409` `AiState::state_hash()` | 逐 actor 写入 + `cooldowns/board/macro_life.state_hash()` | 0.87–0.99 ms |
| `crates/wb_sim/src/ai/life.rs:827-858` `MacroLife::state_hash()` | **默认 20,000 统计群体**（`MACRO_GROUPS=20_000`，`AiSystem::new` 里 `MacroLife::default_seed`，与 512² TIER-01 的 5,000 统计单位不符）逐组 ~34 B、逐字节 FNV（`StateHasher::write_bytes` 串行乘链） | ≈0.87–0.99 ms（STG-8 0.10/0.15 ms 的 ~6×） |
| `crates/wb_sim/src/session/tick.rs:93-120` | `scheduler.run_tick` 后扫描全部块 dirty 位并清除（`scan`） | 0.4–0.5 µs |
| `crates/wb_headless/src/longrun.rs:1273-1276` | 逐 tick 计时范围 = `driver.step(tick, &[])`（`catch_unwind` 内） | 真实步进 + `RealDriver` 包装 |
| `crates/wb_headless/src/real_driver.rs:237-276` | `sim.step_one()` + 每步新建 `Vec<TraceEvent>`；tick 0/100 的倍数附加 `TickMilestone` 字符串 | 包装开销 ~1–3 µs（`tick − session_step`） |

---

## 3. 真实每 tick 成本 vs 基准/soak 额外开销

| 开销项 | 是否进入 `step_ms` | 量级/说明 |
|---|---|---|
| `SimSession::step` 正常 tick（sched/systems/scan/frame delta） | 是 | p50 0.015–0.021 ms、p95 0.03–0.04 ms；真实 |
| StateHash@50（`refresh_cadence` → `compute_state_hash` → `terrain_digest` + `hs_ai`） | 是 | **尖峰来源**；基线 35–190 ms/次；优化后 0.9 ms/次（地形 0.002 ms + `hs_ai` 0.87–0.99 ms） |
| `longrun` 的 `Instant::now()` ×2 + `catch_unwind` + `samples.push` | 是（极小） | 每 tick < ~0.5 µs；`catch_unwind` 无 panic 时零成本；非尖峰来源 |
| `RealDriver` 每 tick `Vec<TraceEvent>::new` + milestone 格式化（tick 0/100/…） | 是（极小） | 计数差异 `tick−session_step` ≈ 1–3 µs；无周期尖峰 |
| `progress_every`（默认 100）的 `driver.metrics()`（只读 stats/计数）、`sample_rss()`、`eprintln!` | **否**（在样本计时结束后执行） | 只影响 wall_ms；`verify.mjs` 已用 `--progress-every 0` |
| `final_state_hash`（循环结束后 `driver.state_hash()` → `snapshot_state_hash()`） | **否** | 基线多花一次冷算（34/139 ms 量级），不影响 `step_ms`/`wall_ms`（wall 在它之前停表） |
| 外层 `prepare_gen`（`wb_world::gen`，计入 `gen.ms`） | 否 | 512² 321–548 ms、1024² 1297–1651 ms（共享机波动） |
| `RealDriver::init` 内 `SimSession::new` **再次生成世界** + `rehash_now()` 冷算地形摘要 | **否**（在 `loop_start` 之前） | 启动期重复成本：再花一次 gen + 37.9/139 ms 冷 hash；拉长进程 wall/首 tick 时间，但不进 `step_ms`、`gen.ms` 也未计（口径缺口） |
| `soak.mjs` 汇总 / Node 启动 | 否 | 进程外；`--quick` 只跑 300 tick×1，p99 同样命中哈希 tick（6 次）故基线 FAIL |

结论：**soak/长跑基准没有人为制造尖峰**；`step_ms` 中 98%+ 的慢 tick 成本是生产 `SimSession::step` 的周期 StateHash。需要改的只有两项**口径/启动期**小项：① `longrun` 重复世界生成（建议 `RealDriver::init_from_gen` / 复用外层 `GenOutput`，并单列 `init_ms`）；② `soak.mjs`/`longrun` 单次门禁在共享机上受调度噪声影响（建议按 `GATE-09` 3 次取中位，或空闲机复测 + 报告中位/波动）。

---

## 4. Top 3–5 来源（按贡献排序）

1. **P0｜`refresh_cadence` 每 50 tick 全图 `terrain_digest()`（`wb_sim::session::host.rs:1029-1054`）**：占尖峰成本约 97%（512² 34.1 ms 中位 / 1024² 137.6 ms 中位；2000 tick 内固定 40 次）。违反 R0 `C-02/SYS-0086`/`C-03/TYPE-17` M-08-2「StateHash@50 轻量增量、禁每 50 tick 全图」；在真实游戏（60 FPS、1×=100 ms/tick、10×=10 ms/tick）会周期性卡顿。**阻塞 V0-18/V0-P15 性能门禁**（本轮实测 p99 44–70 ms@512、205–242 ms@1024）。
2. **P1（不阻塞 V0-18）｜`MacroLife::state_hash()`（`wb_sim::ai::life.rs:827-858`，经 `AiState::state_hash`）**：20,000 群体 × ~34 B 串行 FNV 哈希 ≈ **0.87 ms@512 / 0.99 ms@1024**，占优化后哈希 tick 的 ~95%；超 `C-04/STG-8`（512² 0.10 / 1024² 0.15 ms）约 6×，但低于 TIER P95/P99 门禁（`0.9 < 2/4 ms`），修复地形后门禁转 PASS。另：512² TIER-01 统计群体口径为 5,000，但 `AiSystem::new` 恒用 20,000 群体（口径/配置不一致，待裁）。
3. **P2｜启动期重复世界生成 + 冷 hash（`longrun.rs:1174-1215` + `real_driver.rs:112-137`）**：外层 `wb_world::gen` 与 `SimSession::new` 各生成一次世界；初始化 `rehash_now()` 冷算地形摘要 37.9/139.0 ms。只影响启动/首 tick 时间与 soak wall，不进 `step_ms`/`gen.ms`。
4. **P3（测试口径/环境，非 sim 成本）｜共享开发机调度噪声**：优化后残余超 2 ms tick 2–5 个/2000（max 5–27 ms），trace 显示发生在 `sched` 段而系统步进仅 0.01 ms，无周期规律；`longrun` 单次 run 判定在忙机上可能左右 WARN/PASS。非代码缺陷。
5. **已排除**：`dirty` 块全块扫描（0.4–0.5 µs）、`scheduler.run_tick` 69 条 spec 遍历（`sched` 主体是 5 个系统步进，合计 ~15 µs）、各系统周期工作（econ 40/400、poli/life/story 周期，在 trace 中均 <50 µs 量级且无慢 tick 命中）、`cells`/`Vec` 重分配尖峰、GC（Rust 无 GC）、`soak.mjs`、`state_hash` 每 tick 调用（longrun 仅终态一次）。

---

## 5. 结论与建议

### 5.1 定性

- **真实 P0 性能缺陷（已定位+已给最小修复）**：每 50 tick 全图 `terrain_digest`；阻塞 V0-18/V0-P15 门禁 + 与 M-08-2 契约冲突。修复后基线 FAIL → PASS（512²/1024² 均 PASS）。
- **不是基准/soak 口径错误**：`step_ms` 未包含任何额外每 tick hash/metrics；尖峰是真实生产路径成本，应修代码而非改门禁口径（除共享机取中位/空闲机复测的统计稳健性外）。
- **需重裁预算？否**：不改 `C-04/TIER-01/02` 与 `GATE-09` 数值；修复后真实内核 p99≈0.94 ms，余量 >2×。
- **残余需后续任务**：地形被神力/脚本写入后的下一次 50 tick 刷新仍会冷算（34/138 ms）；`MacroLife` state hash 0.9 ms 超 STG-8；`AiSystem` 统计群体数未按 TIER 档位；`longrun` 重复 gen。

### 5.2 最小优化（已实现，`perf/sim-tick-spike @ f9b6eb1`）

改动（`crates/wb_sim/src/session/host.rs` + `crates/wb_sim/tests/session_root.rs`）：

- `SimSession` 新增 `terrain_cache: Mutex<TerrainDigestCache>`（`width/height/revisions: Vec<u64>/digest: [u8;32]`）。
- `compute_state_hash()` 用 `cached_terrain_digest()` 取代 `with_world(terrain_digest)`：持读锁逐块比较 `chunk.revision()`；尺寸+逐块 revision 完全一致则直接返回缓存摘要；否则重算并更新缓存。
- **正确性依据**：`C-01/INV-05` 规定任意热层写（`set_*`/`write_cell`）必然 bump 所属块 `revision`；`clear_all_dirty()`/`wake()` 不改 revision（`wb_world/src/grid.rs:642-656`、`522-541`）；`terrain_digest` 只读热层字段，故缓存命中 ⇔ 全图热层字节与上次完全一致。摘要本身字节序列不变 → 金值不变。
- **测试**：`terrain_digest_cache_hits_are_stable_and_invalidate_on_terrain_write`（走 60 tick 缓存命中、两次 snapshot 一致；Power 命令写地形后 `parts.terrain` 改变、control 会话不变；再步进一致）。实测 `cargo test -p wb_sim --test session_root --locked` → **22 passed / 0 failed**；`cargo fmt --all -- --check` exit 0；`cargo clippy -p wb_sim --all-targets --locked -- -D warnings` exit 0。
- **实测效果**（§1.2）：哈希 tick 从 35–40 ms（512²）/ 139–192 ms（1024²）降到 **~0.92 ms / ~0.95 ms**（地形摘要缓存命中 1.6–2.6 µs，剩余为 `hs_ai` 0.87–0.99 ms）；p99 58.36→0.94 ms（512²）、230.21→0.95 ms（1024²）；最终 state hash / events / live 与基线逐项一致；`soak.mjs --quick --driver auto` PASS。
- **移植到 main 提示**：main `db4e4be` 的 `host.rs` 仍为同路径（`refresh_cadence`/`compute_state_hash`/`terrain_digest` 未改），但新增了 `SimSession::from_bootstrapped` 构造器，cherry-pick/合并时需在该构造器的 `Self { .. }` 中同样补 `terrain_cache: Mutex::new(TerrainDigestCache::default())`（以及 bootstrap 注入后首次 `rehash_now` 会按需冷算一次）。

### 5.3 R0 v0.4 候选建议（口径澄清，非改预算数字；供主进程裁决）

> 现行权威仍为 `CONTRACTS-R0.md` v0.3.2；以下为「R0 v0.4 候选（未冻结）」，不改变 `C-04/TIER-*`、`C-04/GATE-09/10` 冻结数值。

| 候选 | 类别 | 内容 | 来源 |
|---|---|---|---|
| `V04-CAND-H1` | 验收/注记（`C-02/SYS-0086`、`C-03/TYPE-17`、`C-04/STG-8`） | 明确 **StateHash@50 必须轻量增量/记忆化**：全图地形摘要按块 `revision` 缓存（或等价增量结构），**禁止每 50 tick 全图重扫**；把 `STG-8`（512² 0.10 / 1024² 0.15 ms）作为 StateHash@50 单次成本验收目标；全图重算只允许发生在 400 tick `world_hash`/存档/检查点，或挪出 tick（后台/分帧）；实现须带 cache-hit+invalidation 测试。 | 本报告；`sim-tick-spike-investigate`；`C-02/SYS-0086` M-08-2 已有禁令 |
| `V04-CAND-H2` | 门禁口径（`C-04/GATE-09` / V0-18 soak） | `longrun`/`soak.mjs` 门禁按 `GATE-09`「3 次取中位并报波动」执行；单次 run 仅作诊断；共享/非空闲机结果标 `[波动]`，正式证据须空闲机或 3 次中位；`verify.mjs` 的 longrun 阶段可保持 3 seed（取中位而非逐 run 全过）。 | 本报告 §1.2/§4；残余噪声 trace |
| `V04-CAND-H3` | 预算/口径澄清（`C-04/STG-8`、`C-02/SYS-0086`） | 明确全图 `world_hash`（400 tick / 存档 / 检查点 / `HashCadence`）**不计入单步 `GATE-09` P99**（与 `SYS-0086` 注一致），并定义其归属（离 tick/后台/存档预算）与不可分帧时的允许上限；禁止将其混入 `step_ms` 门禁或反复以预算重裁掩盖实现缺口。 | `C-02/SYS-0086` 括注；本报告 §3 |

补充（非 R0，建议实现任务）：

- `sim-tick-spike-followup`（P1）：地形变更后的冷重算尖峰 —— 方案 A（推荐、合契约）：StateHash@50 不再含全图地形（用块级/增量摘要或只保留轻量 terrain 校验，400 tick/检查点算全图）；方案 B：`terrain_digest` 改行缓冲批量 blake3（保字节序列、不合金值），预计 512² 34→~5 ms / 1024² 138→~20 ms（仍须分帧/后台）；方案 C：增量分块 Merkle（改哈希值须升 hash schema/GEN_VERSION 并重录金值）。
- `stg8-macro-life-hash`（P1）：`MacroLife::state_hash` 20,000 群体逐字节 FNV ≈0.9 ms；按档位群体数（512² TIER-01 5,000）或对群体摘要缓存/增量（注意保持或显式升级哈希口径）；目标 `STG-8` 0.10/0.15 ms。
- `longrun-init-dedup`（P2）：`longrun` 避免双 gen（`RealDriver::init_from_gen`/`SimSession::from_gen_output`），报告增 `init_ms` 并单列 `gen.ms`/`init_rehash_ms`。

---

## 6. 风险与限制

1. **地形写入后的残余尖峰**：本最小修复只消除“地形未变”时的周期尖峰（longrun/无命令路径 100% 消除）；真实游戏玩家施放神力会 bump revision，下一次 50 tick 仍全图重算（冷算 512² 37.9 ms / 1024² 139.0 ms）。此点必须与 V0-18 门禁通过分开记账（后续任务见 §5.3）。
2. **`hs_ai` 0.9 ms 随世界/档位可能增长**：若 `MacroLife` 群体数按 1024² 20,000/2048² 80,000（TIER-03）扩展，或 `StateHasher` 写入更多字段，可能逼近/超过常规预算；需后续按 STG-8 处理。
3. **共享机噪声**：本轮所有数字取自并发编译中的共享 Windows 机器，max/p99 的绝对值有 2–3× 波动；中位数与 40/2000 的规律性稳定。正式门禁证据仍需空闲机复测（GAP-P01/P18）。
4. **测量范围**：仅 `wb_headless longrun --driver auto/sim`（`SimSession` 组合根）与 `wb_headless` 内 5 个内置系统（econ/life/poli/ai/story）；未覆盖 `wb_app` 渲染/帧调度、`wx`/元素层（尚未接 `SimSession`）、map 2048² 与 `--threads`；`rss_supported=false`（Windows）。
5. **未直接测 main `db4e4be` 的 binary**：通过源码 diff 确认 `refresh_cadence`/`compute_state_hash`/`terrain_digest` 与 3debb34 逐行相同（仅新增 `from_bootstrapped` 等），结论可迁移；合并时按 §5.2 补 `terrain_cache` 初始化。

---

## 7. 证据与复现清单

- 交付：`synthesis/qa/sim-tick-spike-investigation.md`（本文件）、`synthesis/qa/sim-tick-spike-investigation-SUMMARY.md`、`synthesis/blueprint/INBOX.md` 1 条。
- 代码分支（本地，不 push/merge）：`E:\新worldbox项目调查\game-worktrees\sim-tick-spike-investigate`，分支 `perf/sim-tick-spike` @ `f9b6eb1`（基于 `3debb34`）；diff 仅 `crates/wb_sim/src/session/host.rs`（+44/−1）与 `crates/wb_sim/tests/session_root.rs`（+31）。
- 原始数据（`E:/rust/spike-out/`）：
  - 基线 3+3 次：`clean-base512-{1,2,3}/longrun_report.json`、`base512-{1,2,3}/`、`clean-base1024-{1,2,3}/`
  - 优化 3+3 次：`clean-opt512-{1,2,3}/`、`clean-opt1024-{1,2,3}/`
  - soak quick：`soak-quick-base/soak_summary.json`、`soak-quick-opt/soak_summary.json`
  - instrumentation trace：`trace512.txt`、`trace512b.txt`、`trace1024.txt`、`trace512opt.txt`、`trace512opt2.txt`
- 门禁复跑（优化分支）：`cargo fmt --all -- --check` exit 0；`cargo clippy -p wb_sim --all-targets --locked -- -D warnings` exit 0；`cargo test -p wb_sim --test session_root --locked` 22 passed；`cargo build -p wb_headless --release --locked` 成功；`soak.mjs --quick --driver auto` PASS。
- 对照契约/文档：`synthesis/blueprint/CONTRACTS-R0.md` v0.3.2（`C-02/SYS-0086`、`C-03/TYPE-17`、`C-04/TIER-01/02`、`C-04/STG-8`、`C-04/GATE-09/10`）、`synthesis/blueprint/PERF_BUDGET.md` v1.2、`docs/V0_18_SOAK_LONGRUN_REPORT.md`（分支 `3debb34`）、`synthesis/qa/impl-review-v0-06-18.md` §5。
