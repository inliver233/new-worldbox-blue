# lod-catchup-bench — LOD 远区积分 / `catch_up` 补结最小可跑原型

纯 Rust、**std-only 零外部依赖**、整数/Q12 定点、纯确定性。把蓝图 **13 章 §4**（远区积分 `INT-01…INT-08` 形式化、`F_n` 闭式、误差界、`catch_up` 七步、观察者一致性测试）与 **06 §4.4 / 08 §13.2** 的 LOD 四档（`Loaded/Settled/Periphery/Background`，`SimMode` 持久分区、迟滞、入档；**禁止相机决定**）以及 **D-02「积分补结须等价测试」** 做成最小可跑原型并实测。

- 结论与对蓝图的可引用数字：`synthesis/blueprint/prototype-results-lod.md`（主文件 `prototype-results.md` 末尾有链接）
- 原始输出：`results/run1.txt`、`results/run2.txt`、`results/run3.txt`（3 次完整运行）；单测清单：`results/tests.txt`
- 状态戳：所有数字为 `[原型实测·开发机]` + `[原型未迁移]`（i7-12700H/20T·15.8 GiB·Win11 10.0.26100·rustc 1.100.1 release opt3/lto=thin/cgu=1；32 并发背景负载环境；3 次运行取中位；不是验收阈值）。

## 运行

```bash
export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' CARGO_TARGET_DIR='E:\rust\target-lod'
cd prototype/lod-catchup-bench
cargo test --release                 # 28 项正确性单测（约 0.03 s）
cargo run --release                  # 误差表 + 观察者一致性 + 性能基准 + 确定性（数秒）
cargo run --release > results/runN.txt
```

## 模块

| 文件 | 内容 |
|---|---|
| `src/model.rs` | 统计群体/聚落 `Group`（`pop` 整数 + `pop_acc` Q12 余量、`food` Q12、`housing`、`land_cap`、`mood` 千分比、`last_tick`、`mode`、`dirty`、`revision`、迟滞计数、`focus`）；`BgState`（背景标量 `pop_q12/food/mood/last_tick`）与 `to_bg/write_bg` 互转；`step_active` 参考全量精算；`apply_event` 到期离散事件；`metrics`/`world_checksum`/`init_world` |
| `src/integrate.rs` | Q32 查表 `LUT_n = (1 − r/4096)^n`（n≤1024，n=0..=64 的 r）与 `(7/8)^n`；`f_n_pop_q12`、`avg_pop_q12_geom`、`apply_f_n`、`integrate_range`（按积分点 + 到期事件分段）；`catch_up` 七步、`catch_up_exact`（P1 安全回退）、`integrate_block`、`advance_exact`；`CatchUpRecord` |
| `src/zone.rs` | `SimMode` 四档状态机 `fsm_step`/`zone_check`/`step_world`（迟滞 2 热 / 4 冷 / Periphery→Background 8 冷；错相检查 `(tick + 7·id) % 8`）；`observer_experiment`（直接周期）、`zone_machine_experiment`（完整状态机）、`error_table`/`error_table_period`、`hysteresis_bench` |
| `src/serialize.rs` | 入档：`LODW1` 文本 canonical 格式（档位/迟滞/`last_tick`/`dirty`/`revision`/`focus`/`pop_acc` 全入档）+ FNV-1a 尾校验；`BG1` 背景标量编解码 |
| `src/bench.rs` | 基准：Active、Background 全量扫/错相推进、catch_up、迟滞套件 |
| `src/rng.rs` | SplitMix64 终结器 `mix64`/`hash3`、`Rng`、FNV-1a |
| `src/tests.rs` | 28 项单测 |
| `src/main.rs` | 打印误差表 / 一致性 / 基准 / 确定性（固定 seed `0x5EED1234ABCD0001`） |

## 模型（最小但真实；每 tick 固定顺序，全部整数确定性）

每个 `Group` 是一个统计群体/聚落；`step_active`（10 Hz 语义）每 tick：

1. **食物**：`prod = min(pop, land_cap) · 12`，`consume = pop · 8`（Q12；即 12/4096、8/4096 食物单位/人/tick）；`raw = food + prod − consume`；`food' = clamp(raw, 0, food_cap)`；缺口 `shortfall = max(0, −raw)`。
2. **饥荒死亡**：`famine_deaths = ceil(shortfall / 512)`（Q12；任何缺口至少 1 人）。
3. **人口（INT-07 同形几何收敛）**：`pop_q12 = pop·4096 + pop_acc`；`pop_q12' = pop_q12 + (r·(Popt_q12 − pop_q12))/4096 − famine_deaths·4096`，`Popt = min(land_cap, housing)`；clamp `[0, housing·4096]`；`pop = pop_q12' >> 12`、`pop_acc = pop_q12' & 4095`。`pop_q12 == 0` 为灭绝吸收态（不自动重生）。`r ∈ {12,16,20,24,32}`（Q12），`Δ>0` 记出生、`Δ<0` 记自然死亡。
4. **情绪**：`target = 300 + 700·food/food_cap`；`mood' = mood + (target − mood)/8`，clamp `[0, 1000]`。
5. **离散事件（到期 tick，`(tick + id) % 40 == 0`）**：`hash3(seed, id, tick) % 8`：0 → 丰收 `food += food_cap/16`；1 → 瘟疫 `pop -= pop/64`；其余无。**先连续量、后离散事件**。

> 关键实现坑（已踩并修正）：整数除法向零截断使 `pop + (r·(Popt−pop))/4096` 在 `|gap| < 4096/r` 时出现**死区**（r=16 时 ~256 人永不收敛），导致闭式与精算误差 34%+；改为 Q12 人口余量 `pop_acc` 后死区降到 <0.1 人，n=1 仍逐位等价。情绪保留整数死区（≤7‰）。

## 闭式 `F_n` 与误差界

- `INT-07` 人口：`P_n = P0 + trunc((Popt − P0)·(1 − q^n))`，`q = 1 − r/4096`，`LUT_n = q^n` 以 **Q32** 预计算（`(d·(1−LUT_n)) >> 32`，先取绝对值再定符号 = 向零截断）。**n=1 时与精算逐位相等**（`1 − q = r/4096`）。
- `INT-06` 食物：`food_n = clamp(food0 + n·net(pop_avg), 0, food_cap)`，`net(p) = min(p, land_cap)·12 − p·8`；`pop_avg` 用几何轨迹闭式均值 `Popt − d0·(1 − q^n)/(n·(1−q))`（Q12 标量，n=1 时 = `pop0`）；`raw < 0` 时按 `ceil(−raw/512)` 扣饥荒死亡（离散修正）。**n=1 时与精算逐位相等**。
- 情绪：`mood_n = target + (mood0 − target)·(7/8)^n`（Q32 查表；n=1 相等）。
- 实测误差表（1000 组，270 组初始 `land_cap < pop` 饥荒压力；A=逐 tick `step_active`，B=`catch_up(0→n)` 按 INTEGRATE 周期 8 分段 + 到期事件；3 次运行结果完全相同）：

| n | max\|Δpop\| (人) | pop_rel max / p95 / mean | max\|Δfood\| (Q12) | food_rel max / p95 / mean | max\|Δmood\| | exact pop / food | agg pop / food rel |
|---|---|---|---|---|---|---|---|
| 1 | 0 | 0 / 0 / 0 | 0 | 0 / 0 / 0 | 0 | 1000 / 1000 | 0 / 0 |
| 8 | 0 | 0 / 0 / 0 | 32 | 0.0081% / 0.0033% / 0.0010% | 4 | 1000 / 342 | 0 / 0.0001% |
| 10 | 0 | 0 / 0 / 0 | 32 | 0.0107% / 0.0035% / 0.0012% | 5 | 1000 / 279 | 0 / 0.0001% |
| 40 | 1 | 1.3699% / 0 / 0.0039% | 104 | 0.0201% / 0.0080% / 0.0028% | 8 | 993 / 117 | 0.0013% / 0.0001% |
| 100 | 1 | 0.9346% / 0 / 0.0019% | 168 | 0.0281% / 0.0115% / 0.0038% | 9 | 996 / 109 | 0.0016% / 0.0002% |
| 400 | 1 | 1.6393% / 0 / 0.0087% | 304 | 0.0356% / 0.0129% / 0.0028% | 9 | 986 / 552 | 0.0023% / 0.0013% |
| 1000 | 1 | 1.3514% / 0 / 0.0086% | 1960 | 0.2295% / 0.0035% / 0.0008% | 6 | 980 / 934 | 0.0066% / 0.0003% |

- 注：`pop_rel max` 由小人口组（~73 人）的 **1 人舍入**主导（1/73 ≈ 1.37%），不是累计漂移；绝对误差始终 ≤1 人。
- **误差界（实测 + 推导）**：
  - 人口：`|Δpop| ≤ 1 + ⌊n/4096 + |d_q12|·n/2^32⌋ + 饥荒取整项`；n≤1000 实测 max = 1 人（Q12 轨迹每步向零截断 ≤1 Q12 单位，LUT 误差 ≤ n·2^-32）。
  - 食物：`|Δfood| ≤ n·8 Q12`（整数 pop 向下取整 vs 几何均值每 tick ≤1 人 × 净率灵敏度 ≤8 Q12/tick）；n=400 上界 3200 Q12、实测 304 Q12；n=1000 上界 8000 Q12、实测 1960 Q12（0.48 食物单位）；饥荒区间额外 ≤ n 人的取整项（本夹具实测 0）。
  - 情绪：≤9‰（整数松弛死区）。
- **折叠分段对照**（Background rtsim 表按 period=40 分段 `F_40` + 到期事件，而非 INTEGRATE 周期 8 分段；1000 组）：n=40/400/1000 的 `max|Δpop|` 同为 1，`max|Δfood|` 160/656/1888 Q12（food_rel max 0.037%/0.106%/0.221%），agg rel ≤0.008%，**仍在设计界内且快 2.8–4.6×**。

## `catch_up` 七步（`integrate.rs::catch_up`）

① 读背景态（`to_bg()`：`pop_q12/food/mood/last_tick`；`t1 ≤ t0` 返回 `None` = 幂等/单调）→
② 按经过 tick 积分：`(t0, t1]` 内取 `INTEGRATE` 积分点（周期 8，相位 `mix64(0x494E5445 ^ id·C) % 8`）与到期离散事件 tick 的有序并集，逐段 `apply_f_n(n = s_k − s_{k−1})`；到事件 tick 先连续量后 `apply_event` →
③ 边界/钳制（pop∈[0,min(housing,POP_MAX)]、food∈[0,food_cap]、mood∈[0,1000]、pop_acc∈[0,4095]）→
④ 写回活跃态（`write_bg`，`last_tick = t1`）→
⑤ 标记 `dirty = true`、`revision += 1` →
⑥ 一致性记录 `CatchUpRecord{id,t0,t1,intervals,events,pop_before/after,food_before/after,clamped,exact,checksum}` →
⑦ 切换 zone → `Loaded`，清零迟滞计数。

`integrated=false` 时走 `catch_up_exact`（逐 tick `step_active`，与精算逐位一致；P1 安全默认）。`catch_up` 只依赖 `(状态@t0, t0, t1, seed)`，不读镜头/线程数/墙钟。

## LOD 四档与迟滞（`zone.rs`）

- `SimMode::{Loaded, Settled, Periphery, Background}`；`focus` 为模拟状态（`CommandKind::Focus` / 事件写入），**绝不读镜头**。
- 状态转移（`fsm_step`）：热：连续 `hot_enter=2` 次检查 → `Loaded`（从 `Periphery/Background` 先 `catch_up`；从 `Settled` 先精确同步）；冷：`Loaded` 连续 `cold_exit=4` 次 → `Settled`（每 4 tick 精确补步），`Settled` 再 4 次 → `Periphery`（每 8 tick `F_n`），`Periphery` 再 `cold_to_bg=8` 次 → `Background`（每 40 tick `F_40`，按 `id % 40` 错相，与到期事件同相）。检查每 8 tick 错相一次（`(tick + 7·id) % 8 == 0`）。
- 切换全部是逻辑状态并**入档**（`LODW1` 编码含 `mode/dirty/revision/streak_hot/streak_cold/focus/pop_acc/last_tick` + FNV-1a 校验；损坏/截断返回 `None`）。
- 已知坑：从 `Settled`/`Periphery` 降档前必须先同步/保留 `last_tick`（否则跳 tick）；周期积分刚好在检查前完成时 `catch_up` 返回 `None`，`zone_check` 仍须切 zone（已处理）。

## 观察者一致性（对照组全程 Active；实验组暖 Loaded 20 tick → 冷 Background 周期积分 → 周期末 `catch_up`；256 组，3 次运行结果相同）

| 场景 | ticks | cycles | agg pop / food rel | max 组 pop / food rel（p95 / mean） | max\|Δpop\| / \|Δfood\| | FirstDivergence（>2% pop 或 >5% food） | 逐 tick 最大 agg 偏差 | within_bounds |
|---|---|---|---|---|---|---|---|---|
| cold=40 | 1800 | 30 | 0.0028% / 0.0000% | 1.0526% (0 / 0.0048%) / 0.0083% (0 / 0) | 1 / 56 | None | 1.70% / 2.32% | true |
| cold=50 | 2100 | 30 | 0.0070% / 0.0000% | 1.4085% (0 / 0.0095%) / 0.0036% (0 / 0) | 1 / 56 | None | 1.71% / 2.42% | true |
| cold=100 | 3600 | 30 | 0.0042% / 0.0000% | 0.4831% (0 / 0.0040%) / 0.0000% | 1 / 0 | None | 1.71% / 2.42% | true |
| cold=400 | 4200 | 10 | 0.0056% / 0.0000% | 1.1111% (0 / 0.0115%) / 0.0000% | 1 / 0 | None | 1.71% / 2.42% | true |
| 完整 zone 状态机（迟滞 2/4/8，warm=300 cold=700） | 4200 | 4 | 0.0000% / 0.0000% | 0 / 0 | 0 / 0 | None | 0.30% / 0.61% | true |
| 完整 zone 状态机（无迟滞） | 4200 | 4 | 0.0000% / 0.0000% | 0 / 0 | 0 / 0 | None | 0.42% / 1.01% | true |

- 逐 tick 比较包含 Background 周期积分的**滞后**（≤1 个积分周期 40 tick），故瞬态 agg 偏差可达 1.71% pop / 2.42% food，仍低于设计界；周期末 `catch_up` 对齐后误差回到 ≤0.09% agg pop、≤0.44% 单组 food、≤2 人 / ≤6860 Q12（1.67 食物）。
- 完整 zone 状态机（含迟滞延迟与 40 tick 错相）4 个冷/暖周期后终态与对照组逐位相等（`max|Δpop|=0, max|Δfood|=0`）。
- 确定性：同参数两次运行 `experiment_checksum` / `control_checksum` 全同；双实例 `catch_up(0→400)` 校验和全同。

## 性能基准（3 次完整运行中位；`results/run{1,2,3}.txt`）

| 项 | 规模 | 实测 | 备注 |
|---|---|---|---|
| ① Active 全量精算 | 1,000 组 | **6.6 µs/tick**（p95 6.7–6.9；6.6 ns/组） | 3 次 6.6/6.6/6.6 |
| ① Active 全量精算 | 2,000 组 | **13.2 µs/tick**（6.6 ns/组） | 3 次 13.2/13.2/13.2 |
| ② Background 全量单 tick 扫（最坏） | 20,000 组 `F_8` / `F_40` | **320.2 / 303.7 µs**（16.0 / 15.2 ns/组） | 全部 20k 同 tick 积分（不现实的最坏） |
| ② Background 全量单 tick 扫（最坏） | 200,000 组 `F_8` / `F_40` | **3,256.8 / 3,057.2 µs**（16.3 / 15.3 ns/组） | 同上；`[波动]` 3.2–3.7 ms |
| ② Background 错相摊销（period=40，`id%40`，含事件） | 20,000 组（500/tick） | **14.9 µs/tick**（p95 16.6–19.9） | 3 次 14.9/14.7/15.1 |
| ② Background 错相摊销（period=40） | 200,000 组（5,000/tick） | **194.1 µs/tick**（p95 273–371） | 3 次 191.8/194.1/211.7；≈0.19 ms/tick |
| ② Periphery 错相摊销（period=8） | 20,000 组（2,458/tick） | **93.7 µs/tick**（p95 107–169） | 3 次 93.5/93.7/95.8 |
| ② Periphery 错相摊销（period=8） | 200,000 组（24,693/tick） | **1,490.0 µs/tick**（p95 1,960–2,214）`[波动]` | 3 次 1,395.7/1,490.0/2,004.7；200k 全 Periphery 不可行 |
| ③ catch_up 切回 Loaded（0→40 tick，1000 组） | 1000 组，6.72 段/组、1 事件/组 | **161.6 µs total**（0.162 µs/组）`[波动]` 134–188 | `catch_up_exact` 324.6 µs（2.0×）；折叠 period=40 67.0 µs（2.8×） |
| ③ catch_up 切回 Loaded（0→400 tick，1000 组） | 1000 组，59.6 段/组、10 事件/组 | **1,078.3 µs total**（1.078 µs/组） | 折叠 period=40 230.0 µs（4.6× faster） |
| ④ 迟滞防抖（1000 组 × 10,000 tick，检查周期 8，信号每 burst 次检查翻转） | burst=1（toggle 8） | 切换 **0 vs 1,249,500**；Loaded 占比 100% vs 50.0% | 无迟滞每次检查都抖 |
| ④ | burst=2（toggle 16） | **0 vs 937,500**；100% vs 50.0% | |
| ④ | burst=4（toggle 32） | **311,000 vs 625,500**（0.497×）；75.1% vs 50.0% | |
| ④ | burst=8（toggle 64） | **233,500 vs 313,500**（0.745×）；62.6% vs 50.0% | 慢信号下迟滞不再减少切换（只抑噪） |

- `size_of::<Group>() = 64 B`（200,000 组 ≈ 12.8 MiB 活跃态；背景标量 32 B/组 ≈ 6.4 MiB）。
- 对照 13 章预算：Active 1,000–2,000 组仅 6.6–13.2 µs/tick；Background 200,000 单位按 40 tick 错相摊销 **≈0.19 ms/tick**（0.1 ms 量级成立；20,000 单位 14.9 µs/tick），前提是**相位分组存储**（每 tick 只遍历到期桶，而非全表扫相位）；若全量单 tick 扫 200k 会到 3.1–3.3 ms（不可接受）。
- 100× 倍速（每 tick 1 ms）：Background 200k 的 0.19 ms 占 19%；若把 200k 放在 Periphery（8 tick）则 1.49 ms > 1 ms → 压力档 200k 抽象人口必须走 Background（40 tick）/rtsim 表，Periphery 仅用于远区具名聚落。

## 对 13 / 06 / 08 章与 `PERF_BUDGET.md` 的建议（供主进程裁决）

1. **`F_n` 的整数实现要点写入 13 §4.3**：人口必须带 Q12 小数余量（`pop_acc` 或 `pop_q12`），否则 `pop + (r·(Popt−pop))/4096` 向零截断有 `4096/r` 人死区（r=16 → 256 人），闭式与精算误差 34%+；LUT 用 Q32（Q12 在 n=400、|d|~400 时误差可达数百人），n=1 用 `trunc((Popt−P0)·r/4096)` 形式保证逐位等价。
2. **误差界表可直接引用**：pop ≤1 人（n≤1000，1000 组含 27% 饥荒组）；food ≤ n·8 Q12 上界、实测 0.48 食物单位@n=1000；观测一致性 40/50/100/400 tick 冷期全部 ≤2% pop / ≤5% food 界（聚合 ≤0.09%，逐组 ≤1.64% 且由 1 人舍入主导）。`[原型实测·开发机]` `[原型未迁移]`。
3. **`catch_up` 分段粒度**：按 §4.3 的 INTEGRATE 周期 8 分段，1000 组补 400 tick 需 ~1.08 ms（59.6 段/组）；Background（rtsim 表）补结按 rtsim 周期 40 折叠为 `F_40` 分段仅 0.23 ms（4.6×），误差仍在界内（food_rel max 0.106%@n=400）。建议 13 §4.3 明确「`Periphery` 按 8 tick 积分点、`Background` 可按 40 tick 折叠分段」，并要求 `catch_up` 的批量成本计入激活预算（1000 组切回 ~0.16–1.08 ms，应分帧/按块触发）。
4. **Background 200k 预算**：实测 194 µs/tick（40 tick 错相、相位分组、含到期事件）——支持 13 章「抽象人口靠事件/积分与相位分组存储」（EV-P15 方向）；须写死「不得全表扫相位」（全量扫 200k 为 3.1 ms）。Periphery 200k 1.49 ms/tick 不可行。
5. **迟滞代价**：2/4/8 迟滞在检查点抖动信号下把切换压到 0（快速抖动）–0.50×（32 tick 周期），代价是 Loaded 响应延迟 16 tick、退出延迟 32 tick；在 `warm=300/cold=700` 周期下切换数不变（4096）且终态逐位一致。06 §4.4 的「进 2 退 4」实测成立，建议补注「冷信号 <32 tick 不降档」的语义。
6. **`SimMode` 状态机**：`Settled→Periphery` 前必须精确同步到当前 tick；`Periphery→Background` 保留 `last_tick` 不清零；周期积分恰好落在检查 tick 时 `catch_up` 返回 `None` 但 zone 仍须切换——三条都应写入 13 §4.3 伪代码注释。

## 未覆盖 / `[待验证]`

- 单组模型仅 `(pop, food, mood)` + 离散丰收/瘟疫；未覆盖 `INT-01…INT-05/INT-08`（植被/水分/水位/焦土/冰雪/文化权重）、多组迁移/商队、事件账本与 `EventLog` 逐事件等价（事件率 ≤1‰ 门禁未测，仅校验事件计数一致）。
- 饥荒/灭绝区间只做了 1000 组样本（270 组初始超载）与单组 land_cap=0 灭绝测试；长时间（20,000 tick）`observer_consistency_20000t`、极端饥荒下 F_n 饥荒修正的误差上界未测。
- 真实 `wb_world` 32×32 块 / `ChunkSim`、存档段往返（仅 `LODW1` 文本往返）、`world_hash` 全量、与渲染/相机无关性（`T-PF-04`）未接入。
- 空闲机复测；`Group` 字段布局/大小与生产 `wb_sim` 实体表不同；性能数字为原型量级，不是验收阈值。
