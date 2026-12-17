# weather-elem-bench — 元素稀疏层 / 粗格空气热场 / 天气 / 灾害 FSM 最小实测原型

独立 Cargo 项目（**std-only，零外部依赖**，`#![forbid(unsafe_code)]`）：用最小但真实的实现验证 `research-weather-disaster-powers.md`（R-WX）、`research-worldgen-climate-gridphysics.md`（R-WG §4）与 `CONTRACTS-R0.md` v0.2（C-01/W-02、C-01/INV-07、C-02/SYS-0012…0016、C-04/STG-2B、ENV-01/02/04）的预算假设：

| 假设 | 来源 | 本原型实测（3 次中位） |
|---|---|---|
| 网格物理 2b ≤ 0.5–0.6 ms @1024²（64k 活跃元素 + 16k 粗格） | R0 STG-2B / R-WG §4.10 / GAP-P15 | **5.13 ms**（64k dense + 强制 16k 粗格；约 9–10× 超） |
| ELEM 0.40–0.50 ms + AIR+HEAT ≤ 0.10 ms @1024² | R0 ENV-04 | ELEM 部分 **4.96 ms**（55k 活跃元素）；AIR+HEAT 16k 粗格 **0.26 ms**（≈2.6× 超） |
| 天气子帽 ≤ 0.13 ms/tick（P95） | R0 ENV-01 / R-WX §2.6 | 错相后 P95 **0.135 ms**（1024²）/ 0.135 ms（2048²），中位 0.0003 ms（≈ 预算 104%，平均 0.014 ms/tick） |
| 灾害子预算 0.08 ms（野火/熔岩/洪水/龙卷风）+ 0.05 ms（地震） | R-WX §7.1 | 5 类各 1 个 **0.060 ms P50 / 0.120 ms P95**；20 个（共享 4096 格/tick 封顶）**0.19 ms P50 / 0.30 ms P95** |

完整结果与逐项分析见 `synthesis/blueprint/prototype-results-weather-elem.md`（`prototype-results.md` 有链接）；原始日志 `results/run1.txt`、`results/run2.txt`、`results/run3.txt`。

## 环境、构建与运行

- 工具链：`rustc 1.100.1 (20ddd0171 2026-11-25)`、`x86_64-pc-windows-msvc`，edition 2024；`[profile.release] opt-level=3, lto="thin", codegen-units=1`。
- 测试机：12th Gen Intel Core i7-12700H（20 逻辑线程）、15.8 GiB、Windows 11 Home China 10.0.26100（与 `prototype-results.md` 其他原型同机；测试期间有背景负载，2048² scattered 行标注 `[波动]`）。
- 依赖：**无**（纯 std；不访问网络、不写 C 盘）。

```bash
export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' CARGO_TARGET_DIR='E:\rust\target-wx'
cd prototype/weather-elem-bench
cargo test --release                                   # 41 单测 + 5 集成自测
cargo build --release
E:/rust/target-wx/release/weather-elem-bench.exe > results/run1.txt 2>&1   # 全量约 15 s
E:/rust/target-wx/release/weather-elem-bench.exe --only grid|weather|hazard|det
```

## 模块与每 tick 阶段顺序

| 文件 | 内容 |
|---|---|
| `src/rng.rs` | SplitMix64（标准参考向量自测）、`stream(seed, sys, entity, tick, salt)`、热路径 `hash(seed, sys, cell, tick, salt)`、FNV-1a 64 状态哈希、`SystemId` 常量（ELEM 0x0012 / AIR 0x0013 / HEAT 0x0014 / WEATHER 0x0015 / HAZARD 0x0016） |
| `src/tiles.rs` | tile 层最小子集：`moist`/`snow`/`fire_bits`/`ice_bits` 可写；`shadow`/`base_moist`/`water` 只读（测试断言不变） |
| `src/field.rs` | 粗格空气/热场 `CELL=4`（1024²→256²、2048²→512²），每粗格 10 B：`vx,vy,p,temp: i16` + `hum,smoke: u8`；3×3 核 `[1,2,1;2,4,2;1,2,1]/16` → 散度→压力 → 压力梯度→速度 → 背景风回拉 → 热扩散+环境弛豫 → 烟衰减/湿度弛豫；读旧写新（scratch 写缓冲）+ scatter 回写；活跃粗格由活跃元素块覆盖 + 1 圈推导（或基准强制） |
| `src/elem.rs` | `ElemChunk`（4096 B 静态断言）+ 侧表 `moved: [u64;16]`（128 B/块）；24 个 `ElemDef`；15 条规范化反应（9 类）；相变/热传导/反应 → update（寿命/Ember 放热）→ 移动（块内 y 自底向上、x 按 tick 奇偶交替、moved 位图防重入）→ 桥接桩 → 空块回收 |
| `src/weather.rs` | `WeatherState`（13 种 `WeatherKind`、季节权重、到期重抽排除当前 kind、8 tick 整数缓动、风/雷击倒计时/气溶胶）+ ≤24 `WeatherCell`（8 tick 定点平流、40 tick 自然生成重试 ≤4）+ 覆盖块列表 + 区块级 moist/snow 效果 |
| `src/hazard.rs` | 稀疏 `Hazard` 列表（≤32）+ FSM `Pending→Warning→Active→Waning→Recover→Done`（+`Cancelled`）+ 5 类效果（Wildfire/Flood/Volcano/Earthquake/Tornado）+ 稀疏 `flood`/`lava: BTreeMap<u32,_>` + 共享 4096 格/tick 预算 |
| `src/sim.rs` | 固定阶段顺序：天气(2a) → 灾害(2a) → 网格物理(2b) → `tick+=1`；天气风写入粗格场背景风/环境温度；`state_hash()` / `state_bytes_equal()` |
| `src/bench.rs` | 网格/天气/灾害/确定性 4 组基准 |
| `tests/selftest.rs` | 双实例 300 tick 逐字节一致、`elem_backlog` 封顶与确定性、粗格 cap/backlog、13 枚举/24 上限拒绝、5 类 FSM 可达 Done |

## 数据结构（与 R0/R-WG 对照）

- **`ElemChunk`（持久 4096 B，4 B/格）**：`kind: [u8;1024]`、`aux: [u8;1024]`、`temp_cx10: [i16;1024]`，`const _: () = assert!(size_of::<ElemChunk>() == 4096)`（对应 `C-01/INV-07`）。**瞬态 `moved: [u64;16]` = 128 B/块（0.125 B/格）** 放在 `ElemLayer` 侧表（不随块分配、不入档）→ 合计 **4.125 B/格**。1024² 全部分配 = 4 MiB + 128 KiB moved；2048² = 16 MiB + 512 KiB。
- **`ElemKind`（24 种，id 0..23，与 R-WG §4.2 表一致）**：Empty, Stone, Wall, Ice, Snow, Wood, Leaves, Ash, Sand, Soil, Gravel, Salt, Seed, Water, Lava, Oil, Acid, Mud, Steam, Smoke, Gas, Ember, Spark, Magic。任务清单中的 "fire" 对应 `Ember(21)`（R-WX §3.2 明确 tile 级 `Fire` 仍归 04 `Burns`）；有实际行为的 16 种（≥12 样例）。
- **相变阈值（0.1 °C，带滞回）**：Water high=1001→Steam / low=−1→Ice；Steam low=1000→Water；Ice/Snow high=0→Water；Lava low=7000→Stone；Stone high=11000→Lava。`phase_target(kind, temp)` 为纯函数（单测）。
- **反应表（15 条 / 9 类，规范化 a≤b，无序 4 邻对匹配并交换结果）**：Water+Lava→Steam+Stone（1000‰）、Water+Ember→Steam+Empty（800‰）、Ice/Snow+Steam→+Water（300‰）、Stone+Acid→Empty+Acid（100‰）、Wood+Acid→Ash+Acid（150‰）、Wood/Leaves/Oil+Lava→Ember+Smoke（600‰）、Wood/Leaves/Oil+Ember→Smoke+Ember（360/600/480‰）、Gas+Ember→Smoke+Ember（500‰）、Gas/Oil+Spark→Ember+Ember（900‰）。
- **`WeatherState`**：与 R-WX §2.2 同字段（`kind,left,cloud,precip,storm,fog,air_temp_c,wind_dir_deg,wind_mps,aerosol,manual,seed_salt`）；13 种 `WeatherDef` 数值取自 R-WX §2.2 表。
- **`WeatherCell`**：`id,kind,cx,cy,r,intensity,age,ttl,vx,vy,source,salt`；`vx/vy` 为 1/16 格定点累加器（每 8 tick 加风位移，`>>4` 取整后 `&15` 留余数）。
- **`Hazard`**：`id,kind,phase,cell,radius,age,seq,strength,salt,origin,phase_left,{pending,warn,active,waning,recover}_ticks,work_per_tick,vx,vy,affected`。

## 与蓝图契约的偏差与简化（重要，引用时须注明）

1. **`HazardKind` 14 种** = R-WX 13 种 + 原型扩展 `Wildfire`（R-WX §3.2 把野火归 04 `Burns`；本原型按任务要求用灾害 FSM 简化驱动：写 `moist` + 生成 `Ember` 元素）。
2. **`aux` u8 寿命压缩**：R-WG 的 Steam life=600、Gas=1200 超过 `aux: u8`（255）→ 原型压缩为 Steam/Gas 200、Smoke 100、Ember 20、Spark 4（tick）。**19 章需规定 `aux` 编码（分频/打包）或把 `life` 独立为 u16 字段**。
3. **天气区块效果错相**：R-WX §2.6 写"活跃块每 10 tick、半活跃 40 tick"；本原型对所有覆盖块按 `block % 10 == (tick/10) % 10` 错相，每块每 10 tick 访问一次、权重 `10/40`（平均速率等价，P95 从"每 10 tick 一次尖峰"变为均匀）。**若集中在一 tick 执行，P95 会 ≈1.3 ms（超 0.13 ms 子帽 10×）**——见结论。
4. **每块取覆盖天气体**：R-WX 写"每格取覆盖天气体中强度最大者"；原型取"块中心处 `intensity × falloff` 最大的覆盖天气体"再逐格 `1−d²/r²` 衰减（每块少扫多次、确定性；相邻天气体交叠块的合成差异未验证）。
5. **天气自然生成约束简化**：`dist_coast ≥ 8` 用 `water==0 && moist<110` 近似；Fog/Sandstorm 归入"降水类"约束；`r`/`ttl`/`intensity` 范围按 R-WX §2.3 表；全局态重抽 `duration_ticks` 固定不抖动。
6. **粗格场简化**：不消费 `blocks_air`；背景风回拉 1/64；环境温度弛豫 1/64/tick（出现在相变前 → 临界阈值附近可能越过，故阈值单测走 `phase_target` 纯函数）；`p/v` 未做远距平流与涡量约束；活跃粗格 = 活跃元素块覆盖的 8×8 粗格 + 1 圈，上限 16k（1024²）/32k（2048²），超限截断并记 `coarse_backlog`（截断为升序前缀，未做轮转）。
7. **元素活跃格上限**：64k（1024²）/128k（2048²）；超限按块轮转选块，`processed_cells` 可超上限至多 1 块（1024 格）；`elem_backlog` 计入 `stats.backlog_cells`。
8. **桥接桩**：只在相变/反应（类型变化）时入队，按 `(y,x)` 排序去重后写 `tile.moist`（Water +2 / Ash +1）、`fire_bits`（Ember/Lava）、`ice_bits`（Ice）；移动不入队（避免 64k 移动 → 排序开销）；`Ash` 对 `base_moist` 的写入未实现。
9. **移动规则简化**：液体横向取首选方向 ≤`dispersion` 最远可入格；气体/Ember 上升/横漂 + 粗格风 `sign(vx)` 1/8 概率平流；粉末 45° 堆角；`viscosity`/`Seed`/`Magic`/`Salt`/`Mud` 未做特化行为；移动为跨块逐格访问（非块内切片优化）。
10. **灾害简化**：`work_per_tick` 固定（Wildfire 384、Flood 384、Volcano 192、Earthquake 2048、Tornado 256）；Earthquake 正常 `active_ticks=1`（瞬时），基准为测稳态令 5 类 `active_ticks=100000`；Flood 为半径内 hash 采样扩张 + Waning 按 key 升序退水；Volcano 在 `r/3` 内生成 Lava 元素 + `lava` 表冷却；Tornado 每 8 tick 沿 8 方位走 1 格并搬运核心区元素；无 `TerrainEdit`/`EditLog`（仅 `edit_revision` 计数）、无链式灾害、无 Cue。
11. **热路径 `hash` 实现**：签名与 R-WG/R-WX 一致，内部为 1 次 `mix64` + 3 次奇数常量乘（非 4 级 `derive_seed` 链；天气/生成用 4 级链）；确定性自测覆盖。
12. **未实现**：线程/并行、存档序列化（段 18C/16C）、天气快照差量、热层 16 B 其余字段、`Warm` 层、气候 `ClimateGrid`、`Fire`/`Burns`、`ScheduledOp`/神力命令、`Cue`。

## 实测结果（3 次运行中位数；`results/run1..3.txt`）

> 主机：i7-12700H / 20T / Win11 / rustc 1.100.1；每次 `Instant::now` 分项计时；`grid_ms = field + transition + update + move + bridge`。

### 1. 网格物理 2b（1024²，元素 dense 70% 填充；N 为初始放置数，elems 列为实测平均活跃元素）

| 场景 | elems | blocks | coarse | grid P50 | grid P95 | field | trans | update | move | bridge |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| dense N=0 | 0 | 0 | 0 | 0.001 | 0.001 | 0.001 | 0 | 0 | 0 | 0 |
| dense N=1,000 | 874 | 10 | 738 | 0.102 | 0.119 | 0.019 | 0.040 | 0.012 | 0.031 | 0.000 |
| dense N=16,000 | 13,714 | 97 | 6,584 | 1.487 | 1.731 | 0.181 | 0.606 | 0.182 | 0.495 | 0.000 |
| dense N=64,000 | 55,283 | 176 | 11,544 | **4.956** | 5.987 | 0.275 | 2.279 | 0.550 | 1.833 | 0.001 |
| N=0 + 强制粗格 16,000 | 0 | 0 | 16,000 | 0.260 | 0.321 | 0.260 | — | — | — | — |
| N=0 + 强制粗格 64,000 | 0 | 0 | 64,000 | 1.055 | 1.348 | 1.055 | — | — | — | — |
| N=64k dense + 强制粗格 16,000 | 55,283 | 176 | 16,000 | 5.126 | 6.026 | 0.273 | 2.385 | 0.555 | 1.872 | 0.001 |
| N=64k dense + 强制粗格 64,000 | 55,283 | 176 | 64,000 | 5.884 | 6.996 | 1.075 | 2.325 | 0.553 | 1.859 | 0.001 |
| scattered N=64k（均匀撒满全图） | 60,618 | **1,024** | 16,000（backlog 49,536） | **8.779** | 10.423 | 0.402 | 3.575 | 1.645 | 3.185 | 0.012 |

（dense N=64k 平均活跃元素 55.3k：Ember/Spark/Smoke 等寿命元素在 132 tick 内衰减约 13%。N=64k dense 的 `coarse_backlog` 中位 6 来自 176 块跨到 11.5k→12k 粗格的边界波动。）

### 2. 网格物理 2b（2048²）

| 场景 | elems | blocks | coarse | grid P50 | grid P95 | field | trans | update | move |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| dense N=1,000 | 874 | 10 | 738 | 0.108 | 0.128 | 0.022 | 0.042 | 0.012 | 0.032 |
| dense N=16,000 | 13,714 | 97 | 6,584 | 1.484 | 1.872 | 0.183 | 0.607 | 0.180 | 0.499 |
| dense N=64,000 | 55,589 | 260 | 17,228 | **5.468** | 6.355 | 0.517 | 2.351 | 0.633 | 1.897 |
| N=0 + 强制粗格 16,000 / 64,000 | 0 | 0 | 16k / 64k | 0.262 / 1.063 | 0.271 / 1.935 | 0.262 / 1.062 | — | — | — |
| N=64k dense + 强制粗格 16,000 | 55,589 | 260 | 16,000 | 5.126 | 5.852 | 0.273 | 2.326 | 0.621 | 1.881 |
| scattered N=64k | 62,178 | **4,096** | 32,000（backlog 230,144） | **20.135** `[波动: 17.6–25.5]` | 23.652 | 1.091 | 7.773 | 4.437 | 6.786 |

### 3. 天气（24 个天气体，9 类循环 r=28..120；360 tick，预热 40）

| 尺寸 | 覆盖块 | wx P50 | wx P95 | global | advect+rebuild | effect P50 | effect P95 | cover_blocked | refused | 块/tick |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1024² | 488 | 0.0003 | **0.1352** | ~0 | 0.0001 | ~0 | 0.1337 | 0 | 2 | 5.4（访问块/10tick ≈ 54） |
| 2048² | 508 | 0.0002 | **0.1348** | ~0 | ~0 | ~0 | 0.1339 | 0 | 2 | 5.6 |

- 90% 的 tick 只有全局态推进 + 老化（0.2–0.3 µs）；10% 的 tick（`tick % 10 == 0`）处理错相的 ~54 个覆盖块（每块 1024 格，约 2.4 µs/块）≈ **0.134 ms**。
- 平均每 tick = 0.0134 ms（≈ 预算 10%）；但按"逐 tick P95"口径，P95 落在 effect tick 上 = **0.135 ms（预算 0.13 的 104%）**。
- `cover_blocked = 0`（每 tick 处理 ≤128 块的上限未触发）；`refused = 2` 为 24 上限已满时自然生成被拒（符合 R-WX 上限语义）。

### 4. 灾害 FSM（底图 8000 元素 dense；160 tick，预热 12；5 类 Active 保持 100000 tick 测稳态）

| 尺寸 | 场景 | haz P50 | haz P95 | cells/tick P50 | budget_exceeded/tick | flood 格 | lava 格 | 生成元素 |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| 1024² | 5 类各 1 | **0.060** | 0.120 | 2,474 | 0 | 3,077 | 211 | 15,332 |
| 1024² | 20 个（5 类×4） | **0.191** | 0.296 | 3,077 | 8.0 | 12,302 | 838 | 50,316 |
| 2048² | 5 类各 1 | **0.062** | 0.079 | 2,474 | 0 | 3,077 | 211 | 15,332 |
| 2048² | 20 个（5 类×4） | **0.188** | 0.301 | 3,077 | 8.0 | 12,302 | 835 | 50,236 |

（5 类各 1 的 2,474 格/tick 中约 1,600 来自 Earthquake 的 2,048 采样——现实中地震仅 1 tick；若只算持续 4 类，约 960 格/tick。）

### 5. 确定性

- 同种子双实例（1024²，4096 元素 dense，8 天气体，5 灾害在 tick 5/15/25/35/45 生成）跑 600 tick：`hash_mismatch = 0`、`bytes_mismatch = 0`（逐 tick `state_hash` + 逐字节比较元素块/tile 动态列/天气/灾害）。
- 三次独立进程运行最终哈希完全相同：`0xd90cc1b67cbb9f67`；另一 seed 双实例一致且哈希不同（`0xd0683ecafab52a04`）。
- 结束时：元素 4,389、活跃块 73、天气体 8、灾害 ended 5 / in-flight 0。

## 对预算的结论与对 13/19/21 章的建议

1. **2b 预算 0.5–0.6 ms（64k 活跃元素 + 16k 粗格）在 1024² 下不达标，实测约 5.1 ms（≈9–10×）**。分项：相变/热传导/反应 2.28 ms（≈41 ns/元素）、移动 1.83 ms（≈33 ns/元素）、update 0.55 ms（≈10 ns/元素）、粗格场 0.27 ms。与 R-WG §4.10 的"10–20 ns/格·步"推断相差 4–5×（R-WG 自身也写了 60–100 ns/粒子·步 的 Powder Toy 折算值）。
   - 线性外推（1024² dense）：0.5–0.6 ms 子预算只够 **约 3k–5k 活跃元素**（实测 874→0.10 ms、13.7k→1.49 ms、55.3k→4.96 ms）；64k 活跃元素即便优化 2–3× 仍需 1.6–2.5 ms。**建议 13/19 章二选一**：(a) 把 `C-04/ENV-02` 的 1024² 活跃元素上限从 64k 降到 ~8k–12k/tick（配合 `elem_backlog` 轮转）或把 STG-2B 峰值调到 2–5 ms 并从其他阶段重分配；(b) 19 章给出优化路线（块内切片/SoA 直访、按块批量热传导、反应 mask 预过滤、活跃格紧凑列表）并以实测复核。`GAP-P15` 状态应更新为"已实测：不达标，见 weather-elem-bench"。
2. **粗格场 16k 单元 = 0.26 ms（≈16 ns/单元），64k = 1.06 ms**；`ENV-04` 的 `AIR+HEAT ≤ 0.10 ms@1024²` 只够 **约 6k 粗格单元**（16,000 上限超 2.6×）。若同时要 64k 元素（4.96 ms）+ 16k 粗格（0.26 ms），2b ≈ 5.2 ms。
3. **32×32 块活跃集在元素分散时退化为全图扫描**：64k 均匀分散 → 1024² 全部 1,024 块活跃（1M 格扫描）→ 8.78 ms（比 dense 176 块慢 1.8×）；2048² 全部 4,096 块活跃（4.2M 格扫描）→ 20.1 ms（预算 1.5 ms 的 13×），同时粗格需求 262k 被 cap 到 32k（backlog 230k）。**建议 19 章引入 8×8 子块位图或活跃格紧凑列表（Powder Toy `parts[0..active)` / Ashfolk CellSet 风格），并规定"粗格活跃仅由元素密度超过阈值的块推导"**，否则 1k 元素分散也会唤醒全图粗格。
4. **天气错相是达标的必要条件**：错相后 effect tick ≈0.134 ms（预算 104%），平均 0.013 ms/tick，`cover_blocked=0`。若按 R-WX §2.6 把覆盖块效果集中在一个 tick 每 10 tick 执行，尖峰约 1.3 ms（10× 超）。**建议 21 章明确"按块错相（block%10）"并把 0.13 ms 子帽写成"摊销/错相后 P95"或把 `EFFECT_EVERY` 从 10 放宽到 20（权重 20/40，尖峰减半 ≈0.07 ms）**；同时保留 `cover_chunk_cap=128`。
5. **灾害预算 4096 格/tick 偏高**：5 类各 1 个 0.060 ms P50 / 0.120 ms P95（≈R-WX 0.08+0.05 的合计），20 个封顶 4096 格后 0.19 ms P50 / 0.30 ms P95（超 0.08 ms 子预算 2.4–3.7×）。成本主要来自 `flood`/`lava` 的 `BTreeMap` 插入/删除（20 灾害场景 ~12k flood 格、838 lava 格）与 hash 采样。**建议 R-WX §1.4 把 `HAZARD_BUDGET_CELLS_PER_TICK` 从 4096 降到 ~1,200–1,500（或 0.08 ms 子预算按 ~2,000 格/tick 计）**，并在 21 章注明稀疏表用 `BTreeMap` 时每格约 50–80 ns。
6. **`aux: u8` 放不下 Steam(600)/Gas(1200) 寿命**（见偏差 2），19 章需给编码方案或独立 `life: u16`。
7. **确定性口径成立**：固定阶段顺序 + 无状态 `hash(seed, sys, cell, tick, salt)` + 有序容器 → 同种子双实例逐 tick 逐字节一致、跨进程哈希一致（3 次运行相同）；`elem_backlog` 轮转路径同样确定性（集成测试）。
8. **I3/I6 可复用的数字**：1024² dense 16k 元素 ≈1.49 ms、64k ≈4.96 ms；粗格 16k ≈0.26 ms；天气 24 体错相 ≈0.013 ms 平均 / 0.135 ms 尖峰；灾害 5 类 ≈0.060 ms P50；所有数字标 `[原型实测·开发机]` + `[原型未迁移]`（单线程、未接热层/存档/并行、简化规则见上）。

## 测试清单（`cargo test --release`：41 单测 + 5 集成，全过）

- 元素：`ElemChunk` 4096 B 静态/运行断言；24 定义/12 样例齐全；相变阈值滞回 + 集成（沸水/融冰/冷熔岩）；反应表合法性（≥6 对、概率 ≤1000、非永动）；Water+Lava→Steam+Stone；Water+Ember 账本（水/火粒/蒸汽计数与 -1 格/反应）；Acid+Stone、Ember+Wood、Spark+Gas、Lava+Wood；无寿命元素守恒（50 格 30 tick 恒等）；活跃块集合与暴力扫描一致 + 空块回收 + 越界计数；跨块移动更新 counts；沙 1 格/tick 与水的横向铺开；气体上升/Ember 寿命；桥接桩（融冰→moist+2）；边界压力 250 tick 无越界且 counts 不变量恒成立。
- 粗格场：静止场保持静止；活跃推导 = 块+1 圈（10×10 / 贴边 9×9）；cap 截断与 backlog；压力梯度→速度。
- 天气：13 枚举/权重季节分布/排除当前 kind/缓动整数/24 上限拒绝/只改 moist+snow（shadow/base/water 不变）/8 tick 平流方向与定点余数/覆盖块暴力对照/手动锁定不重抽/双实例确定性。
- 灾害：FSM 全阶段有序可达（Pending→Warning→Active→Waning→Recover→Done）；5 类均达 Done 且 flood/lava 清空；32 上限拒绝；共享预算封顶；野火干湿+生成 Ember；洪水填满并排空；火山生 Lava 并冷却清表；地震 1 tick + edit bump；龙卷风路径移动；取消。
- 集成：双实例 300 tick 逐字节一致（含 5 类灾害）；`elem_backlog` 封顶 + 确定性；粗格 cap/backlog；13 枚举与 24 拒绝；5 类 FSM 可达 Done。

## 局限与 `[待验证]`

- 单线程；未接 rayon 分块并行（R0 允许阶段 2 按块并行，收益与逐字节一致需另测）。
- 未实现热层 16 B 其余字段、`Burns` 火、`TerrainEdit`/`EditLog`、气候 `ClimateGrid`、存档往返（段 18C/16C）、快照差量、`Cue`、神力 `PowerOp`。
- 元素规则为 24 种中的 16 种简化行为；`viscosity`、种子生长、盐水、Magic 未做。
- 天气覆盖块"块中心最强"近似与逐格 max 的差异、`dist_coast` 约束、雪融化温度条件未验证。
- 背景负载使 2048² scattered 行出现 17.6–25.5 ms 波动；空闲机复测三次取 P95 中位。
- 优化路线（块内切片/活跃格紧凑列表/反应 mask 批量、粗格场 3×3 核减负）能回收多少 ms 未实测 `[待验证]`。
