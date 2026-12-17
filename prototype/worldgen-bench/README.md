# worldgen-bench — 17 步世界生成管线原型（std-only）

《新世界盒》原型：按 `synthesis/blueprint/research-worldgen-climate-gridphysics.md`（R-WG §1–§3、§6、§7.3）、`CONTRACTS-R0.md` v0.2（§1.2 16 B 热层、§2.1 生成期 17 步、`StageSeeds[0..31]`、`WORLDGEN` 子种子槽 0–15、§2.4 哈希派生）与 03/04 章 R1 稿思路，用**纯 Rust std、零外部依赖**实现的最小可跑世界生成管线，实测 512²/1024²/2048² 的每步耗时、确定性、不变量与内存。不是游戏，不实现玩法。

- 完整结果与预算对照：`synthesis/blueprint/prototype-results-worldgen.md`
- 原始 stdout（3 次完整运行）：`results/run1.txt`、`results/run2.txt`、`results/run3.txt`（每次内部再做 3 次重复取中位）
- 环境：i7-12700H（14C/20T，24 MiB L3）/ 15.8 GiB / Windows 11 / rustc 1.100.1 / `[profile.release] opt-level=3, lto="thin", codegen-units=1`；运行期间机器有其他并发负载（`[波动]`，2048² 1T 单次 2045–2992 ms）。

## 运行

```bash
export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' CARGO_TARGET_DIR='E:\rust\target-worldgen'
cd prototype/worldgen-bench
cargo test --release          # 26 项单测（约 5 s）
cargo build --release && /e/rust/target-worldgen/release/worldgen-bench.exe          # 全量基准（约 27 s/次）
/e/rust/target-worldgen/release/worldgen-bench.exe one --size 1024 --seed 3271 --style watershed --threads 1 [--ascii]
/e/rust/target-worldgen/release/worldgen-bench.exe rehydro     # 只跑堵河/恢复场景
```

## 模块

| 文件 | 内容 |
|---|---|
| `src/rng.rs` | SplitMix64（对齐参考向量）、`derive_seed(seed, sys, entity, tick, salt)`、`stream`、`StageSeeds[0..32]`（槽 0–15 命名）、`hash_local`/`roll_permille`、`lattice`/`noise`/`fbm`（f64，仅 `+ − × ÷ floor round sqrt`） |
| `src/hash.rs` | std-only 128-bit 双通道字哈希（替代 blake3，见"偏差"）；`hex16` |
| `src/hot.rs` | `TerrainBase` 16 B `#[repr(C)]`（R0 §1.2 逐字节布局，编译期 `size_of/align_of/offset_of` 断言）、`flags`/`state` 位域访问器、`flow_dir` 编解码、`DIR8`、`RiverClass`/`river_class`/`flux_est` |
| `src/biomes.rs` | 26 条生境规则（16 陆 + 10 水/冰/湿地，`priority` 0,10,…,250，`BiomeId=priority/10`，**后者覆盖**不 break，`priority=0` `rocky_wasteland` 兜底首）、`classify_biome`、`validate_rules`、树密度/veg 加成/土壤加成/可居性表 |
| `src/climate.rs` | `base_temp`（纬向 + `lapse_c_per_m=0.35` + 近海 8 格混合 + 噪声）、`sweep_line`（04 §2.3 雨影模型）、`ClimateGrid`（`C=clamp(size/4,128,256)`，双线性 `temp_sea`） |
| `src/hydro.rs` | Priority-Flood（`BinaryHeap<Reverse<u64>>`，键 `(spill<<32)|cell` 全序）、多源 4 邻 BFS 距离场 |
| `src/pipeline.rs` | 参数/样式/样式规划（穹丘/造山带/环）、`WorldMap`（12 热列 SoA + 派生 `rock/shadow/soil/climate`）、`Gen` 编排、`par_rows`（`std::thread::scope` 行分块）、`hash_columns`、`rehydro_full`、`valley_dam_cells` |
| `src/steps_terrain.rs` | 步骤 0–8：validate、mask、detail（含全分辨率陆地占比校正）、热侵蚀、flood（+D8 最陡下降流向）、flux、rivers（下切/展宽/湖塘/瀑布）、coast（+`dist_coast`） |
| `src/steps_climate.rs` | 步骤 9–12：温度、湿度（`dist_river`+sweep+3 行平滑+粗格填充）、生境判定（含抖动）、过渡借用（快照双缓冲） |
| `src/steps_final.rs` | 步骤 13–16：资源（土壤/树/矿/渔/veg）、淡咸标记、`prewarm`、统计+`content_hash`/`world_hash`、站点候选+区域命名 |
| `src/validate.rs` | 10 项不变量检查 + 确定性修复（`biome_range`、`flow_dir_encoding`、`flags_fresh_brackish_exclusive`、`flags_water_required`、`state_reserved_codes`、`water_biome_consistency`、`deep_sea_depth`、`fresh_biome_flag`、`owner_zero_at_gen`、`no_orphan_water` 记忆化 O(n)） |
| `src/tests.rs` | 26 项单测 |

## 17 步管线（`STEP_NAMES`，与 03 §3.1 / R-WG §2.1 同名）

| # | 步骤 | 子种子槽 | 原型实现要点 | 1024² 1T 实测 ms | R-WG 预算 ms |
|---:|---|---|---|---:|---:|
| 0 | `validate+seeds` | — | 参数断言 + `StageSeeds::derive` + `data_hash` | 0.00 | <0.1 |
| 1 | `mask`（MASK） | 0 | L=size/8 低分 fBm（5/4/3 阶 + 脊线）+ 域扭曲 + 穹丘/环 + 造山带 + 边缘压低 + 内点分位陆地校正 | 3.89 | 1 |
| 2 | `detail`（DETAIL） | 1 | 双线性 + ±0.3 格抖动 + 高频细节（3+2 阶）+ 全分辨率直方图陆地校正 + 峰值归一 | 118.73 | 25 |
| 3 | `erosion`（EROSION） | 2 | 热侵蚀 8 次、休止角 26 dm、4 种扫描序轮换（串行） | 13.98 | 30 |
| 4 | `hydro_erosion`（HYDRO_EROSION） | 3 | **stub**（可选步骤，默认关；未实现） | 0.00 | 0/40 |
| 5 | `flood`（FLOOD） | 4 | Priority-Flood 堆实现；随后按 `(spill, rank)` 求 D8 最陡下降流向 `down` | 58.03 | 45 |
| 6 | `flux`（FLUX） | 5 | 基础降水（4 阶 fBm，6–14 单位）+ 逆出队序累积 | 57.51 | 5 |
| 7 | `rivers`（RIVERS） | 6 | `gen_t=(land_surface/300).clamp(64,4096)`；海/湖塘（`spill−rock≥5`）/河（T、3T、9T、27T → 深 3/8/15/18、宽 1/2/3/4）/瀑布（落差≥20 dm）；宽≥2 展宽；湖=连通块≥`max(8,n/700)`+`LAKE_OUTLET` | 19.20 | 12 |
| 8 | `coast+dist`（COAST） | 7 | 沙滩候选（陆 rock≤8 邻海）、礁候选（海 water≤12 邻陆）；`dist_coast` 多源 BFS | 8.67 | 3 |
| 9 | `climate`（CLIMATE） | 8 | `ClimateGrid.temp_sea` 纬向粗格；水格=粗格双线性海温；陆格=`base_temp`（纬向+0.35°C/m+8 格近海 50% 混合+噪声） | 21.82 | 4 |
| 10 | `moist+grid`（MOIST） | 9 | `dist_river` BFS；逐行 `sweep_line` → 3 行 (1,2,1)/4 平滑 → `moist=clamp(110+90·n_m+60·coast+50·river−shadow,0,255)`；粗格 humidity/precip/npp | 75.91 | 8 |
| 11 | `biome`（BIOME） | 10 | 特征缓存（relief8/adj_land8/adj_fresh8/global_peak/fresh/brackish 谓词）+ 温湿抖动（±3°C/±30）+ 26 规则后者覆盖 | 70.40 | 6 |
| 12 | `transition`（TRANSITION） | 11 | 陆地格 8 邻不同生境、`roll<300‰` → 借最常见邻格陆生境（平局取小 id；读快照写新值） | 9.35 | 6 |
| 13 | `resource+soil`（RESOURCE） | 12 | 土壤/肥力派生；树（密度‰ + 高 4..8 m）；矿（`ridge>0.80 ∧ elev≥300`，8 矿种/丰度 1..15）；渔（浅海/礁/深海，`river_class≥Trunk` +2）；`veg=clamp(0.6·moist+bonus)` | 24.20 | 5 |
| 14 | `fresh`（FRESH） | 13 | 内陆水 `FRESH`；河格沿流向 ≤2 格到海 → `BRACKISH`；`LAKE_OUTLET` | 1.47 | 2 |
| 15 | `write+stats+hash` | — | `GenStats`（含 `biome_cells[26]`、各类计数、`river_cells_class_none`）、`content_hash`、`world_hash` | 11.45 | 8 |
| 16 | `sites+regions`（SITES） | 14 | 可选（默认开）：Top-16 陆地站点评分 + 64×64 区域 + 确定性音节命名 | 11.26 | 0/20 |
| — | `prewarm`（⑬） | — | 简化 2 遍 4 邻 veg 松弛（`veg'=(3v+Σ邻)/cnt`），记 `prewarm_mean_delta_milli` | 8.6 | — |
| — | `validate/repair`（⑫） | — | 10 项不变量全图检查（应为 0 违规/0 修复） | 8.0 | — |

任务书 ①–⑰ 的映射：① → 1；② → 2；③ → 9；④ → 10；⑤ → 5+6+7+8；⑥ → 13（soil）；⑦ → 11；⑧ → 13；⑨ → 13+prewarm；⑩ → 16（sites）；⑪ → 16（regions/name）；⑫ → validate/repair；⑬ → prewarm + `rehydro_full`（`rehydro` 子命令）；⑭ → 15；⑮ → 15（热层 12 列 SoA = 16 B/格，`TerrainBase` 布局断言）；⑯ → `GenStats` + 内存核算；⑰ → 结束。

## 确定性 / 不变量（`results/run*.txt` C/D 节，3 次运行一致）

- 同种子双实例：`content_hash`、`world_hash`、12 列逐字节、`TerrainBase` 16 B 视图、`shadow`、`soil` 全等（512² seed 135 → `cc465ccd88bad27c119013de7df02a89`；1024² watershed seed 3271 → `e472e83b7f8463a7709a2f670af71c0e`；2048² continent seed 8191 → `24c7fff84ba8049283e514ef778d450f`）；1T 与 8T 哈希相同。
- 不同种子（3271 vs 136）哈希不同。
- 10 个固定种子（含 135、136、3271；512/1024/2048；4 style）：`violations=0 repairs=0`，10 项检查全 0；`biome_cells` 求和 = n。
- 回归种子（R-WG §6.3）：3271 1024 Watershed、135 512 Continent、0/111/3271 × 4 style（512² 生成矩阵）、4096 1024 Archipelago、8191 2048 Continent、12345 512 Atoll、7 512 Watershed，均输出 `content_hash` 与统计（见 run 文件 E 节）。
- `rehydro_full`（1024² seed 3271，堵 (711,343) 处 39 格河谷横断面 +80 dm）：上游新增 ~666 格塘/积水（ponds 10820→11486，另使下游 1 个湖 725 格消失 → lakes 7649→6924）；恢复 `rock` 后重跑 → `water/flow_dir/flags/elev/biome/content_hash` 与原始逐字节相等；3 次中位 **244/232/374 ms**（机器并发负载下 `[波动]`；预算 `rehydro` 全图回退 ≤60 ms 未达，见下）。

## 实测 vs 预算（3 次运行 × 每次 3 重复，跨 run 中位，`[原型实测·开发机]` `[原型未迁移]`）

| 尺寸 | 1T 总 ms | 预算 1T | 8T 总 ms | 预算 8T | 热层 MiB | 临时峰值 MiB | 稳态 MiB | 峰值合计 MiB |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 512² | **128.8**（124.4 步骤 + 2.3 prewarm + 2.2 validate） | ≤60 | **60.4** | ≤25 | 4.00 | 4.75（19 B/格） | 5.14 | 8.89 |
| 1024² | **526.6**（509.5 + 8.6 + 8.0） | ≤300 | **234.3** | ≤100 | 16.00 | 19.00（19 B/格） | 20.56 | 35.56 |
| 2048² | **2160.4**（2090.7 + 34.0 + 35.7） | ≤1200 | **941.3** | ≤450 | 64.00 | 76.00（19 B/格） | 80.56 | 140.56 |

每步 6 列中位见 `results/run*.txt` B 节与 `prototype-results-worldgen.md`。要点：1T 约为预算 1.8–2.2×、8T 约 2.1–2.4×；最大头是 `detail`（1024² 1T 119 ms，23%）、`moist` 76 ms（15%）、`biome` 70 ms（14%）、`flood` 58 ms（11%，串行）、`flux` 58 ms（11%，4 阶 fBm 降水）；8T 下串行步骤（flood 57 + rivers 20 + erosion 14 + write 11.5 + sites 11 + coast 8 ≈ 122 ms）已超 100 ms 预算。

## 与草案/R-WG 的偏差、简化与原型发现（供 03/04/13 章与 INBOX）

1. **流向：Priority-Flood 洪泛父节点 `out` 不能直接当 D8 流向**。按草案 03 §4.4–4.6 用 `out` 累积，平地/缓坡上退化为 BFS 走廊，512² seed 135 河道格 28,951（11% 全图）且水量 11.8%；改为在填洼面 `spill` 上取 8 邻最小 `(spill, rank)`（`rank`=出队序，严格递减保证无环）后，河道 12,805（4.9%）、1024² watershed 23,956（4.0% 陆面，符合 4–6% 目标）。
2. **展宽缺宽度类 + 可成环**：草案展宽不写 `tag` 宽度位（宽 0 既非 stream 也非 river → 落兜底 `rocky_wasteland`）；且直接写 `flow_dir→c` 可能形成 `c↔nb` 环（实测 946/2652 格违规）。原型：复制宽度类，并要求 `key(nb) > key(c)` 才展宽。
3. **`rock == 0` 的海格**：`water=(-z)=0` 会变成"陆地"却 `spill<=0` → 礁规则误命中/流向链断（实测 1224+1428 违规）。修复：海格 `water = clamp(-z, 1, 255)`。
4. **陆地占比**：step 1 低分分位校正后经双线性+细节，全分辨率陆地仅 406‰（目标 520‰）。原型在 step 2 末加全分辨率直方图阈值+峰值归一，实测 4 style × 多尺寸均在目标 ±3‰ 内。
5. **步骤顺序两处循环依赖**：`base_temp` 需 `sea_dist` → 原型把 `dist_coast` 放在 step 8；规则 16/19–23 依赖 `FRESH/BRACKISH` → step 11 用 `water>0 ∧ spill>0` 与"沿流向 ≤2 步到海"现算谓词，step 14 再落 `flags`。建议 03 §3.1 表注同步。
6. **`sweep_line` 收敛判据不可靠**：`CONVERGE_RUNS=8` 只比较 shadow 输出；8 格输出相同不代表内部 `vapor` 相同（小上游扰动可致远处山脊降雨不同，单测 `t18` 复现）；且从 0 扫描会在未变前缀提前停（编辑在 x=26 时第 8 格即停）。另：函数无 `(vapor, prev)` 初值参数，无法从 `x0−1` 中段续扫。建议整行扫（W≤2048，成本已很低）或把状态并入收敛判据。
7. **`RiverClass` 量化错配**：生成按精确 `flux ≥ gen_t` 判河，运行期 `flux_est = 1<<level` 分级；`flux ∈ [T, 2^ceil(log2 T))` 的河格被判 `None`（512² continent gen_t=453：1029/12805=8%；1024² watershed T=2021：212/23956=0.9%；T=4096 幂次时 0）。建议提取阈值改为 `1<<ceil_log2(T)` 或分级直接用 `level`。
8. **矿脉不稀疏**：`ridge=1−|fbm| > 0.80` 等价 `|fbm|<0.2`，实测 1024² 有 140,881 格（23% 陆地）为矿。建议提高阈值/改归一化脊线或加概率门。
9. **Atoll 参数不可达**：环 `r=0.22..0.30, w=0.03..0.05, h=300..600` 面积仅 ~6.5% < 150‰ 陆地目标 → 分位校正抬升整个泻湖底；且闭合环使泻湖 `spill>0` → 巨型淡水湖（512² 实测 30k–75k 格）。原型：加宽环（`rw=0.06..0.09`）、降低 crest（80–140 dm）并由哈希开一条主方位 channel；实测 4 种子 lakes=0、陆 149‰、峰值 ~550。
10. **`season_amp` 类型**：R-WG §3.4 写 `Vec<u8>` 千分比，但默认 1000 装不下；原型用 `u16`（粗格 9 B）。
11. **预算表低估噪声密集步骤**：`flux`(5 ms 预算 vs 57.5 实测 1T)、`moist`(8 vs 75.9)、`biome`(6 vs 70.4)、`detail`(25 vs 118.7) 均含每格 fBm/noise（与 EV-P13 "4 倍频 fBm 1024² 40.5 ms" 一致）；1T 300 ms 预算需把降水/湿度噪声降到粗格/低阶或预计算，8T 100 ms 还需压低串行段（bucket flood、并行 erosion、sites 可选/并行）。
12. **生境比例未调参**：`plateau`（elev≥350∧relief8<30）与 `alpine`（temp≤−8∧elev≥700）合计占 1024² 陆地 ~32%；属于规则阈值 × 高程分布的调参问题，原型不设比例验收（仅可达性：1024² watershed 25/26 种，Ice 仅运行期结冰可达；Atoll 18–21 种）。

## 单测（`cargo test --release`，26/26 通过）

t01 SplitMix64 参考向量；t02 derive_seed/StageSeeds；t03 噪声范围/连续性/盐敏感；t04 16 B 布局（size/align/12 偏移）；t05 state/flags 位域；t06 flow_dir 编解码 + RiverClass 阈值；t07 26 规则静态校验（16+10、priority 0..250、兜底首）；t08 后者覆盖 + 冷干兜底 + meadow/desert；t09 swamp/ice/brackish 覆盖；t10 热层逐格视图 + 16 B/格；t11 同种子双实例全等；t12 不同种子/风格不同；t13 1T==8T；t14 10 种子全不变量；t15 1024² 逐格位不变量；t16 4 style 陆地占比 ±3%；t17 温度直减 35°C/100 m；t18 sweep 雨影/背风/收敛缺口；t19 海岸/水体生境规则一致性；t20 rehydro 堵河+恢复逐字节；t21 哈希金值（512² continent 135）与重算一致；t22 小尺寸 64/128/256 + 非 8 倍数拒绝；t23 内存 16 B/格与临时峰值 ≤20 B/格、粗格尺寸；t24 站点/区域确定性；t25 可选步骤与哈希范围；t26 header/`gen_t`/子种子槽。

## 未覆盖 / `[待验证]`

- 步骤 4 水力侵蚀（stub）、步骤 16 道路骨架、湖泊水位/季节、`rehydro` 局部半径（只做全图重算）、`ClimateGrid` 全字段的 NPP/季节口径（简化公式）。
- 原型哈希为 128-bit std-only 字哈希（非 blake3 32 B），不可跨平台/跨实现比对；跨平台 `content_hash`（Q-WG-1）未验证。
- 生成质量（视觉/生境比例/雪线位置/河流形态）未做人工目视验收；无 PNG 预览（仅 `--ascii` 调试）。
- 空闲机复测、与 `wb_world` 迁移后的等价性、64 位/32 位平台差异。
