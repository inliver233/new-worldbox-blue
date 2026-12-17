# worldgen-bench 世界生成原型（2026-12-17）

> 原型子进程交付｜路径：`prototype/worldgen-bench/`（纯 Rust std-only、零外部依赖；`Cargo.toml`、`src/*.rs`、`README.md`、`results/run1..3.txt`）｜26 项单测 `cargo test --release` 全过。
> 状态戳：全部数字为 `【原型实测·开发机】` + `[原型未迁移]`（i7-12700H 14C/20T/24 MiB L3、15.8 GiB、Win11、rustc 1.100.1、release `opt-level=3,lto="thin",codegen-units=1`；运行期间有其他子进程并发负载 → `[波动]`）。
> 依据：R-WG（`research-worldgen-climate-gridphysics.md`）§1–§3/§6/§7.3、`CONTRACTS-R0.md` v0.2 §1.2/§2.1/§2.4、草案 03 §3–§4.14（R1 稿）。建议在 `evidence-ledger.md` 登记为 **EV-P36…EV-P45**（号段待主进程分配）。

## 1. 做了什么

最小可跑的 17 步生成管线（步骤 0–16，与 03 §3.1 表同名、各自独立子种子槽 `StageSeeds[0..15]`），外加任务书要求的附加阶段：`prewarm`（简化植被松弛）、`validate/repair`（10 项不变量）、`rehydro_full`（堵河→全图重算→恢复逐字节）。热层为 12 字段 SoA 列（16 B/格，`TerrainBase` `#[repr(C)]` 布局按 R0 §1.2 编译期断言）；`content_hash` 覆盖 header + 12 列（byte-plane 序），`world_hash` 另加域标签与空暖层/元素段；派生 `rock`(2 B)/`shadow`(1 B)/`soil`(1 B)/`ClimateGrid` 不计入热层与哈希。每步实现、简化与偏差见 `prototype/worldgen-bench/README.md`。

## 2. 耗时（3 次完整运行 × 每次 3 重复，跨 run 中位；ms；`【原型实测·开发机】`）

| 步骤（StageSlot） | 512²/1T | 512²/8T | 1024²/1T | 1024²/8T | 2048²/1T | 2048²/8T | 1024² 1T 预算（R-WG §2.1） |
|---|---:|---:|---:|---:|---:|---:|---:|
| 0 validate+seeds | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | <0.1 |
| 1 mask (MASK) | 0.96 | 0.76 | 3.89 | 1.80 | 16.96 | 5.66 | 1 |
| 2 detail (DETAIL) | 29.56 | 7.17 | **118.73** | 26.17 | **484.54** | 106.12 | 25 |
| 3 erosion (EROSION) | 3.58 | 3.43 | 13.98 | 13.80 | 53.36 | 52.14 | 30 |
| 4 hydro_erosion (off, stub) | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0/40 |
| 5 flood (FLOOD) | 12.36 | 12.28 | 58.03 | 57.43 | 265.24 | 258.11 | 45 |
| 6 flux (FLUX) | 14.31 | 3.80 | 57.51 | 14.60 | 240.21 | 62.93 | 5 |
| 7 rivers (RIVERS) | 3.60 | 3.65 | 19.20 | 19.97 | 88.14 | 84.58 | 12 |
| 8 coast+dist (COAST) | 2.29 | 2.36 | 8.67 | 7.90 | 41.09 | 28.80 | 3 |
| 9 climate (CLIMATE) | 5.20 | 1.65 | 21.82 | 4.99 | 93.31 | 18.45 | 4 |
| 10 moist+grid (MOIST) | 19.47 | 7.64 | **75.91** | 25.22 | **306.98** | 98.59 | 8 |
| 11 biome (BIOME) | 18.43 | 3.97 | **70.40** | 14.67 | **296.63** | 57.16 | 6 |
| 12 transition (TRANSITION) | 2.23 | 0.96 | 9.35 | 2.88 | 35.73 | 8.39 | 6 |
| 13 resource+soil (RESOURCE) | 5.64 | 2.58 | 24.20 | 7.62 | 89.94 | 25.81 | 5 |
| 14 fresh (FRESH) | 0.46 | 0.38 | 1.47 | 0.77 | 6.62 | 1.68 | 2 |
| 15 write+stats+hash | 2.87 | 2.86 | 11.45 | 11.51 | 50.90 | 46.19 | 8 |
| 16 sites+regions (opt, on) | 2.63 | 2.61 | 11.26 | 11.03 | 43.84 | 40.71 | 0/20 |
| **步骤 0–16 合计** | 124.4 | 56.8 | 509.5 | 221.5 | 2090.7 | 896.3 | ≈160→≤300 |
| prewarm（简化 veg 松弛） | 2.3 | 1.5 | 8.6 | 3.9 | 34.0 | 13.0 | — |
| validate/repair（不变量） | 2.2 | 2.2 | 8.0 | 7.8 | 35.7 | 31.4 | — |
| **总耗时（全部阶段）** | **128.8** | **60.4** | **526.6** | **234.3** | **2160.4** | **941.3** | — |
| 预算（R-WG §2.2 / C-04/BUD-GEN） | ≤60 | ≤25 | ≤300 | ≤100 | ≤1200 | ≤450 | — |
| 实测/预算 | 2.15× | 2.42× | 1.76× | 2.34× | 1.80× | 2.09× | — |

- 单次运行波动 `[波动]`：2048²/1T 三次 run 的 3-重复中位为 2160 / 2992 / 2045 ms（并发负载）；512² 1T 141/129/126 ms。
- 生成种子：512² Continent 135、1024² Watershed 3271、2048² Continent 8191（`enable_sites=true, enable_prewarm=true`）。
- 8T 用 `std::thread::scope` 行分块（每步临时起线程，约 0.3–0.6 ms/步）；1T 与 8T `content_hash` 逐字节相同（全部 6 个格子哈希一致）。

### 2.1 对预算的结论（03 §3.1 / R-WG §2.1 / C-04/BUD-GEN）

1. **1024² 1T 实测 ≈ 527 ms，超 300 ms 预算 1.76×**；8T ≈ 234 ms，超 100 ms 预算 2.34×。2048² 1T 2160 ms（超 1.80×）、8T 941 ms（超 2.09×）。
2. **超标主因是每格 fBm/noise**（与 EV-P13「4 倍频 fBm 1024² 40.5 ms」一致）：`detail` 118.7 ms（5+2 阶 + 抖动 + 2 次双线性 + 陆地校正，占 23%）、`moist` 75.9 ms（4 阶 `n_m` 38–45 ms + sweep/平滑/粗格）、`biome` 70.4 ms（2 次抖动 noise + 特征 + 26 规则）、`flux` 57.5 ms（4 阶 fBm 降水 ≈ 45 ms）。预算表对 `flux`(5 ms)、`moist`(8 ms)、`biome`(6 ms)、`detail`(25 ms) 的估计未计入逐格噪声成本。
3. **8T 天花板在串行段**：flood 57.4 + rivers 20.0 + erosion 13.8 + write 11.5 + sites 11.0 + coast 7.9 ≈ **122 ms > 100 ms 预算**，即使无限线程也不达标。需：flood 换 65 536 桶队列（预计 20–30 ms）、erosion 两缓冲/分块并行、`sites` 默认关或并行、write/hash 按块并行。
4. **可行的降本方向**（供 13/03 章裁决，未在原型实测）：降水与 `n_m` 噪声降到 2 阶或粗格（1/4）+ 双线性；`detail` 用整数查表噪声或 3 阶；`biome` 抖动噪声改粗格或并入 `moist` 噪声复用；否则把 1024² 1T 预算上调到 ~550 ms、8T ~250 ms（开发机口径）。
5. 各步骤 8T 加速：detail 4.5×、moist 3.0×、biome 4.8×、flux 3.9×、climate 4.4×、mask 2.2×、transition 3.2×、resource 3.2×；串行步骤（erosion/flood/rivers/write/hash/sites）0.9–1.1×。

## 3. 内存（逻辑缓冲核算，3 次运行一致；`【原型实测·开发机】`）

| 尺寸 | 热层 16 B/格 | 生成期临时峰值（含 rock 2 B 等） | 粗格气候 `ClimateGrid` | 稳态（热层+rock+shadow+soil+climate） | 峰值合计 | R-WG §2.2 临时峰值预算 |
|---|---:|---:|---:|---:|---:|---:|
| 512² | 4.00 MiB | 4.75 MiB（19 B/格） | 0.14 MiB（128²，shift 4） | 5.14 MiB | 8.89 MiB | ≈5 MiB（20 B/格） |
| 1024² | 16.00 MiB | 19.00 MiB（19 B/格） | 0.56 MiB（256²，shift 4） | 20.56 MiB | 35.56 MiB | ≈20 MiB（20 B/格） |
| 2048² | 64.00 MiB | 76.00 MiB（19 B/格） | 0.56 MiB（256²，shift 8） | 80.56 MiB | 140.56 MiB | ≈80 MiB（20 B/格） |

- 临时峰值构成（每格）：rock 2 + out/order/flux 12 + spill 2 + rank 4（step 5–7 峰值 19 B/格，其中 rank 为原型流向修正新增）→ 之后降到 8–9 B/格；均 ≤ 20 B/格预算（含新增 rank 仍为 19）。
- 2048² 峰值合计 140.56 MiB（热层 64 + 临时 76 + 粗格 0.56）；未计入 `Vec` 分配器开销、栈与 `regions/sites`（<0.1 MiB）。暖层（EcoDynamic/ElemChunk/Territory）原型未分配。

## 4. 确定性、不变量、回归种子（3 次运行逐字一致；`【原型实测·开发机】`）

- **确定性**：512² Continent 135 与 1024² Watershed 3271 各跑两次：`content_hash`、`world_hash`、12 列逐字节、`TerrainBase` 16 B 视图、`shadow`、`soil` 全等；1T 与 8T 哈希相同。种子 3271 vs 136 哈希不同（`e472e83b…` vs `0e67e4f7…`）。金值：512² Continent 135 `content=cc465ccd88bad27c119013de7df02a89 / world=8e210f8bf30e3da30dd3fa8d69c95601`；1024² Watershed 3271 `e472e83b7f8463a7709a2f670af71c0e`；2048² Continent 8191 `24c7fff84ba8049283e514ef778d450f`。
- **10 个固定种子不变量**（0/7/42/111/135/136/3271/4096/8191/12345，含 135、136、3271；512/1024/2048；4 style）：10 项检查（biome 范围、`flow_level==0→dir==0`、`FRESH/BRACKISH` 互斥、水格才有淡咸/溢流位、state 保留码、水陆生境一致、深海深度、淡水生境带标志、`owner==0`、无孤立水 O(n) 记忆化）**全部 0 违规、0 修复**；`biome_cells` 求和 = n；陆地占比（`rock>0`/n）：continent 516–519‰（目标 520）、watershed 576–579‰（580）、archipelago 298–299‰（300）、atoll 147–149‰（150）。
- **回归种子（R-WG §6.3）**：17 行（含 0/111/3271 × 4 style 生成矩阵、3271/1024 Watershed、4096/1024 Archipelago、8191/2048 Continent、12345/512 Atoll、7/512 Watershed）全部跑通并输出 `content_hash`、陆地‰、河/湖/塘数、生境种数、最高高程（见 `results/run*.txt` E 节）。
- **`rehydro_full`**（1024² Watershed 3271，堵 (711,343) 处 39 格河谷横断面 +80 dm）：上游积水 `ponds 10820→11486`、`lakes 7649→6924`（下游一个湖失去来水/被坝体切分）；`fresh 41926→41886`；恢复 `rock` 后重跑：`water/flow_dir/flags/elev/biome/content_hash` 与原始**逐字节相等**；不变量 0 违规。耗时 3 次中位 244 / 232 / 374 ms（`[波动]`）——**超 R-WG §2.5「全图重算 1024² ≤60 ms」预算 4–6×**（主因 flood 58 + flux 58 + rivers 20 + coast 9 + biome 70 + transition 9 + stats/hash 11，且 `rehydro` 原型未并行）。
- **测试**：26/26（`cargo test --release`，约 5 s）：SplitMix64 向量、derive_seed/StageSeeds、噪声范围/连续、16 B 布局 size/align/12 偏移、state/flags 位域、flow_dir+RiverClass 阈值、26 规则静态校验、后者覆盖/兜底、swamp/ice/brackish 覆盖、热层逐格视图、同种子全等、异种子不同、1T==8T、10 种子不变量、1024² 逐格位不变量、4 style 陆地 ±3%、lapse 35°C/100 m、sweep 雨影+收敛缺口、海岸规则一致、rehydro 堵河+恢复、哈希金值、小尺寸 64/128/256+非法尺寸拒绝、内存 16 B/格与 ≤20 B/格、站点/区域、可选步骤与哈希范围、header/gen_t/子种子。

## 5. 发现的不变量/算法缺口（已写入 INBOX；供 03/04/13 章 R2 修订）

| # | 缺口（实测/构造） | 证据 | 建议 |
|---|---|---|---|
| G1 | **Priority-Flood 洪泛父节点 `out` 直接作 D8 流向**：平地上退化为 BFS 走廊；按草案实现 512² seed 135 河道 28,951 格（11% 全图，淡水 11.8%）。 | `prototype/worldgen-bench/results/run*.txt`（改前记录在开发日志；改后 12,805 格/4.9%） | 03 §4.4–4.6：`down[c]=argmin_{8邻}(spill, rank)`（`rank`=出队序，严格递减→无环）；`out` 仅用于填洼/湖泊出口判定。 |
| G2 | **展宽缺宽度类 + 可成环**：草案展宽不写 `tag>>6`（宽 0 既非 stream 也非 river → 兜底 `rocky_wasteland`）；`flow_dir→c` 无约束可成 `c↔nb` 环（实测 946 格违规）。 | 同左；`src/steps_terrain.rs` 展宽段 | 复制父格宽度类；仅当 `key(nb) > key(c)` 时展宽。 |
| G3 | **`rock==0` 的海格**：`water=(-z)=0` 变成"陆地"但 `spill<=0` → 礁规则误命中 + 流向链断（1024² 实测 1224 + 1428 违规）。 | 同左 | 海格 `water = clamp(-z, 1, 255)`（或 `spill<=0 ⇒ water≥1`）。 |
| G4 | **陆地占比**：低分分位校正经双线性+细节后 406‰（目标 520‰）。 | 改前实测；改后 4 style ±3‰ | 在 step 2 末做全分辨率直方图阈值+峰值归一（或低分目标补偿系数）。 |
| G5 | **步骤顺序循环依赖**：step 9 `base_temp` 需 `sea_dist`（草案在 step 10 才算 `dist_coast`）；step 11 规则依赖 `FRESH/BRACKISH`（草案 step 14 才写 flags）。 | 03 §3.1 表 vs §4.8/§4.10 | `dist_coast` 移到 step 8；step 11 用谓词（`water>0∧spill>0`、沿流向 ≤2 步到海），step 14 落位。 |
| G6 | **`sweep_line` 收敛判据不可靠**：`CONVERGE_RUNS=8` 只比 shadow 输出；8 格相同不代表 `vapor` 状态相同（小上游扰动→远处降雨不同，`t18` 复现）；从 0 扫会在未变前缀提前停（编辑在 x=26 → 第 8 格即停）；签名无 `(vapor, prev)` 初值，无法从 `x0−1` 续扫。 | `src/tests.rs` t18 | 整行扫（W≤2048 成本极低）或把 `(vapor, prev)` 纳入收敛判定并加初值参数。 |
| G7 | **`RiverClass` 量化错配**：生成按精确 `flux≥gen_t`，运行期 `flux_est=1<<level`；`flux∈[T, 2^ceil(log2 T))` 的河格分级为 `None`（512² continent T=453：1029/12805=8%；1024² T=2021：212/23956=0.9%；T=4096 幂次：0）。 | `river_cells_class_none`（run D 节） | 提取阈值改 `1<<ceil_log2(T)`，或分级直接用 `level` 阈值；`T-WG-06` 的 "flux=1833→Creek" 与 R0 公式（level=10→flux_est=1024→None）矛盾，需统一。 |
| G8 | **矿脉不稀疏**：`ridge=1−|fbm|>0.80` ⇔ `|fbm|<0.2`，1024² 实测 140,881 格（23% 陆地）为矿。 | run stats `ore=140881` | 提高阈值（如 0.92–0.95）/归一化脊线/加概率门；或按地壳省偏置。 |
| G9 | **Atoll 参数不可达**：环面积 ~6.5% < 150‰ 目标 → 分位校正抬升泻湖底；闭合环使泻湖 `spill>0` → 巨型淡水湖（512² 30k–75k 格）。 | run E 节 atoll 行；`--ascii` 目视 | 加宽环（rw 0.06–0.09）+ 降低 crest（80–140 dm）+ 由哈希开一条方位 channel；或 Atoll 专用陆地校正/`spill` 连通规则。 |
| G10 | **`season_amp: Vec<u8>` 装不下 1000‰**（R-WG §3.4 vs §5.2）。 | R-WG 原文 | 改 `u16` 或存 /4 千分比；粗格 9 B 不变。 |
| G11 | **预算表低估噪声密集步骤 / 串行天花板**：见 §2.1。 | 本表 §2 | 03 §3.1/13 §1.4 修订预算或加粗格噪声/桶队列/并行 erosion/sites 可选。 |
| G12 | **生境比例未调参**：`plateau`+`alpine` 占 1024² 陆地 ~32%（elev≥350∧relief<30 与 temp≤−8∧elev≥700 过宽）。 | run 1024 stats | 规则阈值与高程分布联合调参（如 relief 用 8 邻高差 dm 的合理尺度、plateau elev 提到 ≥500、alpine 用雪线比例）；原型不做比例验收。 |

## 6. `[待验证]`

- 空闲机复测（本轮有其他子代理并发负载，2048² 1T 波动 2045–2992 ms）。
- 降本方案实测（粗格/低阶噪声、桶队列 flood、并行 erosion、sites 关闭）能否把 1024² 压回 1T ≤300 / 8T ≤100 ms；或按实测修订预算（1T ~550 ms、8T ~250 ms）。
- 迁移到 `wb_world`（blake3 32 B `content_hash`、`ChunkHot` 分块 SoA、暖层 `EcoDynamic`）后的等价性与金值；跨平台（Windows/Linux）逐字节一致（Q-WG-1）。
- 生成质量目视验收（雪线 60–80%、河网形态、海岸/群岛/环礁观感、26 生境比例与可达性：原型 1024² watershed 25/26 种，Ice 仅运行期可达）。
- 步骤 4 水力侵蚀、步骤 16 道路、湖泊水位/季节、`rehydro` 局部半径（24→128 自适应）与分帧、`ClimateGrid` NPP/季节口径。
- 与 03 §11 / R-WG §6 的 T-WG-01…26 对齐：原型覆盖 T-WG-01/02（部分：1T vs 8T）/04/05/06（阈值）/07/08/10（缺口）/14（未做粗格 vs 全分辨率容差）/15/16；T-WG-03 金值仅原型哈希；T-WG-11/12 为全图简化版。
