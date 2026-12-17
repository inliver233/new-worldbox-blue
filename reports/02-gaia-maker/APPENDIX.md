# 02-gaia-maker 附录（APPENDIX）

> 本附录是 `REPORT.md` 的配套速查：A 核心数据结构字段表；B 关键常量参数表；C 算法伪代码/公式；D 端到端调用链；E 证据锚点索引（符号 + 路径:行号）；F 术语/枚举速查；G 未验证项。所有路径相对 `repos/02-gaia-maker`；行号以 commit `246ba31bf7f7e5341b865bf18e9fea175d04c0fb` 为准。

---

## A. 核心数据结构字段表

### A.1 `Tile`（`src/planet/mod.rs:55-74`）

| 字段 | 类型 | 单位 / 语义 | 写入者（主要） | 读取者（主要） | 布局备注 |
|---|---|---|---|---|---|
| `biome` | `Biome` | 群系枚举，`#[repr(u8)]`、`Serialize_repr`（Rock=1、IceSheet=2、Desert=3、Ocean=21、SeaIce=22、Grassland=41、Tundra=42、BorealForest=61、TemperateForest=62、TropicalRainforest=63） | `src/planet/water.rs:44-50`、`src/planet/biome.rs:194-265`、`src/planet/tile_event.rs:132-135`、`src/planet/geological_event.rs:60-62`、`src/planet/debug.rs:122-124` | `heat_transfer`、`biome`、`animal`、`civ`、`draw` | 1 B 判别值 |
| `structure` | `Option<Structure>` | 6 种设施或 `Settlement(Settlement)`；每格至多 1 个 | `src/planet/action.rs:25`、`src/planet/civ.rs:28,97,100,260`、`src/planet/tile_event.rs:72,109,170`、`src/planet/war.rs:238` | `buildings`、`civ`、`biome`、`draw`、`ui/map` | 枚举最大载荷约 32 B + 判别符，约 36–40 B [推断] |
| `animal` | `[Option<Animal>; 3]` | 按 `AnimalSize::{Small,Medium,Large}` 分三槽，每槽至多 1 个物种的存量 | `src/planet/animal.rs:70,111,136,168,181`、`src/planet/tile_event.rs:74,111,173`、`src/planet/geological_event.rs:59` | `animal.rs`、`src/draw.rs:363`、`src/planet/achivement.rs:81-82`、`src/ui/map.rs:289` | `Animal{id:ArrayString<20>(20B), n:f32(4B), evo_exp:f32(4B)}` + 判别 → 约 28–32 B/槽 [推断] |
| `height` | `f32` | 海拔 [m]，≥0 | `src/planet/map_generator.rs:49-52`、`src/planet/new.rs:17-19`、`src/planet/debug.rs:126-130`、`src/planet/geological_event.rs:84`、`src/planet/tile_event.rs:122` | `src/planet/water.rs:44,47,58`、`src/planet/heat_transfer.rs:64,178`、`src/planet/civ_energy.rs:40`、`war.rs`/`geological_event` | 4 B |
| `biomass` | `f32` | 生物量密度 [kg/m²]；全球质量 = `Σbiomass·tile_area·1e-9` Mt | `src/planet/biome.rs:174,181`、`src/planet/tile_event.rs:60,114,165`、`src/planet/geological_event.rs:68` | `src/planet/animal.rs:220`、`src/planet/civ.rs:161`、`src/planet/biome.rs:147,302-354` | 4 B |
| `fertility` | `f32` | 肥力 [%]，0..100 | `src/planet/biome.rs:105`、`src/planet/water.rs:48` | `src/planet/animal.rs:222`、`src/planet/biome.rs:54,56,292`、`src/planet/civ.rs:245` | 4 B |
| `temp` | `f32` | 空气温度 [K]，默认 300.0 | `src/planet/heat_transfer.rs:165`、`src/planet/initial_conditions.rs:23` | `src/planet/water.rs:83,122,135`、`src/planet/biome.rs:51,274`、`src/planet/animal.rs:202`、`src/overlay.rs:49` | 4 B |
| `sea_temp` | `f32` | 海水温度 [K]；非海格写 `NaN` 哨兵 | `src/planet/heat_transfer.rs:132,156`、`src/planet/water.rs:46`、`src/planet/initial_conditions.rs:20` | `src/planet/heat_transfer.rs:106`、`overlay`/调试 | 4 B |
| `rainfall` | `f32` | 降水量 [mm/year] = `vapor × 360` | `src/planet/water.rs:120` | `src/planet/biome.rs:278`、`src/planet/civ_energy.rs:46`、`src/planet/tile_event.rs:80`、`civ.rs` | 4 B |
| `vapor` | `f32` | 格点水汽（日尺度） | `src/planet/water.rs:118`、`src/planet/initial_conditions.rs:24` | `src/planet/sim.rs:93`（重建 `Sim`） | 4 B |
| `buried_carbon` | `f32` | 埋藏碳 [Mt] | `src/planet/new.rs:149-150`、`src/planet/biome.rs:183`、`src/planet/buildings.rs:127`、`src/planet/geological_event.rs:73-74`、`src/planet/civ_energy.rs:298`、`src/planet/tile_event.rs:130` | `src/planet/civ_energy.rs:58,277`、`src/planet/war.rs:277`、`src/overlay.rs:95` | 4 B |
| `ice` | `f32` | 冰厚 [m] | `src/planet/water.rs:141-155`、`src/planet/initial_conditions.rs:22` | `src/planet/biome.rs:224,268`、`src/planet/water.rs:161`、`src/planet/debug.rs:42` | 4 B |
| `tile_events` | `TileEvents(SmallVec<[TileEvent; 4]>)` | 格上时效事件；同 `kind()` 原地替换 | `src/planet/tile_event.rs:8-14,223,335`、`src/planet/civ.rs:384,395`、`src/planet/war.rs:232,341`、`src/planet/plague.rs:28,90,120,147`、`src/planet/decadence.rs:53-55,156`、`src/planet/exodus.rs:27`、`src/planet/debug.rs:150` | `src/planet/tile_event.rs:46-178`、`src/planet/civ.rs:76,231,355`、`src/draw.rs:353,423`、`src/planet/exodus.rs:24` | 内联 4 槽 + 长度；`TileEvent` 最大变体约 40 B，总计约 180–200 B [推断] |

### A.2 `Sim` 工作区（`src/planet/sim.rs:11-76`）

| 字段 | 类型 | 语义 | 生产者 → 消费者 | 是否并行写 |
|---|---|---|---|---|
| `rng` | `SmallRng` | 模拟随机源（不存档） | `misc::get_rng()`（`src/planet/sim.rs:97`）→ 动物/文明/事件 | 否 |
| `size` / `n_tiles` / `tile_area` / `planet_area_factor` | `(u32,u32)`/`u32`/`f32`/`f32` | 地图尺寸、格数、每格面积 `4πR²/(w·h)`（`src/planet/sim.rs:83-86`）、相对默认半径的面积平方因子 | `Sim::new` → 全模拟 | 只读 |
| `geothermal_power_per_tile` | `f32` | 地热总功率 / 格数 [W] | `src/planet/sim.rs:103` → `src/planet/heat_transfer.rs:68` | 只读 |
| `insolation` | `Array2d<f32>` | 日照 [J/m²]（纬度表 × `state.solar_power`） | `src/planet/heat_transfer.rs:194-206` → `:59` | 否 |
| `atemp` / `atemp_new` | `Array2d<f32>` | 大气+地表温度 [K]，双缓冲 | `src/planet/heat_transfer.rs:54-101` | 是（写 `atemp_new`） |
| `atmo_heat_cap` / `sea_heat_cap` | `Array2d<f32>` | 大气柱热容、深海层热容 [J/K] | `src/planet/heat_transfer.rs:19-34` | 是（生成） |
| `stemp` | `Array2d<f32>` | 深海温度 [K] | `src/planet/heat_transfer.rs:105-107` → `:114-132` | 是（海洋扩散写回 `Tile`） |
| `albedo` | `Array2d<f32>` | 反照率 0..1 | `src/planet/heat_transfer.rs:37-46` → `:59` | 是 |
| `vapor` / `vapor_new` | `Array2d<f32>` | 水汽双缓冲 | `src/planet/water.rs:74-112` | 是（写 `vapor_new`） |
| `humidity` | `Array2d<f32>` | 温度修正后湿度 [mm] | `src/planet/water.rs:122-125` → `src/planet/biome.rs:53,296` | 是（读） |
| `fertility_value_and_effect` | `Array2d<(f32,f32)>` | 新肥力与建筑/定居点效果 | `src/planet/biome.rs:18-41`（串行写效果）→ `:47-96`（并行算值） | 部分 |
| `diff_biomass` | `Array2d<f32>` | 本周期生物量变化 [kg/m²] | `src/planet/biome.rs:136-165` → `:169`、`src/planet/civ.rs:169` | 是（写） |
| `working_buildings` | `FnvHashMap<BuildingKind,u32>` | 运作建筑计数 | `src/planet/buildings.rs:134-155` → `:29-99` | 否 |
| `energy_hydro_geothermal` | `Array2d<f32>` | 水力+地热供给 [GJ] | `src/planet/civ_energy.rs:38-49` → `:146,152` | 否 |
| `civ_sum` | `CivSum(HashMap<AnimalId, CivSumValues>)` | 每文明周期聚合（总人口、各时代定居点数、各能源消耗、化石 Top-36、赠礼、移动数） | `src/planet/civ_energy.rs:8-88`、`src/planet/civ.rs:37-39,109-139` | 否 |
| `energy_wind_solar` | `f32` | 每格风/光供给 [GJ] | `src/planet/civ_energy.rs:27-30` → `:145,150` | 否 |
| `domain` | `Array2d<Option<(AnimalId,f32)>>` | 定居点及 8 邻文明归属，值为定居点人口 | `src/planet/civ_energy.rs:90-112` → `src/planet/biome.rs:159`、`src/planet/animal.rs:157`、`src/ui/map.rs:289` | 否 |
| `energy_eff` | `Array2d<f32>` | 能源效率 `demand / Σ(消耗/eff)` | `src/planet/civ_energy.rs:239` → `src/planet/civ.rs:164`、`src/planet/war.rs:491`、`src/planet/debug.rs:93` | 否 |
| `settlement_cr` | `Array2d<f32>` | 5×5 核拥挤度 0..1 | `src/planet/civ_energy.rs:14-24` → `:150-152`、`src/planet/civ.rs:24,243` | 是 |
| `biomass_consumption` | `Array2d<f32>` | 定居点生物质消费 [Mt] | `src/planet/biome.rs:334-362` → `:158`、`src/planet/achivement.rs:181-188` | 否 |
| `war_counter` / `war_target_settlements` | `FnvHashMap<u32,u32>` / `HashMap<AnimalId,(f32,Coords)>` | 战争定居点计数、战争目标 | `src/planet/tile_event.rs:149`、`src/planet/war.rs:264-299` → `src/planet/event.rs:131`、`src/planet/war.rs:258` | 否 |
| `new_achievements` | `FnvHashSet<Achivement>` | 本周期新解锁成就 | `src/planet/tile_event.rs:103`、`src/planet/war.rs:71`、`src/planet/exodus.rs:120` → 成就系统 | 否 |
| `animal_evolution_table` | `AnimalEvolutionTable` | `evolve_from` 反向加权表 | `src/planet/sim.rs:198-240` → `src/planet/animal.rs:123` | 否 |

### A.3 其他核心结构

| 结构 | 字段 | 位置 | 说明 |
|---|---|---|---|
| `Animal` | `id: AnimalId`、`n: f32`、`evo_exp: f32` | `src/planet/defs.rs:288-293` | `n` 为 0..1 占位；`evo_exp` ≥100 触发演化 |
| `Settlement` | `id: AnimalId`、`age: CivilizationAge`、`pop: f32`、`tech_exp: f32`、`str: f32`、`biomass_consumption: f32`、`state: SettlementState`、`kind: SettlementKind`、`since_state_changed: u16` | `src/planet/defs.rs:326-336` | 复制文明身份 + 本地状态 |
| `Civilization` | `name: Option<String>`、`most_advanced_age`、`total_pop: f32`、`total_settlement: [u32; 6]`、`total_energy_consumption: [f32; 6]`、`civ_control: CivControl` | `src/planet/defs.rs:296-304` | 键为 `AnimalId`，`current_age()` 取最高有定居点的时代（`src/planet/civ.rs:504-515`） |
| `CivControl` | `pop_growth: i16`、`tech_development: i16`、`aggressiveness: i16`、`energy_weight: BTreeMap<EnergySource,u8>` | `src/planet/defs.rs:307-312` | 默认 100；UI 滑条直接绑定 |
| `Building` | `n: u32`、`control: BuildingControlValue` | `src/planet/mod.rs:97-116` | 太空建筑全局计数；`control` 含 `IncreaseRate(i32)` |
| `BuildingAttrs` | `power: f32`、`cost: f32`、`build_max: Option<u32>`、`effect: Option<BuildingEffect>`、`control: BuildingControl` | `src/planet/defs.rs:424-435` | `power>0` 发电、`<0` 耗电 |
| `BiomeAttrs` | `z: f32`、`albedo: f32`、`revaporization_ratio: f32`、`priority: u32`、`mean_transition_time: f32`、`requirements: BiomeRequirements`、`color: [u8;3]` | `src/planet/defs.rs:101-109` | `BiomeRequirements{temp:(°C,°C), rainfall, fertility, biomass}` |
| `AnimalAttr` | `size`、`cost`、`habitat`、`growth_speed`、`temp: (°C,°C)`、`settlement_effect`、`civ_prob`、`color`、`evolve_from: Vec<(AnimalId,f32)>` | `src/planet/defs.rs:238-254` | 来自 `*.animal.ron` |
| `StartParams` | `basics`、`size`、`difference_in_elevation`、`material`、`atmo: FnvHashMap<GasKind,f64>`、`water_volume`、`space_buildings`、`cycles_before_start`、`initial_conditions`、`height_table`、`target_sea_level`、`target_sea_area`、`height_map`、`initial_buried_carbon` | `src/planet/defs.rs:601-618` | 新星球全部输入 |
| `StartPlanet` | `id`、`habitability`、`radius:(f32,f32)`、`solar_constant`、`geothermal_power: Option`、`elevation`、`water_volume`、`nitrogen/oxygen/carbon_dioxide/argon: Option`、`initial_conditions`、`height_table`、`target_sea_level/target_sea_area`、`height_map`、`initial_buried_carbon` | `src/planet/defs.rs:1054-1084` | 区间经 `SymmetricalLinearDist` 采样 |
| `Params` | `sim: SimParams`、`event: EventParams`、`custom_planet`、`default_start_params`、`history: HistoryParams`、`biomes`、`structures`、`space_buildings`、`start_planets`、`animals`、`monitoring: MonitoringParams` | `src/planet/defs.rs:573-589` | 前 5 项来自 `planet.params.ron`，后 5 项由多文件资产合并（`#[serde(skip)]`） |
| `SaveFile` | `version: String`、`time: SavedTime`、`name: String`、`metadata: SaveFileMetadata`、`planet_data: Vec<u8>` | `src/saveload.rs:101-107` | 头部长度前缀布局见 `src/saveload.rs:128-143` |
| `SaveFileMetadata` | `debug_mode_enabled: bool`、`tutorial_state: Option<TutorialState>` | `src/saveload.rs:109-115` | 随存档头保存但不进 `Planet` |
| `HistoryParams` / `MonitoringParams` / `PlagueParams` | `max_record: usize`、`interval_cycles: u64` / `interval_cycles` + 4 阈值 / `w,w_manual,infectivity,distant_infectivity,lethality,infection_limit_cycles` | `src/planet/defs.rs:1049-1052,1098-1104,1003-1016` | 观测与事件参数 |

---

## B. 关键常量参数表

### B.1 代码常量

| 常量 | 值 | 位置 | 用途 |
|---|---|---|---|
| `TILE_SIZE` / `PIECE_SIZE` | 48.0 / 24.0 px | `src/planet/defs.rs:13-14` | 每格像素与角块尺寸 |
| `KELVIN_CELSIUS` | 273.15 | `src/planet/defs.rs:16` | RON 中 °C ↔ 内存 K |
| `RAINFALL_DURATION` | 360.0 | `src/planet/defs.rs:17` | 年 mm ↔ 日水汽换算（`src/planet/water.rs:84,119`） |
| `AnimalId` | `ArrayString<20>` | `src/planet/defs.rs:19` | 物种与文明 ID |
| `MOLECULAR_WEIGHT_N2/O2/CO2/ARGON` | 28.0 / 32.0 / 44.0 / 40.0 | `src/planet/atmo.rs:9-12` | 质量↔摩尔 |
| `CO2_CARBON_WEIGHT_RATIO` / `CO2_OXYGEN_WEIGHT_RATIO` | 44/12 / 44/32 | `src/planet/atmo.rs:14-15` | 碳循环化学计量 |
| `AEROSOL_EQUILIBRIUM_TARGET` | 1.0 | `src/planet/atmo.rs:26` | 气溶胶松弛目标（硬编码，覆盖 RON 同名项） |
| `STEFAN_BOLTZMANN_CONSTANT` | 5.670E-8 W/(m²·K⁴) | `src/planet/heat_transfer.rs:7` | 辐射出射 |
| `FERTILITY_MAX` / `FERTILITY_MIN` | 100.0 / 0.0 | `src/planet/biome.rs:9-10` | 肥力截断 |
| `MATERIAL_MAX` / `GENE_POINT_MAX` | 0.999e6 / 999.0 | `src/planet/resources.rs:4-5` | 资源上限 |
| `N_POINTS` | 64 | `src/overlay.rs:29` | 叠加层色阶 |
| `SETTLEMENT_STATE_UPDATE_INTERVAL_CYCLES` | 8 | `src/planet/civ.rs:12` | 状态评估间隔 |
| `SETTLEMENT_RANDOM_EVENT_INTERVAL_CYCLES` | 10 | `src/planet/civ.rs:13` | 随机事件轮盘周期 |
| `SETTLEMENT_STR_SUPPLY_INTERVAL_CYCLES` | 3 | `src/planet/war.rs:5` | 兵力补给/部队生成间隔 |
| `TROOP_STR_THRESHOLD` | 0.01 | `src/planet/war.rs:6` | 部队消亡阈值 |
| `CAUSE_EXODUS_INTERVAL_CYCLES` | 4 | `src/planet/exodus.rs:5` | 出埃及检查间隔 |
| `CHECK_ACHIVEMENT_INTERVAL_CYCLES` | 10 | `src/achivement_save.rs:23` | 成就检查间隔 |
| `ACHIVEMENT_NOTIFICATION_DURATION` | 5 s | `src/achivement_save.rs:25` | 成就提示时长 |
| `H_LEGEND_IMG` | 8 px | `src/ui/map.rs:16` | 图例渐变高度 |
| `BUILDING_BACKGROUND_SIZE` | (336, 48) | `src/ui/space_buildings.rs:14` | 太空建筑图标行尺寸 |
| `HELP_TOOLTIP_WIDTH` | 256.0 | `src/ui/mod.rs:41` | 帮助提示宽度 |
| `SLIDER_WIDTH` | 250.0 | `src/ui/control.rs:18` | 控制面板滑条宽 |
| `GLOBAL_DATA_FILE_NAME` | `"global.json"` | `src/manage_planet.rs:19` | 最近存档记录 |
| `CONF_FILE_NAME` | `"conf.toml"` | `src/conf.rs:9` | 配置文件名 |
| `SAVE_FILE_EXTENSION` | `"planet"` | `src/saveload.rs:12` | 存档扩展名 |
| `TUTORIAL_PLANET` | `"tutorial"` | `src/tutorial.rs:9` | 教程星球 ID |
| `CIVILIZEABLE` | `AtomicBool(true)` | `src/tutorial.rs:11` | 教程禁用自动文明化的全局开关 |
| `--num_threads` 默认值 | 4 | `src/main.rs:44` | rayon 与 Bevy 任务池线程数默认值 |

### B.2 `planet.params.ron` 关键参数（正文行号）

| 参数 | 值 | 行号 | 说明 |
|---|---|---|---|
| `mol_per_atm` | 1.85e+8 | `assets/planet.params.ron:3` | 1 atm 对应 10¹² mol 数 |
| `secs_per_cycle` | 86400 | `assets/planet.params.ron:4` | 1 周期 = 1 天 |
| `air_heat_cap` | 1000.0 J/(kg·K) | `assets/planet.params.ron:5` | 空气比热 |
| `land_surface_heat_cap` | 5.0e+6 J/(K·m²) | `assets/planet.params.ron:6` | 陆地表层热容 |
| `sea_heat_cap` | 4.0e+6 J/(K·m³) | `assets/planet.params.ron:7` | 海水体积热容 |
| `sea_surface_depth` | 10 m | `assets/planet.params.ron:8` | 海洋表层参与热容深度 |
| `sea_heat_transfer_layer_thickness` | 8 m | `assets/planet.params.ron:9` | 海气交换层厚上限 |
| `max_deep_sea_layer_thickness` | 300 m | `assets/planet.params.ron:10` | 深海层厚上限 |
| `latitude_insolation_table` | 10 点，0→0.315，π/2→0.131 | `assets/planet.params.ron:11-22` | 纬度日照权重 |
| `air_diffusion_factor` | 0.30 | `assets/planet.params.ron:23` | 大气四邻热扩散 |
| `sea_diffusion_factor` | 0.02 | `assets/planet.params.ron:24` | 海洋四邻扩散 |
| `n_loop_atmo_heat_calc` | 6 | `assets/planet.params.ron:25` | 大气温度子迭代数 |
| `cloud_albedo_table` | (0,0)(50,0.30)(100,0.80)(1000,0.92) | `assets/planet.params.ron:26-31` | 云量→反照率 |
| `aerosol_remaining_rate` | 0.9992 | `assets/planet.params.ron:32` | 气溶胶每周期留存 |
| `aerosol_cloud_table` | (0,10)(1,50)(2,70)(4,80)(8,100) | `assets/planet.params.ron:34-40` | 气溶胶→云量 % |
| `co2_green_house_effect_table` | (0,0)(1e-4,0.20)(0.01,0.40)(1,0.50)(80,0.75) | `assets/planet.params.ron:41-52` | pCO₂→温室系数 |
| `cloud_green_house_effect_table` | (0,0)(50,0.20)(100,0.40)(1000,0.90) | `assets/planet.params.ron:53-58` | 云量→温室系数 |
| `green_house_effect_height_decrease` | 8.0e-5 | `assets/planet.params.ron:59` | 海拔削弱系数 |
| `n_loop_vapor_calc` | 4 | `assets/planet.params.ron:60` | 水汽子迭代数 |
| `vapor_diffusion_factor` / `coeff_vapor_diffusion_adjust_by_h_diff` / `vapor_loss_ratio` | 0.03 / 0.04 / 0.005 | `assets/planet.params.ron:61-63` | 水汽扩散、地形阻滞、损失 |
| `ocean_vaporization_table` | (-10,0)(0,200)(20,1000)(40,4000)(90,5000) mm | `assets/planet.params.ron:64-70` | 海温→蒸发 |
| `drying_factors` | (24.0, 10.0) | `assets/planet.params.ron:71` | `humidity=rainfall-24×(T°C-10)` |
| `temperature_fertility_table` | -20→0，15–20→1.0，50→0 | `assets/planet.params.ron:72-83` | 温度肥力因子 |
| `humidity_fertility_table` | 0→0，1000–2000→1.0，12000→0 | `assets/planet.params.ron:84-95` | 湿度肥力因子 |
| `nitrogen_fertility_table` | 0→0，0.5–2→1.0 | `assets/planet.params.ron:96-102` | 氮分压肥力因子 |
| `max_biomass_fertility_table` | 0→0，60→10，100→16 kg/m² | `assets/planet.params.ron:111-121` | 肥力→生物量上限 |
| `max_biomass_factor_o2_table` | 0→0.2，0.15–0.3→1.0，2→0.2 | `assets/planet.params.ron:129-137` | O₂ 对生物量上限 |
| `max_biomass_pop_table` | 0→16，4000→8 | `assets/planet.params.ron:138-143` | 人口压制生物量 |
| `biomass_to_buried_carbon_ratio_o2/co2_table` | 见 §C.2 | `assets/planet.params.ron:157-176` | 碳埋藏比例 |
| `sea_biomass_factor` | 0.05 | `assets/planet.params.ron:178` | 海洋生物量系数 |
| `ice_thickness_of_ice_sheet` / `ice_melting_temp` / `ice_melting_height_per_temp` | 2.0 m / 260 K / 0.8 m/K | `assets/planet.params.ron:179-181` | 冰盖与融冰 |
| `animal_sim_interval` / `animal_extinction_threshold` / `animal_growth_speed` / `animal_growth_speed_max` | 5 / 0.04 / 0.01 / 0.2 | `assets/planet.params.ron:199-202` | 动物基础 |
| `animal_cap_max_biomass` / `animal_cap_max_fertility` | 12.5 / 30.0 | `assets/planet.params.ron:203-204` | 承载力分母 |
| `coef_animal_fisson_a/b` / `coef_animal_kill_by_congestion_a/b` | 0.7/0.6 / 0.02/0.65 | `assets/planet.params.ron:208-211` | 分裂/致死系数 |
| `livable_oxygen_range` | (0.05,0.50),(0.14,0.45),(0.16,0.45) | `assets/planet.params.ron:213` | 三体型 O₂ 区间 |
| `coef_gene_point_income` | 3,000,000 | `assets/planet.params.ron:214` | 基因点收入 `sqrt(biomass/coef)` |
| `needed_evo_exp_to_evolve` / `base_evolution_prob` / `base_civ_prob` | 100 / 0.01 / 0.0006 | `assets/planet.params.ron:215-217` | 演化与文明 |
| `civ_prob_factor_by_existing_civs` | (0.25,0.125,0.0625,0,0,0) | `assets/planet.params.ron:219` | 已有文明压制新文明 |
| `settlement_init_pop` / `settlement_max_pop` | (1,5,10,30,40,40) / (16,120,400,3200,4000,5200) | `assets/planet.params.ron:221-222` | 六时代人口 |
| `civ_temp_bonus` | (0,1.5,3,4.5,6,7.5) °C | `assets/planet.params.ron:224` | 时代温度宽容 |
| `settlement_state_changeable_cycles` / `settlement_biomass_decrease_threshold` / `settlement_deserted_by_biomass_factor` | 50 / -0.02 / 20 | `assets/planet.params.ron:225-227` | 状态机 |
| `settlement_state_change_weight_table` 等 3 张 4×4 表 | 见 RON | `assets/planet.params.ron:228-246` | 马尔可夫转移权重（第 2 张受 Bug 影响不生效） |
| `settlement_spread_interval_cycles` / `base_settlement_spreading_prob` / `base_settlement_spreading_threshold` | 7 / 0.05 / 0.67 | `assets/planet.params.ron:247-250` | 扩张 |
| `technology_propagation_prob` / `settlement_extinction_threshold` | 0.2 / 0.5 | `assets/planet.params.ron:251-252` | 科技传播/灭绝 |
| `energy_demand_per_pop` | (10,33,66,170,340,420) GJ | `assets/planet.params.ron:253` | 六时代人均能耗 |
| `biomass_energy_factor` | 40000 GJ/Mt | `assets/planet.params.ron:254` | 生态冲击→生物量 |
| `advance_tech_interval_cycles` / `base_tech_exp` / `tech_exp_evolution` | 5 / 0.05 / (150,200,300,500,800) | `assets/planet.params.ron:256-261` | 科技 |
| `table_rainfall_hydro` | (0,0)(1000,2e-7)(2000,4e-7) GJ/m² | `assets/planet.params.ron:262` | 降水→水能 |
| `available_geothermal_ratio` | 0.015 | `assets/planet.params.ron:263` | 可采地热比例 |
| `table_solar_constant_wind_solar` | (0,0.3e-5)(1000,1e-5)(2000,2e-5) GJ/m² | `assets/planet.params.ron:264` | 太阳常数→风/光 |
| `buried_carbon_energy_threshold` / `n_tiles_fossil_fuel_mine` / `fossil_fuel_combustion_energy` / `available_fossil_fuel_ratio` | 200 Mt / 36 / 1e7 GJ/Mt / 0.005 | `assets/planet.params.ron:265-269` | 化石能源 |
| `energy_source_limit_by_age` / `energy_source_waste_by_age` / `energy_efficiency` / `energy_high_efficiency` | 6×6 矩阵 | `assets/planet.params.ron:272-297` | 能源矩阵 |
| `energy_efficiency_required` | (3.5,4.0,4.5,15,20,30) | `assets/planet.params.ron:305` | 定居点存续门槛 |
| `event.civilize_cost` / `tile_event_costs` | 300 / fire 100 材料、black_dust 50、aerosol 1、plague 1 基因点、volcanic 2000、solar_ray 5000 | `assets/planet.params.ron:316-324` | 工具成本 |
| `event.fire_burn_ratio` / `black_dust_cycles` / `aerosol_injection_cycles` / `solar_ray_cycles` | 0.2 / 1000 / 40 / 8 | `assets/planet.params.ron:325-372` | 事件参数 |
| `event.base_civil_war_prob` / `inter_species_war_prob` / `nuclear_war_prob` | 1e-4 / (0,0,2e-3,4e-3,4e-3,3e-3) / (0,0,0,0,2e-3,8e-5) | `assets/planet.params.ron:342-357` | 战争 |
| `custom_planet` | solar 500–2000、elev 1000–15000、water/nitrogen/co2 最大与默认百分比 | `assets/planet.params.ron:385-392` | 自定义星球范围 |
| `default_start_params` | radius 6.3e6、solar 1400、geo 3e13、size (128,64)、material 1000、水 5e17、150 周期 | `assets/planet.params.ron:394-415` | 默认开局 |
| `space_buildings` | 8 种太空建筑（power/cost/build_max/effect/control） | `assets/planet.params.ron:424-469` | 戴森群 +1000、轨道镜 `AdjustSolarPower` 等 |
| `monitoring` | 100 周期；313.15 K / 273.15 K / 0.15 atm / 150 ppm | `assets/planet.params.ron:470-476` | 告警阈值 |
| `default.conf.toml` | 自动存档 1000 周期、保留 5+5、刷新 medium、慢/中速 250/100 ms、报告寿命 10000 | `assets/default.conf.toml:1-20` | 玩家配置默认值 |

---

## C. 算法伪代码 / 公式

### C.1 单周期大气温度迭代（`src/planet/heat_transfer.rs:48-102`）

```text
G = clamp( interp(co2_greenhouse_table, atm * mole_ratio[CO2])
         + interp(cloud_greenhouse_table, cloud_amount), 0, 1 )
cloud_albedo = interp(cloud_albedo_table, cloud_amount)
albedo[p]   = sqrt( biome_albedo[biome[p]]^2 + cloud_albedo^2 )
air_heat_cap_per_tile = total_atmo_mass / (w*h) * air_heat_cap * 1e9
C_atmo[p]  = air_heat_cap_per_tile + (Ocean ? sea_heat_cap * sea_surface_depth : land_surface_heat_cap) * tile_area
C_sea[p]   = sea_heat_cap * clamp(-height_above_sea[p] - sea_surface_depth, 0, max_deep_layer) * tile_area

dt = secs_per_cycle / n_loop_atmo_heat_calc
for loop in 0..n_loop_atmo_heat_calc:
    parallel for each tile p:                    # 写 atemp_new[p]，读 atemp[*]
        G_eff = G * max(0, 1 - height_decrease * max(height_above_sea[p], 0) * atm)
        inflow  = insolation[p] * (1 - albedo[p]) * tile_area + geothermal_power_per_tile
        outflow = sigma * atemp[p]^4 * tile_area * (1 - G_eff)
        adj_flow = sum_{4-neighbor q (wrap X)} 0.5 * air_diffusion_factor * air_heat_cap_per_tile * (atemp[q] - atemp[p])
        heat = C_atmo[p] * atemp[p] + (inflow - outflow) * dt + adj_flow + heater_heat(p)
        atemp_new[p] = heat / C_atmo[p]
    swap(atemp, atemp_new)

# 海洋内部扩散（并行，仅 sea_heat_cap>0 的格）
for each sea tile p:
    c = min(C_sea[p], C_sea[q]); flow = 0.5 * sea_diffusion_factor * c * (stemp[q] - stemp[p])
    sea_temp[p] = (C_sea[p]*stemp[p] + sum flow_q) / C_sea[p]
# 海气交换（串行）
for each sea tile p:
    d = min(sea_heat_transfer_layer_thickness, deep_layer_thickness[p])
    dQ = 0.25 * (sea_temp[p] - atemp[p]) * tile_area * d * sea_heat_cap
    atemp[p] += dQ / C_atmo[p];  sea_temp[p] -= dQ / C_sea[p]
```

### C.2 生物量—碳闭环与群系转移（`src/planet/biome.rs:112-265`）

```text
density_to_mass = tile_area * 1e-9                    # kg/m2 -> Mt
speed   = min(interp(biomass_growth_speed_atm_table, atm),
              interp(biomass_growth_speed_co2_table, pCO2))
burial  = min(interp(biomass_to_buried_carbon_ratio_o2_table, pO2),
              interp(biomass_to_buried_carbon_ratio_co2_table, pCO2))

for each tile p (parallel):
    max_density = min(
        interp(max_biomass_fertility_table, fertility[p]) * planet_O2_factor * (sea ? 0.05 : 1.0),
        interp(max_biomass_humidity_table, humidity[p]),
        max_by_population(p)                          # 本格定居点人口 + 8 邻 0.7 衰减
    )
    diff = max_density - biomass[p]
    if diff > 0 and speed > 0:
        delta = apply_control_value(base_increase_speed * speed, 0.9, state.forestation_speed)
    else:
        delta = diff * base_decrease_speed
    delta = max(delta - consumption[p] / density_to_mass, -biomass[p])
    if delta > 0 and domain[p] is Some: delta *= 0.24   # 定居点抑制增长
    diff_biomass[p] = delta

for each tile p (serial):
    carbon = density_to_mass * abs(delta)
    if delta > 0:  if atmo.remove_carbon(carbon): biomass[p] += delta   # CO2->C, 释放 O2
    else:
        atmo.release_carbon(carbon * (1 - burial))  # 氧化回大气
        biomass[p] += delta
        buried_carbon[p] += carbon * burial          # 地质封存

# 群系转移（每格并行）
if sea: next = (temp < sea_ice_temp) ? SeaIce : Ocean; P = 1/mean_transition_time[next]
elif ice >= 2.0: next = IceSheet (立即)
else:
    cur_prio = requirements_met(current) ? priority[current] : 0
    next = argmax_{b != current, priority[b] > cur_prio, requirements_met(b)} priority[b]
    P = (has Fire or NuclearExplosion event) ? 1.0 : (before_start ? 0.5 : 1/mean_transition_time[next])
if rng.bool(P): biome[p] = next
```

### C.3 文明能源分配（`src/planet/civ_energy.rs:114-284`）

```text
demand = settlement.pop * energy_demand_per_pop[age]
# 供给（GJ）
supply[SolarWind]       = (sum_{8-neighbors non-settlement} energy_wind_solar) * (1 - cr) + energy_wind_solar
supply[HydroGeothermal] = (sum_{8-neighbors} energy_hydro_geothermal) * (1 - cr) + energy_hydro_geothermal[p]
supply[FossilFuel]      = civ_sum.fossil_fuel_supply * (pop / civ.just_prev_total_pop)
supply[Gift]            = civ_sum.gift_supply * (pop / civ.just_prev_total_pop)
supply[Nuclear]         = demand * (age==Atomic ? clamp(0.2 + tech_exp,0,1)
                                   : age==EarlySpace ? 1.0 : 0.0)

# 高效档与普通档拆成候选 (src, eff, supply)，按 eff 降序
for src in [Gift, HydroGeothermal, Nuclear, FossilFuel, SolarWind]:
    if high_eff[age][src] > 0:
        he_cap = demand * high_efficiency_limit_by_demand[src] * weight[src]
        he = min(supply[src] * high_efficiency_limit_by_supply[src], he_cap)
        candidates.push((src, high_eff[age][src], he))
        candidates.push((src, eff[age][src], supply[src] - he))
    else: candidates.push((src, eff[age][src], supply[src]))
sort candidates by eff desc

# 贪心满足需求
consume[Biomass] = high_eff_biomass_supply;  remaining = demand - consume[Biomass]
for (src, eff, s) in candidates:
    limit = demand * energy_source_limit_by_age[age][src] * weight[src]
    a = min(limit - consume[src], s, remaining)
    consume[src] += a; remaining -= a; sum_eff += a / eff
consume[Biomass] += remaining
sum_eff += remaining / (eff[age][Biomass] * biomass_eff_factor(biome, biomass/fertility))
energy_eff[p] = demand / sum_eff
# 存续门槛：energy_eff[p] < energy_efficiency_required[age] -> Deserted
# 生态冲击
biomass_consumption = sum_src(energy_source_biomass_impact[src] * consume[src]) / 40000
# 化石：consume[FossilFuel] / fossil_fuel_combustion_energy -> 按 Top-36 格比例扣 buried_carbon，并 atmo.release_carbon(该质量)
```

### C.4 动物单格处理（`src/planet/animal.rs:44-187`）

```text
if no animal in slot: return
cap  = habitat_match ? biomass_or_fertility_factor * trapz(temp_range, 0, temp) * trapz(O2_range[size], 0, pO2) * settlement_effect : 0
ratio = n / cap;  dn = clamp(0.01 * ratio * (1 - ratio), -0.2, 0.2); n = min(n + dn, 1.0)
if n < 0.04: clear slot; return
cr = weighted_avg(5x5 kernel, same_species=1.0, competing_species=0.2, else 0)
if rng.bool(clamp(0.7 * (0.6 * n - cr), 0, 1)):
    candidates = 8-neighbors where can_overwrite && cap > 0.04
    if target: n /= 2; target.slot = copy(animal)
evo_exp += n
if evo_exp >= 100:
    evo_exp = 0
    if rng.bool(0.01 * state.animal_evolution/100): place evolved species in Chebyshev r<=2 with cap>0; return
    elif rng.bool(calc_civ_prob(...)) and domain[p] is None: civilize_animal(p)
if rng.bool(clamp(0.02 * (cr - 0.65), 0, 1)): clear slot; return
if rng.bool(0.2): move to random empty 8-neighbor with prob clamp(cap_dest/(cap+0.001),0,1)
```

### C.5 文明人口、科技与扩张（`src/planet/civ.rs:54-312`）

```text
# 每周期
cap_base = settlement_max_pop[age] * planet_area_factor * trapz(temp_range + civ_temp_bonus[age], temp) * trapz(O2_range, pO2)
cap = match state:
    Growing  => cap_base
    Stable   => settlement.pop.min(cap_base) * uniform(0.95, 1.05)
    Declining|Deserted => settlement.pop * pop_factor_by_settlement_state[state]
dn = 0.001 * pop * (1 - pop / cap)
if dn > 0 and not blocked_by_tile_event: dn = apply_control_value(dn, 1.0, civ_control.pop_growth)
pop += dn
if pop < settlement_init_pop[age] * 0.5: destroy settlement

# 每 8 周期 update_state
if biomass_consumption > tile.biomass * density_to_mass * 20 or energy_eff < required[age]: state = Deserted
elif diff_biomass < -0.02 and state != Growing and since_state_changed >= 50:
    state = sample(weight_table[state])     # 注意 §REPORT 12 的 OnceLock 缺陷

# 每 5 周期 tech_exp
if state in {Growing, Stable} and pop > init_pop[age]:
    diff = 0.05 * sqrt(pop/init_pop[age]) * min(civ.total_pop / tech_exp_total_pop_factor[age], 2.0)
    diff = apply_control_value(diff, 1.0, civ_control.tech_development)
else: diff = -0.4
tech_exp += diff
if age < 5 and tech_exp > tech_exp_evolution[age]: age += 1; tech_exp = 0; state = Growing
elif age > 0 and tech_exp < -100: age -= 1; tech_exp = 0; state = Stable

# 每 7 周期 spread
P = clamp(0.05 * min(pop / settlement_spread_pop[age], 2.0), 0, 1); P = apply_control_value(P, 1.0, pop_growth_control)
if rng.bool(P):
    candidates = tiles in Chebyshev r<=2: habitat ok, no blocking event, structure None,
                 settlement_cr[q] < 0.67 * (fertility[q]/100) * cap_animal(q)
    also: same-civ lower-age neighboring settlements: with prob 0.2 set age to source age
    if candidate: place new Settlement{pop = init_pop[age], ..same age/id}
```

### C.6 公式速查

- 梯形隶属函数（`src/planet/misc.rs:52-78`）：令 `l = max-min`、`b = l/a`（`a=5.0`），`x≤min-b→0`；`x≤min+b→ x/(2b)-min/(2b)+0.5`；`x≤max-b→1`；`x≤max+b→ -x/(2b)+max/(2b)+0.5`；否则 0；结果 clamp 0..1。若 `min>max` 则区间退化为中点。
- 滑条混合（`src/planet/misc.rs:105-109`）：`value_out = value·(1-ratio) + value·ratio·(control/100)`，`control` 默认 100。
- 拥挤度（`src/planet/misc.rs:81-103`）：5×5 核（中心为 0 不计；内圈权重 2、外圈 1），`cr = Σ w_i·f(p_i) / Σ w_i`。
- 海平面（`src/planet/water.rs:38-66`）：求 `L` 使 `Σ_{h_p < L} (L - h_p)·tile_area = water_volume - ice_volume`，`L∈[0,10000]`，10 次二分，容差 10 m。
- 湿度（`src/planet/water.rs:122-126`）：`humidity = max(0, rainfall - 24·(temp°C - 10))`。
- 含水量/水汽（`src/planet/water.rs:81-126`）：海洋格 `vapor_new = interp(ocean_vaporization_table, temp)/360`；非海洋格 `vapor_new = vapor + Σ 0.5·d·max(vapor_adj-vapor,0) - vapor·0.005·(1-revaporization_ratio)`，其中 `d = 0.03/(1+0.04·max(h_adj-h,0))`；`rainfall = vapor·360`。
- 冬季积雪（`src/planet/water.rs:146-156`）：`a = rainfall + 0.1·(-(temp-273.15))`，`ice_limit = interp(ice_thickness_limit_table, a)`，`mass = rainfall·0.015`；`ice` 增至不超过 `ice_limit`；`ice_volume = Σ ice·tile_area`。
- 温室高度修正（`src/planet/heat_transfer.rs:61-66`）：`G_eff = G·max(0, 1 - 8e-5·max(h_above_sea,0)·atm)`。
- 初始温度（`src/planet/heat_transfer.rs:209-222`）：`T = ((1-α)·S·lat_factor / (σ·(1-G)))^{1/4}`。
- 基因点收入（`src/planet/mod.rs:165-166`）：`diff_gene_point = sqrt(sum_biomass / 3,000,000)`。
- 战争兵力基础值（`src/planet/war.rs:490-492`）：`str_max = pop × energy_eff × 0.01`；每 3 周期补至 `str += str_max × 0.3`（若已达上限则 `str *= garrison_rate`）。
- 战斗（`src/planet/war.rs:495-501`）：`d_def = offence_str × 0.02`、`d_off = defence_str × 0.02`；双方各扣；人口损失 `damage × 0.3`（`src/planet/tile_event.rs:145-148`）。
- 动物承载力（`src/planet/animal.rs:212-235`）：陆生 `clamp(biomass/12.5,0,1)`，海生 `clamp(fertility/30,0,1)`；乘温度/O₂ 梯形值（O₂ 区间按体型）；在定居点格再乘 `settlement_effect`。
- 文明起源概率（`src/planet/animal.rs:237-260`）：见 §C.4 注释与正文 §4.3。

---

## D. 端到端调用链

### D.1 主链：新建星球 → 第一帧模拟（完整版）

```text
[CLI/窗口]
main()                             src/main.rs:53-62
  Args::parse()                    src/main.rs:54  (--num_threads=4 默认)
  platform::init_rayon(num_threads) src/platform/native.rs:185-190
  App::new() + DefaultPlugins(裁剪 feature) + 14 个自定义插件   src/main.rs:79-113
  init_state::<GameState>() -> AssetLoading                     src/main.rs:99,116-122

[资产加载期]
AssetsPlugin: LoadingState::new(AssetLoading).continue_to_state(MainMenu)  src/assets.rs:40-51
  load_collection::<TranslationTexts/PlanetAssetCollection/UiAssets/BiomeTextures/StructureTextures/SoundEffectSources/MusicLists/Credits>
OnExit(AssetLoading):
  create_assets_list              src/assets.rs:182-411 (合并 Params, 生成图集布局)
  text_assets::set_text_global    src/text_assets.rs:96-136
  audio::set_music_list           src/main.rs:57
  load_conf -> Conf 资源          src/conf.rs:43-56
  load_global_data -> GlobalData  src/manage_planet.rs:96-112
  load_unlocked_achivement        src/achivement_save.rs:39-60
OnEnter(MainMenu): reset_save_state  src/manage_planet.rs:152-154

[新建]
UI new_planet::start -> ManagePlanet::New(StartParams)   src/ui/new_planet.rs:169-198
manage_planet 系统 (Update, before Draw, in ManagePlanetSystemSet)  src/manage_planet.rs:253-399
  ManagePlanet::New => Planet::new(start_params, &params)  src/planet/new.rs:6-119
     map_generator::generate(Perlin+SphereMapBuilder / height_map)  src/planet/map_generator.rs:16-38
     Atmosphere::new / Water::new / Resources::new / Stat::new
     locate_initial_buried_carbon                          src/planet/new.rs:122-153
     [target_sea_level/area] 二分 water_volume 调用 update_sea_level  src/planet/new.rs:48-79
     advance x3 + initial_conditions + heat_transfer::init_temp
     before_start=true; for 0..150 { advance }             src/planet/new.rs:100-110
     cycles=0; clear_history; material=0; record_stats    src/planet/new.rs:112-116
  Sim::new(&new_planet, &params)                           src/planet/sim.rs:79-130
  command.insert_resource(sim); insert/replace Planet
  ew_centering.send(...); ew_switch_planet.send_default(); next_game_state=Running  src/manage_planet.rs:382-398

[进入 Running]
OnEnter(Running):
  start_sim -> update_draw.update()                        src/manage_planet.rs:75-78,156-158
  setup_cursor (HoverTile 精灵, 隐藏)                      src/screen.rs:63-66,115-130
  map::update -> NeedUpdate=true                           src/ui/mod.rs:119, src/ui/map.rs:176-178
Update 帧:
  centering / on_resize (before Draw)                      src/screen.rs:67-72
  manage_planet (before Draw)                              src/manage_planet.rs:80-85
  toolbar (MainPanelsSystemSet, before UiWindows)          src/ui/mod.rs:125-131
  UiWindowsSystemSet (17 面板) -> 写 OccupiedScreenSpace   src/ui/mod.rs:132-155, src/ui/toolbar.rs:36-68
  update_hover_tile (after UiWindows) -> 更新 HoverTile    src/screen.rs:73-79,300-395
  mouse_event (after UpdateHoverTile) -> CursorAction      src/screen.rs:80-85,139-224
  DrawPlugin (GameSystemSet::Draw, run_if Running):
    update_layered_tex_map.pipe(spawn_map_textures)        src/draw.rs:74-85,109-220
    spawn_structure_textures / spawn_animal_textures / spawn_tile_animation_textures / spawn_overlay_meshes
  reset_update_draw.after(Draw)                            src/draw.rs:86,546-548
FixedUpdate:
  update: wos 检查 -> 若 SwitchPlanet 则 speed=Paused 且 planet.update -> 速度门控
          -> if advance_planet { debug::clear_logs; planet.advance(); planet.monitor();
               if cycles%1000==0 发 ManagePlanet::Save{auto:true} }
          -> 刷新率到点则 update_draw.update()              src/manage_planet.rs:160-245
  check_periodic (每 10 周期成就)                        src/achivement_save.rs:32-34
```

### D.2 玩家工具链（Build → 状态变更 → 渲染 → 存档）

1. `src/ui/toolbar.rs:269-275` 点击菜单项 → `CursorMode::Build(kind)`；
2. `src/screen.rs:206-214` 左键按下 → `CursorAction{p,_drag:false}`；
3. `src/action.rs:77-85` 校验 `buildable`+`placeable` → `planet.place(p, new_structure(kind), &mut sim, &params)`（`src/planet/action.rs:21-29`）→ 写 `Tile.structure`、扣 `res.material` → `planet.update`（`src/planet/mod.rs:154-167`）重算建筑/电力/太阳倍率 → `update_draw.update()`；
4. `src/draw.rs:222-315` 在 `GameSystemSet::Draw` 中仅对可见格重建建筑精灵 → `reset_update_draw`；
5. 下一周期 `planet.advance`（`src/planet/mod.rs:135-151`）的 `buildings::advance` 执行 `SprayToAtmo` 等效果，`sim_atmosphere`/`heat_transfer`/`biome` 依次使用；
6. 自动存档：`src/manage_planet.rs:227-232` 发 `ManagePlanet::Save{auto:true}` → `src/manage_planet.rs:307-320` → `saveload::save_to`（`src/saveload.rs:57-85`）→ `rmp_serde::to_vec(planet)` → `SaveFile::to_bytes` → `platform::write_savefile`（zstd level 3，`src/platform/native.rs:44-58`）→ `check_save_files_limit`（`src/saveload.rs:284-307`）。

### D.3 读档链

`ManagePlanet::Load{sub_dir_name,auto,n}`（`src/manage_planet.rs:321-345`）→ `saveload::load_from`（`src/saveload.rs:87-99`）→ `SaveFile::from_reader`（头 + metadata）→ `rmp_serde::from_slice::<Planet>` → `src/manage_planet.rs:382-398`：`Sim::new(&new_planet, &params)` → `command.insert_resource(sim)` → 替换 `Planet` → `Centering`、`SwitchPlanet`、`next_game_state.set(Running)`；`SwitchPlanet` 在下一次 `update` 中把速度置 Paused 并执行一次 `planet.update`（`:182-185`）。

---

## E. 证据锚点索引（符号 + 路径:行号，均已逐条核对存在）

| # | 符号 | 路径:行号 | 作用一句话 |
|---|---|---|---|
| 1 | `Args` | `src/main.rs:40-51` | CLI 参数（线程数/日志/launcher 端口） |
| 2 | `GLOBAL` 插件装配 | `src/main.rs:79-113` | `App::new()` 注册 14 个自定义插件 |
| 3 | `GameState` | `src/main.rs:116-122` | `AssetLoading/MainMenu/Running` |
| 4 | `GameSpeed` | `src/main.rs:124-131` | `Paused/Slow/Medium/Fast` |
| 5 | `GameSystemSet` | `src/main.rs:133-138` | `Draw/StartSim/UpdateHoverTile` |
| 6 | `GlobalData` | `src/manage_planet.rs:21-24` | 最近存档目录记录（global.json） |
| 7 | `ManagePlanet` | `src/manage_planet.rs:27-45` | New/Save/Load/Delete 事件 |
| 8 | `ManagePlanetPlugin` | `src/manage_planet.rs:63-93` | 各状态系统挂载点 |
| 9 | `update()`（节流） | `src/manage_planet.rs:160-245` | 真实时间门控推演与刷新 |
| 10 | `manage_planet()` | `src/manage_planet.rs:253-399` | 存档/读档/新建统一出口 |
| 11 | `Tile` | `src/planet/mod.rs:55-74` | 格点全部字段 |
| 12 | `Building` | `src/planet/mod.rs:97-116` | 太空建筑计数与控制值 |
| 13 | `Planet` | `src/planet/mod.rs:119-132` | 可序列化世界状态 |
| 14 | `Planet::advance` | `src/planet/mod.rs:135-151` | 12 阶段主流水线 |
| 15 | `Planet::update` | `src/planet/mod.rs:154-167` | 操作后重算（不推进） |
| 16 | `calc_longitude_latitude` | `src/planet/mod.rs:174-184` | 格坐标→经纬度 |
| 17 | `start_planet_to_start_params` | `src/planet/mod.rs:191-247` | 预置星球参数随机采样 |
| 18 | `Sim` | `src/planet/sim.rs:11-76` | 瞬态工作区（双缓冲场） |
| 19 | `Sim::new` | `src/planet/sim.rs:79-130` | 从 `Planet` 重建工作区 |
| 20 | `CoordsConverter` | `src/planet/sim.rs:146-157` | X 轴环绕坐标转换 |
| 21 | `CivSum` | `src/planet/sim.rs:159-196` | 每文明聚合缓存 |
| 22 | `AnimalEvolutionTable` | `src/planet/sim.rs:198-240` | 演化加权反向索引 |
| 23 | `TILE_SIZE` / `KELVIN_CELSIUS` / `RAINFALL_DURATION` | `src/planet/defs.rs:13-17` | 渲染/温度/降水常量 |
| 24 | `AnimalId` | `src/planet/defs.rs:19` | `ArrayString<20>` 物种 ID |
| 25 | `Biome` | `src/planet/defs.rs:72-88` | 10 群系枚举（repr u8） |
| 26 | `Structure` | `src/planet/defs.rs:146-160` | 设施/定居点枚举 + `kind()` |
| 27 | `TileEvent` | `src/planet/defs.rs:174-234` | 12 种格上事件 + `kind()` |
| 28 | `AnimalAttr` | `src/planet/defs.rs:238-258` | 动物 RON 结构 |
| 29 | `Animal` | `src/planet/defs.rs:288-293` | 物种存量 + 进化经验 |
| 30 | `Civilization` | `src/planet/defs.rs:296-304` | 文明汇总状态 |
| 31 | `CivControl` | `src/planet/defs.rs:307-323` | 文明滑条控制值 |
| 32 | `Settlement` | `src/planet/defs.rs:326-336` | 定居点本地状态 |
| 33 | `CivilizationAge` | `src/planet/defs.rs:342-354` | 六时代枚举与 `LEN` |
| 34 | `EnergySource` | `src/planet/defs.rs:386-397` | 六种能源 |
| 35 | `GasKind` | `src/planet/defs.rs:416-421` | 四种气体 |
| 36 | `BuildingAttrs` | `src/planet/defs.rs:424-435` | 建筑参数与效果 |
| 37 | `SpaceBuildingKind` | `src/planet/defs.rs:447-460` | 8 种太空建筑 |
| 38 | `BuildingEffect` | `src/planet/defs.rs:480-517` | 10 种建筑效果 |
| 39 | `PlanetEvent` | `src/planet/defs.rs:524-535` | 4 种进行中事件 |
| 40 | `Params` | `src/planet/defs.rs:573-598` | 参数总容器与查表访问 |
| 41 | `StartParams` | `src/planet/defs.rs:601-626` | 新星球输入 |
| 42 | `SimParams` | `src/planet/defs.rs:630-882` | 物理/生态/文明参数 |
| 43 | `EventParams` | `src/planet/defs.rs:885-1000` | 事件参数 |
| 44 | `Cost` | `src/planet/defs.rs:1018-1024` | 工具成本枚举（Power/Material/GenePoint） |
| 45 | `Atmosphere::remove_carbon` | `src/planet/atmo.rs:89-100` | CO₂→C + O₂ 化学计量 |
| 46 | `sim_atmosphere` | `src/planet/atmo.rs:118-141` | 摩尔比/分压/气溶胶/云量 |
| 47 | `STEFAN_BOLTZMANN_CONSTANT` | `src/planet/heat_transfer.rs:7` | σ 常数 |
| 48 | `heat_transfer::advance` | `src/planet/heat_transfer.rs:9-175` | 温度、反照率、海洋与海气交换 |
| 49 | `greenhouse_effect` | `src/planet/heat_transfer.rs:183-192` | CO₂+云温室合成 |
| 50 | `init_temp` | `src/planet/heat_transfer.rs:209-222` | 辐射平衡初始温度 |
| 51 | `Water` | `src/planet/water.rs:8-30` | 水体积/海平面/冰体积 |
| 52 | `update_sea_level` | `src/planet/water.rs:38-66` | 海平面二分与海陆切换 |
| 53 | `advance_rainfall_calc` | `src/planet/water.rs:68-129` | 水汽扩散/降雨/湿度 |
| 54 | `snow_calc` | `src/planet/water.rs:131-162` | 融雪/积雪/冰储量 |
| 55 | `sim_biome` | `src/planet/biome.rs:12-192` | 肥力→生物量→碳交换 |
| 56 | `process_biome_transition` | `src/planet/biome.rs:194-265` | 群系迟滞相变 |
| 57 | `calc_tile_max_biomass_density` | `src/planet/biome.rs:284-325` | 生物量上限 |
| 58 | `sim_animal` / `process_each_animal` | `src/planet/animal.rs:19-42,44-187` | 动物生命周期 |
| 59 | `calc_cap` / `calc_cap_by_atmo_temp` | `src/planet/animal.rs:189-235` | 承载力 |
| 60 | `calc_civ_prob` | `src/planet/animal.rs:237-260` | 文明起源概率 |
| 61 | `sim_civs` | `src/planet/civ.rs:15-146` | 文明主循环 |
| 62 | `update_state` | `src/planet/civ.rs:148-203` | 定居点状态机（含 OnceLock 缺陷） |
| 63 | `spread_settlement` | `src/planet/civ.rs:205-265` | 扩张与科技传播 |
| 64 | `tech_exp` | `src/planet/civ.rs:267-312` | 科技经验与升/降代 |
| 65 | `civilize_animal` | `src/planet/civ.rs:407-444` | 动物文明化并放置首城 |
| 66 | `update_civ_energy` | `src/planet/civ_energy.rs:8-88` | 文明域/拥挤/能源源/swarm 缓存 |
| 67 | `update_civ_domain` | `src/planet/civ_energy.rs:90-112` | 定居点 8 邻归属 |
| 68 | `process_settlement_energy` | `src/planet/civ_energy.rs:114-284` | 能源分配与效率 |
| 69 | `consume_buried_carbon` | `src/planet/civ_energy.rs:286-303` | 化石耗碳释放 CO₂ |
| 70 | `tile_event::advance` | `src/planet/tile_event.rs:41-183` | 逐格事件/载具/部队推进 |
| 71 | `cause_tile_event` | `src/planet/tile_event.rs:185-225` | 玩家/随机触发格事件 |
| 72 | `advance_vehicle` | `src/planet/tile_event.rs:227-337` | 载具移动与殖民 |
| 73 | `buildings::update` / `advance` | `src/planet/buildings.rs:29-99` | 建筑统计与效果 |
| 74 | `update_working_buildings` | `src/planet/buildings.rs:134-155` | 全图建筑计数 |
| 75 | `Events` | `src/planet/event.rs:5-63` | 进行中事件容器与查询 |
| 76 | `event::advance` | `src/planet/event.rs:72-145` | 事件分发与结束判定 |
| 77 | `cause_war_random` | `src/planet/war.rs:8-118` | 内战/物种战/核战发起 |
| 78 | `spawn_troops` / `advance_troops` | `src/planet/war.rs:210-241,350-488` | 部队生成与移动/合并 |
| 79 | `exec_combat` | `src/planet/war.rs:495-501` | 线性回合战斗 |
| 80 | `sim_settlement_str` | `src/planet/war.rs:192-208` | 兵力补给 |
| 81 | `sim_plague` | `src/planet/plague.rs:39-155` | 瘟疫致死/传播/治愈 |
| 82 | `sim_decadence` | `src/planet/decadence.rs:83-160` | 颓废状态与传播 |
| 83 | `sim_exodus` / `cause_exodus` | `src/planet/exodus.rs:7-50,52-130` | 出埃及倒计时与触发 |
| 84 | `advance_geological_event` | `src/planet/geological_event.rs:3-39` | 火山概率与推进 |
| 85 | `Planet::new` | `src/planet/new.rs:6-119` | 新星球生成与预热 |
| 86 | `map_generator::generate` | `src/planet/map_generator.rs:16-38` | 球面噪声高度图 |
| 87 | `linear_interpolation` / `bisection` | `src/planet/misc.rs:4-27,29-50` | 通用插值/二分 |
| 88 | `range_to_livability_trapezoid` | `src/planet/misc.rs:52-78` | 梯形适宜度 |
| 89 | `calc_congestion_rate` | `src/planet/misc.rs:89-103` | 5×5 拥挤度 |
| 90 | `apply_control_value` | `src/planet/misc.rs:105-109` | 滑条混合公式 |
| 91 | `ConstantDist::sample` | `src/planet/misc.rs:118-122` | 区间写错的随机分布（坑） |
| 92 | `Resources` | `src/planet/resources.rs:8-66` | 功率/材料/基因点 |
| 93 | `Requirement` | `src/planet/requirement.rs:5-108` | 条件枚举与检查 |
| 94 | `Stat` / `record_stats` | `src/planet/stat.rs:8-97` | 统计与历史环形缓冲 |
| 95 | `Reports` | `src/planet/report.rs:11-69` | 报告与持久告警 |
| 96 | `Achivement` / `check_achivements` | `src/planet/achivement.rs:10-59` | 成就枚举与检查 |
| 97 | `PlanetDebug` | `src/planet/debug.rs:109-182` | 调试工具 trait |
| 98 | `save_to` / `load_from` | `src/saveload.rs:57-99` | 存档/读档入口 |
| 99 | `SaveFile::to_bytes` / `from_reader` | `src/saveload.rs:128-188` | 二进制头 + 载荷布局 |
| 100 | `check_save_files_limit` | `src/saveload.rs:284-307` | 存档保留数淘汰 |
| 101 | `write_savefile`（native） | `src/platform/native.rs:44-58` | zstd level 3 写盘 |
| 102 | `init_rayon` | `src/platform/native.rs:185-190` | 全局 rayon 线程池 |
| 103 | `write_savefile`（wasm） | `src/platform/wasm.rs:27-44` | gzip+base64 写 localStorage |
| 104 | `DrawPlugin` | `src/draw.rs:67-93` | 渲染系统注册 |
| 105 | `UpdateDraw` | `src/draw.rs:12-40` | 重绘脏标记 |
| 106 | `update_layered_tex_map` | `src/draw.rs:109-148` | 每格可见群系层预计算 |
| 107 | `spawn_map_textures` | `src/draw.rs:150-220` | 角块地形精灵重建 |
| 108 | `corner_idx` | `src/draw.rs:532-544` | 角连通类型判定 |
| 109 | `CursorMode` | `src/screen.rs:33-45` | 十种工具模式 |
| 110 | `mouse_event` | `src/screen.rs:139-224` | 地图输入→CursorAction/Centering |
| 111 | `centering` | `src/screen.rs:226-298` | 相机/缩放/可见范围 |
| 112 | `update_hover_tile` | `src/screen.rs:300-395` | 悬停格与工具高亮 |
| 113 | `OccupiedScreenSpace` | `src/screen.rs:397-455` | UI 遮挡判定 |
| 114 | `OverlayLayerKind` | `src/overlay.rs:16-27` | 6 种叠加层 |
| 115 | `ColorMaterials::get` | `src/overlay.rs:38-106` | 标量→色阶映射 |
| 116 | `cursor_action` | `src/action.rs:32-146` | 工具→Planet API |
| 117 | `cursor_mode_lack_and_cost` | `src/action.rs:160-200` | 成本缺口计算 |
| 118 | `UiPlugin` / `WindowsOpenState` | `src/ui/mod.rs:44-106` | UI 插件与窗口状态 |
| 119 | `create_assets_list` | `src/assets.rs:182-411` | 资产→Params/图集 |
| 120 | `new_planet::start` | `src/ui/new_planet.rs:169-198` | 自定义星球参数换算与发事件 |
| 121 | `planet_control` / `civ_control` | `src/ui/control.rs:90-171,173-297` | 滑条面板 |
| 122 | `map_img` | `src/ui/map.rs:240-326` | 小地图逐像素配色 |
| 123 | `TutorialState` / `update_tutorial` | `src/tutorial.rs:13-90` | 教程状态机与 CIVILIZEABLE |
| 124 | `CHECK_ACHIVEMENT_INTERVAL_CYCLES` | `src/achivement_save.rs:23` | 成就检查间隔 |
| 125 | `help.rs` `todo!()` | `src/ui/help.rs:229` | `Cost::Power` 帮助渲染未实现 |

---

## F. 术语 / 枚举速查

- **周期（cycle）**：模拟最小步长，`secs_per_cycle = 86400` 秒（`assets/planet.params.ron:4`），即 1 天；`cycles` 从 `Planet::new` 结束时归零。
- **Mt（兆吨）**：10¹² g = 1 百万吨；气体质量、生物量总量、埋碳均以 Mt 计。**GJ**：能源消耗单位（`energy_demand_per_pop`、能源供给/消耗）。
- **atm**：气体分压/大气压单位；`mol_per_atm = 1.85e8`（单位 10¹² mol）。
- **tile_area**：每格球面面积 `4πR²/(w·h)`，默认半径 6.3e6 m、128×64 时约 6.09e10 m²（约 247 km 见方）。
- **Biome（10）**：`Rock(1)`, `IceSheet(2)`, `Desert(3)`, `Ocean(21)`, `SeaIce(22)`, `Grassland(41)`, `Tundra(42)`, `BorealForest(61)`, `TemperateForest(62)`, `TropicalRainforest(63)`。`is_sea()` 仅 `Ocean|SeaIce`；`is_land()` 为其余。
- **Structure（7）**：`OxygenGenerator`, `Rainmaker`, `FertilizationPlant`, `Heater`, `CarbonCapturer`, `GiftTower`, `Settlement(Settlement)`；`StructureKind::buildable_by_player()` 排除 Settlement。
- **SpaceBuildingKind（8）**：`FusionReactor`, `AsteroidMiningStation`, `DysonSwarmUnit`, `OrbitalMirror`, `IceImporter`, `NitrogenImporter`, `CarbonImporter`, `IonIrradiator`。
- **BuildingEffect（10）**：`ProduceMaterial`, `AdjustSolarPower`, `RemoveAtmo`, `SprayToAtmo`, `AddWater`, `Vapor`, `Heater`, `Fertilize`, `CaptureCarbonDioxide`, `SupplyEnergy`。
- **TileEvent（12）**：`Fire`, `BlackDust`, `AerosolInjection`, `Plague`, `Vehicle`, `Decadence`, `War`, `NuclearExplosion`, `Troop`, `Exodus`, `VolcanicEruption`, `SolarRay`。其中 `is_settlement_event()` = `War|Decadence|Plague|Exodus`。
- **PlanetEvent（4）**：`Plague(PlagueEvent)`, `Decadence(DecadenceEvent)`, `War(WarEvent)`, `Exodus(ExodusEvent)`；`WarKind` = `CivilWar | InterCity | InterSpecies(AnimalId, AnimalId) | NuclearWar`（`InterCity` 源码中未见使用 [归纳]）。
- **CivilizationAge（6）**：`Stone(0)`, `Bronze`, `Iron`, `Industrial`, `Atomic`, `EarlySpace(5)`。
- **SettlementState（4）**：`Growing`, `Stable`, `Declining`, `Deserted`；`SettlementKind（3）`：`Normal`, `Aquatic`, `Shelter`（仅 Normal 被使用 [归纳]）。
- **EnergySource（6）**：`Biomass`, `SolarWind`, `HydroGeothermal`, `FossilFuel`, `Nuclear`, `Gift`。
- **GasKind（4）**：`Oxygen`, `Nitrogen`, `CarbonDioxide`, `Argon`。
- **AnimalSize（3）**：`Small`, `Medium`, `Large`；`AnimalHabitat`：`Land`, `Sea`, `Biomes(Vec<Biome>)`。
- **Cost（3）**：`Power(f32, u32)`、`Material(f32)`、`GenePoint(f32)`。
- **Ingredient（`BuildingControl` / `BuildingControlValue`）**：`AlwaysEnabled`、`IncreaseRate(i32)`；`BuildingControl` 来自 RON，`BuildingControlValue` 存于运行时 `Building`。
- **OverlayLayerKind（7）**：`None`, `Height`, `AirTemperature`, `Rainfall`, `Fertility`, `Biomass`, `BuriedCarbon`；`ui::map::MapLayer（10）` 额外含 `Biome`, `Cities`, `Civilizations`, `Structures`。
- **CursorMode（10）**：`Normal`, `Demolition`, `Civilize`, `Build`, `TileEvent`, `SpawnAnimal`, `EditBiome`, `ChangeHeight`, `PlaceSettlement`, `CauseEvent`；`CauseEventKind`：`Decadence`, `CivilWar`, `NuclearExplsion`（原拼写如此）。
- **Requirement（8）**：`StructureBuilt`, `SpaceBuildingBuilt`, `BiomeTiles`, `PartialPressureHigherThan`, `AnimalTiles`, `Settlements`, `CivPopGrowthAdjust`, `OrbitalMirrorAdjust`。
- **Achivement**：`Grasslands/Forests/Animals/Civilize/GiantMirror/GreenPlanet`（1xx）、`MeltedIce/DesertGreening/ArtificialBlueSky/OceanParadise`（101–104）、`IndustrialRevolution/InterSpeciesWar/Pandemic/StepTowardEcumenopolis/MagicalEnergy/Exodus`（201–206）、`AbundantPower/LowCarbonDioxide/DestroyPlanet/DarkClouds/PlanetSculpting/Deforestation/HeavenlyFire/ThreeWayDeadlock`（301–308）。
- **TutorialStep（17 步）**：`Start(0..1) → Power → Fertilize → BuildOxygen → WaitOxygen → Carbon → Animal → Civilize → ControlCiv → OrbitalMirror → Complete(false/true)`（`src/tutorial.rs:130-148`）。
- **看板缩写**：AoS = Array of Structs；SoA = Struct of Arrays；EBM = Energy Balance Model；CDN/`CDist`（`tile-geom` 的切比雪夫距离迭代器）；`RNG` = 随机数发生器。

---

## G. 未验证项

1. **外部依赖**：`tile-geom`（git 未钉 rev，`Cargo.toml:56`）与 `bevy_asset_tar`（rev `f0b7266`，`Cargo.toml:55`）源码不可见；`Array2d` 内存布局、`CyclicMode::X` 边界语义、`SpiralIter`/`CDistRangeIter`/`Shape::Circle` 的具体顺序与复杂度、`addon_directories` 覆盖机制均未验证（报告中标 `[推断]`）。
2. **运行时验证**：未编译、未运行游戏；所有单周期耗时、内存占用（约 2–2.5 MB）、存档压缩后体积、Bevy 同帧 `FixedUpdate`/`Update` 实际先后顺序、wasm localStorage 容量限制均为静态推断。
3. **未逐行读取的非核心文件**：`src/ui/` 中 `main_menu.rs`、`saveload.rs`、`stat.rs`（80 行后）、`help.rs`（200 行前）、`reports.rs`、`tutorial.rs`、`debug_tools.rs`、`achivements.rs`、`preferences.rs`、`dialogs.rs`、`indicators.rs`、`tools_expander.rs`、`misc.rs`；`src/audio.rs`、`src/title_screen.rs`、`src/image_assets.rs`、`src/gz.rs`、`src/text.rs`、`src/tools.rs`、`src/platform/client.rs`；以及全部文案 TOML 与二进制素材。其调用入口通过 rg/调用点确认，但不保证内部细节无遗漏。
4. **数据表数值平衡**：`assets/planet.params.ron`、生物群系/建筑/动物/星球 RON 的数值均按原文引用，未做量纲一致性或平衡性演算；其中 `aerosol_equilibrium_target` 与 `fertility_increase_factor_from_nitrogen_table` 为无结构字段冗余项（serde 忽略）已确认存在，但未检查是否还有其他被忽略字段（未对 RON 全字段与 `SimParams` 逐项 diff）。
5. **代码缺陷清单**（报告 §12）为静态阅读发现，未通过运行复现：`src/planet/civ.rs:176-197` `OnceLock` 复用与选表反向、`src/planet/misc.rs:118-121` `ConstantDist` 零宽区间、`src/planet/tile_event.rs:162-167` 核爆碳释放缺乘数、`src/planet/resources.rs:48` 与 `src/ui/help.rs:229` 的 `todo!()`、`src/planet/heat_transfer.rs:141` NaN 哨兵、`src/planet/war.rs:500` 结束判定语义、`src/planet/civ.rs:270` `unwrap`、`achivement.rs` 对 `sim` 缓存的时序依赖。
6. **枚举/字段使用情况**：`SettlementKind::{Aquatic,Shelter}`、`WarKind::InterCity`、`plague::cause_plague_random` 为空、`SAVE_DIRS_LIMIT` 无消费点等结论基于 rg 检索；不排除通过宏或动态方式被引用。
7. **CI 与测试**：`.github/workflows/ci.yml:23-25` 执行 `cargo test`，但 `src/` 中无 `#[test]`/`#[cfg(test)]`，仓库根无 `tests/` 目录；未验证 CI 是否在远端实际通过。
8. **跨项目对照**：按任务纪律未访问其他 `repos/<id>` 目录，未做横向比较。

---

## H. 源码精读补充笔记与设计评注

### H.1 Bevy 在本项目中的真实角色

精读全部插件后可以确认：Bevy 被当作“带状态机、事件总线与 2D 精灵批处理的 Rust 应用框架”使用，而非 ECS 游戏逻辑框架。全部模拟状态集中在 `Planet`、`Sim`、`Params`、`Conf`、`SaveState`、`GlobalData`、`WindowsOpenState`、`OverlayLayerKind`、`CursorMode`、`DisplayOpts`、`UpdateDraw`、`OccupiedScreenSpace`、`InScreenTileRange`、`UiTextures`、`TextureHandles` 等十余个 Resource 中；真正的 ECS Component 只有渲染用的 `Sprite`（内置）、`Mesh2d`（内置）、`AnimatedTexture`（`src/draw.rs:49-55`）、`HoverTile`（`src/screen.rs:98-99`）与 `Camera2d`。System 之间靠 `Res/ResMut/EventReader/EventWriter/Query` 通信，排序全部用 `in_set` 与少量 `.before/.after` 表达。这种用法把“Bevy 的调度器 + 变更检测（`Res<Planet>::is_changed`）+ egui 集成 + 多平台窗口”当作免费基础设施，而避免了 ECS 在规则频繁变动的模拟逻辑中的样板成本，适合单人开发的模拟/沙盒项目参考。

### H.2 数值模型的两层结构：量纲真实 vs 响应查表

项目把“物理量纲”与“响应函数”刻意分开：`Tile`、`Sim`、`SimParams` 全部字段带真实单位（K、W/m²、J/K、kg/m²、Mt、m、%），热量计算用真实的斯蒂芬-玻尔兹曼定律与显热容；但所有二阶过程（对流、辐射强迫曲线、蒸发、肥力、生物量上限、碳埋藏比例、能源效率）都用 4–12 点的分段线性表近似。这样做的好处是：策划改一张表就能改变全球反馈强度，而不会破坏量纲自洽；调试时也能用真实物理直觉判断异常（例如把 `land_surface_heat_cap` 写大 10 倍会直接降低昼夜/季节振幅）。局限同样明显：表之间没有交叉校准机制，参数文件存在冗余字段与重复定义；没有季节循环（赤道与极地日照用固定纬度表，不随“天”变化），所以“一年”的体感完全来自 `RAINFALL_DURATION=360` 的降水统计而非天文季节；扩散是各向同性四邻，无法表达盛行风带与洋流。

### H.3 可维护性与代码组织的观察

正面：模拟层（`src/planet/`）对 Bevy 几乎零依赖，纯函数签名统一为 `(planet, sim, params)`，很适合单元测试与无头批处理；数据定义高度集中于 `defs.rs`，并大量用 `EnumDiscriminants`、`strum`、`serde_with` 减少样板；`misc.rs` 的插值与二分是全局复用的基础设施；`assets.rs` 对多文件资产的合并逻辑清晰地说明了“配置如何变成运行时参数”。负面：`defs.rs` 单个文件 1109 行、`SimParams` 110 多个字段，字段依赖关系只能靠注释理解；`Planet::advance` 的阶段顺序与 `Sim` 缓存的读写关系没有类型系统约束，只能靠调用约定；同一套枚举（如 `Structure`/`BuildingEffect`/`TileEvent`）在若干文件各自 `match`，新增变体时编译器可帮助穷尽检查，但业务上容易漏改（`src/ui/help.rs:229` 的 `todo!()` 就是因为只处理了部分 `Cost` 分支）；UI 面板直接 `ResMut<Planet>` 修改状态（如滑条、太空建筑），绕过了 `action.rs` 的统一入口，增加了“所有写路径是否都触发重算/重绘”的心智负担。此外，`src/planet/civ.rs` 用 `OnceLock` 缓存权重表、`src/planet/misc.rs` 的 `ConstantDist` 区间错误、`src/planet/tile_event.rs` 核爆碳释放缺乘数等，都说明“无测试 + 大函数 + 可调数据”的组合容易让静默错误长期存活。

### H.4 若复刻本项目，建议的验证与测试顺序

1. **纯函数单测**：`linear_interpolation` 端点/越界/单点、`bisection`、`range_to_livability_trapezoid`（含 `min>max` 退化）、`apply_control_value`（control=0/100/200）、`ConstantDist`/`SymmetricalLinearDist` 采样范围、`remove_carbon/release_carbon` 的 O₂/CO₂ 质量守恒；这些不需要完整世界即可验证，能直接捕获 §12 中两处已确认缺陷。
2. **无头（headless）单周期测试**：构造小的 `StartParams`（例如 16×8）运行 `Planet::new` 与 N 个 `advance`，断言守恒量（大气总质量+生物量碳+埋碳+海洋/生物碳在允许误差内、`0<=fertility<=100`、`n<=1`、`temp` 有限、`sea_temp` 在非海格为 NaN 的约定）、概率边界与无 panic；`Sim::new` 重建前后 `atemp/vapor` 的连续性。
3. **确定性测试**：给 `Sim` 注入可存档的种子，改用按 `(coords, cycle, stream_id)` 派生的 RNG，确保同一存档重放产生相同结果；并行闭包用确定性哈希而非线程 RNG。
4. **存档往返测试**：`save_to` 后 `load_from` 得到等价的 `Planet`（比较关键字段），并覆盖版本号、元数据、损坏文件（解码失败路径）、存档上限淘汰；校验 `SaveFile::from_reader(header_only=true)` 不读取载荷。
5. **数据 schema 校验测试**：加载 RON 时启用未知字段拒绝或对比 `SimParams` 字段集，捕获 `aerosol_equilibrium_target` 类漂移；校验所有枚举值、表长度≥2、表按 x 递增。
6. **配置与 UI 联动测试**：对每个 `Cost` 变体渲染帮助文本不 panic；对每个 `CursorMode` 检查成本校验存在；对 `BuildingEffect`/`TileEvent` 的每个变体至少有一条 simulate 路径与一条渲染路径。
