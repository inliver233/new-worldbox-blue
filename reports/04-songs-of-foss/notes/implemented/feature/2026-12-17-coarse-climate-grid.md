# Agent Note: 气候在 256×256 粗格网上一次性求解，tile 用双线性插值 + 高程递减采样

Status: implemented

## Problem

在约 100 万 tile 的球面上逐格求解气候（温度、降水、湿度、风速）成本高，而且相邻 tile 的气候几乎相同；同时运行期每月/每次查询都需要 O(1) 拿到任意 tile 的 1 月/7 月气候值。若把气候只存成“每格一个值”，又会丢失山地垂直递减与季节变化，需要额外的空间与时间插值方案。

## Decision

气候是**独立于 tile 的 256×256 等距圆柱格网上的标量场**，在生成期一次性求解，运行期只做采样：

- 格网大小 `WORLD.climate_grid_size = 256`（65,536 格，`sote/game/entities/world.lua:94`）；索引与经纬度换算全部集中在 `sote/game/climate/utils.lua:39-90`（`get_x_y`、`get_id`、`longitude`、`latitude`、`latitude_degrees`），x 方向环绕、y 方向截断（`:13-37`）。
- 管线顺序写在 `sote/game/climate/buffer-tile-data.lua:17-21` 的 `buf.run_hex(world)`：`reset-cell-data`（重建气候格并按经纬度做 tile→格映射）→ `calculate-grid-elevation`（格平均高程与 `water_fraction`）→ `calculate-distance-to-sea`（多源 BFS，`:3-101`）→ `calculate-saldo`（每经度列南北半球陆地加权盈余，`:8-35`）→ `calculate-saldo-based-zones`（Hadley 24°±10°、ITCZ 1 月 -8°±15° / 7 月 8°±15°、地中海 32°±8°，带中心按盈余偏移，`:9-67`）→ `calculate-continentality`（双向扫描大陆度与雨影并按 `sigmoid(±6·lat/90)^6` 加权融合，`:4-118`）→ `post-process-tile-data`（6 次 5 点平滑；Hadley 按大陆度抑制再 6 次平滑，`:4-64`）→ `climate-simulation.run_hex` 的 `simulate_climate`（常量在 `:4-33`，公式在 `:35-275`）。
- tile 采样：`ut.get_tile_lerp_factors(lat, lon)`（`utils.lua:124-152`）返回 4 个格与权重；`ut.get_climate_data(lat, lon, elevation)`（`:154-179`）对 1 月/7 月的温度与降水做双线性插值，再按 `TEMP_DELTA_PER_KM = 4.3` 做高程递减（`:168-171`）；`get_humidity_and_wind_speed`（`:181-196`）同理。
- 月内插值：`world:get_temperature_for(ti, month) = lerp(jan, jul, 1 - |month-6|/6)`，降水/湿度同式并截断 ≥0（`sote/libsote/world.lua:408-422`）。
- 求解结果在 `gen-climate.lua:3-6` 里通过 `world:cache_climate_data()`（`sote/libsote/world.lua:384-397`）写回每个 tile 的 `jan_rainfall/jan_temperature/jan_humidity/jan_wind_speed/jul_*` 八个 float 字段，供运行期 `Tile:get_climate_data()` 直接读取。
- 柯本分类仅作地图模式展示，`kopp.get_koppen`（`sote/game/climate/koppen.lua:57-190`）用 1/7 月值做两季近似，不参与模拟。

## Alternatives considered

- **每个 tile 直接算气候（与 `plant-simulation.lua:38-500` 同样在 Lua 表上逐格计算）** — 最强理由：无需粗格网与双线性代码，tile 级细节（例如 1 格宽的山谷）不会被抹平。否定原因：降水/温度管线包含 BFS、双向扫描、6 次平滑与十余个分段公式，在 100 万格上计算量约为 65,536 格的 15 倍；且气候本身是数千公里尺度的场，1 格差异没有意义；仓库另用 `TEMP_DELTA_PER_KM` 弥补山地垂直差异。
- **把气候做成运行时每 tick/每年重算的动态系统** — 最强理由：可以支持气候变化、玩家“上帝之手”改地形后的即时反馈。否定原因：代码中没有任何运行期重算气候的入口（`sote/game/entities/world.lua` 的月度管线不含气候调用），只有生成期 `run_hex` 与 `load_default`/`generate` 的 `climate-simulation.run()`（`sote/game/scenes/world-loader.lua:321-340`、`:438-455`）；`sote/libsote/world.lua:408-422` 暗示运行期把气候当作静态场做插值。此路线更像“未采用”，而非作者有记录的取舍。
- **在生成期保存 12 个月气候数组** — 最强理由：季节过渡更真实。否定原因：仓库只存 jan/jul 两套值，其余月份由 `lerp` 得到；12 套 float 会让 SoA 气候字段从 10 个增至 60 个，增加内存与传输；且原 C++ 版也以 1 月/7 月为端点（`sote_params` 里没有月份维度）。

## Consequences

- **收益**：气候计算集中于 65,536 格，生成期 O(256²) 级别；tile 读取气候是 O(1) 的四格插值；气候分量（距海、大陆度、雨影、ITCZ、Hadley、地中海）都是独立可调、可用地图模式单独查看的标量场（`sote/game/scenes/game/map-modes.lua:18-…` 的 `itcz`、`jan_rain`、`koppen` 等模式）。
- **代价与已知上限**：①运行期气候是静态的，除非重跑 `reset-cell-data` + `calculate-*` + `simulate_climate`；②粗格网分辨率与平滑迭代（6 次 5 点均值）会抹平小于 3–4 格（约 4.7° ≈ 500km）的细节；③两季近似使春秋季温度/降水为线性过渡，无法表达季风突变；④存在疑似缺陷：`calculate-grid-elevation.lua:29/38` 把 `cell.elevation` 覆盖赋值而非累加后又被 `update_climate_cells` 除以总格数（`:8`），`calculate-distance-to-sea.lua:84/92` 的 `top_cell/bottom_cell` 取错为右邻居；`climate-simulation.lua:73` 的 `extra_deposit = 0.0` 令地形抬升降水项无效；`AXIAL_TILT_TEMPERATURE_DEVIATION = 0.0`（`:6`）令轴向倾角项无效。这些在修改气候前必须先修/验证。
- **重访信号**：如果自研需要“气候随时间漂移”或“小地图高分辨率气候”，应把粗格网尺寸做成配置并评估是否直接在 tile 上求解（或两层嵌套格网）。
