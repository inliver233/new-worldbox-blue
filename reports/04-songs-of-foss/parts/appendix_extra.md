## H. 生成阶段输入/输出与数据依赖明细（补充）

| 阶段（函数） | 读取 | 写入/修改 | 借用的暂存区 | 随机源 | 迭代/复杂度特征 |
|---|---|---|---|---|---|
| `gen-rocks.run` | `rock_type`、`plate`、`seed`、`is_land` | `rock_type`（陆地补 acid_volcanics）、`rock_layer` | 无 | `pcg_hash`（确定） | O(tile) |
| `gen-climate.run` → `climate-simulation.run_hex` | `elevation`、`is_land`、经纬度 | 65,536 气候格全部字段；随后 `cache_climate_data` 写 tile 的 `jan_*/jul_*` | 无（Lua 表） | 无 | O(256²) + 6 次平滑 + O(tile) 双线性 |
| `gen-initial-waterbodies`、`def-prelim-waterbodies` | `is_land` | `waterbody_id_by_tile`、`waterbodies`、perimeter、lowest_shore_tile | 无 | 无 | O(水体格 × 6) |
| `waterflow.run(world_gen)` | `elevation/true_elevation`、`is_land`、气候、临时质地 333/334/333 | `water_movement`、`snow`、`soil_moisture`（少量） | `tmp_float_1..4`、`tmp_bool_1` | 无 | O(N log N) 排序 + O(N×6) |
| `gen-parent-material.run` | 气候、`water_movement`、`rock_type`、`elevation`、偏置 `tmp_float_2/3`（=1） | `sand/silt/clay`、`mineral_richness` | 无 | 无 | O(tile) |
| `glacial-formation.run`（冰期 + 现代两趟） | 气候、`true_elevation`、`is_land`、`rock_type`、水体规模、`rng` | `ice`、`ice_age_ice`、`silt`、`mineral_richness` | `tmp_bool_1..2`、`tmp_float_2..5`、`tmp_int_1..4`、`carry_float_1` | `world.rng`（可 align） | 前沿扩散 + 25/10 轮冰流 + 融冰省 BFS（50 环） |
| `gen-dynamic-lakes.run` | 气候降水/湿度、`true_elevation`、`elevation`、水体 | 湖泊水体、`water_level`、`lake_open`、`is_land`、`water_movement` | `tmp_bool_1`、`tmp_float_2/3` | 无 | 多轮前沿推进 + 湖泊循环（每轮 `lake_divisor=20`） |
| `gen-rivers.run` | `water_movement`、`true_elevation`、`ice`、水体、湖出口 | `river/wetland` 水体、`source/drain`、`basin`、`water_movement` 清零 | `tmp_bool_1/2`、`tmp_int_1` | 无 | 10 阶段 BFS/路径行走，O(N log N) 排序 |
| `gen-volcanic-silt.run` | 火山活动格、`slope_retention_factor`、`rock-qualities` | `silt`、`mineral_richness` | `tmp_bool_1`、`tmp_int_1`、`carry_float_1` | `world.rng` | ≤35 轮随机扩散 |
| `gen-sand-dunes.run` | `rock_type`、气候、地形 | `sand`、`mineral_richness` | 多个 `tmp_*` | `world.rng` | 沙丘生长/修剪/扩散 |
| `thinning-silts.run` | `true_water_for_tile` | `silt`、`mineral_richness` | 无 | 无 | O(tile) |
| `gen-bedrock-buffer.run` | `sand/silt/clay/mineral_richness` | 同上（平滑扩散） | `tmp_int_1..4` | 无 | 100 轮 × O(陆地格 × 6) |
| `gen-sediment-load.run` | 气候、`water_movement`、地形、土壤、`soil_organics` | `soil_organics`、`sand/silt/clay`、矿物、水体 load | `tmp_bool_1`、`tmp_float_1..5`、`tmp_int_1..4` | 无 | 前沿多轮（按地形深度） |
| `weather_alluvial_texture.run` | 水体拓扑、`river_slope`、`water_level`（流量）、load | `wb.sand_load/silt_load/...`、`river_slope` | 无 | 无 | 按下游链长排序，O(#水体×#tile) |
| `gen-alluvial-soils.run` | 水体 load、`water_level`、`true_elevation`、`is_land` | `sand/silt/clay/mineral_richness` | `tmp_bool_1/2`、`tmp_float_1..4`、`tmp_int_1/2` | `world.rng` | 每水体 ≤20 环洪水扩张 |
| `recalc_waterflow` | 最终地形/土壤/水体 | `water_movement`、`jan/jul_water_movement`、`soil_moisture` | 同 `calculate-waterflow` | 无 | 3 次全量单趟 + 1 次土壤水 |

**说明**：上表“借用暂存区”一栏是读懂 `libsote` 阶段间隐式依赖的关键——同一个 `tmp_bool_1` 在不同阶段分别表示“未处理”“冰川种子”“已加入边界”“是否融冰格”等完全不同的语义，正确性完全依赖各阶段入口的 `fill_ffi_array` 与管线调用顺序（见 REPORT 第 12 章第 6 条）。

## I. 源码片段摘录（≤30 行/段）

### I.1 气候单格核心（`sote/game/climate/climate-simulation.lua:61-76` 与 `:175-182`）

```lua
local jan_temp_base -- C
local jul_temp_base -- C
local jan_rain_base -- mm
local jul_rain_base -- m
local lat = ut.latitude_degrees(y) -- degrees
local lat_rad = ut.latitude(y)
local hadley_influence = cell.hadley_influence -- 0 - 1
hadley_influence = math.sqrt(math.sqrt(hadley_influence))
local med_influence = cell.med_influence --  0 - 1
local land_in_cell = 1 - cell.water_fraction
local extra_deposit = 0.0
local rain_shadow_drying_impact_multiplier = math.max(0.0, 1.0 - cell.true_rain_shadow)
local itcz_jan_influence = cell.itcz_january * rain_shadow_drying_impact_multiplier -- 0 - 1
local itcz_jul_influence = cell.itcz_july * rain_shadow_drying_impact_multiplier --  0 - 1
-- ...
local cont_dryness = math.sqrt(cell.true_continentality)
jan_rain_base = jan_rain_base * (1.0 - math.min(0.9, cont_dryness))
jul_rain_base = jul_rain_base * (1.0 - math.min(0.9, cont_dryness))
-- For drying out areas based only on distance to sea
jan_rain_base = jan_rain_base * (1.0 - math.min(0.9, math.max(0, (cell.distance_to_sea - 10.0) / 75.0)))
jul_rain_base = jul_rain_base * (1.0 - math.min(0.9, math.max(0, (cell.distance_to_sea - 10.0) / 75.0)))
```

### I.2 湖泊蓄水/溢流核心（`sote/libsote/hydrology/gen-dynamic-lakes.lua:171-199` 摘录）

```lua
local function manage_expansion_and_drainage(wb, water_to_disburse)
	local lowest_shore_ti = wb.lowest_shore_tile
	local true_elevation_for_waterflow = world.true_elevation[lowest_shore_ti]
	local volume_to_fill = (true_elevation_for_waterflow - wb.water_level) * wb:size()
	if water_to_disburse < volume_to_fill then
		wb.water_level = wb.water_level + water_to_disburse / wb:size()
		return 0
	end
	water_to_disburse = water_to_disburse - volume_to_fill
	wb.water_level = true_elevation_for_waterflow
	local body_to_kill = nil
	local has_lower_neigh = false
	for i = 0, world:neighbors_count(lowest_shore_ti) - 1 do
		local nti = world.neighbors[lowest_shore_ti * 6 + i]
		local nwb = world:get_waterbody_by_tile(nti)
		if nwb and nwb.id == wb.id then goto cont_loop3 end
		local elevation_to_check = world.true_elevation[nti]
		if nwb and nwb.id > 0 then
			elevation_to_check = nwb.water_level
			if wb.water_level == nwb.water_level then
				body_to_kill = nwb
			end
		end
		if true_elevation_for_waterflow > elevation_to_check then
			has_lower_neigh = true
		end
		::cont_loop3::
	end
```

### I.3 决策概率链（`sote/game/ai/decide.lua:11-35` 摘录）

```lua
for _, decision in pairs(RAWS_MANAGER.decisions_characters_by_name) do
	local d = decision
	PROFILER:start_timer(d.name)
	if love.math.random() < d.base_probability then
		if d.pretrigger(character) then
			local fails = 0
			while fails < d.ai_targetting_attempts do
				local target, success = d.ai_target(character)
				if success then
					if d.clickable(character, target) then
						local secondary_target, secondary_success = d.ai_secondary_target(character, target)
						if secondary_success then
							if d.available(character, target, secondary_target) then
								if love.math.random() < d.ai_will_do(character, target, secondary_target) then
									d.effect(character, target, secondary_target)
									break
								end
							else goto CONTINUE end
						else goto CONTINUE end
					else goto CONTINUE end
				else goto CONTINUE end
				::CONTINUE::
				fails = fails + 1
			end
		end
	end
	PROFILER:end_timer(d.name)
end
```

## J. 作者注释与自述摘录（避坑证据）

| 注释/自述 | 位置 | 解读 |
|---|---|---|
| “don't ask me why” | `sote/game/climate/calculate-continentality.lua:113` | `true_continentality *= 2/3` 是经验标定，原作者自己也说不清；调整气候时不要把它当物理量 |
| “Don't evaporate big rivers — we don't want to kill our Niles!” | `sote/libsote/hydrology/calculate-waterflow.lua:292` | `>=6000` 的水流不蒸发是刻意的保河规则 |
| “TODO: use an actual min heap” | `sote/game/ai/pathfinding.lua:1` | 省份图 Dijkstra 的取最小仍是线性扫描 |
| “TODO: rewrite to ffi” | `sote/game/economy/production-and-consumption.lua:64` | 经济核心循环尚未迁到 FFI 数组，是运行期性能债 |
| “TODO: this file needs to be split up into smaller, more managable files.” | `sote/game/scenes/game/tile-inspector.lua:1` | UI 检查器巨型文件 |
| “TODO figure out beter way to keep character count lower” | `sote/game/society/pop-growth.lua:97` | 角色（个体 POP）数量膨胀是已知问题 |
| “suspicious, as it does not follow the pattern, but Demian seems to remember it was on purpose, to 'skew toward a specific outcome for silt'” | `sote/libsote/glaciation/glacial-formation.lua:680-682`（约） | 粉砂保留四档公式里有一项故意不按规律 |
| “odd thing to do, wiping out water movement that was calculated in 'calculate-waterflow'” | `sote/libsote/hydrology/open-issues.lua:20-25` | 湖泊扩展前把盐湖/咸水湖的 `water_movement` 清零，破坏了前一阶段结果（作者也困惑） |
| “the formula in the original is overriden by 0, for as yet unknown reasons” | `sote/libsote/hydrology/open-issues.lua:15-18` | `current_saturation` 恒 0，土壤入渗未考虑当前饱和度 |
| “the bias matrix was not finalized by the original author” | `sote/libsote/soils/open-issues.lua:8-10` | `gen-bias-matrix` 是占位函数（全 1），砂/黏偏置恒为中性 |
| “original repeats the previous threshold of 15000, which is probably a copy paste mistake” | `sote/libsote/soils/open-issues.lua:17-20` | `lowest_wetland_thresh` 取 1500（Demian 确认） |
| “the original code happily divides by zero if it chances on a flat piece of terrain” | `sote/libsote/glaciation/glacial-formation.lua:645`（约） | 粉砂坡度保留率对平地做了除零保护 |
| “In order to distinguish between the original comments and the new ones, the original ones are marked with --*” | `sote/libsote/glaciation/glacial-formation.lua:3`、`soils/gen-parent-material.lua:3` | 2024 年移植工作留下了原版注释与移植注释的区分约定 |
| “we want the game to be able to run on Linux”（README 路线图声称 Linux support 已完成） | `README.md`（“Version 0.5 (Alfheim)” 节） | 实际 `libsote.init()` 在非 Windows 直接失败（`sote/libsote/libsote.lua:157-160`），世界生成不可用 |
| “Includes the game part of the project, notably not including the original world generator” | `README.md` 首段 | 与仓库内 `libSOTE.dll` + `libsote/` 生成后处理管线并存不符，精确说法见 REPORT 第 0 章辨析 |
| “Ocean Currents - a static model was implemented for the purposes of world generation, will be revisited and improved in future updates” | `README.md`（“Version 0.2 (Niflheim)” 节） | Lua 版未找到洋流实现，可能仅存在于 C++ DLL 内部 |
| “Abandoned features” 清单 | `README.md`（“Abandoned features” 节） | 多人、Wiki、动物 POP 与迁徙、地图编辑器、边疆、Mac 支持均已放弃 |

## K. 精读文件清单速查（与 READING_LOG.md 对应）

| 文件 | 行数 | 阅读方式 | 主要收获 |
|---|---|---|---|
| `sote/main.lua` | 约 300 | 全文 | 入口、类注册、PROFILER、热键 |
| `sote/libsote/libsote.lua` | 420 | 全文 | 50 项 DLL 参数、FFI 内存保留、任务协议 |
| `sote/libsote/world-generator.lua` | 286 | 全文 | 阶段状态机、phase_02 顺序、CSV 覆盖 |
| `sote/libsote/world-allocator.lua` | 524 | 全文（分两段） | 高德堡多面体分配与邻接 |
| `sote/libsote/world.lua` | 760 | 全文 | SoA 字段表、高程排序、水体系接口 |
| `sote/libsote/post-tectonic.lua` | 32 | 全文 | 等高微扰消平 |
| `sote/game/scenes/world-gen.lua` | 420 | 全文 | 生成协程、预览键位、地图模式刷新 |
| `sote/game/scenes/world-loader.lua` | 501 | 全文（两段） | 四种加载路径、default PNG 协议 |
| `sote/game/entities/world.lua` | 775 | 全文（多段 Read） | 运行期容器、tick 分层、经度错峰 |
| `sote/game/entities/tile.lua` | 587 | 全文（多段 Read） | Tile 字段、立方球跨面邻接、球面距离 |
| `sote/game/climate/climate-simulation.lua` | 286 | 全文 | 气候合成公式与常量 |
| `sote/game/climate/utils.lua` | 196 | 全文 | 格网索引、经纬度、双线性采样与高程递减 |
| `sote/game/climate/calculate-continentality.lua` | 118 | 全文 | 双向扫描大陆度/雨影 |
| `sote/game/climate/calculate-distance-to-sea.lua` | 102 | 全文 | 多源 BFS 距海 |
| `sote/game/climate/calculate-saldo-based-zones.lua` | 68 | 全文 | 经向带移动 |
| `sote/game/climate/post-process-tile-data.lua` | 65 | 全文 | 5 点平滑、Hadley 抑制 |
| `sote/game/climate/koppen.lua` | 194 | 全文 | 两季柯本分类 |
| `sote/libsote/hydrology/calculate-waterflow.lua` | 522 | 全文 | 单格水量平衡、蒸发、汇流、土壤水 |
| `sote/libsote/hydrology/gen-dynamic-lakes.lua` | 428 | 全文 | 湖泊蓄水/溢流/合并 |
| `sote/libsote/hydrology/gen-rivers.lua` | 575 | 全文 | 河网 10 阶段 |
| `sote/libsote/hydrology/waterbody.lua` | 约 150 | 全文 | 水体类型与字段 |
| `sote/libsote/hydrology/gen-initial-waterbodies.lua`、`def-prelim-waterbodies.lua` | 约 40 / 18 | 全文 | 初始水体与分类 |
| `sote/libsote/glaciation/glacial-formation.lua` | 793 | 全文（三段） | 冰川两趟过程与粉砂保留 |
| `sote/libsote/glaciation/open-issues.lua` | 170 | 全文（两段） | 移植口径与温度档 |
| `sote/game/ecology/plant-simulation.lua` | 577 | 全文（两段） | 植被功能型乘子模型 |
| `sote/game/ecology/recalculate-biomes.lua` | 约 135 | 全文 | 群系有序匹配 |
| `sote/game/economy/diet-breadth-model.lua` | 393 | 全文（两段） | NPP、觅食资源、饮食广度模型 |
| `sote/game/ai/decide.lua`、`events.lua`、`pathfinding.lua` | 118 / 18 / 118 | 全文 | 概率决策链、自动事件、Dijkstra |
| `sote/game/world-gen/province-gen.lua`、`spawn-tribes.lua` | 586 / 约 290 | 全文（两段） | 省份生成、初始部落与扩张 |
| `sote/libsote/soils/gen-parent-material.lua`、`gen-sediment-load.lua`、`gen-alluvial-soils.lua` | 159 / 354 / 268 | 全文（分段） | 母质风化、泥沙搬运、冲积土 |
| `sote/libsote/soils/gen-bias-matrix.lua`、`thinning-silts.lua`、`gen-bedrock-buffer.lua`、`weather_alluvial_texture.lua`、`gen-volcanic-silt.lua`、`gen-sand-dunes.lua` | 70 / 30 / 98 / 135 / 118 / 373 | 全文或前 90 行 + 函数表 | 土壤各辅助阶段 |
| `sote/engine/bitser.lua` | 1018 | 分段 Read（编码/解码/API） | 类型标签、共享引用、协程分帧、类注册 |
| `sote/game/scenes/game.lua` | 2696 | 关键段 Read（init/update/draw/间隙/刷新） | 帧预算、加速、渲染、地图模式刷新 |
| `sote/game/scenes/game/planet-shader.lua`、`planet.lua`、`map-modes.lua` | 783 / 约 300 / 428 | 前 200 行 + 关键函数；注册表全文 | 行星着色器、网格、44 个地图模式 |
| `sote/game/raws/biomes-loader.lua`、`raws.lua`、`decisions.lua`、`events/template.lua` | 475 / 约 80 / 约 430 / 约 45 | 全文或字段契约段 | 数据驱动范式 |
| `sote/libsote/world-gen-utils.lua`、`heap-sort.lua`、`randomness.lua`、`rock-qualities.lua`、`rock-layers.lua`、`gen-rocks.lua` | 约 140 / 约 160 / 约 80 / 约 130 / 95 / 约 35 | 全文或函数段 | 公共工具、排序、RNG、岩石特性 |

