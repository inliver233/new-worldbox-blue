# economy-bench — 《新世界盒》经济原型（T0+T1+T2-lite+T3-lite）

独立 Cargo 项目（**纯 Rust、std-only、零外部依赖**），用最小但真实的代码验证蓝图《08 文明经济与政权》§2A–§2D 与裁决 **D-05**（经济 T0→T3 分层）中的 T0/T1 主干，并实测性能、确定性与价格稳定性。不是游戏，不实现玩法。

- 完整结果与结论：`synthesis/blueprint/prototype-results.md` 的「economy-bench 经济原型」一节
- 摘要：`synthesis/blueprint/prototype-results-SUMMARY.md`
- 原始输出：`results/run1.txt`、`results/run2.txt`、`results/run3.txt`（完整 3 次）、`results/summary.txt`（3 次中位数）
- 戳：所有数字为 `[原型实测·开发机]`；未迁移进游戏内核前引用须标 `[原型未迁移]`

## 环境与依赖

- 工具链：`rustc 1.100.1 (20ddd0171 2026-11-25)`、`cargo 1.100.1`、`x86_64-pc-windows-msvc`
- 测试机：12th Gen Intel(R) Core(TM) i7-12700H（14 核 / 20 逻辑线程）、Windows 11 Home China 10.0.26100（运行期间同机有并发后台负载）
- 依赖：**无**（`[dependencies]` 为空；仅 std）。构建配置：`[profile.release] opt-level = 3, lto = "thin", codegen-units = 1`
- 构建耗时：首次 release 约 2–3 s；二进制约 0.5 MB

## 运行

```bash
export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' CARGO_TARGET_DIR='E:\rust\target-econ'
cd prototype/economy-bench
cargo test --release                # 25 项测试（14 单测 + 11 集成；debug 与 release 均全过，约 0.05 s）
cargo run --release                 # selftest + 价格微基准 + 4 场景 + 冲击恢复 + 汇总表（约 1.5–2 s）
cargo run --release -- --only s8_p2000   # 只跑一个场景
E:/rust/target-econ/release/economy-bench.exe > results/run1.txt 2>&1   # 保存原始输出（run1..3）
python tools/summarize.py           # 汇总 run1..3 → results/summary.txt
```

## 模块与范围

| 文件 | 内容 |
|---|---|
| `src/goods.rs` | 16 商品 `GoodId u8`、定长 `GoodMap<T>([T;16])`、基准价/目标库存/消费表、Q12（4096=1.0） |
| `src/rng.rs` | `derive_seed(seed, sys, entity, tick, salt)` + SplitMix64（对齐 CONTRACTS-R0 §2.4 C-02/HASH-01 风格）；仅初始化抖动使用 |
| `src/market.rs` | `Market`（stock/target/floor/ceiling/price/ema_price/supply/demand/confidence/exp_pb/act_pb/treasury）、`Price(i32)`、`price_step`/`conf_step`/`ema_step`/`exp_pb`/`act_pb`（逐行对照蓝图 08 §2B，整数 Q12） |
| `src/recipe.rs` | `Recipe { inputs, outputs, labor_ticks, output_good }` 与 14 条配方（覆盖 食物/木材/石料/工具/布/药/酒/铁 8 类 + 采集/中间链） |
| `src/sim.rs` | `Settlement`（库存池、人口、工人、市场、稳定度、税、订单、在制、账本）、T0 最低库存派单、T1 周期结算、T2-lite 价差商队、T3-lite 税-国库-稳定度、指标、守恒对账、规范字节快照 |
| `src/bench.rs` | `bench_price_200x8` 微基准、4 场景基准、双实例确定性检查、冲击—恢复基准、selftest、格式化 |
| `src/stats.rs` | 最近秩分位数（P50/P95/P99）与计时汇总 |
| `tests/economy_tests.rs` | 11 项集成测试（见 §测试） |

### 数据结构（与任务/蓝图 08 对应）

```rust
pub type GoodId = u8;                       // 0..15
pub struct GoodMap<T>([T; 16]);             // 定长、零堆分配、可 memcpy 存档
pub struct Market {
    pub stock: GoodMap<i32>,                // 库存池（整数件）
    pub target: GoodMap<i32>, pub floor: GoodMap<i32>, pub ceiling: GoodMap<i32>,
    pub price: GoodMap<i32>,                // 现价 Q12（4096 = 1.0 粮当量）
    pub ema_price: GoodMap<i32>,            // 参考价 EMA（0.8/0.2）
    pub supply: GoodMap<i32>, pub demand: GoodMap<i32>,   // 本周期冻结快照
    pub confidence: GoodMap<u16>,           // Q12 0..=4096
    pub exp_pb: GoodMap<u16>, pub act_pb: GoodMap<u16>,   // 期望/实际购买概率 Q12
    pub treasury: i64,                      // 国库（粮当量 Q12）
}
pub struct Recipe { pub inputs: GoodMap<i32>, pub outputs: GoodMap<i32>, pub labor_ticks: u16, pub output_good: GoodId }
pub struct Settlement { pub pop: u32, pub workers: Vec<Worker>, pub market: Market, pub orders: Vec<Order>,
    pub wip_inputs: GoodMap<i32>, pub inflight_outputs: GoodMap<i32>, pub ledger: Ledger, ... }
```

**16 商品**：`Grain, Flour, Bread, Meat, Fish, Hide, Wood, Plank, Stone, Ore, Ingot, Tool, Cloth, Coin, Medicine, Wine`。
对照蓝图 08 §2B 草案的 16 项（含 `Weapon`/`Luxury`），本原型把 T2/M12+ 预留的 `Weapon`/`Luxury` 两槽换成任务要求的 `Medicine`/`Wine`，`Coin` 保留为 T2 预留槽（不参与 T1 价格更新与贸易，无目标库存）。

**14 条配方**（批/劳动 tick）：`FarmGrain`(2 Grain, 8) · `GatherFish`(1 Fish, 6) · `HuntMeat`(1 Meat+1 Hide, 8) · `GatherWood`(1 Wood, 6) · `QuarryStone`(1 Stone, 8) · `GatherOre`(1 Ore, 8) · `MillFlour`(2 Grain→1 Flour, 4) · `BakeBread`(1 Flour+1 Wood→2 Bread, 8) · `SawPlank`(1 Wood→1 Plank, 6) · `SmeltIngot`(2 Ore+1 Wood→1 Ingot, 10) · `ForgeTool`(1 Ingot+1 Plank→1 Tool, 12) · `WeaveCloth`(2 Hide→1 Cloth, 8) · `BrewWine`(2 Grain→1 Wine, 8) · `BrewMedicine`(1 Wine+1 Grain→1 Medicine, 10)。

## 模型与口径

### T0 库存池 + 配方 + 最低库存派单

- 每聚落 `workers = 50% × pop` 个生产者；每 tick 推进在制工单（`remaining -= 1`，到 0 完成：扣 `wip_inputs`、产出入库、记台账）。
- 空闲工人从聚落订单队列（FIFO，按商品 id 升序生成）取第一条**可领取**订单：领取瞬间按 `recipe.inputs × batches` 扣库存进 `wip_inputs`，`remaining = labor_ticks × batches`（单订单最多 4 批）。
- 每 40 tick 经济周期末尾 `plan_restock`：对每个有主生产配方的活跃商品，`projected = stock + inflight_outputs`（排队+在制产出）；若 `projected < plan_target`，派单到 `plan_target`，且不超过 `ceiling`（= 2×target）。
- **订货点 = 目标**（order-up-to-target；`floor = target`），**价格弹性目标**：`plan_target = target × clamp(price / anchor, 0.75, 1.5)`；`anchor = 基准价 × 0.75`（专精商品，本地成本锚）或 `基准价`（其余）。专精商品劳动 = 70%。
- 副产物 `Hide`（`HuntMeat` 产出）不单独派单（`PRODUCER_RECIPE[HIDE] = None`），避免与 Meat 双驱动过产。

### T1 市场与价格（每 40 tick，阶段 7）

- 顺序：T2-lite 贸易（用上周期价格）→ 消费 → T1 价格结算（冻结快照）→ T3-lite 税/稳定度 → 采样 → T0 补货规划 → 复位周期累计。
- 价格公式**逐行对照蓝图 08 §2B**（Alice 简化，整数 Q12）：`SPEED_Q12=82`(0.02)、`SMOOTH_Q12=31`(0.0075)、`MIN=1`、`MAX=1<<24`、`expm1_trunc_q12(x)=x+x²/2+x³/6`（截断，x=±1 误差约 3%）、`conf_step`（+410/周期）、`ema_step`（0.8/0.2）、`act_pb/exp_pb`。全部 `i64` 中间量，无浮点、无 NaN。
- 供需快照口径（**关键设计取舍，见 §发现**）：
  - `supply = 期初库存 start_stock + 本周期产出 produced_cycle + 本期进口 imported_cycle`
  - `demand = 本周期最终消费 need + 生产领料 inputs_used + 外销 exported + 合意库存 desired`
  - 计划消费需求用千分比余数进位（`consume_carry`），长期平均消费率 = `pop × per / 1000`，消除整数截断偏差。
  - `desired = max(0, target − c)`（`c` = 消费+领料+外销；order-up-to-target 下期末库存 ≈ target − c）；副产物 `Hide` 取 `desired = start_stock`。
- 每聚落 1 个 `Market`；未消费/无外销商品（`c ≤ 0`）`desired` 口径自然使其 supply≈demand。

### T2-lite 价差商队

- 每 40 tick 对每对聚落 `(a<b)`、每个可贸易商品：低价方 → 高价方；仅当 `price_b − price_a > price_a×15%（运输+风险）+ price_b×5%（关税）` 时发运。
- 卖方保留 `target/2`，单次最多移动 `(stock − target/2 + 1)/2`；买方受 `ceiling` 空间与国库约束（`可负担件数 = treasury / price_b`，国库为 Q12 粮当量），按买方本地价支付；买卖双方国库一增一减（守恒），货物计入 `imported/exported`。
- 专精聚落的本地成本锚（0.75×基准）制造持续价差，实测 100k tick 内 269–2,814 次贸易（约 1–2% 货量）。

### T3-lite 税—国库—稳定度

- 年（400 tick）人头税：`base = pop × 1 粮当量`（Q12），`assessed = base × rate(100‰) × (1000 + (stability−50)×4) / 1000²`；从食物库存（Bread/Grain/Fish/Meat 顺序）按基准价征收，`assessed = collected + written_off`，入库国库。
- 每 40 tick 稳定度：目标 = 50 + 软饱和(食物库存/目标 + 国库≥0 + 是否缺货)，惯性 0.8/0.2，夹 0..100。
- 国库支出仅用于 T2-lite 进口；本原型不模拟军费/工资/破产（T3 属 M12+）。

### 确定性

- 全整数/Q12；固定遍历顺序（聚落 id 升序、商品 id 升序、配方 id 升序、订单 FIFO、贸易 `(a<b, good)`）；无 `HashMap` 迭代、无浮点进裁决。
- 运行期 tick 不消耗随机；初始化抖动用 `Rng::new(seed, SYS_ECONOMY, settlement_id, 0, SALT_INIT_STOCK/PRICE)`（SplitMix64 + `derive_seed` 风格）。
- `Sim::snapshot_bytes()` 规范 LE 字节快照 + FNV-1a 64 指纹；测试与 selftest 验证同种子双实例逐字节一致、异种子不同。

## 结果摘要（3 次运行中位数；详见 `prototype-results.md` 与 `results/run1..3.txt`）

环境：i7-12700H / Win11 / rustc 1.100.1 / release；`[原型实测·开发机]` `[原型未迁移]`。

| 场景 | 聚落 | 人口 | tick | 每 tick avg / p50 / p95 (µs) | 40t 经济周期 p95 (µs) | 稳态平均相对偏差 | 最大相对偏差 | 缺货率 | 积压率 | 贸易次数 | 稳定度均值 |
|---|---:|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|
| s2_p200 | 2 | 200 | 100,000 | 0.189 / 0.100 / 0.600 | 1.10 | 38‰ | 557‰ | 0‰ | 6‰ | 269 | 51.0 |
| s4_p600 | 4 | 600 | 100,000 | 0.499 / 0.400 / 1.800 | 2.70 | 34‰ | 459‰ | 0‰ | 0‰ | 776 | 50.8 |
| s8_p1200 | 8 | 1200 | 100,000 | 1.099 / 0.800 / 3.800 | 8.10 | 34‰ | 483‰ | 0‰ | 8‰ | 2,487 | 50.5 |
| s8_p2000 | 8 | 2000 | 100,000 | 1.423 / 1.100 / 4.800 | 6.80 | 32‰ | 424‰ | 0‰ | 8‰ | 2,814 | 50.6 |

- **每 tick 耗时 0.19–1.42 µs**（avg），p95 0.6–4.8 µs，远低于 50 µs/tick 量级（约 35–260× 余量）；计时含 `Instant` 自身约 30–60 ns 开销。
- **`bench_price_200x8`（200 市场 × 8 商品，蓝图 08 §2B 目标 < 0.08 ms）**：**18.39 µs/sweep**（3 次 18.39 / 18.64 / 17.69 µs；23% 预算，余量 4.4×）；200×16 为 37.24 µs。
- **确定性**：4 场景各 10,000 tick 双实例逐字节一致（bytes 6,082–26,000，hash 见原始日志），异种子不同；守恒对账全部通过。
- **价格稳定性**：稳态（跳过前 20% 周期）平均相对基准价偏差 32–38‰，最大 424–557‰（来自副产物 Hide 与专精成本锚 0.75×）；单周期价格变动均值 0‰、最大 1–5‰；前后半均值差 8–11‰（无发散）；缺货率 0‰；积压（stock>target）0–8‰。
- **冲击—恢复**（4 聚落/600 人；结算 0 损失 80% 食物库存 + 前 100 周期仅 20% 工人在岗）：食物综合价格 913‰ → 峰值 6,428‰（+103 周期）→ 487 周期回到 ±5%×5 周期（≈49 年；价格速度上限 ~2%/周期决定恢复慢）；冲击期缺货 101 周期 / 8,516 件；守恒通过；末 50 周期均值 980‰。
- **测试**：25 项全过（debug + release）：配方台账守恒、无负库存、价格上下限与极端输入、置信度/概率有界、确定性、稳态有界、T0 取单/扣料/完工、T0 补货不超 ceiling、T2 贸易守恒、T3 税账与稳定度、冲击恢复。

## 发现与设计缺口（供 08/07/13 章与 D-05 复核）

1. **蓝图 08 §2B 的 demand 口径缺“合意库存/补货需求”**：按 `supply=期初库存+产出+在途`、`demand=消费+预留+外销`，只要稳态库存 > 0，`supply > demand` 每周期成立 → 价格单边下滑至 `MIN_PRICE`（原型首版实测 Bread/Hide 等跌至 1/4096）。建议 08 R1 明确 demand 是否含目标库存/补货需求；原型取 `demand = 消费+领料+外销+合意库存(target−c)`。
2. **Alice 价格公式无均衡价锚**：`delta=0` 当且仅当 `supply==demand`；需求口径任何系统偏差都会把价格推到 MIN/MAX 并粘住（原型的副产物 Hide 在多次调参中复现该现象）。原型用“T0 补货目标的价格弹性（`price/anchor` 夹 0.75–1.5）+ 专精本地成本锚”提供弱锚，使稳态价收敛到基准价附近；建议 08 决定是否引入成本/基准价弱锚或让生产对价格更敏感。
3. **锯齿补货 × expm1 凸性 → 单向漂移**：`floor=target/2` 迟滞锯齿下，块状商品（Bread、副产物 Hide）出现持续单边漂移（Bread 1.45×、Hide 触 MAX）；原因是 `expm1` 正端最高 +1.72×、负端仅 −0.63×，同等偏离涨多跌少。原型改用 order-up-to-target（`floor=target`）令逐周期 supply≈demand；建议 08 R1 明确 T0 补货节奏（连续小批量 vs 批次锯齿）与 T1 价格更新的匹配。
4. **价格速度上限决定恢复时间**：`SPEED_Q12=0.02` 下单周期最大涨跌约 ±3.4%/±1.3%，冲击后 6.4× 峰值需 ~490 周期恢复；若 08 要求“灾后 X 年内回稳”，需调 `SPEED_Q12` 或加价格冲击/救济机制。
5. **副产物单配方双产出**：`HuntMeat` 同时产 Meat+Hide，Meat 与 Hide 若都独立派单会互相过产（实测一侧价格触底/触顶）；原型把 Hide 设为非派单副产物。建议 07/08 的 `RecipeDef` 对副产物给出“副产物不驱动派单/可设上限”的规则。
6. **贸易需要本地价差 > 运输+关税阈值**：全局同锚时 T2-lite 几乎不发车（5–18 次/100k tick）；加入专精本地成本锚后 269–2,814 次、货量约 1–2%，守恒且不破坏价格稳定。
7. **`SMOOTH_Q12×105/100=32` vs `31` 的 1 单位差**：`supply==demand` 时每周期 −1 Q12（0.024%/周期，可忽略但非严格零）；若要求严格零可让两侧平滑常数相同。

## 测试（25 项：14 单测 + 11 集成）

`cargo test`（debug，开溢出检查）与 `cargo test --release` 均全过：

- 单测：`GoodMap`/表一致性；`derive_seed` 字段顺序敏感与 RNG 可复现；`expm1_trunc_q12` 单调/已知点；`price_step` 方向、上下限、极端输入（`i64::MAX`）、单周期步长 ≤3.5%；`conf_step`/`ema_step`/概率有界；`Market::settle_good` 更新与夹取；配方表合法性（≥8 条、主产出、稀疏列表一致、活跃商品有产出、8 类必测配方）；`stats` 分位数。
- 集成：4000 tick 逐聚落/逐商品/逐配方守恒 + 无负库存；8 类配方全部实际运转且台账一致；价格上下限与极端输入；12,000 tick 市场字段有界；双实例逐字节确定性；40,000 tick 稳态价格有界/收敛（均值 ≤±10%、漂移 ≤50‰、缺货 ≤5‰、积压 ≤100‰）；T0 手工取单扣料完工；T0 补货不超 ceiling 且到 target；T2 贸易守恒（货物+国库）；T3 10 年税账与稳定度；冲击—恢复。

## 局限与 `[待验证]`

- 未实现真实商队运输/在途（T2-lite 为周期内即时交割）、`Coin` 流通/铸币、工资与欠薪、腐败/损耗、人口增长与迁徙、多政权/关税关系表、饥荒状态机；T3 仅到人头税+稳定度标量。
- 消费/目标库存为原型参数（见 `goods.rs` 表），未经玩法平衡；只测了一个种子（`0x5EEDE0C000010001`）。
- 基准在并发后台负载下测得，`max` 列受调度毛刺影响（p50/p95 稳定）；未在空闲机复测。
- 未迁移到 `wb_sim`/`wb_data`；类型与 `CONTRACTS-R0` 的 `GoodId/Price/GoodMap` 命名对齐但未复用内核 crate（`[原型未迁移]`）。
