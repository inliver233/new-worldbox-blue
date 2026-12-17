# lod-catchup-bench — LOD 远区积分 / `catch_up` 补结原型（13 章 §4 / 06 §4.4 / 08 §13.2 / D-02）

> 原型：`prototype/lod-catchup-bench/`（纯 Rust、std-only 零外部依赖、整数/Q12 定点、纯确定性；`README.md`、`src/{model,integrate,zone,serialize,bench,rng,main,tests}.rs`、`results/run{1,2,3}.txt`、`results/tests.txt`）。
> 口径：`[原型实测·开发机]` `[原型未迁移]`。主机 i7-12700H（14C/20T，24 MiB L3）/ 15.8 GiB / Win11 10.0.26100 / rustc 1.100.1 release（opt3 / lto=thin / cgu=1）；32 并发背景负载环境；3 次完整运行取中位（性能项标 `[波动]` 者 3 次间差异 >10%）；固定 seed `0x5EED1234ABCD0001`；28 项单测全过（`results/tests.txt`）。数字不是验收阈值，整机验收只认 `wb_headless bench`（DR-06 / GAP-P18）。
> 本文件独立成文，`prototype-results.md` 末尾仅留链接，避免并发追加冲突。

## 0. 范围与交付对照

| 任务书要求 | 原型实现 |
|---|---|
| 微观个体/聚落模型（`pop`、`food`、`housing`、`mood`；出生/死亡/消耗/上限；`step_active` + `metrics`） | `model.rs::Group`（64 B；`pop` 整数 + `pop_acc` Q12 余量、`food` Q12、`housing`、`land_cap`、`mood` 千分比、`r_q12`、`food_cap`、`last_tick`、`mode`、`dirty`、`revision`、`streak_hot/cold`、`focus`）；`step_active`（10 Hz 语义）；`metrics`、`world_checksum`、`init_world` |
| Background 积分器（LOD3）：`(pop, food)` 闭式/查表 `F_n`，支持 n=1/10/40/400；背景标量态与活跃态互转 | `integrate.rs`：Q32 查表 `LUT_n=(1−r/4096)^n`（n≤1024）与 `(7/8)^n`；`f_n_pop_q12`、`avg_pop_q12_geom`、`apply_f_n`（连续闭式 + 饥荒离散修正 + clamp）；`BgState{id,pop_q12,food,mood,last_tick}` 与 `to_bg/write_bg` |
| `catch_up` 七步（读背景态→积分→钳制→写回→dirty→一致性记录→切 zone）；zone 四档 + 迟滞；入档可序列化 | `integrate.rs::catch_up`（七步逐条注释 + `CatchUpRecord`）、`catch_up_exact`（P1 安全回退）；`zone.rs::fsm_step/zone_check/step_world`（`Loaded/Settled/Periphery/Background`；进 2 热 / 退 4 冷 / Periphery→Background 8 冷；`focus` 为模拟状态、不看镜头）；`serialize.rs`（`LODW1` 文本 canonical + FNV-1a 校验、`BG1` 背景标量） |
| 观察者一致性测试（对照全程 Active vs 实验组在 LOD 间切换/40/400 tick 后 `catch_up`；相对误差、FirstDivergence、误差界公式/表） | `zone.rs::observer_experiment`（直接周期：暖 20 tick → 冷 40/50/100/400 tick Background → 周期末 `catch_up`；256 组）、`zone_machine_experiment`（完整状态机 + 迟滞）、`error_table`/`error_table_period`；`tests.rs` 第 5/6/20 项 |
| 性能基准（3 次中位）：Active 1k/2k；Background 20k/200k；catch_up 1k 切回；迟滞切换 vs 无迟滞 | `bench.rs`：`bench_active`、`bench_bg_full_sweep`、`bench_bg_staggered`（相位分桶）、`bench_catchup`（+ exact / 折叠 period=40 对照）、`bench_hysteresis_suite`；`main.rs` 输出、`results/run{1,2,3}.txt` |
| ≥15 测试：n=1 等价、n 步误差界、catch_up 幂等/单调、zone 迟滞、确定性双实例、边界（归零/封顶）、序列化往返 | 28 项（见 §5） |

## 1. 模型（最小但真实；每 tick 固定顺序、全整数）

每个 `Group` 为统计群体/聚落；`step_active`：

1. 食物：`prod = min(pop, land_cap)·12`、`consume = pop·8`（Q12），`raw = food + prod − consume`，`food' = clamp(raw, 0, food_cap)`，缺口 `shortfall = max(0, −raw)`；
2. 饥荒死亡：`famine_deaths = ceil(shortfall / 512)`（向上取整：任何缺口至少 1 人，避免小群体 0 食物卡死）；
3. 人口（INT-07 同形几何收敛）：`pop_q12 = pop·4096 + pop_acc`；`pop_q12' = pop_q12 + (r·(Popt_q12 − pop_q12))/4096 − famine_deaths·4096`，`Popt = min(land_cap, housing)`；clamp `[0, housing·4096]`；`pop = pop_q12' >> 12`、`pop_acc = pop_q12' & 4095`；`pop_q12 == 0` 为灭绝吸收态；`r ∈ {12,16,20,24,32}`（Q12），`Δ>0` 记出生、`Δ<0` 记自然死亡；
4. 情绪：`target = 300 + 700·food/food_cap`，`mood' = mood + (target − mood)/8`，clamp `[0,1000]`；
5. 到期离散事件（`(tick + id) % 40 == 0`）：`hash3(seed, id, tick) % 8` → 0 丰收 `food += food_cap/16`、1 瘟疫 `pop -= pop/64`；**先连续量、后离散事件**（与 13 §4.3 顺序一致）。

初始化：N 组；`pop0∈[50,400)`、`housing=pop0+[50,550)`、`land_cap∈[0.75·pop0, 1.75·pop0)`（约 25% 初始超载 → 饥荒压力；实测 270/1000）、`food_cap=(150..400)·4096`、`food=30–90%·food_cap`、`mood∈[500,900)`。

**关键实现坑（已修正并回归）**：整数除法向零截断使 `pop + (r·(Popt−pop))/4096` 在 `|gap| < 4096/r` 时出现**死区**（r=16 时 256 人、r=40 时 102 人永不收敛），闭式与精算误差达 34%+（首版实测 `cold=40` agg pop 34.4% / 单组 97%）。改为 Q12 人口余量 `pop_acc` 后死区 <0.1 人，n=1 仍逐位等价。情绪保留整数死区（≤7‰）。

## 2. 闭式 `F_n` 与误差界

- **人口（INT-07）**：`P_n = P0 + trunc((Popt − P0)·(1 − q^n))`，`q = 1 − r/4096`，`LUT_n = q^n` 以 **Q32** 预计算；`delta = (|d|·(1−LUT_n)) >> 32` 后定符号（向零截断；`|d|·(1−LUT_n) < 1.8e18` 用 u64 安全，避免 i128 软除）。n=1 时 `1−q = r/4096`，与精算逐位相等（含向零截断与 clamp）。
- **食物（INT-06）**：`food_n = clamp(food0 + n·net(pop_avg), 0, food_cap)`，`net(p)=min(p,land_cap)·12 − p·8`；`pop_avg` 用几何轨迹闭式均值 `Popt − d0·(1−q^n)/(n·(1−q))`（Q12 标量；n=1 时 = `pop0`）；`raw<0` 时 `pop -= ceil(−raw/512)`（饥荒离散修正）。n=1 与精算逐位相等。
- **情绪**：`mood_n = target + (mood0 − target)·(7/8)^n`（Q32 查表）；n=1 相等。
- 查询表在首次调用时构建（`OnceLock`）：65 个 r × 1025 个 n（约 533 KiB）+ 1025 mood；n>1024 用 Q32 快速幂回退。

**误差表（1000 组，270 组初始超载；A=逐 tick `step_active` n 步，B=`catch_up(0→n)` 按 INTEGRATE 周期 8 分段 + 到期事件 + 饥荒修正；3 次运行结果逐位相同）**

| n | max\|Δpop\|（人） | pop_rel max / p95 / mean | max\|Δfood\|（Q12） | food_rel max / p95 / mean | max\|Δmood\| | exact pop / food（/1000） | agg pop / food rel |
|---|---|---|---|---|---|---|---|
| 1 | 0 | 0 / 0 / 0 | 0 | 0 / 0 / 0 | 0 | 1000 / 1000 | 0 / 0 |
| 8 | 0 | 0 / 0 / 0 | 32 | 0.0081% / 0.0033% / 0.0010% | 4 | 1000 / 342 | 0 / 0.0001% |
| 10 | 0 | 0 / 0 / 0 | 32 | 0.0107% / 0.0035% / 0.0012% | 5 | 1000 / 279 | 0 / 0.0001% |
| 40 | 1 | 1.3699% / 0 / 0.0039% | 104 | 0.0201% / 0.0080% / 0.0028% | 8 | 993 / 117 | 0.0013% / 0.0001% |
| 100 | 1 | 0.9346% / 0 / 0.0019% | 168 | 0.0281% / 0.0115% / 0.0038% | 9 | 996 / 109 | 0.0016% / 0.0002% |
| 400 | 1 | 1.6393% / 0 / 0.0087% | 304 | 0.0356% / 0.0129% / 0.0028% | 9 | 986 / 552 | 0.0023% / 0.0013% |
| 1000 | 1 | 1.3514% / 0 / 0.0086% | 1960 | 0.2295% / 0.0035% / 0.0008% | 6 | 980 / 934 | 0.0066% / 0.0003% |

- `pop_rel max` 由小人口组（~73 人）的 **1 人舍入**主导（1/73 ≈ 1.37%），非累计漂移；绝对误差 ≤1 人。normal/famine 分组最大 pop_rel：n=400 normal 1.2048% / famine 1.6393%，food_rel 0.0241% / 0.0356%。
- **误差界公式（实测 + 推导）**：
  - 人口：`|Δpop| ≤ 1 + ⌊n/4096 + |d_q12|·n/2^32⌋ + 饥荒取整项`（Q12 轨迹每步向零截断 ≤1 Q12 单位；LUT 误差 ≤n·2^-32）；n≤1000 实测 max = 1 人。
  - 食物：`|Δfood| ≤ n·8 Q12`（整数 pop 向下取整 vs 几何均值，每 tick 偏差 ≤1 人 × 净率灵敏度 ≤8 Q12/tick）；n=400 上界 3200 Q12、实测 304 Q12；n=1000 上界 8000 Q12、实测 1960 Q12（0.48 食物单位）；饥荒区间额外 ≤n 人取整项（本夹具实测 0）。实测食物误差不随 n 严格单调（clamp 与事件主导，n=1000 时 934/1000 组逐位相等）。
  - 情绪：≤9‰（整数松弛死区）。
- **折叠分段对照**（Background rtsim 表按 period=40 分段 `F_40` + 到期事件，1000 组，逐位确定）：n=40/400/1000 → `max|Δpop|=1`；`max|Δfood|=160/656/1888 Q12`（food_rel max 0.037%/0.106%/0.221%）；`max|Δmood|=15/13/7`；agg rel ≤0.008%。**仍在设计界内，且比周期 8 分段快 2.8–4.6×**。

## 3. `catch_up` 七步与 LOD 四档状态机

- `catch_up(g, t1, seed)`：① 读背景态 `to_bg()`（`t1 ≤ last_tick` 返回 `None`：幂等/单调）→ ② `integrate_range(t0→t1, period=8)`：取 `(t0, t1]` 内 INTEGRATE 积分点（周期 8，相位 `mix64(0x494E5445 ^ id·C) % 8`）与到期事件 tick 的有序并集，逐段 `apply_f_n`，到事件 tick 先连续后事件 → ③ 边界/钳制 → ④ `write_bg` 写回活跃态（`last_tick=t1`）→ ⑤ `dirty=true, revision+=1` → ⑥ `CatchUpRecord`（t0/t1/intervals/events/pop_before/after/food_before/after/clamped/exact/checksum）→ ⑦ 切 `Loaded` 并清零迟滞。`integrated=false` 走 `catch_up_exact`（逐 tick `step_active`，与精算逐位一致，P1 安全默认）。`catch_up` 只依赖 `(状态@t0, t0, t1, seed)`。
- **zone 状态机**（`fsm_step` 纯函数 + `zone_check` 副作用）：热 `focus=true` 连续 2 次检查 → `Loaded`（`Periphery/Background` 先 `catch_up`；`Settled` 先精确同步）；冷：`Loaded` 4 次 → `Settled`（每 4 tick 精确补步）、`Settled` 4 次 → `Periphery`（每 8 tick `F_n`）、`Periphery` 8 次 → `Background`（每 40 tick `F_40`，`id % 40` 错相，与到期事件同相）。检查错相 `(tick + 7·id) % 8 == 0`。`focus` 是模拟状态（`CommandKind::Focus`/事件），**不读镜头**。
- 入档：`LODW1` 文本 canonical（`id pop pop_acc food mood housing land_cap r_q12 food_cap last_tick mode dirty revision streak_hot streak_cold focus`）+ 尾部 FNV-1a；损坏/截断返回 `None`；`BG1` 编码背景标量。
- 三条实现注意（建议写入 13 §4.3 伪代码）：`Settled→Periphery` 前必须精确同步到当前 tick；`Periphery→Background` 保留 `last_tick` 不清零；周期积分恰好落在检查 tick 时 `catch_up` 返回 `None`，`zone_check` 仍须切 `Loaded`。

## 4. 观察者一致性（256 组；对照组全程 Active；实验组暖 20 tick Loaded → 冷 Background 周期积分 → 周期末 `catch_up`；ticks 取 cycle 整数倍；3 次运行逐位相同）

| 场景 | ticks / cycles | agg pop / food rel | max 组 pop rel（p95 / mean） | max 组 food rel（p95 / mean） | max\|Δpop\| / \|Δfood\|（人 / Q12） | FirstDivergence（>2% pop 或 >5% food） | 逐 tick 最大 agg 偏差（pop / food） | within_bounds |
|---|---|---|---|---|---|---|---|---|
| cold=40 | 1800 / 30 | 0.0028% / 0.0000% | 1.0526% (0 / 0.0048%) | 0.0083% (0 / 0) | 1 / 56 | None | 1.70% / 2.32% | true |
| cold=50 | 2100 / 30 | 0.0070% / 0.0000% | 1.4085% (0 / 0.0095%) | 0.0036% (0 / 0) | 1 / 56 | None | 1.71% / 2.42% | true |
| cold=100 | 3600 / 30 | 0.0042% / 0.0000% | 0.4831% (0 / 0.0040%) | 0.0000% (0 / 0) | 1 / 0 | None | 1.71% / 2.42% | true |
| cold=400 | 4200 / 10 | 0.0056% / 0.0000% | 1.1111% (0 / 0.0115%) | 0.0000% (0 / 0) | 1 / 0 | None | 1.71% / 2.42% | true |
| 完整 zone 状态机（迟滞 2/4/8，warm=300 cold=700） | 4200 / 4 | 0.0000% / 0.0000% | 0.0000% (0 / 0) | 0.0000% (0 / 0) | 0 / 0 | None | 0.30% / 0.61% | true |
| 完整 zone 状态机（无迟滞） | 4200 / 4 | 0.0000% / 0.0000% | 0.0000% (0 / 0) | 0.0000% (0 / 0) | 0 / 0 | None | 0.42% / 1.01% | true |

- 逐 tick 比较包含 Background 周期积分的**滞后**（≤1 个积分周期 40 tick），故瞬态 agg 偏差可达 1.71% pop / 2.42% food，仍低于设计界；周期末 `catch_up` 对齐后聚合误差 ≤0.09% pop / ≤0.44% 单组 food，绝对差 ≤2 人 / ≤6860 Q12（1.67 食物）。
- 完整 zone 状态机（含迟滞延迟与错相）4 个冷/暖周期后终态与对照组**逐位相等**（max|Δpop|=0、max|Δfood|=0）；迟滞开/关切换数均 4096（16/组 = 4 次/周期）。
- 确定性：同参数两次运行 `experiment_checksum`/`control_checksum` 全同；`catch_up(0→400)` 双实例 64 组校验和全同（`0xb8c8ad96ee83561d`）。

## 5. 性能基准（3 次完整运行中位；`results/run{1,2,3}.txt`）

| 项 | 规模/口径 | 3 次中位 | 备注（3 次值） |
|---|---|---|---|
| ① Active 全量精算 | 1,000 组，400 tick × 5 重复/运行 | **6.6 µs/tick**（6.6 ns/组；p95 6.7–6.9） | 6.6 / 6.6 / 6.6 |
| ① Active 全量精算 | 2,000 组 | **13.2 µs/tick**（6.6 ns/组） | 13.2 / 13.2 / 13.2 |
| ②a Background 全量单 tick 扫（最坏） | 20,000 组 `F_8` / `F_40` | **320.2 / 303.7 µs**（16.0 / 15.2 ns/组） | 335.3/320.2/319.9；305.3/301.7/303.7 |
| ②a Background 全量单 tick 扫（最坏） | 200,000 组 `F_8` / `F_40` | **3,256.8 / 3,057.2 µs**（16.3 / 15.3 ns/组）`[波动]` | 3237/3590/3257；3057/3043/3659 |
| ②b Background 错相摊销（period=40，`id%40`，含到期事件） | 20,000 组（500/tick，400 tick × 3） | **14.9 µs/tick**（p95 16.6–19.9） | 14.9 / 14.7 / 15.1 |
| ②b Background 错相摊销（period=40） | 200,000 组（5,000/tick） | **194.1 µs/tick**（p95 273–371） | 191.8 / 194.1 / 211.7 |
| ②b Periphery 错相摊销（period=8） | 20,000 组（2,458/tick） | **93.7 µs/tick**（p95 107–169） | 93.5 / 93.7 / 95.8 |
| ②b Periphery 错相摊销（period=8） | 200,000 组（24,693/tick） | **1,490.0 µs/tick**（p95 1,960–2,214）`[波动]` | 1395.7 / 1490.0 / 2004.7 |
| ③ catch_up 切回 Loaded（0→40 tick） | 1,000 组，6.72 段/组、1 事件/组 | **161.6 µs total**（0.162 µs/组）`[波动]` | 134.1 / 161.6 / 187.6；`catch_up_exact` 324.6 µs（2.0×）；折叠 period=40 67.0 µs（2.8×） |
| ③ catch_up 切回 Loaded（0→400 tick） | 1,000 组，59.6 段/组、10 事件/组 | **1,078.3 µs total**（1.078 µs/组） | 983.3 / 1078.3 / 1102.9；折叠 period=40 230.0 µs（4.6×） |
| ④ 迟滞防抖（1000 组 × 10,000 tick，检查周期 8；信号每 burst 次检查翻转） | burst=1（toggle 8） | 切换 **0 vs 1,249,500**；Loaded 占比 100% vs 50.0% | 无迟滞每次检查都抖 |
| ④ | burst=2（toggle 16） | **0 vs 937,500**；100% vs 50.0% | |
| ④ | burst=4（toggle 32） | **311,000 vs 625,500**（0.497×）；75.1% vs 50.0% | |
| ④ | burst=8（toggle 64） | **233,500 vs 313,500**（0.745×）；62.6% vs 50.0% | 慢信号下迟滞不再减少切换（只抑噪） |

- `size_of::<Group>() = 64 B`（200,000 组 ≈ 12.8 MiB 活跃态；背景标量 32 B/组 ≈ 6.4 MiB）。
- **对照 13 章预算**：Active 1,000–2,000 组仅 6.6–13.2 µs/tick；Background 200,000 单位按 40 tick 错相摊销 **≈0.19 ms/tick**（0.1 ms 量级成立；20,000 单位 14.9 µs/tick），前提是**相位分组存储**（每 tick 只遍历到期桶）；全量单 tick 扫 200k 为 3.1–3.3 ms（不可接受）。100× 倍速（1 ms/tick）下 200k Background 占 19%；200k 全放 Periphery（8 tick）需 1.49 ms/tick > 1 ms → 压力档 200k 抽象人口必须走 Background/rtsim 表，Periphery 仅用于远区具名聚落。
- 迟滞：2/4/8 在检查点抖动信号下把切换压到 0（快速抖动）–0.50×（32 tick 周期），代价是进 Loaded 延迟 16 tick、退出 Loaded 延迟 32 tick；`warm=300/cold=700` 周期下切换数不变且终态逐位一致。

## 6. 测试（28 项全过；`results/tests.txt`）

`f_n_1_pop_equals_active_formula`、`f_n_1_equals_active_continuous_random_states`、`catch_up_1tick_equals_active_including_event`、`f_n_n1_clamp_and_famine_exact`、`f_n_error_within_bounds_normal`、`error_table_n1_exact_all_groups`、`active_pop_zero_is_absorbing`、`active_pop_capped_and_converges_to_popt`、`famine_drains_food_and_pop_to_zero`、`catch_up_idempotent_same_t1`、`catch_up_monotonic_ignores_past`、`catch_up_deterministic_two_copies`、`catch_up_split_additivity_at_integration_point`、`catch_up_switches_zone_dirty_revision_and_record`、`catch_up_exact_matches_active`、`zone_hysteresis_enter_requires_two_hot_checks`、`zone_hysteresis_exit_requires_four_cold_checks`、`zone_hysteresis_reduces_switches_vs_none`、`zone_background_integrates_and_returns_to_loaded`、`observer_consistency_40_and_400_within_bounds`、`observer_experiment_deterministic_two_runs`、`zone_machine_experiment_deterministic`、`lod_switch_order_invariance`、`serialization_world_roundtrip`、`serialization_corruption_detected`、`bg_active_conversion_roundtrip`、`f_n_large_n_no_overflow_and_clamped`、`integrate_range_matches_apply_f_n_and_metrics_bounded`。

## 7. 对 13 / 06 / 08 章与 `PERF_BUDGET.md` 的建议（供主进程裁决）

1. **`F_n` 整数实现要点写入 13 §4.3**：人口必须带 Q12 小数余量（`pop_acc`/`pop_q12`），否则向零截断有 `4096/r` 人死区（r=16 → 256 人），闭式与精算误差 34%+；LUT 用 Q32（Q12 在 n=400、|d|~400 时误差可达数百人）；n=1 用 `trunc((Popt−P0)·r/4096)` 形式保证逐位等价。情绪同样建议 Q12 余量（当前整数死区 ≤7‰）。
2. **误差界表可直接引用**（`[原型实测·开发机]` `[原型未迁移]`）：pop ≤1 人（n≤1000，1000 组含 27% 饥荒组）；food ≤ n·8 Q12 上界、实测 0.48 食物单位@n=1000；观测一致性 40/50/100/400 tick 冷期全部 ≤2% pop / ≤5% food（聚合 ≤0.09%，逐组 ≤1.64% 且由 1 人舍入主导）。
3. **`catch_up` 分段粒度**：按 INTEGRATE 周期 8 分段，1000 组补 400 tick 需 ~1.08 ms（59.6 段/组）；Background（rtsim 表）按 rtsim 周期 40 折叠为 `F_40` 分段仅 0.23 ms（4.6×），误差仍在界内（food_rel max 0.106%@n=400）。建议 13 §4.3 明确「`Periphery` 按 8 tick 积分点、`Background` 可按 40 tick 折叠分段」，并要求 `catch_up` 批量成本计入激活预算（1000 组切回 0.16–1.08 ms，应分帧/按块触发）。
4. **Background 200k 预算**：实测 194 µs/tick（40 tick 错相、相位分组、含到期事件）——支持 13 章「抽象人口靠事件/积分与相位分组存储」（EV-P15 方向）；须写死「不得全表扫相位」（全量扫 200k 3.1 ms）。Periphery 200k 1.49 ms/tick 不可行。
5. **迟滞语义补注**：06 §4.4「进 2 退 4」实测成立；建议补注「冷信号 <32 tick 不降档（退出 Loaded 需 4 次检查 = 32 tick）」；迟滞在快速抖动下会让 Loaded 占比保持 100%（防抖有效但放弃短冷期降档收益）。
6. **`SimMode` 状态机三条注释**（见 §3）：`Settled→Periphery` 先精确同步；`Periphery→Background` 保留 `last_tick`；周期积分恰在检查 tick 时 `catch_up` 返回 `None` 仍须切 `Loaded`。

## 8. 未覆盖 / `[待验证]`

- 单组模型仅 `(pop, food, mood)` + 离散丰收/瘟疫；未覆盖 `INT-01…INT-05/INT-08`（植被/水分/水位/焦土/冰雪/文化权重）、多组迁移/商队、`EventLog` 逐事件等价（事件率 ≤1‰ 门禁未测，仅校验事件计数一致）。
- 饥荒/灭绝区间仅 1000 组样本（270 组初始超载）与单组 `land_cap=0` 灭绝测试；`observer_consistency_20000t` 长跑与极端饥荒下 F_n 饥荒修正误差上界未测。
- 未接入真实 `wb_world` 32×32 块 / `ChunkSim` / 存档段 / `world_hash` / 相机无关性（`T-PF-04`）；`LODW1` 文本往返仅为原型级。
- 空闲机复测；`Group` 布局与生产 `wb_sim` 实体表不同；性能数字为原型量级。
