# DEEP DIVE：Gaia Maker 模拟内核、气候—碳循环与文明引擎（二次深挖·中）

> 本册接 `DEEP_DIVE_climate_civ_engine.md`，覆盖 §3 文明引擎与 §4 事件/灾害系统。全部锚点相对 `repos/02-gaia-maker`，行号经实读核对。

---

## 3. 文明引擎

### 3.1 6 时代 × 6 能源的静态矩阵

**时代** `CivilizationAge`（`src/planet/defs.rs:338-354`）：`Stone=0, Bronze, Iron, Industrial, Atomic, EarlySpace`，`LEN=6`。**能源** `EnergySource`（`src/planet/defs.rs:381-397`）：`Biomass=0, SolarWind, HydroGeothermal, FossilFuel, Nuclear, Gift`，`LEN=6`。所有时代相关参数都是按 `[CivilizationAge::LEN]` 或 `[[_; EnergySource::LEN]; CivilizationAge::LEN]` 的定长数组（`src/planet/defs.rs:820-875`），集中写在 `assets/planet.params.ron:253-308`：

| 时代 | 初始人口 | 人口上限 | 人均能耗 GJ | 科技阈值 `tech_exp_evolution` | 人均能耗因子 `tech_exp_total_pop_factor` | 维持效率门槛 `energy_efficiency_required` |
|---|---|---|---|---|---|---|
| Stone | 1 | 16 | 10 | 150 | 600 | 3.5 |
| Bronze | 5 | 120 | 33 | 200 | 2000 | 4.0 |
| Iron | 10 | 400 | 66 | 300 | 1.6e5 | 4.5 |
| Industrial | 30 | 3200 | 170 | 500 | 1e6 | 15.0 |
| Atomic | 40 | 4000 | 340 | 800 | 1.5e6 | 20.0 |
| EarlySpace | 40 | 5200 | 420 | —（最高时代） | 2.0e6 | 30.0 |

（列锚点：`assets/planet.params.ron:221-222,253,258,260,307`；科技阈值为 5 元组 `[Stone→Bronze, …, Atomic→EarlySpace]`。）

**能源×时代矩阵**（`assets/planet.params.ron:270-301`）：

- `energy_source_limit_by_age[age][src]`（每格该能源最多可满足需求的占比）：Stone 只能 Biomass 1.0 + Gift 1.0；Bronze 起 SolarWind 0.01→0.30、HydroGeothermal 0.02→0.95；Iron 起 FossilFuel 0.04→0.98；Atomic 起 Nuclear 0.80→0.96。
- `energy_efficiency[age][src]`（普通档效率，越高越省）：Biomass 5→8，Gift 10→100，SolarWind 0→15，HydroGeo 0→50，Fossil 0→40，Nuclear 0→60。
- `energy_high_efficiency[age][src]`（高效率档）：只有 Biomass（Stone–Iron 7、Industrial 60、Atomic 70、EarlySpace 80）、HydroGeo（Industrial 起 70→90）、SolarWind（Atomic 50、EarlySpace 90）、Nuclear（Atomic 40、EarlySpace 85）有非零值；FossilFuel 与 Gift 无高效率档。
- `energy_source_waste_by_age[age][src]`（需求之外额外损耗的需求占比）：Biomass 从 3% 降到 0.01%，Gift 高达 30%→70%（“赠礼能量虽强但浪费大”，与帮助文案“不劳而获的能量也有负面影响”呼应，`assets/text/en/help.toml:18,80`），Fossil 工业时代 5%→1%。

**效率档拆分规则**（`src/planet/civ_energy.rs:171-203`）：Biomass 的“高效率档”供给固定为 `demand × high_efficiency_limit_by_demand[Biomass](0.002) × 控制权重`；其余 5 种能源按 `src_without_biomass` 顺序（Gift, HydroGeo, Nuclear, Fossil, SolarWind）处理：若 `energy_high_efficiency[age][src] > 0`，拆成两段——
- 高效段 `high_eff_supply = min(supply × high_efficiency_limit_by_supply[src], demand × high_efficiency_limit_by_demand[src] × 控制权重)`（限供：SolarWind 0.4、HydroGeo 0.3、Nuclear 1.0；限需：SolarWind 0.1、HydroGeo 1.0、Nuclear 0.5）；
- 普通段 `normal_supply = supply − high_eff_supply`；
否则整段按普通效率入列。最后把全部 (src, eff, supply) 项按效率降序排序（`:204`）。

### 3.2 一次能源分配：贪心拍卖会（`process_settlement_energy`）

输入：定居点 `settlement`（含 `age/pop/tech_exp`）、格子 `p`、拥挤度 `cr = sim.settlement_cr[p]`、控制权重 `limit_by_control[src] = civ_control.energy_weight[src]/100`。步骤（`src/planet/civ_energy.rs:114-284`）：

1. **需求** `demand = pop × energy_demand_per_pop[age]`（`:133`）。
2. **稀疏能源供给**（`:137-152`）：遍历 8 邻中**非定居点**格，累加 `sim.energy_wind_solar` 与 `sim.energy_hydro_geothermal[adj]`；本格则直接加自己的 `energy_wind_solar` 与 `energy_hydro_geothermal[p]`。`supply[SolarWind] = 邻域和 × (1 − cr) + 自身`，`supply[HydroGeo] = 邻域和 × (1 − cr) + 自身`（拥挤度越高，越依赖本格）。
   - `sim.energy_wind_solar = interp(table_solar_constant_wind_solar, solar_constant) × tile_area`（`src/planet/civ_energy.rs:27-30`，表 0→3e-6、1000→1e-5、2000→2e-5 GJ/m²）。
   - `sim.energy_hydro_geothermal[p] = interp(table_rainfall_hydro, rainfall) × tile_area + geothermal`（`:38-49`；表 0→0、1000→2e-7、2000→4e-7 GJ/m²）；地热仅当 `height_above_sea_level(p) > max_depth_undersea_resource(−10000)` 时给 `geothermal_per_tile = geothermal_power × 0.015 × 86400 × 1e-9 / n_tiles`（`:32-44`）。
3. **化石与赠礼供给**（`:51-87,154-158`）：第 4 步 `update_civ_energy` 已按文明汇总：`fossil_fuel_src_tiles: BTreeMap<NotNan<f32>, Coords>` 维护“埋藏碳 − 阈值(200 Mt)”最大的前 `n_tiles_fossil_fuel_mine(36)` 个格（`src/planet/civ_energy.rs:58-68`、`assets/planet.params.ron:264-268`）；`fossil_fuel_supply = Σ可用碳 × fossil_fuel_combustion_energy(1e7 GJ/Mt) × available_fossil_fuel_ratio(0.005)`。赠礼塔每座累加 `SupplyEnergy{value: 8e8}` GJ。分配到单个定居点时按人口份额 `a = pop / total_pop_prev` 分摊（`:155-158`）。
4. **核能供给**（`:160-168`）：Atomic 时 `a = clamp(base_nuclear_ratio(0.2) + tech_exp, 0, 1)`，EarlySpace 时 `a = 1.0`，其他为 0；`supply[Nuclear] = demand × a`——核能是“凭空”按需求比例给的，不依赖地格。
5. **贪心分配**（`:206-239`）：先扣高效 Biomass 段：`remaining −= high_eff_biomass_supply`，`sum_eff += 该量 / energy_high_efficiency[age][Biomass]`；然后按效率降序遍历 `v`：每项可用量 `a = min(demand_limit − 已用[src], supply, remaining)`，`demand_limit = demand × energy_source_limit_by_age[age][src] × 控制权重`；`consume[src] += a`，`remaining −= a`，`sum_eff += a / eff`（`eff=0` 的能源不贡献效率但仍消耗）。遍历完仍有 `remaining > 0` 的部分全部记入 Biomass 普通档（`:225`），效率按 `energy_efficiency[age][Biomass] × biomass_eff_factor` 计，其中 `biomass_eff_factor` 由本格生物量（陆地，表 0→0.2、4→1.0）或肥力（海洋，表 0→0.3、20→1.0）查表（`:226-238`）。
6. **加权平均效率** `sim.energy_eff[p] = demand / sum_eff`（`:239`）。这是“单位需求所需的等效能源消耗”的倒数；效率越高数值越大，用于判断定居点能否维持：`energy_eff < energy_efficiency_required[age]` → 定居点转为 `Deserted`（`src/planet/civ.rs:159-168`）。
7. **浪费损耗**（`:241-256`）：对每种能源，`req = demand × energy_source_waste_by_age[age][src]`，剩余供给 `supply − consume`（Gift 要乘控制权重）；`src == 0`（Biomass）或 `剩余 > req` 时 `consume[src] += req`，否则 `consume[src] += max(剩余, 0)`。
8. **生态冲击折算**（`:264-283`）：`impact = Σ_src energy_source_biomass_impact[src] × consume[src]`（数组 `[1.00, 0.02, 8e-5, 4e-5, 2e-5, 0.0]`，`assets/planet.params.ron:306`）；特殊项：Biomass 只计超出高效段的部分，SolarWind 的高效段用 `high_efficiency_wind_solar_biomass_impact(6e-5)`；最后 `settlement.biomass_consumption = impact / biomass_energy_factor(40000 GJ/Mt)`。即 **Biomass 能源 1 GJ 消耗 1/40000 Mt = 25 kg 生物量**，SolarWind 仅 2%（且高效率段更低），Gift/Nuclear 几乎为零。
9. **化石碳结算**（`consume_buried_carbon`，`:286-303`，在 `sim_civs` 末尾调用，`src/planet/civ.rs:114`）：每文明 `mass = 总化石能耗 / fossil_fuel_combustion_energy`，按各源格可用量占比扣 `buried_carbon`（下限 0），并 `atmo.release_carbon(mass)` 释放到大气（加 CO₂、扣 O₂）。

**设计洞察**：整个能源系统没有“发电厂/电网/输送损耗”实体，而是“每格每周期按可得性、控制权重、时代上限、效率档位做一次线性规划式贪心”。优点：O(定居点数 × 6)，无迭代求解；缺点：效率是“需求/加权和”而非真实物理效率，核能供给凭空产生，且 `sim.civ_sum` 在 `sim_civs` 中只累加能耗而不清零（每周期由 `update_civ_energy` 的 `civ_sum.reset` 清零，`src/planet/civ_energy.rs:9`、`src/planet/sim.rs:175-182`）。**迁移时可直接照抄“供给向量 + 效率排序 + 兜底能源 + 生态冲击系数”四段式**，这比模拟电网简单一个数量级又能产生“工业革命烧煤 → CO₂↑ → 变暖 → 减产 → 文明衰落”的叙事。

### 3.3 文明起源：概率连乘与抑制

`animal.rs::process_each_animal` 中每次进化经验满 `needed_evo_exp_to_evolve(100)` 时，先按 `base_evolution_prob(0.01) × animal_evolution滑条/100` 尝试进化；失败后按 `calc_civ_prob` 尝试文明化（`src/planet/animal.rs:115-161`）：

```
P_civ = base_civ_prob(0.0006)
      × (state.civ_prob / 100)
      × animal.civ_prob(每物种 0.02..0.90)
      × biome_factor(海洋动物 0.15，否则 1.0)
      × civ_prob_factor_by_size[size](小 0.1 / 中 1.0 / 大 0.5)
      × Π_{已存在文明} civ_prob_factor_by_existing_civs[该文明当前最高时代]
```

`civ_prob_factor_by_existing_civs = (0.25, 0.125, 0.0625, 0.0, 0.0, 0.0)`（`assets/planet.params.ron:219`）：每多一个文明就乘 1/4，且一旦有文明进入 Industrial 时代，后续文明概率直接归零——**星球上最多 3–4 个文明**（Stone/Bronze/Iron 各乘一次后已很小）。另有两道闸门：`tutorial::CIVILIZEABLE` 原子布尔在教程前期强制 false（`src/planet/animal.rs:238-240`、`src/tutorial.rs:63-90`），以及 `sim.domain[p].is_none()` 要求该格不在任何已有定居点 8 邻势力域内（`src/planet/animal.rs:157`）。文明化成功后 `civilize_animal` 用 `SpiralIter::new(pos).take(0xFF)` 找范围内第一个空结构格放石器定居点（`src/planet/civ.rs:407-444`），手动文明化（玩家工具/调试）还要扣 `civilize_cost=300` 基因点（`src/planet/action.rs:123-126`、`src/planet/action.rs:53-75`）。

### 3.4 定居点状态机（Growing / Stable / Declining / Deserted）

`SettlementState`（`src/planet/defs.rs:356-370`）四态。更新函数 `update_state` 每 8 周期（`SETTLEMENT_STATE_UPDATE_INTERVAL_CYCLES=8`，`src/planet/civ.rs:12,44-47`）调用一次：

1. **强制废弃**：状态非 Deserted 且（`biomass_consumption > tile.biomass × density_to_mass × 20` 或 `sim.energy_eff[p] < energy_efficiency_required[age]`）→ `Deserted` 并返回（`src/planet/civ.rs:159-168`、`settlement_deserted_by_biomass_factor=20`）。
2. **冷静期**：`since_state_changed < settlement_state_changeable_cycles(50)` 或（非 Growing 且未出现生物量下降）时返回（`:169-174`）。
3. **加权随机转移**：用 `settlement_state_change_weight_table` 4×4 权重矩阵对当前状态抽样新状态（`:176-202`）。注意这里存在**实锤缺陷**：`CHANGE_WEIGHT` 与 `CHANGE_WEIGHT_DECREASE` 是同一个 `static OnceLock`，第二次 `get_or_init` 直接返回第一次初始化的表，因此 `settlement_state_change_weight_table_decrease` 永远不会被加载；且 `let table = if biomass_decrease { change_weight } else { change_weight_decrease }` 选表方向与命名相反（`src/planet/civ.rs:176-197`）。结果：实际永远使用 `settlement_state_change_weight_table`（`assets/planet.params.ron:228-233`，对角 1000 自保持，Growing→Stable 3、Stable→Growing 5、Stable→Declining 5、Declining→Stable 100、Declining→Deserted 5）。
4. **坏事件后的转移** `change_state_after_bad_event`：独立 `OnceLock`（`src/planet/civ.rs:465-483`），用 `settlement_state_change_weight_after_bad_event`（`:240-245`），Growing 被打后有 500/300/200 概率转 Stable/Declining/Deserted。

各状态下的人口承载力（`src/planet/civ.rs:55-74`）：
- `cap_base = settlement_max_pop[age] × planet_area_factor × calc_cap_by_atmo_temp(planet, p, animal_attr, params, civ_temp_bonus[age])`；其中 `calc_cap_by_atmo_temp` = 梯形温度适宜度 × 梯形 O₂ 适宜度（`src/planet/animal.rs:189-210`），`civ_temp_bonus` 让高时代文明更能耐寒/耐热（0→7.5 °C 扩展），`planet_area_factor=(R/R0)²` 让大星球承载力更高。
- Growing：`cap = cap_base`；Stable：`cap = pop.min(cap_base) × U(0.95, 1.05)`（`settlement_stable_pop_fluctuation=0.05`）；Declining/Deserted：`cap = pop × pop_factor_by_settlement_state[state]`（`(1.0, 1.0, 0.94, 0.20)`）。
- 人口 Logistic：`dn = base_pop_growth_speed(0.001) × pop × (1 − pop/cap)`；正增长且被格事件阻挡（`settlement_blocked_by_tile_event`：Fire/BlackDust/War/NuclearExplosion/VolcanicEruption/SolarRay/未治愈 Plague）时置 0；否则受文明 `civ_control.pop_growth` 滑条调制（`apply_control_value(dn, 1.0, control)`，`src/planet/civ.rs:73-90`）。
- 灭绝：`pop < settlement_init_pop[age] × settlement_extinction_threshold(0.5)` 时移除定居点（`:92-101`）。

### 3.5 科技、扩散与时代跃迁

- **科技经验**（`tech_exp`，`src/planet/civ.rs:267-312`）：每 `advance_tech_interval_cycles(5)` 周期结算一次。仅当定居点处于 Growing/Stable 且 `pop > settlement_init_pop[age]`（`normalized_pop>1`）时正增长：`diff = base_tech_exp(0.05) × sqrt(normalized_pop) × min(civ.total_pop / tech_exp_total_pop_factor[age], 2.0)`，再乘 `tech_development` 滑条；否则 `diff = −tech_exp_declining_speed(0.4)`。
- **升代**：`age < 5 && tech_exp > tech_exp_evolution[age]` → `age += 1`、`tech_exp = 0`、状态强制 `Growing`；若该文明 `most_advanced_age < new_age` 则更新并写报告 `EventCivAdvance`（`:287-306`）。
- **降代**：`age > 0 && tech_exp < −100.0` → `age −= 1`、`tech_exp = 0`、状态 `Stable`（`:307-311`）——文明可倒退，但需要科技经验跌到 −100（约 250 次衰退结算）。
- **扩散**（`spread_settlement`，每 `settlement_spread_interval_cycles(7)` 周期，`:205-265`）：`normalized_pop = min(pop / settlement_spread_pop[age], 2.0)`，`prob = clamp(base_settlement_spreading_prob(0.05) × normalized_pop, 0, 1)` 再乘人口增长滑条；在 `CHEBYSHEV_DISTANCE_2_COORDS`（24 格）内筛选：生境匹配、无阻挡事件、`structure.is_none()`、且拥挤度 `cr < base_settlement_spreading_threshold(0.67) × (fertility/100) × cap_animal`；对已有同文明低级定居点按 `technology_propagation_prob(0.2)` 直接拉齐时代（`s.age = settlement.age`）；在候选里随机选一格放置新定居点（人口 = `settlement_init_pop[age]`，其余字段 `..*settlement` 复制，包括 `str` 和 `biomass_consumption`）。
- **拥挤度** `settlement_cr[p]`：`calc_congestion_rate` 用 5×5 核（`CALC_CONGESTION_TARGET_TILES`：内圈 8 邻权重 2、外圈 16 邻权重 1，中心 0，总权重 24）对“是否定居点”做加权平均（`src/planet/misc.rs:80-103`、`src/planet/civ_energy.rs:12-24`）。同一函数也用于动物拥挤度（§4.5）。
- **文明整体**：每周期 `sim_civs` 末尾把 `sim.civ_sum` 聚合回 `planet.civs[id]`（`total_settlement[age]`、`total_pop`、`total_energy_consumption[src]`）；若某文明定居点与移动单位全为 0，则 `civs.remove` 并写 `EventCivExtinct`（`src/planet/civ.rs:116-139`）。`Civilization::current_age()` 取“有定居点的最高时代”（`src/planet/civ.rs:504-515`），而 `most_advanced_age` 只增不减，用于核战概率、颓废门槛与成就判定。

### 3.6 文明与网格环境的耦合点清单

| 耦合方向 | 机制 | 锚点 |
|---|---|---|
| 环境 → 文明 | 温度+O₂ 适宜度决定 `cap_animal` 与人口上限；生物量/肥力决定 `biomass_eff_factor`；降水决定水电；太阳常数决定风光；地热/海深决定地热；生境不匹配则定居点直接删除 | `src/planet/civ.rs:26-30,55-60`、`src/planet/civ_energy.rs:27-49,226-236` |
| 环境 → 文明（事件） | 格事件阻挡人口增长与扩散；瘟疫/颓废/战争/核爆改人口与状态 | `src/planet/civ.rs:76,231,446-457`、`src/planet/tile_event.rs:139-178` |
| 文明 → 环境 | `biomass_consumption` 扣生物量（经 `calc_biomass_consumption_dist_by_settlements` 转嫁到邻格最高生物量格）；化石燃烧释放 CO₂；定居点压低肥力（`fertility_settlement_impact`）与生物量上限（`max_biomass_pop_table`）；建筑 CarbonCapturer 埋碳 | `src/planet/biome.rs:36-40,158,334-362`、`src/planet/civ_energy.rs:286-303`、`src/planet/buildings.rs:101-132` |
| 文明 → 环境（事件） | Fire/SolarRay/核爆/火山清除定居点与动物、改生物量/高度/群系 | `src/planet/tile_event.rs:56-178`、`src/planet/geological_event.rs:41-92` |
| 玩家 → 文明 | 控制滑条（人口增长/科技/侵略性/6 能源权重，范围 0..200 或 0..100）直接写 `civ.civ_control`；赠礼塔加能量；轨道镜改太阳常数倍率 | `src/ui/control.rs:173-297`、`src/planet/defs.rs:306-323`、`src/planet/buildings.rs:52-55` |
| 文明 → 玩家资源 | 无直接回馈；基因点只来自生物量（`sqrt(sum_biomass/3e6)`），材料只来自小行星采矿站 | `src/planet/mod.rs:165-166`、`src/planet/buildings.rs:49-51` |

### 3.7 文明子系统中的数值/逻辑陷阱

- **科技经验依赖 `civ.total_pop`，但该值在 `sim_civs` 末尾才更新**（`src/planet/civ.rs:277-279` 读、`:134-138` 写），所以同周期内新建立/刚灭绝的定居点科技经验用的是上周期文明总人口；并且 `tech_exp` 里 `planet.civs.get_mut(&settlement.id).unwrap()`（`:270`）在“本周期刚被 `civilize_animal` 插入、尚无 `civ_sum` 记录”的边界下是安全的（`civs.insert` 发生在 `civilize_animal`），但若定居点由调试工具 `place_settlement` 放置且 `civs` 已有默认项，`total_pop=0` 会让 `total_pop_factor=0` 使科技停滞到下一周期。
- **新定居点复制 `..*settlement`**（`src/planet/civ.rs:260-263`）会继承父定居点的 `str`（军力）与 `biomass_consumption`，相当于新城市立刻拥有母城军力，对战争平衡有影响[推断]。
- **`update_state` 的 `OnceLock` 缺陷**导致“生物量下降时更容易衰退”的设计意图失效（见上）；修复方式是把两张表分别放两个 `OnceLock` 或干脆在 `Sim::new` 预构建 `Vec<WeightedIndex>` 存入 `Sim`（`Sim` 已经持有 `animal_evolution_table` 的先例）。
- **核能供给 `demand × a`**（`src/planet/civ_energy.rs:168`）与“化石/赠礼按人口份额”不同，不受 `energy_source_limit_by_age` 以外约束，Atomic 时代只要 `tech_exp` 高就能以 0.8+ 比例白得能源，是后期文明几乎不会衰退的原因之一。

---

## 4. 事件/灾害系统

### 4.1 两级事件模型与槽位容器

**格子级 `TileEvent`**（`src/planet/defs.rs:168-221`）12 个变体，全部 `Copy`（所以 `TileEvents` 能直接 `get().copied()`）：

| 变体 | 字段 | 语义 | 默认持续 | 来源 |
|---|---|---|---|---|
| `Fire` | — | 每周期烧 `fire_burn_ratio(0.2)` 生物量并放碳/气溶胶，生物量低于抽样灭绝阈值时熄灭 | 直到生物量 ≤ `ConstantDist(0.25, 0.1)` 抽样值 | 玩家/调试 |
| `BlackDust` | `remaining_cycles: u32` | 反照率强制 0.05；每周期减 `rainfall/200 + 1` | 1000 | 玩家 |
| `AerosolInjection` | `remaining_cycles` | 每周期 `atmo.aerosol += 0.002` | 40 | 玩家 |
| `Plague` | `i, cured, target_pop` | 瘟疫在定居点上的感染标记 | 由 `sim_plague` 决定 | 玩家/随机（随机入口为空函数） |
| `Vehicle` | `kind, id, age, direction, moved_counter` | 船/飞机移动殖民单位 | 移动至定居或 `moved_counter > w` | 文明自动生成 |
| `Decadence` | `cured` | 颓废标记 | 事件结束/文明降代治愈 | 随机事件 |
| `War` | `i, offence_str, offence` | 战斗进行中标记（被攻打格） | 战斗结束 | 内战/跨物种战 |
| `NuclearExplosion` | `remaining_cycles` | 每周期烧 4% 生物量、放气溶胶、清定居点/动物 | 10 | 核战/调试 |
| `Troop` | `id, age, dest, str` | 行军部队 | 抵达目标/战力耗尽 | 定居点自动生成 |
| `Exodus` | `remaining_cycles` | 定居点倒计时离开 | 300 | 出埃及事件 |
| `VolcanicEruption` | `remaining_cycles, power` | 持续喷发，中心+8 邻抬升地形、烧生物量、放 CO₂/气溶胶 | 10..40 | 地质随机/玩家 |
| `SolarRay` | `remaining_cycles` | 每周期烧光生物量、挖低地形、放气体/气溶胶、烧埋藏碳、蒸海洋 | 8 | 玩家 |

**容器 `TileEvents(SmallVec<[TileEvent; 4]>)`**（`src/planet/tile_event.rs:4-39`）：`insert` 按 `kind()` 去重（已存在同 kind 则覆盖），提供 `remove/contains/get/get_mut/retain/list`。内联 4 个槽位意味着绝大多数格零堆分配；`TileEventKind` 由 `EnumDiscriminants` 自动生成（`src/planet/defs.rs:168-173`），与 `TileEvent` 同步维护。序列化用 `smallvec` 的 serde feature（`Cargo.toml:50`）。

**格子事件生命周期**（`tile_event::advance`，`src/planet/tile_event.rs:41-183`）：
1. 先调 `geological_event::advance_geological_event`（自然火山）；
2. `sim.war_counter.clear()`；
3. 遍历每格：空则跳过；若格上不是定居点则移除所有“定居点事件”（`is_settlement_event`：War/Decadence/Plague/Exodus，`src/planet/tile_event.rs:339-346`）；
4. 依次处理 Fire → BlackDust → AerosolInjection → SolarRay → War → NuclearExplosion（按固定顺序，互不短路）；
5. 最后 `advance_vehicle` 与 `war::advance_troops`（全局移动阶段）。

**全球级 `PlanetEvent`**（`src/planet/defs.rs:519-570`）：`Plague(PlagueEvent{i,start_pos})`、`Decadence(DecadenceEvent{id,start_pos,remaining_cycles,age})`、`War(WarEvent{i,kind,start_pos,ceased})`、`Exodus(ExodusEvent{id})`。`WarKind` 四种：`CivilWar / InterCity / InterSpecies(AnimalId, AnimalId) / NuclearWar`（`InterCity` 在代码中未见构造[推断：仅定义未使用]）。`Events` 是 `Vec<EventInProgress{event, progress, duration: Option<u64>}>`（`src/planet/event.rs:5-70`）。

`event::advance`（`src/planet/event.rs:72-145`）：收集进行中事件的 kind 去重排序后**每类只分派一次**（`Plague→sim_plague`、`Decadence→sim_decadence`、`War→sim_war`、`Exodus→sim_exodus`）；所有事件 `progress += 1`；随后 `retain` 过滤：达到 `duration` 的记入 `completed_events`（该 Vec 之后未再使用，死代码）；`plague_ended` 清所有 Plague；内战且 `war_counter[i]` 为 0/None 时清；`exodus_ended` 清 Exodus 并在清之前写 `EventExodusCompleted` 报告、`civs.remove(id)`；最后每周期调用 `cause_exodus` 检查是否触发新出埃及（`src/planet/exodus.rs:52-130`）。

### 4.2 格事件触发入口：玩家与自然两条线

**玩家触发** `Planet::cause_tile_event(p, kind, sim, params)`（`src/planet/action.rs:87-103`）→ 校验 `res.enough_to_consume(tile_event_costs[kind])` → 扣资源 → `tile_event::cause_tile_event`（`src/planet/tile_event.rs:185-225`）→ 按 kind 构造事件：Fire（若格上有 pop>1000 的定居点解锁成就 `HeavenlyFire`）、BlackDust、AerosolInjection、Plague（仅当格上有定居点才调用 `plague::cause_plague` 并返回 false）、VolcanicEruption（`volcanic_eruption_tile_event(.., artificial=true)`，功率范围 `(20,40)` 远高于自然 `(0.2,1.0)`）、SolarRay；其余 kind 走 `unreachable!()`（不会由玩家工具传入）。最后 `insert` 进 `tile_events` 并返回 true。成本表（`assets/planet.params.ron:315-322`）：fire `Material(100)`、black_dust `Material(50)`、aerosol_injection `Material(1)`、plague `GenePoint(1)`、volcanic_eruption `Material(2000)`、solar_ray `Material(5000)`。**注意 `tile_event_costs` 的键不含 Vehicle/Troop/War 等，`toolbar::action_menu` 遍历 `tile_event_costs.keys()` 生成按钮（`src/ui/toolbar.rs:301-321`），因此菜单天然只显示可购买的 6 种**。

**自然触发**：`geological_event::advance_geological_event` 每周期以 `prob = clamp((log10(planet_geo_power) + 1) × volcanic_eruption_prob(0.004), 0, 1)` 概率在随机格触发一次火山（`src/planet/geological_event.rs:3-17`）；默认地热 3e13 与默认值相同 → `log10(1)+1 = 1` → 0.4%/周期。火山持续时间 `random_range(10..40)`，功率 `random_range(0.2..1.0) × planet_relative_geo_power`（`:94-115`）。

### 4.3 灾害传播机制逐个拆解

**(1) 火灾 Fire**（`src/planet/tile_event.rs:56-75`）：每周期 `burned = biomass × 0.2`，`tile.biomass −= burned`，`atmo.release_carbon(burned × density_to_mass)`，`atmo.aerosol += 0.002`；`extinction_biomass = sample(ConstantDist(0.25, 0.1))`——注意 `ConstantDist` 的 `sample` 写成 `random_range((mean − d)..=(mean − d))`（`src/planet/misc.rs:118-121`），实际恒返回 `0.15`；生物量 ≤0.15 时移除 Fire；若格上有定居点则清除定居点，动物槽全部清空。**火不会主动向邻格蔓延**——只有玩家在每格分别点火或 `solar_ray` 的持续效果；`biome.rs` 中带 Fire 的格群系转移概率为 1.0（`src/planet/biome.rs:249-255`），下一周期即转为满足条件的低优先级群系（通常是 Rock/Desert）。

**(2) 黑尘 BlackDust**（`:77-88`）：每周期 `decrease = (rainfall / 200) as u32 + 1`，`remaining_cycles` 递减到 0 移除。反照率影响在 `heat_transfer.rs:40-41` 生效。它用降水加速消散（多雨地区黑尘寿命更短）。

**(3) 气溶胶注入 AerosolInjection**（`:90-98`）：每周期 `aerosol += 0.002`，40 周期后移除。由于 `aerosol` 每周期仅向 1.0 回归 0.08%（保留率 0.9992），40 周期约净累积 +0.07 的气溶胶[推断：`0.002×40` 减去缓慢衰减]，经 `aerosol_cloud_table` 小幅抬升云量（约 50%→52%）→ 反照率与温室同步微增。

**(4) 太阳射线 SolarRay**（`:100-137`）：每周期：成就 `PlanetSculpting`；清除定居点与动物；烧光生物量并放碳；`aerosol += 0.008`；若陆地：`height = max(0, height − sample(ConstantDist(30, 5)))`（同样因 `ConstantDist` 缺陷恒为 25 m），按 `solar_ray_gases`（`{oxygen: 8000, nitrogen: 100, carbon_dioxide: 200, argon: 100}`）乘 `U(0.5,1.5)` 加入大气，烧掉 `8%` 埋藏碳释放到大气，群系置 `Rock`；若海洋：`water_volume −= 4e12 m³`，群系置 `Ocean`。8 周期后可挖掉 200 m 地形、蒸发 3.2e13 m³ 海水[推断：25×8 与 4e12×8]。

**(5) 核爆 NuclearExplosion**（`:159-178`）：每周期 `burned = biomass × 0.04`，`tile.biomass −= burned`，`atmo.aerosol += 0.0004`；清定居点与动物；10 周期后移除。**缺陷**：`let burned_biomass = sim.biomass_density_to_mass();`（`:166`）漏乘 `burned_biomass`，导致每周期释放到大气的碳恒为 `tile_area × 1e-9 ≈ 60.9 Mt`（默认星球），相当于“每周期烧掉 1 kg/m² 生物量”的碳量，与格上实际烧掉的 `0.04×biomass` 无关——贫瘠格多算、茂盛格（biomass>25）少算[推断：按 `tile_area≈6.09e10 m²` 核算]。

**(6) 战争 War**（`:139-157` 格上战斗；`src/planet/war.rs` 全球调度）：
- 开战（`cause_war_random`，`war.rs:8-118`，每 10 周期 `cycles%10==4` 调用）：对每个定居点以 `base_civil_war_prob(1e-4) × aggressiveness因子` 触发内战（`start_civil_war`，`:302-348`：对自身及 Iron 起 8 邻、Industrial 起 50% 概率 24 邻内的**同文明**定居点插入 `TileEvent::War{offence_str = 该定居点.str × 0.6}`）；对每对文明以 `inter_species_war_prob[age] × sqrt(a0²+a1²)` 触发跨物种战争（`inter_species_war_prob = (0,0,2e-3,4e-3,4e-3,3e-3)`，`assets/planet.params.ron:353`），已在进行则跳过；若当前无核战，每个文明以 `nuclear_war_prob[most_advanced_age] × aggressiveness因子` 触发核战（概率 `(0,0,0,0,2e-3,8e-5)`，`:360`），持续 `nuclear_war_interval_cycles=10000`（`sim_war` 在 `progress > nuclear_war_duration_cycles(16)` 后置 `ceased=true`，之后才可再次触发）。
- 兵力（`sim_settlement_str` 每 3 周期：`str += max × 0.3` 或超过时乘 `garrison_troop_str_remaing_rate=1`；`base_settlement_strength = pop × energy_eff × 0.01`，`war.rs:192-208,490-492`；`spawn_troops` 每 3 周期相位 1：`str ≥ 0.5×base` 且随机 `spawn_troop_prob(0.005)` 时派出一半兵力为 `Troop`，目标为 8/24 邻内交战敌定居点或 `war_target_settlements[enemy]` 中评分最高的城——评分 = 邻域埋藏碳/阈值加权 + 赠礼塔 1000 + 人口/5200，`war.rs:210-300`）。
- 行军（`advance_troops`，`:350-463`）：每周期沿 8 方向向目标走一格（环形 X 轴，取 `dest`、`dest±w` 中切比雪夫距离最小者），抵达无主格则驻留/合并；抵达敌城且处于战争状态则插 `TileEvent::War` 或合并/取大；两军相遇且双方文明交战则 `exec_combat_until_finish` 用 `sqrt(str_def² − str_off²)` 解析结算（`:504-512`）。
- 战斗（`tile_event.rs:139-157` + `exec_combat`，`war.rs:495-501`）：每周期 `d_def = offence_str × base_combat_speed(0.02)`，`d_off = defence_str × 0.02`，双方扣减，`settlement.pop −= d_def × coef_pop_decrease_by_combat_damage(0.3)`（下限 0）；任一方归零则 `finished` → `change_state_after_bad_event` 并移除 War。`sim.war_counter[id] += 1` 用于内战结束判定（`:131`）。
- 跨物种战结束：`sim_war` 在 `progress > duration.0(250)` 后每周期以 `1/(400−250)` 概率，超过 `duration.1(400)` 后概率 1 置 `ceased=true` 并写报告（`war.rs:151-189`）。
- 核战：`sim_war` 期间每周期对每个 `age ≥ Industrial` 的定居点以 `nuclear_war_bomb_prob(0.01)` 概率插入 `NuclearExplosion`（`war.rs:136-148`）。

**(7) 瘟疫 Plague**（`src/planet/plague.rs`）：`cause_plague` 若已有进行中瘟疫则复用其 `i`，否则新建 `PlanetEvent::Plague{ i: 0, start_pos }`（参数表 `plague_list` 目前只有 1 项，`assets/planet.params.ron:331-338`）；只对目标格是定居点时插入 `TileEvent::Plague{ i, cured:false, target_pop: pop×(1−lethality(0.5)) }`。`sim_plague` 每周期：遍历全图，非定居点格移除 Plague；已感染未治愈的定居点 `pop −= (pop − target_pop/2) × plague_base_lethality_speed(0.01)`，当 `pop < target_pop` 时标 `cured=true` 并 `change_state_after_bad_event`；若 `elapsed ≤ infection_limit_cycles(1200)`，以 `plague_spread_base_prob(0.2) × infectivity(0.4)` 概率向 8 邻中随机一个定居点传播（`target_pop = 邻城 pop × (1−lethality)`）；全图感染数归零时清空并返回 true；否则以 `0.2 × distant_infectivity(0.2)` 概率向全图人口最大的未感染 Industrial+ 定居点“跳跃传播”（`plague.rs:39-155`）。**随机触发入口 `cause_plague_random` 是空函数**（`plague.rs:36`）——瘟疫只能由玩家工具或调试触发，主报告已指出。

**(8) 颓废 Decadence**（`src/planet/decadence.rs`）：`cause_decadence_random` 每 10 周期（`cycles%10==3`）对每个 Iron+ 文明中处于最高时代、Growing/Stable、`since_state_changed > 50` 且人口 > `settlement_max_pop[age] × 0.1` 的定居点以 `decadence_prob(1e-6)` 触发；`cause_decadence` 插入 `TileEvent::Decadence{cured:false}` 并启动 `PlanetEvent::Decadence{id, start_pos, remaining_cycles: U(2000,4000), age}`，持续 `remaining + U(3000,4000)`；`sim_decadence` 每周期递减 `remaining_cycles`，对每个未治愈的 Decadence 定居点：若其时代低于事件 `age`（即成功降代）→ `cured=true` 并坏事件转移；否则若处于 Growing/Stable 强制置 `Declining`；并以 `decadence_infectivity(0.2)` 概率向同文明同时代且无其他定居点事件的 8 邻城传播（`decadence.rs:9-160`）。它通过“强制 Declining → 科技经验每 5 周期 −0.4 → 降到 −100 降代 → 治愈”形成一条完整的衰落链。

**(9) 出埃及 Exodus**（`src/planet/exodus.rs`）：`cause_exodus` 每 4 周期检查：须有文明已达 EarlySpace；计算各文明 EarlySpace 定居点的平均 `tech_exp`；若当前有任何事件进行中（Decadence/Exodus/War/Plague）则返回；对每文明要求 `tech_avg ≥ exodus_tech_level_threshold(2750)` 且 `total_pop ≥ 2,000,000`，触发概率 `base_exodus_prob(0.4) × (tech滑条/100)² × (核权重<0.5 ? 0 : 核权重²) × (tech_avg/2750) × (pop/2e6)`（上限 1）；触发后 `start_event(Exodus{id}, None)` 并写报告/成就。`sim_exodus` 每周期对该文明每城以 `settlement_exodus_prob(0.02)` 概率插入 `Exodus{remaining_cycles:300}`；倒计时归零时移除定居点与事件；全部定居点消失后 `delete_civ` 清除其所有载具/军队（`exodus.rs:7-50,132-154`）。`sim_civs` 对处于出埃及的文明跳过人口/科技/扩散，只累计统计（`src/planet/civ.rs:35-41`），并在随机事件触发时跳过（`:142`）。

**(10) 载具 Vehicle**（`src/planet/civ.rs:326-405`、`src/planet/tile_event.rs:227-337`）：每 10 周期（`cycles%10==1`）`spawn_vehicles` 遍历每个定居点的 8 邻：若邻格是海而本格是陆，Iron+ 生成 `Ship`（Atomic+ 40% 为 `AirPlane`）；Atomic+ 且邻格无结构 20% 生成 `AirPlane`；方向 `(±1, dy)`，`moved_counter=0`。`advance_vehicle` 每周期：取出现有 Vehicle、`moved_counter+1`，超过地图宽 `w` 则消失；以 `vehicle_ns_move_prob(0.25)` 决定是否沿 y 移动；目标格有结构则消失；目标格生境不匹配则继续移动（Ship 遇非海格消失）；匹配则按 `1 − pop_growth_control` 概率放弃殖民，否则以 `settlement_cr < 0.67 × (fertility/100) × cap_animal × vehicle_settlement_penalty(0.8)` 判定建立新定居点（人口 = `settlement_init_pop[age]`），AirPlane 不满足则继续飞。这本质上是**文明自动跨海/远距离殖民的“随机游走粒子”**，不是寻路。

**(11) 火山 VolcanicEruption**（`src/planet/geological_event.rs:41-92`）：每周期对中心及 8 邻：清除定居点与动物；陆地非沙漠群系置 `Rock`；烧 `burn_ratio × power`（clamp 0..1）的生物量，其中 `volcanic_eruption_carbon_release_ratio(0.9)` 释放到大气、其余 0.1 埋回 `buried_carbon`；抬升 `U(0.1,0.2)×power`（中心翻倍；若海拔已 >10000 m 则只抬 1%）；循环结束后对整个事件加一次 `aerosol += 0.0005×power`，再加一次 `CO₂ += 0.5 × power²` Mt（`:85-91`）。人工触发时 `power` 范围 `(20,40)`，是自然值的 100 倍量级，且 `CO₂` 按 `power²` 放大到数千 Mt，足以在数十年周期内显著抬升温室。

### 4.4 事件系统设计评价与迁移要点

- **轻量实体**：格事件靠 `SmallVec` 内联 + `kind()` 去重 + 枚举 `Copy`，没有分配、没有 ID 表、没有销毁队列；`TileEvents::insert` 是 O(k) 线性查重（k≤4 内联+溢出），远低于 ECS 实体开销。迁移到 WorldBox-like 时，**“每格一个按 kind 去重的 SmallVec + 一个全局进行中事件 Vec”**足以承载 80% 的灾害/事件玩法。
- **状态放格子、流程放全局**：瘟疫的“已治愈/目标人口”在格上，瘟疫的“开始位置/编号/已历时”在全球事件里；战争编号 `i` 在 `WarEvent` 与 `TileEvent::War` 间共享，用 `empty_war_id` 线性找最小空闲 id（`war.rs:534-546`）。这种弱关联省掉了外键表，但要求每个格事件的清理路径（定居点被毁、文明灭亡）都记得删，否则出现“孤儿 War 事件”（`tile_event.rs:52-54` 与 `:154-156` 已做兜底）。
- **事件推进顺序**：`tile_event::advance` 在热/水/生物量之前执行，所以火灾/核爆/火山造成的生物量下降与气体释放**当周期即进入气候与生态计算**；而文明（第 11 步）和全球事件（第 12 步）在之后，瘟疫/颓废的入口在 `sim_civs` 内部的 `cause_random_events`，其效果在下一周期 `event::advance` 才被推进——存在 1 周期启动延迟[推断]。
- **可迁移的“事件 = 数据 + 周期函数”结构**：每种事件一个 `match` 分支处理，参数全在 `EventParams`（`src/planet/defs.rs:884-1000`）。风险是 12 个分支挤在一个 140 行函数里、共享 `&mut Planet`，新增事件要改 3 处（枚举、`advance` 分支、`tile_event_order_key` 绘制优先级、`tile_event_texture` 动画映射），迁移时应改为“事件处理器表”或 ECS 系统。

### 4.5 动物“存量”模型（与事件的耦合）

动物不是实体而是每格每体型一个 `Option<Animal>`，`Animal.n ∈ [0,1]` 是“该格该物种的相对丰度/存量”，`evo_exp` 是进化经验（`src/planet/defs.rs:287-293`）。每 `animal_sim_interval=5` 周期遍历全图×3 体型（`src/planet/animal.rs:19-42,44-187`）：

1. **Logistic 增长**：`cap = calc_cap(planet, p, attr, params)`（生境不匹配 → 0；陆地用 `min(biomass/12.5, 1)`、海洋用 `min(fertility,30)/30`，乘温度/O₂ 梯形适宜度，乘定居点 `settlement_effect`；`animal.rs:212-235`）；`ratio = n/cap`；`dn = animal_growth_speed(0.01) × ratio × (1 − ratio)`，clamp ±`animal_growth_speed_max(0.2)`；`n < animal_extinction_threshold(0.04)` 则清空。
2. **拥挤度**：`calc_congestion_rate` 5×5 核，同种动物计 1.0，异种但生境竞争（`compete_at_biome`）计 `0.2`，否则 0（`animal.rs:77-95`）。
3. **分裂**：`prob = clamp(0.7 × (0.6 × n − cr), 0, 1)`；触发时在 8 邻中筛选可迁入（空或可被覆盖，`can_fisson_to` 要求 `evolve_from` 关系 + `animal_fission_overwrite_prob(0.9)`）且 `cap > extinction_threshold` 的格，随机选一格，`n /= 2` 并复制到目标格（`animal.rs:96-113`）。
4. **进化**：`evo_exp += n`；满 `100` 时清 0，按 `base_evolution_prob(0.01) × animal_evolution滑条/100` 尝试进化：从 `AnimalEvolutionTable` 加权抽目标物种，在自身及 1/2 圈切比雪夫邻域找第一个 `cap > 0` 的格放置 `Animal{id: evolve_to, n: 1.0, evo_exp: 0}`（可能覆盖原有同体型槽位）；首次出现写 `EventAnimalBorn` 报告（`animal.rs:115-154`）。20 个物种的 `evolve_from` 构成一条“星鱼→三叶虫/水母→章鱼/蟹→…→蜥蜴→鼠/鳄/恐龙→狐/狸/渡鸦→象”的 DAG（`assets/animals/*.animal.ron`，例如 `starfish` 可被 `jellyfish` 或 `octopus` 演化而来，`shark` 来自 `dunkleosteus`）。
5. **文明化**：进化判定失败时按 §3.3 的 `calc_civ_prob` 尝试。
6. **拥挤死亡**：`prob = clamp(0.02 × (cr − 0.65), 0, 1)`，触发清空该槽位。
7. **随机游走**：`animal_move_weight(0.2)` 概率随机选 8 方向一格，若目标槽位为空且 `cap_dest/(cap+0.001)` 概率通过则整槽迁移（`animal.rs:172-186`）。

**与事件/气候的耦合**：火灾、核爆、太阳射线、火山都会把 `tile.animal = [None; 3]`（`tile_event.rs:74,111,173`、`geological_event.rs:59`）；`draw.rs` 只在格上无结构且无 Vehicle/Troop 事件时显示最大体型动物（`draw.rs:344-365`）；`sim_animal` 只用 `sim.rng` 串行抽样，因此动物阶段**不是并行的**（每周期 8192×3 次 `process_each_animal` 全串行，是文明阶段之外另一个热点）。动物总丰度写 `stat.animals` 用于 `ui/stat` 与成就。

### 4.6 观察层：Stat / Reports / Monitoring / Achievement

- **`Stat`**（`src/planet/stat.rs:7-87`）：每周期更新 `average_air_temp/average_sea_temp/average_rainfall/sum_biomass/sum_buried_carbon`；每 `history.interval_cycles(100)` 周期 `record_stats` 把快照 `Record{average_*, biomass, buried_carbon, p_o2, p_n2, p_co2, pop: FnvHashMap<AnimalId,f32>}` `push_front` 进 `VecDeque`，长度超 `history.max_record(101)` 则 `pop_back`——即保留最近 10100 周期。`stat.record(cycles, params)` 用 `history[cycles/100]` 回查历史（`DestroyPlanet` 成就用 `record(3000)` 查第 30 条，见 `src/planet/achivement.rs:165-175`）。
- **`Reports`**（`src/planet/report.rs:10-69`）：`reports: BTreeMap<Reverse<u64>, Report>` + 自增计数 `count`（倒序键让最新报告在前），外加 `persistent_warns: Vec<Report>`（同内容超过 1000 周期才刷新时间）；`iter()` 把两者按 `cycles` 合并成时间倒序。`remove_outdated(cycles, span)` 由 `monitor` 每 100 周期调用，清除超过 `report_lifespan(10000)` 周期的非警告报告。`ReportContent` 15 个变体（`report.rs:95-149`），文案模板在 `assets/text/en/report.toml`。
- **`monitor`**（`src/planet/monitoring.rs:4-45`）：每 100 周期（相位 1）检查 4 个阈值（`assets/planet.params.ron:470-476`）：均温 >313.15 K(40 °C) / <273.15 K(0 °C)、pO₂ < 0.15 atm、pCO₂ < 150 ppm；命中则置持久警告，否则移除。
- **成就**（`src/planet/achivement.rs:47-202`）：24 个枚举值（`Grasslands=1…ThreeWayDeadlock`），`AchivementPlugin` 在 `FixedUpdate` 每 `cycles%10==0` 调 `check_achivements`（`src/achivement_save.rs:72-141`），新成就经 `sim.new_achievements` 通知 UI 5 秒、写 `saves/achivements`（base64 + msgpack 的 `Vec<u16>`），并可选通过 `--launcher_port` 的本地 TCP 客户端上报 `UnlockAchivement`（`src/platform/client.rs:21-31`）。其中多项直接读取模拟内部状态：`Deforestation` 用 `sim.biomass_consumption` 陆地总和 > 10000（`achivement.rs:177-190`）、`DarkClouds` 用 `cloud_albedo >= 0.79`（`:176`）、`MagicalEnergy` 用 Iron 文明赠礼能耗 >1 GJ（`:152-155`）、`DestroyPlanet` 用历史记录（`:165-175`）。
