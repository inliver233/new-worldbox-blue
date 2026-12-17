# DEEP DIVE：Gaia Maker 模拟内核、气候—碳循环与文明引擎（二次深挖·上）

> 范围：`repos/02-gaia-maker`（commit `246ba31`，v1.0.1，Rust edition 2024 + Bevy 0.15）。
> 定位：对 `REPORT.md` / `ESSENCE.md` / `APPENDIX.md` 的**子系统级追加深挖**，聚焦“模拟内核 → 气候—碳闭环 → 文明引擎 → 事件系统 → 数据/存档 → 渲染/交互 → 迁移与避坑”，只补充和深化主报告，不重复其导航内容。全部锚点相对 `repos/02-gaia-maker`，行号经实读核对。全文分三册：
> - 本册（`DEEP_DIVE_climate_civ_engine.md`）：§0 方法与新发现总览、§1 模拟内核、§2 气候—碳循环闭环；
> - `DEEP_DIVE_climate_civ_engine_part2.md`：§3 文明引擎、§4 事件/灾害系统；
> - `DEEP_DIVE_climate_civ_engine_part3.md`：§5 数据驱动与存档、§6 渲染/UI/上帝交互、§7 字段表/迁移模式/避坑清单/锚点核对。

---

## 0. 二次深挖的新增结论（先看这里）

主报告已覆盖“是什么”，本轮精读全部 28 个 `src/planet/*.rs` 与关键外围文件后，新增/修正了以下结论（均带锚点，详见正文）：

1. **`advance` 不是 12 个“等权阶段”，而是一条“状态推进 → 场计算 → 生物/文明 → 事件 → 观测”的单向数据流**，且存在明确的**半周期滞后**：`update_civ_energy` 在周期最前端（`src/planet/mod.rs:141`）先算 `domain/settlement_cr/energy_hydro_geothermal/fossil_fuel_supply`，此时本周期的大气、温度、降水、生物量都还没更新；而 `sim_civs` 在周期末端才消费这些场（`src/planet/mod.rs:148`），其中 `process_settlement_energy` 读取的 `biomass/fertility/biome` 却已是本周期新值。也就是说**文明能源分配用的是“上周期环境 + 本周期地表”的混合快照**，这是作者用阶段顺序省掉一份缓存字段的隐性契约。
2. **双缓冲只用于两个场**（`atemp/atemp_new` 6 次子迭代、`vapor/vapor_new` 4 次子迭代，`src/planet/heat_transfer.rs:53-102`、`src/planet/water.rs:74-112`）；海洋温度 `stemp` 与 `map[p].sea_temp` 是单缓冲两段式（先并行扩散写回 `tile.sea_temp`，再串行做海气交换，`src/planet/heat_transfer.rs:104-159`）；`diff_biomass`、`fertility_value_and_effect`、`energy_eff` 等则是“先并行算增量场、再串行回写”，属于 **SoA 暂存 + AoS 回写** 的第三类模式。
3. **`Planet::new` 的预热管线里有一行无操作残留**（`src/planet/new.rs:95-97`：读出 `water_volume`、置 0、再写回），以及“先 `advance` 一次 → 应用初始条件 → 再 `advance` → `init_temp` 直接解析求平衡温度 → 再 `advance` → 150 周期 `before_start` 预热”的六步序列（`src/planet/new.rs:81-117`）；预热期雪球条件每周期强制 `sim.albedo.fill(0.8)`（`:102-108`）。
4. **气候模型里没有风带、洋流、季节、科里奥利力**：热量输送只有 4 邻显式扩散（大气 0.30、海洋 0.02，`assets/planet.params.ron:23-24`）+ 纬度日照表（10 个采样点，`assets/planet.params.ron:11-22`）。水汽输送有“只上坡受阻、只下坡扩散”的方向性规则（`src/planet/water.rs:88-104`），这是用 30 行代码近似“地形雨/雨影”的关键技巧。
5. **温室与反照率形成双通道反馈**：气溶胶 → 云量（`aerosol_cloud_table`）→ 同时抬高 `cloud_albedo`（降温）与 `cloud_green_house_effect`（保温），再加 CO₂ 温室表与海拔衰减（`src/planet/heat_transfer.rs:36-48,183-192`、`src/planet/atmo.rs:134-140`）。火山、火灾、核爆、气溶胶注入、太阳射线都通过这一对表作用于全球温度。
6. **碳循环是一个严格的四账本闭环**：大气 `Atmosphere.mass[GasKind]`（Mt）↔ 植被 `Tile.biomass`（kg/m²）↔ 土壤 `Tile.buried_carbon`（Mt）↔ 化石能源消耗（`consume_buried_carbon`，`src/planet/civ_energy.rs:286-303`）；并有氧/二氧化碳分压对“埋藏比例”的查表调控（`src/planet/biome.rs:125-132,167-186`），使早期低氧星球能自发把碳封存成化石燃料。
7. **文明引擎本质是“每个定居点一次能量拍卖会”**：把 6 种能源按效率拆成“高效率档/普通档”若干供给项，按效率降序贪心填满需求，Biomass 兜底，再按各能源的 `energy_source_biomass_impact` 折算成对生物量的消耗（`src/planet/civ_energy.rs:170-284`）。能源不是存量，而是每周期按 `pop / total_pop_prev` 份额分配的“流量”。
8. **事件是“双层层级结构”**：格子级 `TileEvent`（`SmallVec<[TileEvent;4]>`，按 `kind()` 去重，`src/planet/tile_event.rs:4-39`）承载瞬时/持续性局部效果；全球级 `PlanetEvent`（`Events.in_progress: Vec<EventInProgress>`，按 kind 去重后每周期分派，`src/planet/event.rs:72-145`）承载战争、瘟疫、颓废、出埃及等跨城/跨周期过程。两者通过 `TileEvent` 里的 `i: u32` 战争编号、`cured: bool` 等字段弱关联。
9. **数据配置存在两处“静默漂移”实锤**（用脚本比对 RON 键与 `SimParams` 字段）：`assets/planet.params.ron:33` 的 `aerosol_equilibrium_target` 与 `:117-121` 的 `fertility_increase_factor_from_nitrogen_table` 在 `SimParams`（`src/planet/defs.rs:630-882`）中均无对应字段，被 serde 静默丢弃；前者在代码里以常量 `AEROSOL_EQUILIBRIUM_TARGET=1.0` 写死（`src/planet/atmo.rs:26`），后者完全未使用。
10. **存档没有任何版本迁移分支**：`SaveFile.version` 仅在读档时被读取并 `log::info!`（`src/saveload.rs:90-98`），之后直接 `rmp_serde::from_slice::<Planet>`；`Planet` 结构一变旧档即 `Decode` 错误。`SaveFileMetadata`（调试开关、教程状态）与 `Planet` 分开放进自描述头，是“世界状态 / 会话状态”分离的极简样板（`src/saveload.rs:109-143`）。

---

## 1. 模拟内核

### 1.1 分层：`Planet`（存档态）+ `Sim`（派生工作区）+ `Params`（规则）

**单一世界容器**。`Planet` 是整个存档的唯一根对象（`src/planet/mod.rs:118-132`），字段分四组：

| 组别 | 字段 | 说明 |
|---|---|---|
| 身份与时钟 | `cycles: u64`、`basics: Basics` | 周期计数；星球半径/太阳常数/地热功率/名称（`src/planet/defs.rs:21-35`） |
| 玩家与规则状态 | `state: State`、`res: Resources` | 太阳倍率、三根全局滑条（造林/演化/文明概率，i16 0..200）；电力/材料/基因点（`src/planet/defs.rs:37-66`、`src/planet/resources.rs:7-15`） |
| 空间世界 | `map: Array2d<Tile>`、`atmo: Atmosphere`、`water: Water` | 128×64 默认网格（`assets/planet.params.ron:399`）；大气 4 气体质量表；水量/海平面/冰量 |
| 宏观与观测 | `space_buildings`、`events: Events`、`civs: Civs`、`stat: Stat`、`reports: Reports` | 8 种太空建筑计数；进行中全球事件；按动物 id 索引的文明表；统计与环形历史；事件报告 |

`Tile`（`src/planet/mod.rs:54-74`）是 AoS 的“世界单元格”，固定 13 个字段（`biome`、`structure: Option<Structure>`、`animal: [Option<Animal>; 3]`、`height`、`biomass`、`fertility`、`temp`、`sea_temp`、`rainfall`、`vapor`、`buried_carbon`、`ice`、`tile_events: TileEvents`），没有实体 ID、没有指针、没有 `Vec` 堆分配（`TileEvents` 用 `SmallVec<[TileEvent; 4]>` 内联）。`Animal` 仅 3 字段（`id: AnimalId`=ArrayString<20>、`n: f32`、`evo_exp: f32`，`src/planet/defs.rs:287-293`），`Settlement` 9 字段（`src/planet/defs.rs:325-336`）。

**`Sim` 是不进存档的派生工作区**（`src/planet/sim.rs:10-76`），共 32 个字段，全部是每周期可重算的量：

- **双缓冲对**：`atemp/atemp_new`（大气+地表温度 K）、`vapor/vapor_new`（水汽 mm）；
- **单缓冲 SoA 场**（`Array2d<f32>`）：`insolation`、`atmo_heat_cap`、`stemp`、`sea_heat_cap`、`albedo`、`humidity`、`diff_biomass`、`energy_hydro_geothermal`、`energy_eff`、`settlement_cr`、`biomass_consumption`；
- **复合场**：`fertility_value_and_effect: Array2d<(f32,f32)>`（新肥力 + 外部效果）、`domain: Array2d<Option<(AnimalId, f32)>>`（文明势力格 + 权重）、`war_target_settlements: HashMap<AnimalId,(f32,Coords)>`；
- **聚合与缓存**：`civ_sum: CivSum`（每文明人口/定居点/能耗累计）、`working_buildings: FnvHashMap<BuildingKind,u32>`、`energy_wind_solar: f32`、`war_counter`、`new_achievements`、`animal_evolution_table`（进化权重表，启动时由 `params.animals` 反向索引构建，`src/planet/sim.rs:197-240`）；
- **标量**：`size`、`tile_area`（`4πR²/(w·h)`，`:83-84`）、`n_tiles`、`planet_area_factor`（`(R/R0)²`，`:85-86`）、`geothermal_power_per_tile`、`solar_constant_before`、`rng: SmallRng`、`before_start: bool`。

`Sim::new` 只从 `Planet` 回填 `atemp` 与 `vapor` 两场（`src/planet/sim.rs:88-94`），其余为零值；这解释了为什么“存档只存 `Planet`，读档重建 `Sim`”成立——**除 RNG 状态外没有任何不可重建信息**。

**为什么不把派生场放 `Planet` 里？** 作者用类型把“持久事实”（温度、生物量、碳、群系）与“周期中间量”（热容、反照率、湿度、拥挤度）隔开，代价是每个消费者都要多传一个 `&mut Sim` 参数（`sim_*` 系列签名统一为 `(planet: &mut Planet, sim: &mut Sim, params: &Params)`），收益是存档体积不膨胀、且 `Sim` 可按帧复用内存。`Sim` 也不实现 `Serialize`，从编译期保证“派生数据不会意外入档”[推断]。

### 1.2 `Planet::advance` 的完整阶段序列与依赖图

`advance`（`src/planet/mod.rs:134-151`）函数体共 **14 条语句** = 3 条前置状态推进（`self.update` 刷新派生、`cycles += 1`、`res.apply_diff`）+ **11 个模块阶段函数**（`atmo` → `stat`，即通常所说“12 阶段”若把前置 `update` 也算作第一阶段）：

```rust
pub fn advance(&mut self, sim: &mut Sim, params: &Params) {
    self.update(sim, params);          // 0 前置刷新：重置 res/solar 倍率、domain、建筑统计、solar_power、基因点收入
    self.cycles += 1;                  // 1 时钟先加 1（后续各阶段看到的 cycles 已是新值）
    self.res.apply_diff();             // 2 把上周期累积的 diff_material / diff_gene_point 并入资源
    self::atmo::sim_atmosphere(..);    // 3 气体摩尔比、总压、气溶胶衰减→云量
    self::civ_energy::update_civ_energy(..); // 4 文明势力域、拥挤度、水/地热/风/光/化石/赠礼供给表
    self::tile_event::advance(..);     // 5 地质事件、格事件（火/黑尘/气溶胶/太阳射线/战争/核爆）、载具、军队
    self::buildings::advance(..);      // 6 太空建筑与格子建筑效果（除气/喷气/加水/碳捕获）
    self::heat_transfer::advance(..);  // 7 日照缓存、热容、反照率、温室、6 次温度迭代、海温扩散、海气交换
    self::water::sim_water(..);        // 8 海平面二分、4 次水汽迭代与降水/湿度、融雪/积雪
    self::biome::sim_biome(..);        // 9 肥力、生物量增量、碳交换、群系相变
    self::animal::sim_animal(..);      // 10 每 5 周期：生长/分裂/进化/文明化/拥挤死亡/随机游走
    self::civ::sim_civs(..);           // 11 定居点能源分配、状态机、科技、人口、扩散、化石碳结算、随机事件轮盘、军队
    self::event::advance(..);          // 12 全球事件推进（瘟疫/颓废/战争/出埃及）与出埃及触发
    self::stat::record_stats(..);      // 13 每 100 周期记录历史快照
}
```

**阶段顺序 = 数据依赖拓扑序**，逐条看“谁生产、谁消费”：

| 阶段 | 读取（本周期新值） | 读取（上周期/周期初旧值） | 产出 |
|---|---|---|---|
| 3 `sim_atmosphere` | `atmo.mass` | — | `mole_ratio`、`atm`、`aerosol`、`cloud_amount` |
| 4 `update_civ_energy` | `civs`、`map[].structure/buried_carbon/rainfall`（**旧**）、`basics` | `map[].rainfall` 是上周期值 | `sim.domain`、`settlement_cr`、`energy_wind_solar`、`energy_hydro_geothermal`、`civ_sum.fossil_fuel_supply/gift_supply/total_pop_prev` |
| 5 `tile_event::advance` | `atmo`（已更新）、`biomass/temp/height`（旧）、`sim.war_counter` | 上周期地表 | 改 `biomass/buried_carbon/height/atmo/water/structure/animal`；移动 Vehicle/Troop |
| 6 `buildings::advance` | `sim.working_buildings`（`update` 里刷新）、`atmo.atm()/partial_pressure` | — | 改 `atmo.mass`、`water.water_volume`、`buried_carbon` |
| 7 `heat_transfer` | `atmo`（新 `atm/mole_ratio/cloud`）、`biome`、`height`、`tile_events`（黑尘）、建筑 Heater | `map[].sea_temp` | `sim.insolation/albedo/atemp/stemp/热容` → `tile.temp/sea_temp`、`stat.average_*_temp` |
| 8 `water` | `tile.temp`（新）、`tile.height`、`biome`、建筑 Vapor | `tile.vapor`（水汽迭代初值来自 `sim.vapor`，即上周期的值） | `sea_level`、`biome(Ocean/Rock)`、`tile.vapor/rainfall`、`sim.humidity`、`tile.ice`、`water.ice_volume`、`stat.average_rainfall` |
| 9 `biome` | `sim.humidity`（新）、`atmo`（新）、`tile.temp/rainfall`（新）、建筑 Fertilize | `tile.fertility/biomass`、定居点 `pop`（旧） | `tile.fertility/biomass/buried_carbon/biome`、`atmo` 碳/氮、`stat.sum_biomass/sum_buried_carbon` |
| 10 `sim_animal` | `biome/biomass/fertility`（新）、`tile.temp`（新）、`atmo` O₂ | `animal` 槽位 | 改 `animal`、`stat.animals`、可能 `civilize_animal` |
| 11 `sim_civs` | `biome/fertility/biomass`（新）、`tile.temp`、`sim.domain/settlement_cr/energy_eff` 输入表（周期初） | 定居点状态 | 改 `structure(Settlement)`、`sim.civ_sum`、`civs`、`buried_carbon`（`consume_buried_carbon`）、`atmo`（化石碳释放）、`tile_events`（载具） |
| 12 `event::advance` | `events`、`tile_events`（本周期 5/11 写入） | — | 推进/结束事件、`civs.remove`、触发 `cause_exodus` |
| 13 `record_stats` | `stat` 汇总、`atmo`、`map` | — | 历史 `Record` 入 `VecDeque` |

三个值得注意的顺序后果：

1. **热力学先于水文、水文先于生态、生态先于文明**：同周期内 `temp → rainfall/humidity → biomass → settlement.pop` 形成因果链，玩家调一次“太阳镜”能在一个周期里看到温度→降水→生物量的联动[推断：各阶段只读本周期已更新的前序字段]。
2. **文明能源输入滞后半周期**：`update_civ_energy` 在第 4 步就用**上一周期**的 `rainfall`（水力）、`buried_carbon`、`domain` 计算 `energy_hydro_geothermal`、`fossil_fuel_supply` 和 `settlement_cr`（`src/planet/civ_energy.rs:8-88`）；第 11 步 `process_settlement_energy` 里 `SolarWind` 来自 `sim.energy_wind_solar`（只依赖 `basics.solar_constant`，无滞后）、`HydroGeothermal` 来自第 4 步的场、而 `biomass_eff_factor` 却读本周期刚更新的 `tile.biomass/fertility`（`src/planet/civ_energy.rs:226-236`）。这不是 bug，而是“把全图扫描型派生表统一放在周期头部”的工程取舍；迁移时要意识到这种“混合快照”会让因果调试变难。
3. **`update` 作为“不推进周期的刷新”**（`src/planet/mod.rs:153-167`）：`res.reset_before_update()` → `solar_power_multiplier=1.0` → `update_civ_domain` → `buildings::update`（统计 `working_buildings`、累加电力、材料产出、轨道镜倍率）→ `solar_power = solar_constant × multiplier` → `diff_gene_point = sqrt(stat.sum_biomass / coef_gene_point_income)`。任何玩家操作后都会调用它，因此“建建筑后电力余量立即变化、暂停时也生效”。注意 `diff_gene_point` 用的是 `stat.sum_biomass`（上一周期末记录的值），所以基因点收入天然滞后一周期。

### 1.3 并行边界与 SoA 数组布局

`tile-geom` 的 `Array2d<T>` 提供 `par_iter`/`par_iter_mut`（依赖 rayon），配合 `Coords::from_index_size(i, size)` 把线性下标还原为坐标；X 轴环形（`CyclicMode::X`，`src/planet/sim.rs:141-157`），Y 轴不环绕（南北极是硬边界）。并行写法分三类：

- **双缓冲子迭代**（热/水汽）：读 `a`、写 `b`、`std::mem::swap(&mut a, &mut b)`，每轮内部完全数据并行（`src/planet/heat_transfer.rs:53-102`、`src/planet/water.rs:74-112`）。`n_loop_atmo_heat_calc=6`、`n_loop_vapor_calc=4` 把显式欧拉的单步稳定域用子步拆小；热扩散子步的 `secs_per_loop = secs_per_cycle / 6 = 14400 s`（`src/planet/heat_transfer.rs:50`），而**邻格扩散项没有乘 `secs_per_loop`**（`:75-85`），即扩散系数 0.5×0.30 是“每子步比例”而非物理通量，这是量纲上的混合近似。
- **并行算增量场 + 串行回写**：肥力（`sim.fertility_value_and_effect` 先串行叠加建筑/定居点效果，再并行算新肥力，最后串行写回并结算氮，`src/planet/biome.rs:18-110`）、生物量（并行写 `diff_biomass`，串行做碳交换，`:136-188`）、海温扩散（并行读 `sim.stemp` 写 `tile.sea_temp`，`:104-133`）、群系相变（`par_iter_mut` 直接改 `tile.biome`，`:194-265`）。
- **纯并行独立格**：热容与反照率（`src/planet/heat_transfer.rs:19-46`）、`settlement_cr` 拥挤度（`src/planet/civ_energy.rs:12-24`）。

**不能并行的全局账本**：大气气体质量增减（`Atmosphere::add/remove_carbon/release_carbon`）、`water_volume/ice_volume`、`stat` 汇总、`civ_sum`、`working_buildings`、事件插入（`tile_events` 在阶段 5/11 串行处理）。并行闭包里只允许写“本格独立输出”或“本格 `tile` 字段”，跨格移动（载具、军队、动物随机游走）一律串行——`advance_vehicle`/`advance_troops` 采用“先收集 `Vec<(目标格, 事件)>`、全部扫描完再统一写回”的双阶段写法，避免同周期二次移动（`src/planet/tile_event.rs:227-337`、`src/planet/war.rs:350-463`）。

**性能数量级**：默认 128×64=8192 格，每周期热 6 子步×4 邻、水汽 4 子步×4 邻、肥力/生物量各 1 次全图 + 若干串行全图扫描（`sim_biome` 至少 6 遍、`sim_civs` 3 遍、`tile_event` 1 遍、`update_civ_energy` 4 遍），单周期总扫描约 40–60 次全图、邻域访问约 10 次/格；在 4 线程 rayon 下这是微秒到毫秒级工作量，真正贵的反而是串行部分与每格 `get_rng()`（见 §7 避坑）。

### 1.4 脏标记与增量重算：哪些“增量”、哪些“全量”

| 对象 | 机制 | 锚点 | 评价 |
|---|---|---|---|
| 日照 `sim.insolation` | 仅当 `solar_power` 变化 >1e-3 才重算全图 | `src/planet/heat_transfer.rs:194-206` | 唯一真正的模拟内缓存；轨道镜/太阳常数不变时零成本 |
| 定居点状态机 | `since_state_changed % 8` 才更新 | `src/planet/civ.rs:44-47` | 时间分频而非脏标记 |
| 科技经验 | `cycles % 5` | `src/planet/civ.rs:50`、`assets/planet.params.ron:256` | 分频 |
| 扩散/动物 | `cycles % 7` / `cycles % 5` | `src/planet/civ.rs:104`、`src/planet/animal.rs:20` | 分频 |
| 随机事件轮盘 | `cycles % 10 == 1..4` | `src/planet/civ.rs:314-321` | 分频+相位错峰 |
| 历史/监控 | `%100` / `%100+1` | `src/planet/stat.rs:59-62`、`src/planet/monitoring.rs:4-7` | 观测层分频 |
| 自动存档 | `cycles % autosave_cycle_duration(1000)` | `src/manage_planet.rs:227-232` | 分频 |
| 地表层叠纹理 `LayeredTexMap` | `update_draw.need_update || planet.is_changed()` 才重建 | `src/draw.rs:109-148` | Bevy 变更检测 + 脏标记 |
| 精灵重建 | `UpdateDraw(true)` 时全量 despawn+重建可见范围 | `src/draw.rs:150-220,222-315` | 无对象池，全量重建但仅限屏幕内 |
| 叠加层网格 | `need_update || layer != prev_layer` | `src/draw.rs:461-509` | 同上 |
| 小地图纹理 | 每 60 帧或 `NeedUpdate` | `src/ui/map.rs:119-126` | UI 侧节流 |
| 模拟本身 | **无脏标记**，每周期全量重算 | `src/planet/mod.rs:135-151` | 规模上限 8192 格下的务实选择 |

`UpdateDraw` 的写-清节奏：`start_sim` 置位（`src/manage_planet.rs:156-158`）、`manage_planet::update` 在推进周期后按 `screen_refresh_rate`（Low=7 / Medium=15 / High=30 FPS，`src/manage_planet.rs:235-243`）置位、`cursor_action`/`centering`/`indicators`/`toolbar` 置位；`DrawPlugin` 的所有 `spawn_*` 系统在 `GameSystemSet::Draw` 中执行，`reset_update_draw.after(GameSystemSet::Draw)` 清除（`src/draw.rs:74-86,546-548`）。这是一个**帧内一次消费**的布尔脏标记，而不是版本号；若同帧多个系统读取，只有排在 Draw 之前的置位才有效（例如 UI 系统在 `UiWindowsSystemSet` 中置位，排在 Draw 之前，能生效）。

---

## 2. 气候—碳循环闭环

### 2.1 能量平衡模型（EBM）：逐项公式与参数

模型是一个**单层大气 + 表层海洋 + 深海层**的 0 维辐射平衡网格化版本，周期 = 1 天（`secs_per_cycle: 86400`，`assets/planet.params.ron:4`）。每周期 `heat_transfer::advance` 的完整流程（`src/planet/heat_transfer.rs:9-175`）：

**(1) 几何与热容**

- 格面积 `tile_area = 4πR²/(w·h)`（`src/planet/sim.rs:83-84`）；默认 R=6.3e6 m、8192 格 → 约 6.09e10 m²/格[推断：按公式计算]。
- 每格大气质量 `= atmo.total_mass()/n`；空气柱热容 `air_heat_cap_per_tile = 每格大气质量 × air_heat_cap(1000 J/(kg·K)) × 1e9`（`src/planet/heat_transfer.rs:13-14`）。`1e9` 是把 Mt 质量换算为 kg 的因子（`Atmosphere` 注释 `mass [Mt]`，`src/planet/atmo.rs:31`）。
- 大气+地表热容 `atmo_heat_cap[p] = air_heat_cap_per_tile + surface_heat_cap × tile_area`，其中陆地 `land_surface_heat_cap=5.0e6 J/(K·m²)`，海洋 `sea_heat_cap(4.0e6 J/(K·m³)) × sea_surface_depth(10 m)`（`:24-30`、`assets/planet.params.ron:5-8`）。
- 深海层厚 `deep_sea_layer_thickness(p) = clamp(-height_above_sea_level - sea_surface_depth(10), 0, max_deep_sea_layer_thickness(300))`（`src/planet/heat_transfer.rs:177-181`）；`sea_heat_cap[p] = 4.0e6 × 厚 × tile_area`（`:32-33`）。

**(2) 日照（纬度表）**

`insolation[p] = solar_power × interp(latitude_insolation_table, |latitude|)`（`src/planet/heat_transfer.rs:194-206`）。纬度由 `calc_longitude_latitude` 的 `y = ((2j+1)/2h)×2-1`、`lat = asin(y)` 给出（`src/planet/mod.rs:174-184`），即等面积正弦纬度。表（`assets/planet.params.ron:11-22`）从赤道 0.315 单调降到极地 0.131，比值 0.416——即“全球年均日照的纬向分布”，不是瞬时天顶角余弦。`solar_power = solar_constant × solar_power_multiplier`（`src/planet/mod.rs:162`），轨道镜的 `IncreaseRate(rate)` 以 `rate/100` 累加进倍率（`src/planet/buildings.rs:52-55`）。

**(3) 反照率**

- 云反照率 `cloud_albedo = interp(cloud_albedo_table, cloud_amount)`：0%→0、50%→0.30、100%→0.80、1000%→0.92（`src/planet/heat_transfer.rs:224-228`、`assets/planet.params.ron:26-31`）。
- 格反照率：有 `BlackDust` 事件 → `black_dust_albedo=0.05`；否则 `albedo = sqrt(α_biome² + α_cloud²)`（`src/planet/heat_transfer.rs:37-46`）。群系反照率：森林/草原 0.2、Rock 0.3、Desert 0.35、Tundra 0.6、海冰/冰盖 0.7、Ocean 0.2（`assets/biomes/list.biomes.ron:4,18,33,46,60,74,88,102,116,130`）。平方和开方让云与地表的反射率不会超过 1，且两者同时存在时取几何平均[推断：这是作者对“重叠反射”的工程近似]。

**(4) 温室效应**

`G = clamp(interp(co2_green_house_effect_table, pCO₂) + interp(cloud_green_house_effect_table, cloud_amount), 0, 1)`（`src/planet/heat_transfer.rs:183-192`）。
- CO₂ 表（`assets/planet.params.ron:41-52`）：pCO₂=0→0；1e-4→0.20；2e-4→0.28；3e-4→0.33；1e-3→0.35；0.005→0.38；0.01→0.40；0.02→0.43；1.0→0.50；80→0.75。**注意**：横坐标单位是 atm（`partial_pressure = atm × mole_ratio`，`src/planet/atmo.rs:72-74`），不是 ppm；地球当前 400 ppm=4e-4 atm 落在 0.20–0.28 段。
- 云温室表（`:53-58`）：0→0；50%→0.20；100%→0.40；1000%→0.90。
- 海拔衰减：`G_eff = G × max(0, 1 − 8.0e-5 × max(h_above_sea,0) × atm)`（`src/planet/heat_transfer.rs:61-66`、`assets/planet.params.ron:59`）。即 1 atm 下每升高 1000 m 温室减弱 8%，随总压线性缩放（无大气则无衰减）。

**(5) 温度子迭代（6 次）**

对每格每子步（`src/planet/heat_transfer.rs:53-102`）：

```
C   = atmo_heat_cap[p]
Q_old = C · T
in  = insolation[p]·(1−albedo[p])·tile_area + geothermal_power_per_tile
out = σ · T⁴ · tile_area · (1 − G_eff)
adv = Σ_{4邻} 0.5 · air_diffusion_factor(0.30) · air_heat_cap_per_tile · (T_adj − T_p)
Q_new = Q_old + (in − out)·(secs_per_cycle / 6) + adv + heater_heat
T_new = Q_new / C
```

要点：
- `σ = 5.670e-8`（`src/planet/heat_transfer.rs:7`）；地热 `geothermal_power_per_tile = geothermal_power / n_tiles`（默认 3e13/8192 ≈ 3.66e9 W，`src/planet/sim.rs:103`、`assets/planet.params.ron:397`）。
- 加热器（Heater）直接给 `Q` 加 `heat=1.0e18 J`（`assets/structures/list.structures.ron:43`），且只在 `planet.working_building_effect(p)` 命中时生效（`src/planet/heat_transfer.rs:87-93`）——**建筑无“是否工作”开关，放下即生效**（`working_building_effect` 只查 `tile.structure` 与 `params.structures`，`src/planet/buildings.rs:13-26`）。
- 邻格扩散读的是 `sim.atemp`（旧）、写 `sim.atemp_new`，用 `air_heat_cap_per_tile` 而非各格 `atmo_heat_cap[p]`，因此空气稀薄（大气总质量小）时扩散项仍按每格平均空气质量缩放，保持通量对称。
- 子步内 `swap` 后 `sim.atemp` 始终是“最新温度”；6 子步结束后的 `sim.atemp` 被写入 `planet.map[p].temp`（`:161-167`），同时求 `stat.average_air_temp`。

**(6) 海洋扩散与海气交换**

- 海洋扩散（并行，单缓冲）：`stemp[p] = map[p].sea_temp` 初始化（`:105-107`）；对 `sea_heat_cap>0` 的格，四邻取 `c = min(sea_heat_cap[p], sea_heat_cap[adj])`，`flow = 0.5 × sea_diffusion_factor(0.02) × c × (stemp[adj] − stemp[p])`，`tile.sea_temp = (c_p·stemp_p + flow)/c_p`（`:109-133`）。海温更新是每周期 1 次（不像大气 6 次），海洋热惯性大、变化慢。
- 海气交换（串行）：对深海层厚 >0 的格，`d = min(sea_heat_transfer_layer_thickness(8 m), deep_layer)`，`ΔQ = 0.25 × (T_deep − T_air) × tile_area × d × sea_heat_cap`；`T_air += ΔQ/C_atmo`；`T_deep −= ΔQ/C_sea`（`:135-159`）。非海格把 `sea_temp` 写成 `f32::NAN` 作哨兵，下一周期读到 `NaN` 时用 `t_surface` 替换（`:140-150`）——这是一个显式的“NaN 哨兵”反模式（见 §7）。
- 汇总：`average_air_temp = Σtemp/n`；`average_sea_temp = Σsea_temp/n_sea`，无海时取 `KELVIN_CELSIUS=273.15`（`:162-174`）。

**(7) 初始温度解析解**：`init_temp` 直接由平衡式 `T⁴ = (1−α)·S / (σ·(1−G))` 求 `T = (T⁴)^0.25`（`src/planet/heat_transfer.rs:209-222`），只在 `Planet::new` 预热序列的第二步调用一次。这就是“0 维 EBM 平衡态”的闭式解，可作为迁移时的初值公式。

### 2.2 温度带与群系阈值

群系判定用**温度（K 与 °C 混用）**、降水、肥力、生物量四维阈值（`src/planet/biome.rs:267-282`）：

| 群系 | 温度 °C | 降水 mm | 肥力 | 生物量 | priority | 转移时间 |
|---|---|---|---|---|---|---|
| Tundra | −15..0 | 50..3000 | 10 | 1.0 | 5 | 100 |
| Grassland | 0..40 | 50..5000 | 20 | 1.0 | 10 | 120 |
| BorealForest | 2..12 | 300..10000 | 40 | 5.5 | 15 | 150 |
| TemperateForest | 12..25 | 500..10000 | 40 | 6.0 | 20 | 180 |
| TropicalRainforest | 25..40 | 800..10000 | 40 | 7.0 | 25 | 180 |
| Desert | 0..100 | 0..100000 | 0 | 0 | 2 | 80 |
| IceSheet | −273..−15 或 ice≥2 m | 任意 | 0 | 0 | 2 | 80 |
| Ocean | −10..100 | 任意 | 0 | 0 | 0 | 100 |
| SeaIce | temp < −20 °C（硬编码） | — | — | — | 0 | 100 |
| Rock | 任意（兜底） | 任意 | 0 | 0 | 1 | 200 |

数据来源：`assets/biomes/list.biomes.ron:1-142`；SeaIce 判定见 `src/planet/biome.rs:204-222`（用 `params.biomes[SeaIce].requirements.temp.1` 即 −20 °C），冰盖硬阈值见 `:224-229`（`ice >= ice_thickness_of_ice_sheet=2.0`）。温度阈值在 RON 里以 °C 写、经 `#[serde_as(as = "(Celsius, Celsius)")]` 转 K（`src/planet/defs.rs:113-123`、`src/planet/serde_with_types.rs:6-33`）。

**转移规则**（`src/planet/biome.rs:194-265`）：当前群系不满足阈值时优先级视为 0；在所有“满足阈值且优先级 > 当前优先级”的群系中取优先级最高者；按 `1/mean_transition_time` 概率切换；若格上有 `Fire`/`NuclearExplosion` 事件则概率 1.0；预热期用 0.5。海洋格与冰盖是短路分支（先判海、再判冰盖）。这一“优先级只升、阈值失效即回落”的规则让森林只能从草原演替而来、烧毁后直接裸地，构成迟滞相变（主报告 §3.7 已述）。

### 2.3 水文：降水、湿度与雪

`water::sim_water` 三步（`src/planet/water.rs:32-36`）：

1. **海平面二分**（`:38-66`）：求 `Σ_{h<L}(L−h)·tile_area = water_volume − ice_volume` 的根，区间 [0, 10000] m、最多 10 次迭代、容差 10 m。每次二分内层是 O(N) 全图求和，所以每周期 O(10N)。根求出后统一改群系：`height < sea_level && is_land` → `Ocean` 且 `sea_temp = temp`；`height >= sea_level && is_sea` → `Rock` 且 `fertility *= change_from_ocean_fertility_factor(0.2)`（`:41-51`）。
2. **水汽 4 次子迭代**（`:68-112`，双缓冲 `vapor/vapor_new`，并行）：
   - 海洋格：`vapor_new = interp(ocean_vaporization_table, temp) / RAINFALL_DURATION(360)`（`:81-84`），表按 °C：−10→0、0→200、20→1000、40→4000、90→5000（`assets/planet.params.ron:64-70`），单位相当于 mm/年 ÷ 360 = mm/天；
   - 造雨机格：`Vapor{value}/360`（5000 → ≈13.9 mm/天，`assets/structures/list.structures.ron:21`、`src/planet/water.rs:85-86`）；
   - 其他格：四邻中**只取高于自身的水汽**，扩散系数按高差衰减 `d = 0.03 / (1 + Δh·0.04)`（Δh = 邻格高度 − 本格高度，向上为正；邻格更高则 d 更小），`flow = Σ 0.5·d·max(vapor[adj] − vapor[p], 0)`；损失 `vapor·0.005·(1 − revaporization_ratio)`（`:88-109`）。`revaporization_ratio` 森林 0.7、草原 0.3、裸地 0.1、海洋 0（`list.biomes.ron` 各群系字段）——森林“保水/再蒸发”的简化。
   - 结束后 `tile.vapor = sim.vapor[p]`、`rainfall = vapor × 360`、`humidity = max(0, rainfall − 24·(T_°C − 10))`（`:117-126`、`drying_factors=(24.0, 10.0)`，`assets/planet.params.ron:71`）。即**温度越高，同等降水折算的“有效湿度”越低**；湿度只用于肥力/生物量上限，不入档（在 `Sim.humidity`）。
   - 关键洞察：扩散项只允许从高水汽格流向低水汽格且上坡受阻，但海洋每子步被强制重置为蒸发量，因此水汽会从海洋向内陆“逐格衰减传播”，形成距海越远降水越少、遇山更少的格局——**没有风带却用 30 行代码近似了海陆降水梯度**。
3. **融雪与积雪**（`:131-162`）：`t > ice_melting_temp(260 K)` 时每 K 融 `0.8 m`（`ice_melting_height_per_temp`）；否则 `a = rainfall + 0.1·(−T_°C)`，`ice_limit = interp(ice_thickness_limit_table, a)`（表 `(0,20),(50,400),(100,1000),(1000,2000)`），新增冰 `mass = rainfall × fallen_snow_factor(0.015)`，不超过上限。最后 `water.ice_volume = Σice × tile_area` 反馈给海平面。

**没有洋流**：海温只有 4 邻对称扩散（系数 0.02，比大气 0.30 小一个数量级）；**没有风场/风带**：`SolarWind` 能源用太阳常数查表而非风速；**没有季节/公转**：`insolation` 只随 `solar_power` 变。迁移时若要加风带，最小侵入点是在 `heat_transfer.rs` 的邻格扩散项加方向性权重，或在 `water.rs` 的 `coeff_vapor_diffusion_adjust_by_h_diff` 之外加一个“盛行风向”格字段。

### 2.4 大气成分、气溶胶与云

`Atmosphere`（`src/planet/atmo.rs:28-39`）：私有 `atm: f32`（总压 atm）、`mass: FnvHashMap<GasKind, f64>`（Mt）、`mole_ratio`、`cloud_amount`（%，默认 50）、`aerosol`（默认 1.0）。分子量常量：N₂ 28、O₂ 32、CO₂ 44、Ar 40（`:9-24`）；`CO2_CARBON_WEIGHT_RATIO = 44/12 ≈ 3.667`，`CO2_OXYGEN_WEIGHT_RATIO = 44/32 = 1.375`（`:14-15`）。初始质量换算：`mass = 体积分数 × mol_per_atm(1.85e8) × 分子量`（`:42-52`、`assets/planet.params.ron:3`），即 `mol_per_atm` 是“1 atm 对应的大气摩尔数（×10¹² mol）”。

每周期 `sim_atmosphere`（`:118-141`）：
1. `mole[g] = mass[g]/M[g]`，`mole_ratio[g] = mole[g]/Σmole`，`atm = Σmole / mol_per_atm`；
2. 气溶胶向平衡值 1.0 一阶回归：`aerosol = (aerosol + (1 − 0.9992)·1.0) × 0.9992`（`:134-137`、`AEROSOL_EQUILIBRIUM_TARGET=1.0` 常量写死）；半衰期约 `ln2/0.0008 ≈ 866` 周期[推断]；
3. `cloud_amount = interp(aerosol_cloud_table, aerosol)`：0→10%、1→50%、2→70%、4→80%、8→100%（`assets/planet.params.ron:34-40`）。

气体换算方法：`remove_carbon(value)`（value 为碳质量 Mt）要求大气 CO₂ 质量足够，扣 `value×44/12` 并**同时加氧** `value×44/32`；`release_carbon(value)` 反向（加 CO₂、扣 O₂，O₂ 下限 0，`src/planet/atmo.rs:84-105`）。`remove_atmo(value)` 按各气体质量占比等比削减（`:107-115`，离子辐照器用）。

### 2.5 碳—生物量—氧闭环

**肥力**（0–100，`src/planet/biome.rs:43-110`）：

- 上限 `max_fertility = 100 × f_temp(T) × f_humidity(humidity) × f_N(pN₂)`；表见 `assets/planet.params.ron:72-102`（温度 −20..50 °C 的梯形响应，15–20 °C 为 1.0；湿度 0..12000 的驼峰，1000–2000 为 1.0；氮分压 0..2 atm，0.5 以上为 1.0）。
- 低于上限时增长 = `Σ_{4邻} max(fert_adj − fert, 0) × 0.01` + `interp(fertility_growth_from_biomass_table, biomass)`（生物量 0→0、25→0.02）；高于上限时 `diff × 0.02` 衰减；海洋格额外 `−0.004 × fertility`；最后叠加外部效果：施肥厂在 `CDistRangeIter(range=2)` 内对 `fertility < max(40)` 的格 `+0.1`，定居点按时代扣 `fertility × fertility_settlement_impact[age]`（`[0, 1e-4, 8e-4, 16e-4, 8e-4, 6e-4]`，工业时代最重），`src/planet/biome.rs:20-41,92-95`、`assets/planet.params.ron:115`。
- 氮守恒：`atmo.add(Nitrogen, −ΣΔfertility × soil_nitrogen(4e-11) × tile_area)`（`src/planet/biome.rs:107-110`）——肥力每增加 1%，从大气扣氮；减少则归还。

**生物量**（kg/m²，`src/planet/biome.rs:112-188,284-332`）：

- 上限 `max = min(max_fert(fertility) × f_O2(pO₂) × land_or_sea(0.05), max_humidity(humidity), max_by_pop)`。`max_biomass_fertility_table`（0→0、30→3、60→10、100→16）；`max_biomass_humidity_table`（1200→16 峰值）；`max_biomass_factor_o2_table`（0.15–0.3 atm 为 1.0，>1.0 降至 0.8、2.0 降至 0.2）；`max_biomass_pop_table`（pop 0→16、4000→8），定居点还按 8 邻 `max_by_pop_zero − 0.7×diff` 压低邻格上限（`assets/planet.params.ron:122-155`、`src/planet/biome.rs:302-320`）。
- 增长速率因子 `speed = min(interp(biomass_growth_speed_atm_table, atm), interp(biomass_growth_speed_co2_table, pCO₂))`：`f_atm` 在 0.2 atm 为 0、1.0 为 1、4.0 为 0、8.0 为 −1（`f_co2` 在 350 ppm=1.0、1000 ppm=2.0），所以 `speed ≤ 0` 时生长分支不执行，直接走衰减（`src/planet/biome.rs:117-124,149-157`、`assets/planet.params.ron:159-174`）。
- 增量：`diff_to_max>0 && speed>0` 时 `diff = apply_control_value(0.01 × speed, 0.90, forestation_speed)`（滑条 0..100 只影响 90% 的速率，`src/planet/misc.rs:105-109`）；否则 `diff = (max − biomass) × 0.06`。再减定居点消费 `biomass_consumption[p] / density_to_mass`（下限 −biomass）；若 `sim.domain[p].is_some()` 且为正，增长乘 `0.24`（定居点周边生长受抑，`src/planet/biome.rs:158-163`、`assets/planet.params.ron:191`）。
- 单位换算 `density_to_mass = tile_area × 1e-9`（kg/m² × m² → Mt，`src/planet/sim.rs:132-135`）。

**碳交换与埋藏**（`src/planet/biome.rs:125-132,167-186`）：

- 埋藏比例 `ratio = min(interp(ratio_o2_table, pO₂), interp(ratio_co2_table, pCO₂))`：O₂ 0→1.0、0.05→0.5、0.1→0.2、0.15→0.08、0.2→0.01、0.5→0.001；CO₂ 0→0、1e-4→0.002、1e-3→0.05、0.1→0.8、0.2→1.0（`assets/planet.params.ron:175-190`）。
- 生长（`diff>0`）：`carbon = density_to_mass × diff`；`atmo.remove_carbon(carbon)` 成功才 `biomass += diff`（CO₂ 不足则生长被拒，形成负反馈）。
- 衰减（`diff≤0`）：`atmo.release_carbon(carbon × (1−ratio))`，`biomass += diff`，`buried_carbon += carbon × ratio`。即**低氧+高 CO₂ 的原始大气把枯落物压成地层碳；高氧时几乎全部氧化回大气**。
- 汇总：`stat.sum_biomass = Σbiomass × density_to_mass`（Mt）、`stat.sum_buried_carbon = Σburied_carbon`（Mt）。
- 定居点消费定位：`calc_biomass_consumption_dist_by_settlements` 让每个定居点从自身及 8 邻中**生物量最高且非定居点格**取食（`src/planet/biome.rs:334-362`），`biomass_consumption` 来自能源分配（§3）。

**完整反馈环**（把上述串起来）：

```
太阳/地热 ─→ 温度 ─→ 蒸发(海温表) ─→ 水汽扩散(地形衰减) ─→ 降水 ─→ 湿度
   ↑              │                                              │
轨道镜/太阳射线   │ 反照率(群系+云, 黑尘)                         ↓
气溶胶(火山/火/  │ 温室(CO₂+云, 海拔衰减)             肥力 ← 温度×湿度×氮
核爆/注入)       ↓                                              │
   └→ 云量 ←─ 气溶胶                     生物量上限 ← 肥力×O₂×湿度×人口
                                               │ 增长需 CO₂、放 O₂
                                               ↓ 衰减按 O₂/CO₂ 比例
                                    大气 CO₂/O₂ ←─→ 埋藏碳(煤/油)
                                               ↑              │
                                    碳捕获器/太阳射线/火山   化石能源燃烧
                                               └──── 文明 ────┘
```

闭环的四个“刹车/油门”：
1. **CO₂ 负反馈**：CO₂↑ → 温室↑ → 温度↑ → 蒸发/降水↑ → 肥力与生物量↑ → 固碳消耗 CO₂；但温度过高时 `temperature_fertility_table` 与 `biomass_growth_speed_atm_table` 归零，反而转向衰减放碳（正反馈），所以系统存在“温和区间稳定、极端区间失控”的双稳态特征[推断]。
2. **O₂ 反馈**：光合作用按 `44/32` 的质量比放氧，`max_biomass_factor_o2_table` 在 O₂ > 0.3 atm 后下降，形成“氧过多抑制生物量”；而埋藏比例在 O₂ 高时趋近 0，使碳回到大气，长期看氧与碳相互制约。
3. **雪球反照率正反馈**：冰盖/海冰反照率 0.7 vs 海洋 0.2，温度下降 → 结冰 → 反照率上升 → 吸收更少 → 更冷；`Planet::new` 用 `Snowball` 初始条件 + 预热期强制 `albedo.fill(0.8)` 制造“冰封星球”开局（`src/planet/new.rs:102-108`、`src/planet/initial_conditions.rs:12-25`）。
4. **人类活动**：化石能源把埋藏碳按 `consume_buried_carbon` 转为大气 CO₂（每周期每文明 `mass = 能耗 / fossil_fuel_combustion_energy(1e7 GJ/Mt)`，`src/planet/civ_energy.rs:286-303`）；生物质能源直接扣生物量（§3）；碳捕获器把大气 CO₂ 的 `mass × (CO₂ 质量占比)` 抽走并以 `carbon_mass` 埋入附近 ±3 格（`src/planet/buildings.rs:101-132`）——注意其 `co2_mass_to_remove = (CO₂ 质量 / 总质量) × mass`，当 `mass=2e4 Mt`、CO₂ 占比 0.0004 时每次只抽 8 Mt 量级[推断]；且 `atmo.remove_carbon(carbon_mass)` 内部已按 `44/32` 比例补氧（1.375 倍碳质量），`src/planet/buildings.rs:118-122` 在 `pO₂ < limit_atm(0.3)` 时**又**额外加 `co2_mass_to_remove − carbon_mass`（2.667 倍碳质量），合计约 4.04 倍碳质量，高于化学计量 2.667 倍，存在重复补氧[推断：按 `remove_carbon` 定义核算，`src/planet/atmo.rs:89-100`]。

### 2.6 气候相关关键参数速查（`assets/planet.params.ron`）

| 参数 | 值 | 行号 | 含义 |
|---|---|---|---|
| `secs_per_cycle` | 86400 s | 4 | 1 周期=1 天 |
| `mol_per_atm` | 1.85e8 | 3 | 1 atm 对应 10¹² mol 数 |
| `air_heat_cap` | 1000 J/(kg·K) | 5 | 空气比热 |
| `land_surface_heat_cap` | 5.0e6 J/(K·m²) | 6 | 陆地表层热容 |
| `sea_heat_cap` | 4.0e6 J/(K·m³) | 7 | 海水体积热容 |
| `sea_surface_depth` / `sea_heat_transfer_layer_thickness` / `max_deep_sea_layer_thickness` | 10 / 8 / 300 m | 8-10 | 海洋三层厚度 |
| `air_diffusion_factor` / `sea_diffusion_factor` | 0.30 / 0.02 | 23-24 | 每子步邻格扩散比例 |
| `n_loop_atmo_heat_calc` / `n_loop_vapor_calc` | 6 / 4 | 25, 60 | 子迭代次数 |
| `aerosol_remaining_rate` | 0.9992 | 32 | 每周期气溶胶保留率 |
| `green_house_effect_height_decrease` | 8.0e-5 /m·atm | 59 | 温室海拔衰减 |
| `vapor_diffusion_factor` / `coeff_vapor_diffusion_adjust_by_h_diff` / `vapor_loss_ratio` | 0.03 / 0.04 / 0.005 | 61-63 | 水汽扩散/损失 |
| `drying_factors` | (24.0, 10.0) | 71 | 湿度 = 降水 − 24·(T−10) |
| `ice_melting_temp` / `ice_melting_height_per_temp` / `fallen_snow_factor` | 260 K / 0.8 / 0.015 | 194-197 | 融雪积雪 |
| `ice_thickness_of_ice_sheet` | 2.0 m | 193 | 成冰盖阈值 |
| `soil_nitrogen` | 4e-11 | 116 | 肥力↔大气氮换算 |
| `base_biomass_increase_speed` / `decrease_speed` | 0.01 / 0.06 | 156-157 | 生物量增减 |
| `biomass_increase_speed_control_ratio` | 0.90 | 158 | 造林滑条可控比例 |
| `sea_biomass_factor` | 0.05 | 192 | 海洋生物量上限系数 |
| `coef_gene_point_income` | 3e6 | 213 | 基因点收入 = sqrt(总生物量/3e6) |
| `before_start_biome_transition_probability` | 0.5 | 198 | 预热期群系转移概率 |
