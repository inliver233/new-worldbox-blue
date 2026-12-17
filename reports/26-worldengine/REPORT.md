# 26-worldengine 深度调研报告：WorldEngine

## 0. 元信息与仓库速览

- 项目 / 仓库 URL / 本地路径 / commit：WorldEngine（Mindwerks），https://github.com/Mindwerks/worldengine ，本地 `repos/26-worldengine`，commit `3b9113ecfad884cab4b32081d138a15e6262ada8`（2026-11-16T21:16:55+01:00，提交信息 “Drop Python 3.10, bump filelock to 4.2.10 (GHSA-v4x8-3wr5-3wq8)”）。本地仓库为单提交快照（`git log` 仅 1 条），无法追溯历史演化，只能以 CHANGELOG 与代码注释还原。
- 规模：仓库总计 80 个文件（不含 `.git`），其中 Python 文件 49 个；`worldengine/` 包内 Python 源码约 6227 行（`wc -l` 统计，含生成器代码 `World_pb2.py` 50 行）。目录结构：根目录主要目录 5 个（`bin`、`docs`、`manual`、`tests`、`worldengine`），`worldengine/` 下含 5 个子包（`cli`、`imex`、`model`、`protobuf`、`simulations`）。
- 版本与许可：`worldengine/version.py:1` 为 `0.20.0`；`LICENSE.txt` 与 `pyproject.toml:14` 为 MIT；`pyproject.toml:17` 标注 Development Status 4 - Beta。依赖：`PyPlatec==1.4.3`、`pypng>=0.20220715.0`、`numpy>=1.24.0`、`protobuf>=4.21.0`（`pyproject.toml:29-34`）；可选 `hdf5`（Cython + h5py）、`gdal`、`dev`（`pyproject.toml:36-64`）。要求 Python `>=3.11`（`pyproject.toml:15`），但 `README.md:57` 写“Python 3.9+ required”、`setup.py:31` 写 `>=3.10`，文档与构建配置不一致。
- 成熟度判断：活跃维护的“生成器工具”而非游戏引擎。CI 覆盖 Ubuntu/macOS/Windows × Python 3.11–3.14（`.github/workflows/ci.yml`），最近提交在 2026-11；但代码中遗留大量旧注释与半成品 TODO，且 Windows 上 PyPlatec 被测试标记为“known issues”（`tests/generation_test.py:15`、`tests/cli_test.py:43`）。
- 一句话定位：一个用 Python + NumPy（板块模拟外包给 C 扩展 PyPlatec）对行星做“科学化”离线生成的程序：按顺序跑板块、温度、降水、河流侵蚀、水文、湿度、Holdridge 生命带、冰盖，输出 `.world` 数据文件（protobuf/HDF5）与一组 PNG 地图（高程、降水、温度、生物群系、海洋、河流、卫星图、古地图、散点图等）。

## 1. 项目定位与架构总览

**设计目标**：“不是游戏式捷径，而是科学模拟”（`.github/copilot-instructions.md` 自述；`README.md:17` 宣称使用板块模拟、侵蚀、雨影、Holdridge 生命带）。定位是**离线世界生成库 + CLI**，不是实时模拟器：没有 tick 主循环、没有实体、没有玩家交互、没有多线程。它把世界表示为“一组等尺寸 2D numpy 图层”，供下游文明模拟器（README 提到 civs 项目、Java 端 WorldEngine-Java，见 `README.md:19,40`）或自己渲染使用。GUI 是外部独立项目（`README.md:52`），本仓库不含图形界面。

**顶层目录职责表**：

| 路径 | 职责 | 关键锚点 |
|---|---|---|
| `worldengine/cli/main.py` | argparse 入口、四个操作（world/plates/ancient_map/info/export）、参数校验、调用生成与绘图 | `main.py:37,276-764` |
| `worldengine/plates.py` | 板块阶段与总装配 `world_gen`；唯一引用 PyPlatec 的模块 | `plates.py:1-2,21-58,92-141` |
| `worldengine/generation.py` | 地形预处理（居中、边界下沉、噪声、海洋填充、阈值、海深）与后段管线编排 `generate_world` | `generation.py:22-270` |
| `worldengine/simulations/` | 9 个可插拔模拟器：temperature、precipitation、erosion、hydrology、irrigation、humidity、permeability、biome、icecap | 各文件 `execute(world, seed)` |
| `worldengine/model/world.py` | 核心数据模型 `World` / `Layer` / `LayerWithThresholds` / `LayerWithQuantiles`，protobuf 序列化与查询辅助 | `world.py:35-110,131-370` |
| `worldengine/step.py` | 生成深度开关 `Step`（plates / precipitations / full） | `step.py:1-53` |
| `worldengine/biome.py` | 41 个生物群系类、元类注册表、群组与名称↔索引映射 | `biome.py:13-38,102-264,271-284` |
| `worldengine/simplex.py` | 纯 NumPy 的 2D simplex 噪声移植（替代旧 `noise` C 扩展），逐位兼容 | `simplex.py:1-6,76-98` |
| `worldengine/astar.py` | A* 寻路，侵蚀模拟中用于绕行/接地路径 | `astar.py:52-136,203-231` |
| `worldengine/common.py` | 全局 verbose 开关、可分离核 `anti_alias`、`count_neighbours`、深度相等 `_equal` | `common.py:10-37,84-156,159-191` |
| `worldengine/draw.py`、`drawing_functions.py`、`image_io.py` | 图层→PNG 的配色/图案绘制，卫星图与古地图，pypng 封装 | `draw.py:380-494,817-832`；`drawing_functions.py:358-560`；`image_io.py:1-25` |
| `worldengine/hdf5_serialization.py` | 可选 HDF5 存取 | `hdf5_serialization.py:9-109,123-227` |
| `worldengine/imex/__init__.py` | 用 GDAL 把高程导出为任意栅格格式 | `imex/__init__.py:52-167` |
| `worldengine/World.proto`、`protobuf/World_pb2.py` | 默认 `.world` 序列化 schema 与生成代码 | `World.proto:1-116` |

**依赖方向**：`cli` → `plates` → `generation` → `simulations` → `model.world`；`model.world` 反向依赖 `biome`、`step`、`common` 与 `protobuf`；绘图层只读 `World` 的图层，不反向写回；`plates.py` 顶部注释明确“所有对 platec 的引用都要隔离在此，因为 Jython 下没有这个 C 扩展”（`plates.py:1-2`），但 `plates.py` 本身仍被 `generation.py` 反向 import 了多个工具函数（`generation.py` 通过 `plates.py` 暴露 `Step` 等），形成一个小环。

**一次典型运行的数据流/控制流**：`worldengine world -s 1 -n seed1` → `main()` 解析参数、`numpy.random.seed(seed)`（`cli/main.py:564-570`）→ `cli.generate_world` → `plates.world_gen` → `_plates_simulation` 调 `generate_plates_simulation` 拿 `(heightmap, platesmap)` 并构造 `World` → `center_land` → `add_noise_to_elevation`（用全局 RNG）→ 可选 `place_oceans_at_map_borders` → `initialize_ocean_and_thresholds` → `generation.generate_world` 依次执行 9 个模拟 → 回到 CLI 写 `.world`、画 ocean/precipitation/temperature/biome/elevation 等 PNG（`cli/main.py:80-114`）。

## 2. 核心模拟循环与时间调度

**不适用“实时 tick 主循环”**：WorldEngine 没有实体调度或游戏循环，整个“模拟”是一次性的分阶段批处理。唯一带迭代循环的是外部板块库：`plates.py:50-52` 在 `while platec.is_finished(p) == 0: platec.step(p)` 中推进，步数由 PyPlatec 内部状态决定；`cycle_count=2`（`plates.py:30`）是传给 `platec.create` 的“重排/再循环轮数”参数之一。其余阶段都是一次 `execute(world, seed)` 调用，顺序固定写死在 `generation.py:235-268`。

**阶段执行顺序与原因**：`generate_world(w, step)` 首先从 `w.seed` 用 `numpy.random.RandomState(w.seed)` 派生 100 个 32 位子种子，按固定槽位分给各模拟（`generation.py:218-233`），并注释“0.19.0 之后不得再改动这里的种子映射，以最大化种子兼容性”。随后：

1. `TemperatureSimulation`（`generation.py:235`）——依赖高程、海洋、山脉阈值；
2. `PrecipitationSimulation`（`:237`）——依赖温度图与世界曲线的 gamma 参数；
3. 若 `step.include_erosion` 为假则提前返回（`:239-240`）；
4. `ErosionSimulation`（`:241`）——改写高程、产出 river_map/lake_map，依赖降水图作为流量；
5. `WatermapSimulation`（`:245`）——随机撒雨滴累积地表水，依赖降水与高程（此时高程已被河流侵蚀改写）；
6. `IrrigationSimulation`（`:248`）——把海水对陆地的距离衰减影响算出来；
7. `HumiditySimulation`（`:249`）——组合降水与灌溉距离；
8. `PermeabilitySimulation`（`:251`）——纯噪声，与其它图层无关；
9. `BiomeSimulation`（`:253`）——用温度带 × 湿度分位查 Holdridge 表；
10. `IcecapSimulation`（`:268`）——用温度图与海洋图生成海冰厚度。

**分阶段开关与不一致点**：`Step` 只暴露三个布尔量 `include_precipitations / include_erosion / include_biome`（`step.py:7-12`）。`Step.get_by_name` 支持 `plates`、`precipitations`、`full`（`step.py:15-22`）；但 `Step.plates()` 实际把三个标志全部置 True（`step.py:42-50`），与 `Step.full()` 仅 `name` 不同，与 README/copilot 文档“plates 只跑板块模拟”的说明矛盾；并且 `generate_world` 从未读取 `include_biome`（`generation.py` 全文只检查 `include_precipitations` 与 `include_erosion`），`include_biome` 只在 CLI 决定是否输出 `_biome.png`（`cli/main.py:105`）。因此 `-t plates` 实际会跑完整个管线。真正只跑板块的入口是独立的 `worldengine plates` 操作（`cli/main.py:142-167,712-716`）。这些是真实的“半成品开关”，迁移时应重新设计而不是照抄。

**确定性机制**：需要复现的关键有三处——(a) 子种子映射固定（`generation.py:218-233`）；(b) 各模拟尽量自建 `RandomState(seed)`（temperature/precipitation/permeability/icecap，及水文的注释说明）；(c) CLI 在生成前设置全局 `numpy.random.seed(seed)`（`cli/main.py:570`），因为 `add_noise_to_elevation` 用 `numpy.random.randint(0, 4096)`（`plates.py:125-127`）、`World.random_land` 用全局 RNG（`world.py:395`）、古地图像素抖动也用全局 RNG（`drawing_functions.py:326`）。测试数据生成脚本特意注明“plate 模拟在不同平台结果不同，所以测试用离线固定数据而不是现场生成”（`tests/data/data_generator.py:7-9`）。因此“同种子 100% 可复现”（CHANGELOG 0.19 自述）只在相同平台、相同 PyPlatec/NumPy 版本下成立 `[归纳]`。

## 3. 世界生成与环境模拟

### 3.1 管线总览

```
PyPlatec(C) 板块模拟 ──► elevation, plates (uint16)
   │  center_land：按行/列和最小处 numpy.roll 平移，让海洋贴边
   │  add_noise_to_elevation：+ 8 octave simplex 噪声
   │  place_oceans_at_map_borders：边界 ocean_border 圈线性压低
   │  fill_ocean：从边界 ≤sea_level 的格子 8 邻域 BFS 洪泛，得 ocean 掩码
   │  thresholds：陆地上 top 10% 为 hill、top 3% 为 mountain
   │  harmonize_ocean + sea_depth
   ▼
Temperature ─► Precipitation ─► Erosion ─► Watermap ─► Irrigation ─► Humidity ─► Permeability ─► Biome ─► Icecap
```

### 3.2 板块阶段与地形预处理

- **板块模拟**（`plates.py:21-58`）：`generate_plates_simulation(seed, width, height, sea_level=0.65, erosion_period=60, folding_ratio=0.02, aggr_overlap_abs=1000000, aggr_overlap_rel=0.33, cycle_count=2, num_plates=10)` 调 `platec.create(...)`，迭代 `platec.step` 直到结束，返回 `get_heightmap` 与 `get_platesmap`。`plates.py:48` 注释“若要缩放到接近地球尺度，把高度图乘以 2000”。**注意**：PyPlatec 的 C 源码不在本仓库，板块运动、碰撞、俯冲、褶皱的具体公式与网格分辨率无法从本仓库验证（见第 14 章）；本仓库只做参数转发与后处理。CLI 默认 `-q 10`，校验 `[1,100]`（`cli/main.py:541-542`）。
- **居中陆地** `center_land(world)`（`generation.py:22-44`）：对 elevation 按行求和（axis=1）与按列求和（axis=0），分别取 `argmin` 的行/列，用 `numpy.roll` 把高程与板块图同步滚动，使海洋尽量落在边界；`latshift` 固定为 0（预留给纬度调整但未启用）。
- **高程叠加噪声** `add_noise_to_elevation`（`generation.py:68-74`）：`octaves=8`，`freq=16.0*octaves=128`，坐标 `x/freq*2, y/freq*2`，`snoise2(..., base=seed)`，值域约 `[-1,1]`（与板块高度图量级同一尺度）。`snoise2` 是 `simplex.py` 对 `noise` C 扩展的纯 NumPy float32 移植，带回归金值表（`simplex.py:1-6`；`tests/simplex_test.py:1-10`）。
- **边界下沉** `place_oceans_at_map_borders`（`generation.py:47-65`）：`ocean_border = int(min(30, max(width/5, height/5)))`，对四边宽度 `ocean_border` 的带内，将高程乘以 `i / ocean_border`（`i` 为距边界层数，最外圈乘 0）。它使地图边缘必然成为海洋，牺牲物理一致性换取“地图看起来完整”。
- **海洋洪泛** `fill_ocean`（`generation.py:77-100`）：收集边界上所有 `elevation <= sea_level`（默认 1.0）的单元格作为队列，向 8 邻域扩张并标记 `ocean=True`（只穿过 `<= sea_level` 的格子）。因此**与边界不连通的内陆洼地（低于海平面却被高地包围）不会被判为海洋**，而是留作“低于海平面的陆地” `[归纳]`；这与后续“depressions are still represented as land”的 CHANGELOG 0.19 描述一致（`CHANGELOG.md:12`）。
- **等级阈值** `initialize_ocean_and_thresholds`（`generation.py:103-118`）：`hl = find_threshold_f(e, 0.10)`（最高 10% 陆地标为 hill），`ml = find_threshold_f(e, 0.03)`（最高 3% 为 mountain），阈值列表 `[("sea", ocean_level), ("plain", hl), ("hill", ml), ("mountain", None)]`。`find_threshold_f`（`simulations/basic.py:47-85`）用 numpy 掩码数组做二分搜索：`masked_less_equal(mask, e).count()` 实际统计“严格大于 e 的未掩码元素数”，因此 `find_threshold_f(map, p)` 返回“恰有比例 p 的陆地高于该值”的分位阈值；默认搜索区间 `[-1000, 1000]`、精度 `mindist=0.005`，可传 `ocean` 掩码排除海洋。这套“按分位数定义地貌/气候带”的做法贯穿全项目。
- **海底平整** `harmonize_ocean`（`generation.py:121-136`）：`shallow_sea = ocean_level*0.85`，`midpoint = shallow_sea/2`；对浅海（`e < midpoint`）向 midpoint 压缩为 `midpoint - (midpoint-e)/5`，对深海（`midpoint < e < shallow_sea`）压缩为 `midpoint + (e-midpoint)/5`，把海底起伏缩小 5 倍。
- **海深** `sea_depth(world, sea_level)`（`generation.py:144-193`）：`next_land_dynamic` 用动态规划逐圈扩张，计算每个海洋格到最近陆地的切比雪夫距离（上限 `max_radius=5`，距陆超过 5 格记 -1）；原始深度 `sea_level - elevation` 按距离乘因子 `factors=[0.0,0.3,0.5,0.7,0.9]`（越远离陆越浅？见源码：`dist_to_next_land>0` 时乘 `factors[dist-1]`，紧邻陆地 factor 0.3），再 `anti_alias(result, 10)` 平滑 10 次，最后 min-max 归一化到 `[0,1]`。测试用 11×11 单岛固定期望矩阵锁死该结果（`tests/generation_test.py:43-201`）。

### 3.3 温度模拟（`simulations/temperature.py`）

- 输出定义：温度是单位化量（无量纲，`_calculate` 内部注释说明轨道参数与公式），阈值按陆地分位划分 `polar/alpine/boreal/cool/warm/subtropical/tropical` 七带（`temperature.py:14-27`）。默认分位数组 `temps=[0.874,0.765,0.594,0.439,0.366,0.124]`（`world.py:87`；`plates.py:66`），CLI 文档给出的 `--temps` 是“冷端比例” `.126/.235/...`，传入时取 `1-v` 转换（`cli/main.py:603-607`）。
- **轨道参数**（`temperature.py:37-66`）：`distance_to_sun ~ Normal(1.0, HWHM=0.12)`（以 `sigma = HWHM/1.1774` 换算，`HWHM * 1.8226` 处为半高），下限钳到 0.1 后**平方**（准备用平方反比定律，但实现是在最终公式里再除一次，见下）；`axial_tilt ~ Normal(0, 0.07/1.1774)`，钳到 `[-0.5,0.5]`（0.5 对应天王星式 90° 倾角）。
- **纬度因子**（`:73-81`）：`y_scaled = y/height - 0.5 ∈ [-0.5, 0.5]`；`latitude_factor = interp(y_scaled, [axial_tilt-0.5, axial_tilt, axial_tilt+0.5], [0,1,0], left=0, right=0)`。也就是说“最热纬度”随轴倾角在中心附近平移，极值线性衰减到 0。
- **噪声扰动**（`:68-88`）：`octaves=8, freq=16*8=128`，`n_scale=1024/height`（让同种子不同尺寸地图纹理尺度相近），左右环绕用 `snoise2(((x*n_scale)+width)/freq, y_sampled, ...)` 与左侧 `width/4` 区域线性混合，减少接缝。
- **温度公式**（`:90-95`）：
  - `temp = (latitude_factor * 12 + n * 1) / 13.0 / distance_to_sun`（其中 `distance_to_sun` 已被平方，即噪声/纬度温度再乘 `1/d²`；权重纬度 12 : 噪声 1）；
  - 海拔递减：`drop = (elevation - mountain_level) / 30`；`altitude_factor = 0.033 if elevation > mountain_level + 29 else 1.00 - drop`；仅当 `elevation > mountain_level` 时 `temp *= altitude_factor`。即从山线起每升高 1 单位线性降温 `1/30`，相对山线高出 29 单位以上时钳到 `0.033`（约山顶恒冷）。**代价**：以“山脉阈值”当参考高程而非海平面，会随地图分位数变化；`drop` 最大 30/30=1 对应因子 0，恰好与上限 29 衔接（`[归纳]`）。
- 后续阈值用 `find_threshold_f(t, world.temps[i], ocean)`（`temperature.py:18-27`），`World.is_temperature_*` 用 `< th` / `>= th` 判断（`world.py:508-553`）。温度图直接用于降水调制的 gamma 曲线、Holdridge 分类与冰盖。

### 3.4 降水模拟（`simulations/precipitation.py`）与“雨影”核查

- 值域：`_calculate` 返回 `[-1, 1]` 的降水量相对值（`:32` 文档字符串；`:107` 重归一化）。阈值 `low=find_threshold_f(pre, 0.75, ocean)`、`med=find_threshold_f(pre, 0.3, ocean)`（`:20-24`）。
- **计算步骤**（`:31-109`）：
  1. 自建 `RandomState(seed)` → `base`；
  2. `octaves=6, freq=64*6=384, n_scale=1024/height`，`snoise2((x*n_scale)/freq, (y*n_scale)/freq, octaves, base=base)`；
  3. 左右环绕：对 `x < width/4` 区域，用平移 `+width` 的采样 `wrapped` 与 `n` 按 `x/border` 权重混合（`:55-61`）；
  4. 将降水噪声与温度图分别 min-max 归一化到 `[0,1]` 得 `p, t`；
  5. **温度调制曲线**：`curve = t^gamma_curve * (1 - curve_offset) + curve_offset`，`precipitations = p * curve`；随后整体重归一化到 `[-1,1]`（`:99-107`）。源码长注释解释：这样避免低温端乘 0 导致过多 Polar Desert，`gamma_curve=1.25`、`curve_offset=0.2` 让曲线值域从 0.2 到 1；manual 也把它当作“让冷区最大持水量随温度下降”的 Holdridge 修正（`manual/biomes.rst:45-61`）。
- **“雨影效应”核查**：README（`README.md:17,214`）与 copilot 指南宣称“考虑了纬度与雨影效应”，但本文件**不读取高程、风向、山脉或海洋距离**，只用到噪声与温度图；全仓库 `rg -i "shadow|wind|rain"` 在 Python 源码中只匹配到卫星图光照阴影（`draw.py:43-46,467-494`）和一处河流注释“Using the wind and rainfall data”（`erosion.py:129`，实际只用降水）。结论：**当前版本没有实现地形雨影/焚风/盛行风**，这是文档与实现的显著不一致；若自研需要雨影，应作为独立“orographic precipitation”阶段自行补上 `[归纳]`。降水也没有随纬度（y）的显式梯度，除了温度曲线间接体现 `[归纳]`。
- 质量评估：`tests/draw_test.py` 用 blessed 图像逐像素比对降水图、温度图等（`draw_test.py:43-76`）；但没有降水/温度的数值正确性测试。

### 3.5 侵蚀与河流模拟（`simulations/erosion.py`）

这是一个五步的“降雨→汇流→河道→下切”流水线（`erosion.py:37-73`），复杂度大量依赖 Python 逐格循环：

1. **流向** `find_water_flow`（`:75-122`）：遍历 `x in range(width-1)`、`y in range(height-1)`，对每个格 `find_quick_path` 在 4 邻域（`DIR_NEIGHBORS = [N, E, S, W]`，`:18`）中找海拔最低的邻居（仅当更低），记录流向编码 `water_path[y,x]`（0=无流向，1=N,2=E,3=S,4=W，对应 `DIR_NEIGHBORS_CENTER`，`:19`）。`wrap=True` 时坐标用 `overflow` 取模环绕（`:24-25,109-112`）。
2. **河源提取** `river_sources`（`:124-173`）：对每个格子令 `water_flow[y,x] = precipitation[y,x]`；沿流向一路向下追溯，把当前格降水累加到下游 `water_flow`；当遇到**山地格**（`world.is_mountain`，即 `> mountain_level`）且累计流量 `>= RIVER_TH = 0.02`（`:21`）时，把它登记为河源；但河源之间距离 `<9` 格（`in_circle(9, ...)`）则跳过，避免源头扎堆。注释说明意图是“trickle→stream→river→sea”。
3. **选线** `river_flow`（`:175-279`）：从河源出发：若 4 邻格已属于某条已有河流，则把已有河流从该交点起的剩余路径拼到当前路径并返回（河网汇合，`:186-200`）；若到达海洋（`world.is_ocean`）结束；否则走 `find_quick_path` 最陡下降；若无更低邻格，则调 `findLowerElevation` 以半径 1..40 的同心圆寻找**圈内最低**的更低格（`:294-338`）：
   - 未发生环绕时用 `astar.PathFinder().find(elevation, current, lower)` 找接地路径（`:214-223`）；
   - 发生跨越地图边的环绕时（`:224-270`），按轴把目标移到对侧边缘、`path` 追加 `[nx, ny]` 环绕跳点再 A* 两次；若找不到则登记为湖泊。
   全都失败则把当前格加入 `lake_list` 并结束（`:272-274`）。
4. **河道侵蚀** `river_erosion`（`:340-379`）+ `cleanUpFlow`（`:281-292`）：
   - `cleanUpFlow` 保证沿河高程单调不升：若某格高于上一格，直接把它压到上一格高程（即强行刻出河床）；
   - `river_erosion` 对河道每格取半径 2 的圆内非河道、高于河面的格子，按距离权重向上抬升（把两侧山坡“削”向河床，等价于河谷加宽）：`newElevation = e + (river_e - e) * curve`，其中相邻（`|dx|==1 or |dy|==1`）`curve=0.2`，距离 2 时 `curve=0.05`（`:367-378`）。它不做经典的水流功率侵蚀（`E = k·A^m·S^n`），只是几何式河谷雕刻 `[归纳]`，成本低、易复现。
5. **河图累积** `rivermap_update`（`:381-394`）：沿河路径从源头起累加：源头记 `water_flow[y,x]`，之后每格记 `precipitation + 上游累加值`，用于给河流分级显示；湖泊只写 `lake_map[ly, lx] = 0.1`（`:70`，带 TODO 说明未按降雨/流量建模）。

实现风险点：
- `river_sources` 对每个格子都沿流向追到尽头累加流量，最坏情况接近 `O((W·H)²)`（源头密集时），但对 512×512 尚可接受 `[推断]`；
- `worldengine.astar` 的 `AStar` 用 Python 列表维护 open/close 并线性扫描最小 score（`astar.py:65-73,91-116`），`find_path` 有 10000 步保险丝（`:125-136`），且 A* 只走 4 邻、启发式是曼哈顿距离（`:190-199`）；在大地图上路径搜索可能成为热点 `[推断]`；
- `river_erosion` 打印分支里 `newElevation = world.layers["elevation"].data[r, x]`（`erosion.py:377`）用列表 `r` 作行索引且引用外层残留 `x`，触发该打印时很可能抛异常/取错值，属于潜在 bug（[推断]，条件为 `newElevation <= river` 极少发生）。

### 3.6 水文/水量图模拟（`simulations/hydrology.py`）

- **方法**：Monte Carlo 雨滴（droplet）粒子模拟，`WatermapSimulation.execute` 固定 `n=20000`（`:13`）。
- `_watermap(world, n)`（`:17-80`）：
  - `land_sample = world.random_land(n)` 从陆地格中均匀随机抽 20000 个起点（`world.py:383-398`，注意用全局 RNG，`tests/simulation_test.py:9-50` 专门测试它消耗 RNG 的方式以保持与旧版一致）；
  - 仅对 `precipitations_at > 0` 的起点调用递归 `droplet(world, pos, q, _watermap)`；
  - 单步：`pos_elev = elevation[y,x] + watermap[y,x]`；对 8 邻域 `tiles_around`（`world.py:414-425`）中更低的邻格计算 `dq = int(pos_elev - e) << 2`（即海拔差×4 取整，作为分流权重，量化为整数），把 `q` 按 `dq / tot_lowers` 等比分配给所有更低邻格；若分配量 `ql > 0.05` 则递归继续流，否则停在当前格；若没有更低邻格则全部累积到当前格（`:18-57`）。这模拟“水滴沿坡面向低处汇聚”，是粒子化坡面汇流，而不是求解浅水方程 `[归纳]`。
  - 递归是 Python 调用栈，深路径或平地可能触发递归深度限制；CLI 可调 `--recursion_limit` 默认 2000（`cli/main.py:357-363,539`），部分原因即在此 `[推断]`；
  - 分级阈值：`creek=find_threshold_f(watermap, 0.05)`、`river=…0.02`、`main river=…0.007`（`:76-79`），`World.contains_creek/river/main_river` 据此判断（`world.py:634-650`）。
- 与侵蚀阶段的关系：`ErosionSimulation` 先用“降水—高程”解析式刻河并改写高程，`WatermapSimulation` 再在高程上用随机水滴算“水量图”，两者共同提供 `river_map`（显示用）与 `watermap`（湿度/灌溉输入）；`watermap` 与 `river_map` 是不同图层，前者是径流累积强度，后者是河网路径强度 `[归纳]`。

### 3.7 灌溉、湿度、渗透率

- **灌溉/海洋影响** `IrrigationSimulation`（`simulations/irrigation.py:13-54`）：对每个海洋格 `(x,y)`，把 `watermap[y,x]` 除以距离核 `logs = ln(sqrt(dx²+dy²)+1) + 1`（`radius=10`，预计算 21×21 核）累加到其周围 10 格半径内陆地切片（`values[tl_v...] += watermap/logs_relevant`）。即**离海越远、海水水量信号越弱**，作为“海洋水汽可达性/地下水补给”的代理量；注意方向是“从海洋向陆地扩散”。性能注释写明一次生成跑一遍、`width*height` 次迭代，永久占用 `width*height*sizeof(float)`（`:14-17`）。
- **湿度** `HumiditySimulation`（`humidity.py:15-36`）：`data = (precipitation*precipitationWeight - irrigation*irrigationWeight) / (precipitationWeight + irrigationWeight)`，默认 `precipitationWeight=1.0`、`irrigationWeight=3`（`:17-23`）。**符号是减号**：海洋影响（irrigation）越大反而越“干”，从物理直觉看 irrigation 在此更像“距海远近”惩罚项而非湿润源 `[推断]`；注释说明“这些分位原本均匀 12.5%，改成钟形曲线效果更好”（`:25-26`）。随后按 `humids` 数组（默认 `[0.941,0.778,0.507,0.236,0.073,0.014,0.002]`，`world.py:88`）对陆地调用 `find_threshold_f` 生成 7 个分位阈值 `quantiles["87"..."12"]`；`World.is_humidity_superarid` 等用相邻阈值比较（`world.py:570-628`），共 8 级：superarid / perarid / arid / semiarid / subhumid / humid / perhumid / superhumid。审计注意：键名 `"87"` 对应的是 `humids[0]`（约 94.1% 陆地高于该阈值，即第 5.9 百分位），键名是“从湿端算的标签”而非百分位数值，容易误读 `[归纳]`。
- **渗透率** `PermeabilitySimulation`（`permeability.py:23-32`）：纯 6 octave simplex 噪声（`freq=384`，无 `n_scale`、无环绕混合），阈值 `low=0.75`、`med=0.25` 分位。全仓库检索显示 `permeability` 仅被生成、写入 World 与序列化框架引用，**没有被生物群系或任何后续模拟消费**，是预留的土壤属性（`:20` 设置 `world.permeability`；`world.py:822-837`），属于未完成特征 `[归纳]`。

### 3.8 Holdridge 生命带与冰盖

- **设计**：manual 明确说明实现的是 Holdridge 生命带模型的**二维简化**：只用温度与降水（湿度）两轴，不用标准模型第三轴的蒸发蒸腾/生物温度；理由是 Koppen 等需要季节天气系统，而本引擎只有年均值（`manual/biomes.rst:11-19`）。湿度与温度都是无量纲相对量。
- **分类实现** `BiomeSimulation.execute`（`simulations/biome.py:10-116`）：双层 `for y / for x` 遍历，先 `if ocean[y,x]: "ocean"`，再依次判断 7 个温度带（`World.is_temperature_*`），在每个温度带内按湿度从干到湿做 `if/elif` 链，命中即赋字符串，最终写入 `world.biome`（`object` dtype 的二维数组）。输出示例：
  - polar：superarid→`polar desert`，否则 `ice`（8 级湿度只分 2 类）；
  - alpine：`subpolar dry/moist/wet/rain tundra`；
  - boreal：`boreal desert / dry scrub / moist forest / wet forest / rain forest`；
  - cool temperate：`desert / desert scrub / steppe / moist forest / wet forest / rain forest`；
  - warm temperate：`desert / desert scrub / thorn scrub / dry forest / moist forest / wet forest / rain forest`；
  - subtropical：`desert / desert scrub / thorn woodland / dry forest / moist forest / wet forest / rain forest`；
  - tropical：`desert / desert scrub / thorn woodland / very dry forest / dry forest / moist forest / wet forest / rain forest`；
  - 全不命中则 `"bare rock"`（`:111`）。
- **注册与序列化**：`biome.py:13-38` 用元类 `_BiomeMetaclass` 自动注册所有 `Biome` 子类，并把类名 CamelCase 转小写空格（`TropicalRainForest` → `"tropical rain forest"`），提供 `Biome.by_name / all_names / name()`；另定义 `BiomeGroup` 子类（`BorealForest`、`Jungle`、`HotDesert` 等）用于古地图按群组画图案（`biome.py:41-99`；`drawing_functions.py:79-98`）。`biome_name_to_index / biome_index_to_name` 基于**排序后的名称列表**（`biome.py:271-284`），测试逐项锁死 0–40 的映射防止存档不兼容（`tests/biome_test.py:35-110`）。共 41 个注册生物群系（含 `ocean`、`sea`），但 `BiomeSimulation` 只会输出 `ocean` 不会输出 `sea`（`Sea` 类未被使用）`[归纳]`。`"bare rock"` 没有对应注册类，若落入该分支后续 `biome_name_to_index` 或绘图会抛异常 `[推断]`。
- **冰盖** `IcecapSimulation`（`simulations/icecap.py:36-93`）：仅对海洋格判断结冰；常量 `max_freeze_percentage=0.60`（最冷的 60% 冷区才可能结冰）、`freeze_chance_window=0.20`（可结冰区中最暖 20% 由随机决定）、`surrounding_tile_influence=0.5`；以温度图第一个阈值（polar 阈值）为 `freeze_threshold`，换算 `freeze_threshold = (polar_th - temp_min)*0.60`，`freeze_chance_threshold = freeze_threshold*(1-0.20)`；`solid_map = (temperature <= freeze_chance_threshold+temp_min) | ~ocean`；逐格：若 `t - temp_min < freeze_threshold`，`chance = interp(t, [temp_min, freeze_chance_threshold, freeze_threshold], [1,1,0])`，统计 3×3 邻域 solid 数（去掉自身）映射到 `[-1,1]` 后乘 0.5 调整 `chance`；`rng.rand() <= chance` 则 `solid_map=True`、`icecap = freeze_threshold - (t-temp_min)` 作为厚度（任意刻度）。注释 TODO：未处理河流结冰、沙漠行星阈值是否动态（`:10-11`）。

### 3.9 可复现的科学化世界生成算法清单（汇总）

| # | 阶段/算法 | 核心公式或规则 | 关键参数 | 锚点 |
|---|---|---|---|---|
| 1 | 板块构造 | PyPlatec 外部 C 模拟，本仓库只转发与迭代 | sea_level 0.65、erosion_period 60、folding_ratio 0.02、aggr_overlap 1000000/0.33、cycle_count 2、num_plates 10（CLI 1–100） | `plates.py:21-58` |
| 2 | 陆地居中 | 行/列最小和处 `numpy.roll` 高程与板块图 | latshift=0 | `generation.py:22-44` |
| 3 | 地形噪声 | `elevation += snoise2(2x/freq, 2y/freq, octaves, base)`，`freq=16·octaves` | octaves 8 | `generation.py:68-74` |
| 4 | 边界海洋化 | 边界带 `e *= i/ocean_border` | `ocean_border=min(30, max(W/5,H/5))` | `generation.py:47-65` |
| 5 | 海洋判定 | 边界起 8 邻域 BFS，仅穿过 `e<=sea_level` | sea_level 1.0 | `generation.py:77-118` |
| 6 | 地貌分位阈值 | 二分搜索“比例 p 的陆地高于阈值” | hill top 10%、mountain top 3%，精度 0.005 | `generation.py:112-114`；`basic.py:47-85` |
| 7 | 海底平整 | 浅海/深海相对 midpoint 压缩 5 倍 | shallow=0.85·ocean_level，mid=shallow/2 | `generation.py:121-136` |
| 8 | 海深 | 距陆 DP（半径 5）+ 因子 [0,0.3,0.5,0.7,0.9] + anti_alias 10 + 归一化 | max_radius 5、steps 10 | `generation.py:144-193` |
| 9 | 温度—纬度/轨道 | 高斯轨道参数；`lat_factor=interp(y/H-0.5,[tilt-0.5,tilt,tilt+0.5],[0,1,0])`；`T=(lat·12+n)/13/d²`；`d~N(1,0.12/1.1774)` 平方；`tilt~N(0,0.07/1.1774)` clamp ±0.5 | 噪声 8 oct、freq 128、n_scale 1024/H | `temperature.py:57-90` |
| 10 | 温度—海拔递减 | `factor = 1 - (e - mtn)/30`（e≤mtn+29），更高取 0.033；仅 e>mtn 生效 | 30、29、0.033 | `temperature.py:92-95` |
| 11 | 温度带 | 陆地分位 `find_threshold_f(t, temps[i])` 7 带 | temps 6 值（CLI 取 1-v） | `temperature.py:14-27` |
| 12 | 降水底图 | 6 octave simplex，`n_scale=1024/H`，左 1/4 环绕混合 | octaves 6、freq 384 | `precipitation.py:42-61` |
| 13 | 温度—降水耦合 | `p' = norm(p) · (norm(t)^γ·(1-o)+o)`，再归一化 [-1,1] | gamma 1.25、offset 0.2 | `precipitation.py:71-107` |
| 14 | 降水阈值 | 陆地分位 75% / 30% | low/med | `precipitation.py:20-24` |
| 15 | 河网方向与源 | 最陡下降 4 邻；沿流向累加降水；山地且流量≥0.02 为源；源间距 9 | RIVER_TH 0.02、in_circle 9 | `erosion.py:75-173` |
| 16 | 河道追踪/汇合/环绕 | 已有河即合并；无更低则半径 1..40 同心圆找最低，A* 接地；跨边则对侧边缘跳接 | maxRadius 40、A* 上限 10000 | `erosion.py:175-338`；`astar.py:118-136` |
| 17 | 河谷侵蚀 | 河道单调压平；两侧半径 2 内 `e += (river_e-e)·curve`，curve 0.2/0.05 | radius 2 | `erosion.py:281-379` |
| 18 | 河图流量 | 沿河累加降水 `rivermap = precip + prev` | 湖标记 0.1 | `erosion.py:381-394,70` |
| 19 | 水文雨滴 | 20000 次随机陆地起点；8 邻按 `(Δe)<<2` 权重分流；`ql>0.05` 继续递归；无更低则沉积 | n=20000、阈值 0.05 | `hydrology.py:17-80` |
| 20 | 水网分级 | 陆地分位 5% / 2% / 0.7% | creek/river/main river | `hydrology.py:76-79` |
| 21 | 灌溉/海陆距离核 | 海洋格向半径 10 陆地累加 `watermap / (ln(√(dx²+dy²)+1)+1)` | radius 10 | `irrigation.py:13-54` |
| 22 | 湿度合成 | `(precip·1 − irrigation·3)/4`，再取 7 个陆地分位 | weights 1/3 | `humidity.py:15-36` |
| 23 | 渗透率 | 6 octave simplex（无缩放） | 分位 0.75/0.25 | `permeability.py:23-32` |
| 24 | Holdridge 分类 | 7 温度带 × 8 湿度级嵌套查表 → 41 名称中约 39 陆地生物群系 | — | `simulations/biome.py:10-116`；`biome.py:102-264` |
| 25 | 冰盖 | 仅海洋；`chance=interp(T,[Tmin,Tc,Th],[1,1,0])`，邻域固体数修正 ±0.5，RNG 判定；厚度 `Th-(T-Tmin)` | max_freeze 0.60、window 0.20、influence 0.5 | `icecap.py:36-93` |

## 4. 实体、AI 与任务系统

**不适用**：WorldEngine 不模拟实体、单位、国家、AI 或任务，没有实体表示、需求/行为树/GOAP、工作队列或群体系统。唯一与“寻路”相关的是通用 `astar.py`：`Path / Node / AStar / SQLocation / SQMapHandler / PathFinder.find(height_map, source, destination)`（`astar.py:21-231`），把 2D 高度图 `flatten("C")` 后当节点代价，4 邻接，代价 = 高度值累加 + 曼哈顿距离启发式（`:190-199`），open 列表线性找最小 score、上限 10000 次迭代。它只在 `ErosionSimulation.river_flow` 中用于找“更低但不相邻的出口”以及环绕接边（`erosion.py:214-270`），并非游戏单位寻路；但该实现思路（高度差作为移动成本、曼哈顿启发、双向/绕边）可被自研世界模拟复用其中“越过高地更贵”的代价设计 `[归纳]`。注释自称“对 height maps 完美，可用于在山地/丘陵间找村庄路径”（`astar.py:10-12`）。

## 5. 宏观系统

**不适用（无文明/国家/经济/人口/战斗/健康系统）**：本项目的“宏观”仅指行星尺度的环境图层与生物群系分类，以及 README 提到下游 civs 项目可以在此世界上模拟文明演化（`README.md:19`）。宏观与微观的耦合点只有 `World` 的图层：每格一个标量/类别（海拔、温度、降水、湿度、水量、海冰厚度、生物群系字符串），所有阶段通过 `world.layers[name]` 读写；更新频率是一次性批处理而非周期 tick。对自研 WorldBox-like 而言，WorldEngine 的定位是“**开档前的地形/气候生成器**”，可把它的输出（高程、温度、降水、湿度、河流、生物群系）作为 WorldBox 离线初始化阶段或地图生成器的参考；它不提供运行时生态/文明演化。

## 6. 关键数据模型与数据结构

**`World`**（`world.py:76-110`）：字段 `name`、`size: Size(width,height)`、`seed`、`temps`（6 个温度分位）、`humids`（7 个湿度分位）、`gamma_curve`、`curve_offset`、`generation_params: GenerationParameters(n_plates, ocean_level, step)`、`layers: dict[str, Layer]`；另保留 `# Deprecated` 的扁平属性 `width/height/n_plates/step/ocean_level`（`:104-109`），任何新图层都必须约定 `(height, width)` 的 numpy 数组（`[y, x]` 索引），各 property setter 做形状校验并把 `(data, thresholds)` / `(data, quantiles)` 包装成不同 Layer 子类（`:685-878`）。

**图层类型**（`world.py:35-73`）：
- `Layer(data)`：普通数组（plates、ocean、sea_depth、irrigation、river_map、lake_map、icecap、biome）。
- `LayerWithThresholds(data, thresholds)`：`thresholds` 是 `[(name, value), ...]` 有序列表（如 elevation 的 sea/plain/hill/mountain），用于分类判断与序列化。
- `LayerWithQuantiles(data, quantiles)`：`quantiles` 是 `{"12".."87": float}` 字典（湿度）。

**内存布局**：每层一个独立的 `numpy.ndarray`（典型 `float64`，`(height, width)`，C 序），整体是“图层字典”（类似 SoA 的按字段分数组），不是结构体数组；`plates` 为 `uint16`，`ocean` 为 `bool`，`biome` 为 `object` 数组存 Python 字符串（内存开销较大，`simulations/biome.py:18-19` 注释“this is still kind of expensive memory-wise”），`water_path` 用 `dtype=int`。大量 `is_*`/`*_at` 辅助方法以 `(x,y)` 元组坐标访存（`world.py:376-675`），与数组原生 `[y,x]` 混用，是读代码时最容易混淆的点。

**精简代码片段（阈值与分类语义）**：

```python
# simulations/basic.py:61-62,83-85
def count(e):
    return numpy.ma.masked_less_equal(mask, e).count()   # 实际统计 > e 的未掩码格数
all_land = mask.count()
desired_land = all_land * land_perc
return search(-1 * max, max, desired_land)               # 二分找分位阈值
```

**生物群系注册**（`biome.py:13-38`）用元类在定义期把子类登记进 `_BiomeMetaclass.biomes`，所以 `Biome.all_names()` 与名称→索引由类定义自动生成；`biome.py:102-264` 用多继承（如 `class PolarDesert(Biome, Iceland)`）同时表达生物群系身份与绘制群组，`Iceland` 等群组供古地图 `is_iceland` 与 `_build_biome_group_masks` 使用。

## 7. 架构范式与解耦机制

- **范式占比**：OOP（`World`/`Layer`/`Biome` 类层次）+ 顺序管线（`generate_world` 里硬编码的 9 个 `XxxSimulation().execute(world, seed)`）+ NumPy 过程式数值计算；没有 ECS、没有事件总线、没有插件注册器、没有数据驱动配置。
- **“可插拔”的真实程度**：每个模拟器都是独立的模块类，统一 `execute(world, seed)` 签名与 `is_applicable(world)` 查询方法（`simulations/*.py`），看起来像插件；但**没有任何地方调用 `is_applicable`**（全仓库 `rg` 只在定义处命中），`generate_world` 直接按固定顺序实例化并调用，且通过 `world.layers["..."]` 键名紧耦合；新增阶段必须同时改 `generation.py`、`world.py`（property/tester）、`hdf5_serialization.py`、`World.proto`（字段号）与 CLI 等，扩展成本高 `[归纳]`。唯一的插件式设计是生物群系类的元类自动注册，可无侵入新增类别，但需要同步 `draw.py` 的颜色表（`_biome_colors`、`_biome_satellite_colors`）与 `tests/biome_test.py` 的索引金值。
- **避免系统爆炸**：项目没有“系统爆炸”问题，因为总共 9 个阶段 + 1 个绘图模块；控制方式是 `Step` 布尔开关，但如前所述 `Step` 的半成品实现与文档不符。
- **共享工具**：`common.py` 的 `anti_alias`（可分离 1D 卷积实现 9 邻+2 倍自身的 11 权重平滑，循环边界手工 pad，`common.py:61-134`）被海深、古地图、绘图复用；`count_neighbours(mask, radius)` 用同样的可分离核统计邻域和（`:137-156`），供山体/生物群组掩码与地图边界检测（`drawing_functions.py:60-98`）复用。这是本项目最优雅的复用机制之一。
- **隔离外部依赖的意图**：`plates.py:1-2` 把 PyPlatec 隔离以便 Jython；`image_io.py:1-14` 把图像库隔离在 `PNGWriter/PNGReader` 之后；`simplex.py` 把原 `noise` 扩展替换为纯 NumPy 实现并保持浮点逐位兼容（`simplex.py:1-6`）；`imex` 在 `gdal` 不可用时延迟报错（`imex/__init__.py:1-7,61-63`）。这些“薄封装 + 可替换后端”是可迁移的做法。

## 8. 性能优化、并发与 GPU

- **并发**：完全单线程、单进程；`pyproject.toml` 没有多进程/并行依赖；没有 GPU 计算或 GPU 渲染；绘图输出是逐像素 Python 循环（`draw.py:510-530`、`drawing_functions.py:358-560`），性能靠 `resize_factor` 与 numpy 简化。
- **NumPy 使用**：噪声、温度、降水、渗透率、湿度加权、灌溉核累加、阈值搜索、归一化、高程图色彩映射等使用整数组向量化（`simplex.py:76-98`、`temperature.py:73-95`、`precipitation.py:49-107`、`irrigation.py:24-51`）；`anti_alias`/`count_neighbours` 用“可分离核 + 1D `numpy.convolve`”避免引入 SciPy（`common.py:80-82`）。但侵蚀、水文雨滴、冰盖、生物群系分类与部分海深循环仍是 `for y/for x` 的 Python 逐格循环（`erosion.py:79-80,140-141`、`hydrology.py:20-57`、`icecap.py:67-91`、`simulations/biome.py:20-21`），是主要性能瓶颈 `[归纳]`。
- **已有优化痕迹**：CHANGELOG 0.19 自述“速度提升近 3 倍（升级 Platec + 大量使用 numpy）、生成 100% 确定”；0.20 自述“海深计算更快、水文模拟更快、古地图更快、BiomeGroups 可通过类层次配置”（`CHANGELOG.md:1-18`）。仓库没有基准测试或性能数字，无法证实倍数；代码中的性能注释包括 `hydrology.py:61-65`（保护全局 RNG 状态）、`irrigation.py:13-17`（内存与迭代次数）、`icecap.py:21-26`、`generation.py:145-149`（海深 DP“可能有更快方式”）、`hydrology.py:28`（`TODO: switch to numpy`）。
- **递归与上限**：水滴递归、A* 搜索（上限 10000 步）、古地图/绘图依赖 `sys.setrecursionlimit` 默认 2000 且大图需要调大（`cli/main.py:357-363,537-539`）；`find_threshold_f` 二分精度 0.005 决定迭代次数约 `log2(2000/0.005) ≈ 19` 次（每次对整图做掩码计数，`O(WH log(1/eps))`）`[归纳]`。
- **随机数策略**：数值模拟主体尽量用 `RandomState(seed)`（可复现），但 `add_noise_to_elevation`、`World.random_land`（水文采样）、古地图纹理抖动使用全局 RNG（`plates.py:126`、`world.py:395`、`drawing_functions.py:326`），所以调用方必须先在 CLI 里 `numpy.random.seed(seed)`（`cli/main.py:570`）；作为库直接调用 `world_gen` 而不设全局种子会破坏可复现性 `[归纳]`。

## 9. 存档、序列化、数据驱动与 Mod

- **默认格式 protobuf（`.world` 文件）**：schema 定义在 `worldengine/World.proto`（proto2，`package World`），消息 `World` 含 `worldengine_tag`/`worldengine_version`（0.18 引入）、name/width/height、`heightMapData: DoubleMatrix`、3 个高程阈值、`plates: IntegerMatrix`、`ocean: BooleanMatrix`、`sea_depth: DoubleMatrix`、可选 `biome: IntegerMatrix`（存索引）、`humidity: DoubleMatrixWithQuantiles`、`irrigation`、`permeabilityData`+2 阈值、`watermapData`+3 阈值、`precipitationData`+2 阈值、`temperatureData`+6 阈值、`generationData {seed,n_plates,ocean_level,step}`、`lakemap`、`rivermap`、`icecap`（`World.proto:52-115`）。矩阵按“行（`repeated DoubleRow rows = 1`）→ 单元（`repeated double cells`）”存储，没有压缩、没有类型变体（只有固定 dtype 的行类型），文件体积随 W×H 线性增长且以文本式 double 编码（protobuf 二进制）。
- **版本/兼容**：文件前两个必填字段是 magic tag（`worldengine_tag()` = `ord('W')<<24 | ord('o')<<16 | ord('e')<<8 | ord('n')`，`world.py:207-209`）与版本哈希（major<<24 | minor<<16 | patch<<8，`:211-214`）。CLI 加载时手写 varint 解析检查第一字段 tag 是否等于 `worldengine_tag()`，不符即拒绝（`cli/main.py:196-255`）。序列化时 Biome 名称↔索引依赖排序后的注册表，测试锁死索引（`tests/biome_test.py:35-110`）；反序列化 `World._from_protobuf_world` 用 `biome_index_to_name`（`world.py:320-321`）。protobuf 由 `worldengine/updating_protobuf_format.sh` 生成，`World_pb2.py` 头部标注 Protobuf Python 6.33.1 / runtime version 6.33.1（`World_pb2.py:1-12`）。
- **HDF5（可选，`--hdf5`）**：`save_world_to_hdf5` 用 h5py `write_direct` 写 group/dataset：`general/*`、`elevation/data+thresholds/*`、`plates`、`ocean`、`sea_depth`、`biome`（uint16 索引）、`humidity/data+quantiles`、`irrigation`、`permeability/*`、`watermap/*`、`precipitation/*`、`temperature/*`、`icecap`、`lake_map`、`river_map`、`generation_params/*`（`hdf5_serialization.py:9-109`）。读取函数名为 `load_world_to_hdf5`（实际是 load from hdf5，命名反了，`:123-227`）。**注意**：CLI 的 `load_world` 只支持 protobuf，没有接 HDF5 分支（`cli/main.py:247-255`）；`--hdf5` 仅在保存时生效，且 `HDF5_AVAILABLE` 由 import 成功与否决定（`cli/main.py:28-33,544-545`）。
- **GDAL 导出**：`export` 操作用 `imex.export` 将 elevation 写成临时 ENVI 再 `gdal.Translate` 到任意驱动格式，支持 datatype（uint8/16/32、int16/32、float32/64）、`--export-dimensions`（CubicSpline 重采样）、`--export-normalize`（scaleParams）、`--export-subset`（srcWin），最终命名 `<path>-<bpp>.<ext>`（`imex/__init__.py:52-167`；`cli/main.py:749-760`）。`gdal_mapper` 把部分 GDAL 短名映射为文件后缀（`:35-49`）。
- **确定性/回放**：没有回放系统；`generationData` 只保存 seed/n_plates/ocean_level/step，**没有保存 `temps`、`humids`、`gamma_curve`、`curve_offset`**（`World.proto:44-49`；`world.py:226-229`），重载后 `World` 用默认构造函数参数（`world.py:291-300`），因此“用非默认气候参数生成的世界”无法从 `.world` 文件完全复现；`README.md:359` 提到的“保存生成参数以便重现世界”只对默认参数成立 `[归纳]`。`fade_borders`、`step` 的包含标志也未完整持久化。
- **数据驱动与 Mod**：没有 Mod 加载、没有 JSON/Lua/XML 规则文件；可调参数全部来自 CLI（宽度、高度、种子、板块数、ocean_level、temps/humids 分位、gamma 值/偏移、是否淡化边界等，`cli/main.py:288-438`）与代码内默认值。CLI 对 `--temps/--humidity` 数量、gamma 范围、板块数做校验（`:541-620`），并在温度/湿度数组未降序或越界时打印警告但不中止（`:657-675`）。`--bw` 仅影响温度与降水 PNG（`manual/cli.rst:37`）。Python API 入口：`worldengine.plates.world_gen(...)` 返回 `World`；`World.open_protobuf(filename)`；`World.protobuf_serialize()/protobuf_to_file()`；`draw.save` 系列；`PNGWriter`/`PNGReader`（`image_io.py:32-296`，供测试比对与绘图）。README 说明 Java 应用可用 WorldEngine-Java 读取 `.world`（`README.md:40`）。

## 10. 表现层与交互/网络

- **渲染与模拟解耦**：模拟只产出 numpy 图层；`draw.py` / `drawing_functions.py` 读 `World` 图层生成 RGBA/灰度数组，经 `image_io.PNGWriter`（pypng 封装，支持 1/2/4/8/16 位灰度、RGB、RGBA，`image_io.py:32-270`）写 PNG；测试用 `PNGReader` 读回与 blessed 图像逐像素对比（`tests/draw_test.py:43-76`）。渲染风格包括：简单高程着色（`draw_simple_elevation`，`draw.py:327-359`）、带阴影的高程图（`:497-530`）、海洋二值图、降水图（注意源码 `draw.py:545` 自注 `# FIXME we are drawing humidity, not precipitations`——彩色版按湿度等级着色，黑白版才用降水数据，`:544-578`）、温度带图（`:595-628`）、生物群系图（`:630-640`）、河流图、灰度 16bit 高程、散点图（温度 x 湿度，红线画 gamma 曲线，灰块标 Holdridge 不存在的组合，`:642-755`）、卫星图（`:380-494`：生物群系卫星色 `_biome_satellite_colors` + 高程分档噪声/调色 `:14-32,150-198`，3×3 邻域平滑，河流/湖泊偏色，沿西北—东南 5 格平均高程差乘 9 做山体明暗，`SAT_SHADOW_SIZE=5`、`SAT_SHADOW_DISTANCE_MULTIPLIER=9`）、古地图（`drawing_functions.py:358-560`：地图边框检测、`count_neighbours` 半径 6/9 防重叠、按 `BiomeGroup` 掩码用字符画式森林/沙漠/山体图案填充、`resize_factor` 放大、`anti_alias` 平滑通道、山脉位置用 `_find_mountains_mask` 半径 3 邻域计数阈值 32，`drawing_functions.py:60-77`）。`draw_ancientmap_on_file` 以 `resize_factor` 创建放大画布（`draw.py:817-832`）。
- **UI/交互**：无交互式 GUI；唯一交互是 CLI 参数与 stdout 进度信息（verbose 下各阶段耗时打印，如 `plates.py:55-57`、`generation.py:242-243`；总入口 `cli/main.py:623-655` 打印参数摘要）。GUI 在外部 `worldengine-gui` 项目（Qt，`README.md:52,125`）。
- **网络/多人**：不适用，无网络、无同步、无确定性锁步/回滚机制；仅有“离线确定性生成”与文件交换（`.world`/PNG）。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

**Must（对世界生成质量/可复现性高价值）**

1. **分阶段管线 + 每阶段独立子种子**：`generation.py:218-233` 用 `RandomState(world.seed)` 生成 100 个固定槽位子种子并按类名分给 `TemperatureSimulation/ErosionSimulation/...`，使“改一个阶段不扰动其它阶段”并锁定种子兼容。落地：在自研生成器中定义 `stage_name -> sub_seed = hash(master_seed, index)`，并像源码注释那样“冻结”映射表；来源 `generation.py:218-233`；适配代价低（几十行）。
2. **按分位数定义气候/地貌带**：`find_threshold_f(map, p, ocean_mask)`（`simulations/basic.py:47-85`）不是用绝对阈值，而是“陆地中最高/最冷 p 比例”动态切分；好处是任意种子/尺寸/参数下都保证极地、山脉等比例可控，避免噪声偏移导致“没有山”。落地：用掩码数组 + 二分搜索 `count(x > m)`，注意 `masked_less_equal(...).count()` 统计的是大于阈值；精度 `mindist` 可调；来源 `basic.py:47-85`、`generation.py:112-114`、`temperature.py:14-27`；适配代价低。
3. **Holdridge 二维查表生物群系**：7 温度带 × 8 湿度级 → 39 个陆地生物群系（`simulations/biome.py:10-116`、`biome.py:102-264`）；结构清晰、可外置为 JSON 表。迁移时注意：(a) 用 `int`/枚举代替 `object` 字符串数组以省内存和便于序列化；(b) 补齐 `"bare rock"` 兜底；(c) 名称→索引需稳定并写测试；适配代价低。
4. **温度模型：纬度 + 海拔 lapse + 轨道扰动**：`temperature.py:57-95` 的公式 `T = (lat·12 + noise)/13 / d²`、`drop=(elev-mountain_level)/30`、山线上钳 0.033，简单且可解释；迁移时建议改用海平面参考高程与真实 lapse rate（如 6.5°C/km），把 `axial_tilt` 换成季节偏移 `[推断]`；来源 `temperature.py:57-95`；适配代价低。
5. **降水 = 噪声底图 × 温度 gamma 曲线**：`precipitation.py:49-107` 用 `t^γ·(1-o)+o` 调制避免冷区过度干燥；**若需要雨影/信风带需自行补**（当前无实现）；落地时把温度降水换成可配置阶段，并保留经度环绕混合技巧（`:55-61`）；适配代价中（雨影需新算法）。
6. **河流/水量图的双轨思路**：`ErosionSimulation` 的“降水累积→河源→最陡下降/汇合/环绕→河谷侧壁侵蚀”与 `WatermapSimulation` 的“20000 雨滴随机粒子分流”分别得到 `river_map` 与 `watermap`（`erosion.py:37-394`、`hydrology.py:17-80`）；迁移到自研引擎时可用更高效的 D8/D-infinity 汇流 + 优先队列（填洼）替代 O((WH)²) 追溯与 Python 递归 `[推断]`；来源同前；适配代价中。
7. **统一图层存储 + 阈值/分位包装**：`World.layers` 字典 + `Layer/LayerWithThresholds/LayerWithQuantiles`（`world.py:35-73`），所有图层 `(height,width)` numpy，分类阈值随数据保存，读档后不依赖重新计算；落地时加上显式 `LayerSpec`（dtype、默认值、是否持久化）与版本号；来源 `world.py:131-370`；适配代价低。

**Should（显著改善表现/扩展性）**

8. **海深与海底质感**：`sea_depth` 的距陆 DP + 因子表 + anti_alias + 归一化（`generation.py:144-193`）直接可用于 WorldBox 的浅海/深海着色与渔业/航行分区；`harmonize_ocean` 压缩海底起伏（`:121-136`）；适配代价低。
9. **冰盖邻域随机生长**：`icecap.py:36-93` 的 “最冷 60% 海洋可结冰 + 邻域固体数修正概率 + 线性 chance” 简单且视觉合理，可扩展为季节/洋流；适配代价低。
10. **可分离核抗锯齿与邻域计数**：`common.anti_alias`（11 权重、循环边界、可分离 1D 卷积，`common.py:61-134`）与 `count_neighbours`（`:137-156`）无需 SciPy，适合任何 2D 网格平滑/海岸线检测/生物群系边界；适配代价低。
11. **海陆距离衰减的“海洋影响”场**：`irrigation.py:13-54` 的 `1/(ln(r)+1)` 核（半径 10）可复用为“距海湿润度/盐雾/地下水”场；但注意当前湿度公式对 irrigation 取**减号**，迁移时应重新校准符号与权重（`humidity.py:17-23`）；适配代价低。
12. **古地图/卫星图的程序化纹理绘制**：`drawing_functions.py:109-355,358-560` 用字符画式森林/沙漠/山体图案、`resize_factor` 放大、邻域防重叠与抗锯齿，纯 NumPy/像素操作不依赖 PIL；对 2D 游戏“羊皮纸风格地图”或调试地图很实用；适配代价中（需重写像素尺寸参数）。
13. **可选 GDAL 导出**：`imex/__init__.py:52-167` 的 ENVI 中转 + `gdal.Translate`（resize/scale/subset）适合把高度图导入 GIS/Blender/Houdini；适配代价低（若不需要外部工具可不接）。

**Nice（工程质量/验证）**

14. **Blessed 图像回归测试**：`tests/blessed_images/generated_blessed_images.py` + `tests/draw_test.py:43-76` 把固定种子生成的地图逐像素锁定，防止绘图重构改变外观；可迁移为自研地图渲染快照测试；代价低。
15. **纯 NumPy 噪声移植与金值测试**：`simplex.py:1-6`、`tests/simplex_test.py:1-10` 把 C 扩展替换为 float32 逐位兼容实现，消除二进制依赖；代价低但繁琐。
16. **手动离散种子兼容表**：CHANGELOG/测试固定 biome 索引与 RNG 调用序列（`tests/simulation_test.py:9-50`），使旧存档与新版本尽量兼容；代价中。

## 12. 避坑、失败教训与未竟之处

1. **文档夸大“雨影效应”**：`README.md:17,214` 与 `.github/copilot-instructions.md` 宣称降水考虑雨影/海洋邻近，实际 `precipitation.py` 不读高程/风向/海洋；`.github/copilot-instructions.md` 还提到已不存在的 `World.from_pickle_file`、`noise` 包、protobuf 3.0.0a3 等过时信息。→ 不要把 README 当规格。
2. **`Step.plates()` 把三个开关全开**（`step.py:42-50`），`generate_world` 又不检查 `include_biome`（`generation.py:212-269`），所以 CLI `-t plates` 实际跑完整管线；只有 `-t precipitations` 因 `include_erosion=False` 能提前返回。设计开关时要在每个阶段边界显式检查并写测试。
3. **未使用/未完成特征**：`is_applicable()` 全部定义但从不调用（8 个模拟文件）；`permeability` 计算并序列化却没有任何消费者（`permeability.py:20`）；`Sea` 生物群系类从不产出；`"bare rock"` 无注册类会破坏序列化/绘图（`simulations/biome.py:111` vs `biome.py:102-264`）；`constants` 如 `RIVER_TH=0.02`、`n=20000`、`radius=10`、`max_freeze_percentage` 等硬编码在代码里，没有配置入口。
4. **气候参数未持久化**：`.world` 的 `GenerationData` 只有 seed/n_plates/ocean_level/step（`World.proto:44-49`），自定义 `temps/humids/gamma_curve/curve_offset` 读档后丢失，破坏“保存参数以重现世界”（`README.md:359` 自述）。
5. **可复现性依赖全局 RNG 与平台**：`add_noise_to_elevation` 的 seed 来自全局 `numpy.random.randint(0,4096)`（`plates.py:125-127`），`World.random_land` 偷用全局 RNG（`world.py:395`），古地图 `_dynamic_draw_a_mountain` 用全局 `numpy.random.randint(-2,2)`（`drawing_functions.py:326`）；若库调用者不先 `numpy.random.seed(seed)` 结果不可复现。加上 PyPlatec 跨平台不一致（`tests/data/data_generator.py:7-9`，Windows 跳过测试 `tests/generation_test.py:15`），不要把“100% 可复现”当跨平台承诺。
6. **性能陷阱**：侵蚀 `river_sources` 对每个格沿路径累加（最坏 O((WH)²)）；`river_flow`/`findLowerElevation` 做半径 40 的同心圆扫描和 A*；水文 `droplet` 递归 Python 调用；A* open 列表线性扫描（`astar.py:65-73`）；冰盖/生物群系逐格 Python 循环；绘图逐像素 `set_pixel`（`image_io.py:176-215`）。在 2048×2048 上这些会非常慢 `[推断]`；地图默认 512×512（`cli/main.py:329-346`），README 示例也只用 2048 并称“could take a few minutes”。
7. **地图边界与环绕语义混乱**：`place_oceans_at_map_borders` 强制压低边缘，而侵蚀/河流又做经度环绕 `wrap=True`（`erosion.py:35,79-80,109-120`），出现“地图边界是海洋、环绕又会拼接左右”的混合假设；跨边河流用“移到对侧边缘 + 跳点 + A*”修补（`erosion.py:224-270`），注释 TODO：“make this more natural”。海拔 `river_erosion` 打印分支有 `data[r, x]` 错误（`erosion.py:377`）`[推断]`。
8. **单位/量纲不严谨**：`manual/biomes.rst:37` 自述湿度/温度是“unitless numbers”，温度公式把 `latitude_factor*12` 与噪声直接相加再除 `distance_to_sun`，没有真实开尔文/摄氏度、没有季节、没有大气温室效应（`temperature.py:64` TODO）、没有洋流；只适合游戏化世界，不适合科学数值模拟 `[归纳]`。
9. **测试覆盖薄弱**：核心生成只有一个 32×16 “不爆炸”测试（`tests/generation_test.py:15-19`，且 Windows 跳过）与序列化往返测试（`tests/serialization_test.py:18-55`）；`biome_test.py:128-131` 对 `BiomeSimulation` 的测试只有 TODO；`simulation_test.py:9-21` 自述只验证 RNG 状态与两个数值，不验证“正确性”；无降水/温度/侵蚀数值断言，无性能基准。
10. **文档/构建漂移**：Python 版本要求三处不一致（`README.md:57` 3.9+、`setup.py:31` 3.10+、`pyproject.toml:15` 3.11+）；`World_pb2.py` 生成工具版本 6.33.1 高于运行依赖 `protobuf>=4.21.0`（`pyproject.toml:33`）且 `_runtime_version.ValidateProtobufRuntimeVersion` 可能要求匹配 `[推断]`；`cli/main.py:327` 自注 `--step` 与 OPERATOR 重复。
11. **不要照抄的部分**：① 把 9 个阶段硬编码在一个函数里并用字符串 key 互相比对（`generation.py:235-268`）；② 用 `object` 数组存生物群系名字；③ 用 Python 逐格循环 + 递归写水文/侵蚀；④ 手写 protobuf varint tag 检查与仅 protobuf 的 CLI 读档；⑤ `Step` 的半成品开关与死代码 `is_applicable`；⑥ 不保存气候参数的 `GenerationData`；⑦ `draw_precipitation` 彩色模式实际画湿度的 FIXME（`draw.py:545`）。

## 13. 关键源码导读路径

- `worldengine/plates.py:21-58` — `generate_plates_simulation`：PyPlatec `create/step/get_heightmap/get_platesmap` 与全部板块默认参数。
- `worldengine/plates.py:92-141` — `world_gen`：完整装配顺序（板块→居中→噪声→边界海洋→阈值→后段管线）。
- `worldengine/generation.py:103-193` — `initialize_ocean_and_thresholds` / `harmonize_ocean` / `sea_depth`：海洋判定、分位地貌阈值、海底平整与距陆海深。
- `worldengine/generation.py:208-270` — `generate_world`：子种子分配表与 9 阶段执行顺序（管线核心）。
- `worldengine/simulations/temperature.py:57-95` — 轨道参数、纬度插值、噪声、海拔递减公式。
- `worldengine/simulations/precipitation.py:31-109` — 降水噪声 + 环绕混合 + 温度 gamma 曲线调制（确认无雨影）。
- `worldengine/simulations/erosion.py:37-73,124-173,281-379` — 河源提取、河道选线、河谷下切与河图累积。
- `worldengine/simulations/hydrology.py:17-80` — 雨滴粒子水量图、分级阈值与 RNG 约束注释。
- `worldengine/simulations/irrigation.py:13-54` — 海洋对陆地的 `1/(ln(r)+1)` 距离衰减核。
- `worldengine/simulations/humidity.py:15-36` — 降水/灌溉合成湿度与 7 分位阈值。
- `worldengine/simulations/biome.py:10-116` — Holdridge 二维分类的完整 `if/elif` 表。
- `worldengine/biome.py:13-38,102-264,271-284` — 元类自动注册、群组多重继承、名称↔索引排序映射。
- `worldengine/simulations/icecap.py:36-93` — 海冰概率模型与邻域固体修正。
- `worldengine/model/world.py:76-110,131-370` — `World` 与 Layer 类型、protobuf 读写、版本 tag。
- `worldengine/hdf5_serialization.py:9-109,123-227` — HDF5 保存/读取（`load_world_to_hdf5`）。
- `worldengine/cli/main.py:42-114,276-764` — CLI 参数、操作分发、五张默认 PNG 输出、种子处理。
- `worldengine/draw.py:380-494,642-755` — 卫星图与温度-湿度散点图。
- `worldengine/drawing_functions.py:60-98,358-560` — 古地图的山脉/群组掩码与字符画式地形绘制。
- `worldengine/common.py:61-156` — `anti_alias` 与 `count_neighbours` 的可分离卷积实现。
- `worldengine/World.proto:1-116` — `.world` 文件 schema 与字段号；`worldengine/simplex.py:76-98` — float32 噪声实现。

## 14. 局限与未验证项

- **未读/外部依赖**：PyPlatec（`platec.create/step/is_finished/get_heightmap/get_platesmap`）的 C 源码不在本仓库，板块运动、碰撞、俯冲、褶皱、`erosion_period/folding_ratio/aggr_overlap_*/cycle_count` 的真实语义与网格分辨率无法在本次调研中验证；`worldengine-data` 测试数据/定版图片仓库未读（测试数据路径 `../../worldengine-data/tests/data`，`tests/draw_test.py:26-30`）；外部 GUI 项目 `worldengine-gui` 未读；`docs/Biomes.html` 只做了关键字扫描未精读。
- **未运行/未实测**：遵守只读纪律未运行项目或测试，所有关于性能、递归深度、`"bare rock"` 触发概率、`[推断]` 标记处的运行行为均为静态分析推断，未做基准测量。“速度提升 3 倍”“100% 可复现”仅有 CHANGELOG/README 自述，无仓库内基准数据支撑。
- **文档与代码不一致已确认项**：雨影效应未实现（`precipitation.py` 不读高程）；`Step.plates()` 与文档不符；Python 版本三处不一致；`README.md:359` 的“保存生成参数可重现”未覆盖 temps/humids/gamma；`draw_precipitation` 彩色模式画湿度（源码自注 FIXME）；copilot 指南提及的 pickle 加载、`noise` 包、旧 protobuf 版本已过时。
- **静态分析中的不确定点**：湿度公式中 `irrigation` 取减号的物理语义（源码注释未解释，`humidity.py:20-23`）；`find_threshold_f` 的 `masked_less_equal(...).count()` 语义通过 numpy 掩码 API 行为推断为“统计大于阈值的未掩码元素”（`basic.py:18-19,61-62`），若对 `numpy.ma.masked_less_equal` 语义理解有误，分位方向需复核，但默认 `temps` 在 CLI 的 `1-v` 转换与 `manual/biomes.rst:41` 的描述相互印证；`erosion.py:377` 的 `data[r, x]` 只在打印分支触发，具体异常类型未验证。
- **未读子系统/未展开**：`image_io.py` 的 PNG 编解码细节只读过类与方法清单；`astar.py` 的完整搜索行为只做静态阅读；`draw.py:1-120` 的颜色表与 `drawing_functions.py:109-355` 的像素图案只抽样阅读；`tests/simplex_test.py` 的完整金值表未逐项核对。整体覆盖率：核心生成/模型/序列化/CLI/绘图主干均已阅读并带锚点；未发现其他隐藏的板块或气候实现。
