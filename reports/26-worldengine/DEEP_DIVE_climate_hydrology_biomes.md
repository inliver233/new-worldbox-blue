# WorldEngine 专项深挖：气候、水文与生物群系（Part 1：气候链、湿度、生物群系与冰盖）

> 定位：本文是对 `repos/26-worldengine`（WorldEngine v0.20.0，快照 commit `3b9113e`）的子系统级追加深挖，独立于主报告。Part 1 覆盖总览、温度、降水、湿度/气候分类、生物群系、冰盖与渗透率；Part 2（`DEEP_DIVE_climate_hydrology_biomes_part2.md`）覆盖水文与侵蚀、板块与 `generation.py` 管线/子种子、protobuf/HDF5/绘图、字段表、自研迁移配方与避坑清单。
>
> 读法约定：源码路径均相对 `repos/26-worldengine/`；锚点写作 `相对路径:行号`。本轮**未运行项目自身代码**，凡属由源码静态推导而非运行观测的结论，统一标注 `[推断]`；能由代码直接读出的行为按源码事实陈述并给出锚点。所有数值推导（分位带占比、gamma 曲线采样等）只用纯数学计算。
>
> 范围提醒：WorldEngine 是「一次性顺序管线」而非 tick/ECS。它没有季节、洋流、风带、水汽输送、土壤和植被生理模型；README 中关于 rain shadow 的宣传与源码不符（详见 §2.5）。

---

## 0. 总览：从板块到冰盖的完整数据流

### 0.1 管线与阶段

```
PyPlatec 板块模拟（plates.py:21-58）
  └─ generate_plates_simulation → (heightmap, platesmap)
       │
world_gen 预处理（plates.py:92-141）
  1. World 初始化（plates.py:77-90）
  2. add_noise_to_elevation（plates.py:125-127；generation.py:68-74）
  3. place_oceans_at_map_borders（plates.py:134-135；generation.py:47-65）
  4. initialize_ocean_and_thresholds（plates.py:136；generation.py:103-118）
       │
generate_world(w, step)（generation.py:208-270）
  Stage 1  TemperatureSimulation（:235）
  Stage 2  PrecipitationSimulation（:237）
  ── if not step.include_erosion: return（:239-240）──
  Stage 3  ErosionSimulation（:241）
  Stage 4  WatermapSimulation（:245）
  Stage 5  IrrigationSimulation（:248）
  Stage 6  HumiditySimulation（:249）
  Stage 7  PermeabilitySimulation（:251）
  Stage 8  BiomeSimulation（:253）
  Stage 9  IcecapSimulation（:268）
```

Stage 之间的真实依赖只有：
`elevation/ocean → Temperature → Precipitation → Erosion → Watermap → Irrigation → Humidity → Biome → Icecap`，其中 `Permeability` 无任何消费者（`grep` 全仓仅见定义与序列化/CLI 打印，`permeability.py:12-32`）。

### 0.2 本轮相对主报告的新增静态发现速览

下表是本专项在通读核心文件与做数学推导后新增或细化的结论，后文逐一给出证明/锚点。状态栏 `[推断]` 表示静态推导，未运行验证。

| 编号 | 发现 | 证据锚点 | 状态 |
|---|---|---|---|
| N1 | **`irrigation` 图层恒为 0**：雨滴模拟只把水写进陆地格，而 `IrrigationSimulation` 只从海洋格读 `watermap`，故读到全 0；随后 `humidity = (precipitation - 3*0)/4 = precipitation/4`，Holdridge 湿度轴退化为降水分位轴 | `hydrology.py:46-57`、`irrigation.py:36-50`、`humidity.py:20-23` | `[推断]` |
| N2 | **`distance_to_sun` 只产生全局正缩放**：温度分位阈值由 `find_threshold_f` 在温度图上求得，所有温度同乘 `1/d²` 后阈值同比例缩放，`is_temperature_*` 分带、降水归一化、群系、冰盖几率全部不变；日距只影响绝对温度值/散点图/灰度图 | `temperature.py:61-63,90-95`、`temperature.py:18-26`、`basic.py:64-85` | `[推断]` |
| N3 | **`ocean_level` 参数未贯通**：`world_gen` 接收 `ocean_level` 并传入 `_plates_simulation`，但 `generate_plates_simulation` 与 `initialize_ocean_and_thresholds(world)` 都未收到它，后者用默认 `1.0`（`plates.py:136`） | `plates.py:75,100,110,136`、`generation.py:103` | 源码事实 + `[推断]` 后果 |
| N4 | **冰盖概率插值量纲混用**：`freeze_threshold`/`freeze_chance_threshold` 是相对 `temp_min` 的温差，`np.interp` 却拿绝对温度 `t` 与它们比较；`solid_map` 与判断条件都正确加了/减了 `temp_min`，唯独插值没有 | `icecap.py:57-58,65,73-75` | 源码事实 + `[推断]` 后果 |
| N5 | **河源累积流量 `water_flow[y,x] = rain_fall` 为赋值而非累加**：行优先扫描到下游格时会覆盖此前上游格累加到该格的流量，导致 `water_flow` 依赖扫描顺序，不是完整汇流累积 | `erosion.py:140-172`（尤其 `:143`、`:171`） | 源码事实 |
| N6 | **河岸侵蚀方向是降低而非抬升**：`newElevation = e + (e_river - e)*curve`，因筛选条件保证 `e > e_river`，结果是把两岸高格向下削向河面（0.2/0.05 系数）；`newElevation <= e_river` 分支不可达，且其修复语句 `data[r, x]` 用列表 `r` 作行索引是坏代码 | `erosion.py:361-378`、`:367-371` | 源码事实 |
| N7 | **ndarray 按字典方式 `["data"]` 下标**：`World.precipitation/temperature/watermap` 属性返回 ndarray，但 `contains_creek/river/main_river`、`watermap_at`、`draw_precipitation` 灰度分支、`draw_temperature_levels` 灰度分支仍写 `world.precipitation["data"]` 之类，运行即 `IndexError`；`--bw` 路径无测试覆盖 | `world.py:637-654,757-759,805-807,839-841`、`draw.py:549-555,599-605` | `[推断]` |
| N8 | **高程 hill/mountain 阈值未排除海洋**：`initialize_ocean_and_thresholds` 调 `find_threshold_f(e, 0.10)` 与 `find_threshold_f(e, 0.03)` 时不传 `ocean`，阈值按全图（含海底）分位；与温度/降水/湿度按陆地分位语义不同 | `generation.py:112-113`、`basic.py:47-85` | 源码事实 + `[推断]` 后果 |
| N9 | **降水是有符号量 `[-1,1]`**：重归一化到 `[-1,1]`（`precipitation.py:107`）；水文只对 `>0` 的格生成雨滴（`hydrology.py:72`），但侵蚀 `river_sources` 直接拿降水当 `rain_fall` 使用（可负，抵消流量）；`rivermap_update` 也直接累加可负的降水 | `precipitation.py:102-107`、`erosion.py:142,171,381-394` | 源码事实 |
| N10 | **温度海拔递减只作用于 mountain 分位以上**：`mountain_level` 是全图最高 3% 阈值，只有 `elevation > mountain_level` 的格才乘 `1-(e-ml)/30`，并在 `e>ml+29` 钳到 `0.033`；平原/丘陵无任何海拔降温 | `temperature.py:92-95`、`generation.py:112-113` | 源码事实 |
| N11 | **`Step.plates()` 三个 include 全置 True**，与 `Step.full()` 等价（`step.py:42-50`）；`generate_world` 从不检查 `include_biome`/`include_plates`（`generation.py:208-270`）；`is_applicable()` 全仓从未调用 | `step.py:24-50`、`generation.py:208-270`、`plates.py:141` | 源码事实 |
| N12 | **`biome_name_to_index` 每次调用都 `sorted(41 个键)`**，而 protobuf/HDF5 序列化逐格调用它（`World.proto` 的 biome 字段走 `numpy.vectorize(biome_name_to_index)`；HDF5 也是逐格），带来 `O(格数 × B log B)` 的隐性开销 | `biome.py:271-284`、`model/world.py:216-287`、`hdf5_serialization.py:36-39` | 源码事实 + `[推断]` 复杂度 |
| N13 | **左右环绕混合的噪声偏移与地图像素宽度不一致**：偏移写死 `width/freq`，但噪声坐标跨度是 `width*n_scale/freq`，只有 `height=1024`（`n_scale=1`）时偏移才等于一个整图周期；`height=512` 时只相当于半图，H≠1024 时环绕处并不严格无缝 | `temperature.py:71,83-88`、`precipitation.py:45,51-61` | `[推断]` |
| N14 | **阈值二分是隐性性能主项**：每次 `find_threshold_f` 约做 `log2(2000/0.005)≈19` 次全图掩码统计；默认 full 世界共 22 次调用（高程 2 + 温度 6 + 降水 2 + 水文 3 + 湿度 7 + 渗透率 2）≈ 418 次全图扫描 | `basic.py:47-85`、`temperature.py:18-26`、`precipitation.py:20-24`、`hydrology.py:77-79`、`humidity.py:29-35`、`permeability.py:15-19` | `[推断]` |
| N15 | **水文 `dq==0` 修补只对首个更优邻格生效**：`dq = int(pos_elev-e)<<2` 在落差 <1 时为 0，`if dq == 0: dq = 1` 写在 `if min_lower is None or e < min_lower:` 块内；后续落差 <1 的邻格仍得到 0 权重，不分水也不递归 | `hydrology.py:31-40` | 源码事实 |
| N16 | **降水/gamma 重归一化有零除边角**：`temp_delta` 或 `precip_delta` 为 0 时（常数图/极端参数）分别除零得 NaN；CLI 未阻止 `--gv 0` 之外导致曲线平坦的组合 | `precipitation.py:64-73,99-107`、`cli/main.py:597-601` | `[推断]` |

---

## 1. 温度模型（`TemperatureSimulation`）

### 1.1 代码地图

| 位置 | 内容 |
|---|---|
| `worldengine/simulations/temperature.py:12-27` | `execute`：取 `elevation`、`mountain_level=world.start_mountain_th()`、`ocean`，调 `_calculate`，再算 6 个陆地分位阈值并写入 `world.temperature = (t, t_th)` |
| `worldengine/simulations/temperature.py:30-95` | `_calculate`：RNG、轨道参数抽样、噪声、环绕混合、纬度因子、海拔因子 |
| `worldengine/model/world.py:508-560` | 7 个 `is_temperature_*` 谓词（阈值比较方向：`polar: t<th0`；`alpine: th1>t≥th0`；…；`tropical: t≥th5`）与 `temperature_at`/`temperature_thresholds` |
| `worldengine/simplex.py:76-98` | `snoise2`：分形 simplex 噪声，float32，按 `amp_max` 归一化 |

重要：**旁支的洋流/海温/季节/大陆度/湿度-温度耦合均不存在**。`temperature.py` 只读取 `elevation` 与 `ocean`，不读降水、海深或地形湿度；温度没有海陆差异项（海洋格与陆地格用同一公式），唯一的海陆差别来自 `execute` 里阈值统计排除了海洋（`temperature.py:19`）。

### 1.2 参数与常量表

| 名称 | 代码位置 | 值 / 推导 | 作用 |
|---|---|---|---|
| `distance_to_sun_hwhm` | `temperature.py:57` | `0.12` | 日距高斯分布的半高半宽；`sigma = 0.12/1.177410023 ≈ 0.10192` |
| `axial_tilt_hwhm` | `temperature.py:58` | `0.07` | 轴倾角高斯分布的半高半宽；`sigma ≈ 0.05945` |
| 归一化常数 | `temperature.py:61,65` | `1.177410023 = sqrt(2 ln 2)` | 把 HWHM 换成高斯标准差 |
| 日距 clamp | `temperature.py:62` | 下界 `0.1` | 禁止「行星贴恒星」；无上界 |
| 日距平方 | `temperature.py:63` | `D = clamp(N(1,σ_d),≥0.1)^2` | 逆平方律；后文统一用 `D` 表示平方后的值 |
| 轴倾角 clamp | `temperature.py:66` | `[-0.5, 0.5]` | 0.5 对应 90°（类天王星） |
| 环绕混合宽度 | `temperature.py:68` | `border = width/4` | 只在 `x ≤ border` 做左右平滑 |
| 噪声 octaves | `temperature.py:69` | `8` | `snoise2` 分形层数 |
| 噪声基频 | `temperature.py:70` | `freq = 16*8 = 128` | 噪声坐标缩放 |
| 分辨率归一 | `temperature.py:71` | `n_scale = 1024/height` | 让不同尺寸地图共享相似图案 |
| 纬度缩放 | `temperature.py:75` | `y_scaled = y/height - 0.5 ∈ [-0.5, 0.5)` | 纬度坐标 |
| 纬度权重节点 | `temperature.py:79-81` | `[α-0.5, α, α+0.5] → [0,1,0]`，`left=0,right=0` | 三角「热赤道」 |
| 噪声基址 | `temperature.py:34-35` | `base = rng.randint(0, 4096)` | 同一子种子下噪声图案的平移种子 |
| 温度组成权重 | `temperature.py:90` | `(L*12 + n*1)/13` | 纬度项 12 份、噪声 1 份 |
| 海拔递减尺度 | `temperature.py:93` | `drop = (e - ml)/30` | 每高出山线 1 个高程单位降 `1/30` |
| 海拔钳位 | `temperature.py:94` | `1 - drop` 与 `0.033` | `e > ml+29` 时取 `0.033`（≈1/30） |
| 温度阈值个数 | `temperature.py:18-26` | 6 个 `find_threshold_f(t, temps[i], ocean)` | 仅按陆地分位 |

`world.temps` 的默认值是**自上而下**的累计分位：`[0.874, 0.765, 0.594, 0.439, 0.366, 0.124]`（`cli/main.py:603` 的代码「`1 - x`」对 CLI 输入做了翻转，详见 §1.6）。

### 1.3 公式

设格点为 `(x, y)`，`H = height`，`W = width`，`α = axial_tilt`，`D = distance_to_sun²`，`e = elevation`，`ml = mountain_level`：

```
σ_d = 0.12 / 1.177410023
σ_t = 0.07 / 1.177410023
D   = max(0.1, N(1.0, σ_d))²
α   = clip(N(0, σ_t), -0.5, 0.5)

y_s = y/H - 0.5
L(y) = interp(y_s, [α-0.5, α, α+0.5], [0, 1, 0], left=0, right=0)

ns = 1024 / H
u  = x*ns/freq,  v = y*ns/freq,  freq = 128
n(x,y) = snoise2(u, v, octaves=8, base=base)
w(x,y) = snoise2((x*ns + W)/freq, v, octaves=8, base=base)
n'(x,y) = (x ≤ W/4) ? ( n*x/border + w*(border-x)/border ) : n

T0(x,y) = (12*L(y) + n'(x,y)) / 13 / D

A(e) = 1                              if e ≤ ml
     = max(0.033, 1 - (e-ml)/30)      otherwise  （实现：e>ml+29 直接 0.033）
T(x,y) = T0 * A(e)                    if e > ml
       = T0                           otherwise
```

伪代码（与原实现一一对应的 NumPy 风格）：

```
def temperature_map(world, seed):
    rng  = RandomState(seed)
    base = rng.randint(0, 4096)
    D    = max(0.1, rng.normal(1.0, 0.12/1.177410023))**2
    tilt = clip(rng.normal(0.0, 0.07/1.177410023), -0.5, 0.5)

    y_s = arange(H)/H - 0.5
    lat = interp(y_s, [tilt-0.5, tilt, tilt+0.5], [0,1,0])
    g   = snoise2((X*ns)/128, (Y*ns)/128, 8, base=base)
    g_w = snoise2((X*ns + W)/128, (Y*ns)/128, 8, base=base)
    g   = where(X <= W/4, g*X/(W/4) + g_w*(W/4-X)/(W/4), g)

    t0 = (12*lat + g) / 13 / D
    drop = (elev - ml) / 30
    alt  = where(elev > ml+29, 0.033, 1 - drop)
    T    = where(elev > ml, t0 * alt, t0)

    thresholds = [find_threshold_f(T, q, ocean) for q in world.temps] + [None]
    return T, thresholds
```

### 1.4 逐项解读

**（1）纬度与轴倾角。** `L(y)` 是在纵向上的三角折线：`α=0` 时赤道在 `y=H/2`，向两极线性降到 0；`α>0` 时热赤道下移 `α·H` 像素（南半球更热），`α<0` 北半球更热。因为 `left=0,right=0`，当 `|α|≥0.5`（被 clamp 截断）时有一半地图恒为 0，没有任何「极昼/极夜」或季节项。`axial_tilt` 的抽样是单次全局值，不是逐纬度/逐经度变化，故它只整体平移纬度带，不改变带上相对强度。`L` 是分段线性的，不像 `cos(lat)` 平滑；这是有意的简化，测试也锁定了种子下的结果（`tests/simulation_test.py:22-50`）。

**（2）噪声项。** `snoise2` 输出按 `amp_max=Σ0.5^k` 归一化，单点绝对值 ≤1（`simplex.py:89-98`；`tests/simplex_test.py:209-232` 以 `1e-6` 公差对照历史黄金值）。所以噪声对温度的贡献最多 `±1/13 ≈ ±0.077`（还要除 `D`），而纬度项最多 `12/13 ≈ 0.923`。噪声的作用是让等温线弯曲/破碎，而不是主导温度。`base = rng.randint(0,4096)` 被加在每个 octave 的 x、y 坐标上（`simplex.py:87,92,97`），等价于沿对角线平移图案。由于 `snoise2` 是 float32 向量化移植，`base` 只有 4096 种取值，但每个 stage 的 `RandomState` 由 100 个子种子各自驱动，不会跨阶段串扰。

**（3）环绕混合。** 想解决左右边缘拼接时噪声不连续。代码在左侧 `x ≤ W/4` 把原噪声和「加了一个偏移」的噪声线性交叉淡化。偏移 `W/freq` 是噪声坐标单位；而地图一整圈的噪声跨度是 `W*ns/freq`。当且仅当 `ns = 1024/H = 1`（`H=1024`）时两者相等。对默认 `H=512`，`ns=2`，偏移只等同于 `W/2` 像素，于是 `w` 实际是「半张图外」的噪声，左右边缘仍不严格周期；对非正方形地图还会在水平/垂直方向产生不同的伸长率（x、y 共用同一个 `ns`）。`[推断]` 这是确定性实现上的几何不一致，不是视觉上的硬错误，但拼图（tile）时会出现接缝。

**（4）`distance_to_sun` 与分位带的尺度不变性。** `T0` 的每一格都除以同一个正数 `D`，海拔因子 `A(e)` 与 `D` 无关。`execute` 的 6 个阈值来自 `find_threshold_f(T, temps[i], ocean)`；若 `T' = T/D`，`find_threshold_f` 在 `T'` 上返回的阈值就是原阈值 `/D`（因为 `T > e ⇔ T' > e/D`，二分框架与目标比例完全相同）。于是所有 `is_temperature_*` 比较 `T` 与阈值等价于比较 `T'` 与阈值'；下游 `PrecipitationSimulation` 用全图 min-max 归一化温度（`precipitation.py:66-72`），正缩放不改变归一化结果；降水、湿度、群系、冰盖的输入全部只通过分位或温差关系；冰盖的 `temp_min`、`freeze_threshold`、`t` 也同步缩放，比值不变（详见 §4）。因此**`distance_to_sun` 对分带/群系/冰盖结果没有影响，只影响温度绝对值、温度灰度图、散点图的横坐标以及 `--temps` 绝对值语义** `[推断]`。这是一个容易误解的「伪随机多样性」：CLI 每次世界都随机抽 `D`，但气候分类结果完全不受它影响。

**（5）海拔递减。** `ml` 是 `world.start_mountain_th()`，即 `initialize_ocean_and_thresholds` 中 `find_threshold_f(e, 0.03)` 的结果（`generation.py:112-113`）。注意该调用**没有传 `ocean`**，所以 `ml` 是「全图（含海底）最高 3% 的高程阈值」，不是「陆地最高 3%」。高海底或深海沟会拉低阈值，使更多陆地进入「山」类。`temperature.py:93-95` 只对 `e > ml` 的格乘 `1-(e-ml)/30`；`e > ml+29` 时取 `0.033`，在 `e=ml+29` 处连续衔接（`1-29/30=0.0333` vs 钳位 `0.033`）。由于 `ml` 已经是 top 3%，绝大多数陆地（97% 全图格）完全没有海拔降温。即使在山地内，`/30` 使温度下降很温和：高出山线 3 个单位才降 10%。所谓「海拔」的物理单位来自 PyPlatec 输出（`plates.py:48` 注释建议乘 2000 换算地球尺度，但代码中未做换算）；默认海洋面 `1.0` 与高程阈值都以该任意单位计。**没有以海平面为基准的递减率（lapse rate），也没有海洋性/大陆性差异。**

**（6）阈值方向与默认分位带占比。** `find_threshold_f(data, p, ocean)` 返回阈值 `e` 使「陆地中 `data > e` 的比例 ≈ p」（`basic.py:61-85`：`count(e) = masked_less_equal(mask,e).count()`，二分目标 `desired = all_land * land_perc`）。`is_temperature_polar` 是 `t < th0`（`world.py:508-512`），因此 6 个默认 `temps` 可换算成如下带占比：

| 温带名 | 判定（`world.py:508-553`） | 默认分位（`world.temps`） | 占陆地比例 |
|---|---|---|---|
| polar | `T < th0` | `temps[0] = 0.874` | `1-0.874 = 12.6%` |
| alpine | `th1 > T ≥ th0` | `temps[1] = 0.765` | `23.5-12.6 = 10.9%` |
| boreal | `th2 > T ≥ th1` | `temps[2] = 0.594` | `40.6-23.5 = 17.1%` |
| cool | `th3 > T ≥ th2` | `temps[3] = 0.439` | `56.1-40.6 = 15.5%` |
| warm | `th4 > T ≥ th3` | `temps[4] = 0.366` | `63.4-56.1 = 7.3%` |
| subtropical | `th5 > T ≥ th4` | `temps[5] = 0.124` | `87.6-63.4 = 24.2%` |
| tropical | `T ≥ th5` | — | `12.4%` |

这 7 段合计 100%，默认是**非均匀**的：subtropical 占近四分之一，warm 只有 7.3%。原因是 `temps` 数组来自经验调参（`manual/biomes.rst:39-43` 强调它们是「无量纲分位」）。CLI 的 `--temps` 语义则是**从下往上累计的 6 个数**（`cli/main.py:594-607`：用 `1 - float(x)` 转换成上表数组）。例如 CLI 默认 `0.126/0.235/0.406/0.561/0.634/0.876` 与内部数组互为补数。文档 `manual/biomes.rst:37` 也承认所有分位数无量纲。

**（7）缺失机制清单。** 无洋流（暖流/寒流）、无海温、无海陆热力差异、无盛行风、无季节/昼夜、无湿度反馈、无纬度-日距联动、无地形遮蔽。对「自研 WorldBox-like」而言，这一层的可迁移价值主要是**分位带分类框架**与**噪声-纬度混合**，而非物理量。

### 1.5 温度模型的种子与确定性

- 每个 stage 用 `RandomState(seed)` 新建局部 RNG（`temperature.py:34`），`seed` 来自 `generate_world` 的子种子槽 4（`generation.py:227,235`）。
- 抽样顺序固定：`base → distance_to_sun → axial_tilt`（`temperature.py:35,61,65`）。
- 全程不碰全局 `numpy.random`（`snoise2` 是确定性的），因此温度阶段对全局 RNG 状态无污染。
- 库调用方不重置/播种全局 RNG 也不会影响温度；但 `plates.world_gen` 的 `add_noise_to_elevation` 仍使用全局 RNG（见 Part 2）。

---

## 2. 降水模型（`PrecipitationSimulation`）

### 2.1 代码地图

| 位置 | 内容 |
|---|---|
| `worldengine/simulations/precipitation.py:15-28` | `execute`：`_calculate` 后取 2 个陆地分位阈值（`low:0.75`、`med:0.3`、`hig:None`）写入 `world.precipitation = (pre, ths)` |
| `worldengine/simulations/precipitation.py:31-109` | `_calculate`：噪声 → 环绕 → 温度/噪声归一化 → gamma 调温曲线 → 乘法 → 再归一化到 `[-1,1]` |
| `worldengine/model/world.py:497-502` | `precipitation` 属性；`World` 的 `gamma_curve`/`curve_offset` 字段（默认 1.25 / 0.2，`world.py:10-32,76-110`） |
| `manual/biomes.rst:48-61` | 对 gamma 调制的文档解释 |

### 2.2 参数与常量表

| 名称 | 代码位置 | 值 | 作用 |
|---|---|---|---|
| 噪声 octaves | `precipitation.py:42` | `6` | 分形层数 |
| 噪声基频 | `precipitation.py:43` | `freq = 64*6 = 384` | 比温度更细/更碎的降水斑块 |
| 分辨率归一 | `precipitation.py:45` | `n_scale = 1024/height` | 同温度 |
| 环绕宽度 | `precipitation.py:40` | `border = width/4` | 仅 `x < border` 混合（注意是 `<`，温度是 `≤`） |
| gamma | `precipitation.py:36` | `world.gamma_curve`，默认 `1.25` | 温度→降水曲线形状 |
| gamma 补偿 | `precipitation.py:37` | `world.curve_offset`，默认 `0.2` | 让曲线底端从 0 抬到 0.2 |
| 曲线 | `precipitation.py:99` | `t^γ*(1-o)+o` | 归一化温度到乘性权重 |
| 输出范围 | `precipitation.py:107` | `[-1, 1]` | 最终降水值域（有符号） |
| 阈值 | `precipitation.py:20-24` | `low=0.75`、`med=0.3` 陆地分位 | 只写入 `LayerWithThresholds`，下游没有实际消费者（见 §2.4） |

### 2.3 公式与伪代码

```
ns = 1024/H; freq = 384; border = W/4
raw(x,y) = snoise2(x*ns/freq, y*ns/freq, octaves=6, base=rng.randint(0,4096))
wrap(x,y) = snoise2((x*ns + W)/freq, y*ns/freq, octaves=6, base=base)
g(x,y) = (x < border) ? raw*x/border + wrap*(border-x)/border : raw

p = (g - min(g)) / (max(g) - min(g))
t = (T - min(T)) / (max(T) - min(T))        # 全图（含海洋）min/max
curve = t^gamma * (1 - offset) + offset
pre = p * curve
pre = ((pre - min(pre)) / (max(pre) - min(pre))) * 2 - 1
```

伪代码：

```
def precipitation_map(world, seed):
    rng = RandomState(seed); base = rng.randint(0, 4096)
    gamma, offset = world.gamma_curve, world.curve_offset
    H, W = world.height, world.width
    ns, freq, border = 1024/H, 384.0, W/4

    g = snoise2((X*ns)/freq, (Y*ns)/freq, 6, base=base)
    g_w = snoise2((X*ns + W)/freq, (Y*ns)/freq, 6, base=base)
    g = where(X < border, g*X/border + g_w*(border-X)/border, g)

    p = (g - g.min()) / (g.max() - g.min())
    t = (T - T.min()) / (T.max() - T.min())
    curve = power(t, gamma) * (1 - offset) + offset
    pre = p * curve
    pre = (pre - pre.min()) / (pre.max() - pre.min()) * 2 - 1
    thresholds = [("low", find_threshold_f(pre, 0.75, ocean)),
                  ("med", find_threshold_f(pre, 0.30, ocean)),
                  ("hig", None)]
    return pre, thresholds
```

### 2.4 逐项解读

**（1）「降水」并不是降水量。** 它是若干噪声乘性调权后再做全图线性归一化的 `[-1,1]` 指数。`min-max` 的两步都在**整张图（含海洋）**上进行，因此海洋的噪声极值会决定陆地降水的相对位置；给地图加一圈海洋/改变陆地占比会改变「降水」分布。值域含负值，负值格没有任何物理含义（见 N9）。水文模拟只对 `precipitation > 0` 的陆地格撒雨滴（`hydrology.py:72`），把 `[-1,0]` 的格当作「无雨」；侵蚀模拟却直接把 `precipitation` 当 `rain_fall` 加到 `water_flow`（`erosion.py:142,171`），负值会**减少**流量；`rivermap_update` 也直接传播该值（`erosion.py:381-394`）。这意味着：在 `precipitation < 0` 的地带，侵蚀的累积流量可被抵消，河网可能比「只看正值」更稀疏；而 `river_sources` 的 `RIVER_TH = 0.02` 本来就很低，符号混合对结果并非无关紧要。`[推断]`。

**（2）gamma 调制的语义。** `curve(t) = t^1.25 * 0.8 + 0.2`。它把「相对温度」映射到 `[0.2, 1.0]` 的乘性权重：温度越低，降水噪声被压得越低；温度越高，权重越接近 1。它**不是**蒸发/水汽/饱和水汽压模型，只是对高温带给一个更高的保底系数，防止冷端把降水乘成 0（代码注释 `precipitation.py:77-97` 自己也解释了这一点）。数值采样如下（`[推导]`）：

| 归一化温度 `t` | 0 | 0.1 | 0.25 | 0.5 | 0.75 | 0.9 | 1.0 |
|---|---|---|---|---|---|---|---|
| `curve(t)`（γ=1.25, o=0.2） | 0.2000 | 0.2450 | 0.3414 | 0.5364 | 0.7584 | 0.9013 | 1.0000 |

注意最后一步又把乘积 min-max 到 `[-1,1]`，因此 `curve` 只改变「乘积的空间相对分布」，不保证平均降水水平；`gamma_curve` 与 `curve_offset` 是全局可配参数（`cli/main.py:597-601` 只校验 `0 ≤ go < 1` 与 `gv > 0`）。

**（3）阈值只存不用。** `execute` 里算的 `low`（top 25% 以上）、`med`（top 70% 以上）阈值（`precipitation.py:20-24`）保存在 `LayerWithThresholds.thresholds` 中，供 protobuf/HDF5 序列化与可能的显示使用；但降水/群系/水文/侵蚀逻辑没有任何地方读取 `precipitation` 的阈值。实际降水分带完全由湿度量化（§3）与 Holdridge 的 `humidity` 完成。这意味着阈值 `low/med/hig` 的「75%/30%」与地图上的 `is_precipitation_*` 之间没有下游一致性保证。

**（4）环绕混合。** 与温度相同的问题：偏移 `W/freq` vs 地图跨度 `W*ns/freq`，H=512 时不是整图周期（N13）；且降水用 `x < border`，温度用 `x ≤ border`，边界像素处理不一致。左侧 1/4 以外的右边界不混合，所以如果打算左右无缝拼接，只有左边缘被平滑，右边缘直接截断。`[推断]`。

**（5）零除/常量图边角。** 如果 `g` 为常数（极小地图、全部同值）则 `g.max()-g.min()=0`，`p` 出 NaN；若温度图为常数则 `temp_delta=0`，`t` 出 NaN；若 `pre` 乘完 `curve` 后为常数则最后一步出 NaN。正常路径下这几率极低，但自研实现应显式短路/兜底 `[推断]`。

**（6）种子。** 只用 `RandomState(seed)` 取一次 `base`（`precipitation.py:33-34`），与温度互不干扰。`base ∈ [0,4095]` 意味着同一尺寸下「降水噪声形状」只有 4096 种；不同 `gamma/offset` 会改变权重但不动噪声。

### 2.5 「雨影 / 风带 / 水汽」核查结论

专项任务要求以源码为准核查这些机制。结论是：**全都没有实现**。

- 在 `worldengine/simulations/` 下检索 `moisture`、`wind`、`rain shadow`、`orographic`、`water vapor`、`humidity` 等关键字：只有 `humidity.py` 与生成湿度层，没有水汽输送/风带/迎风坡-背风坡逻辑。
- 降水只依赖两类输入：`snoise2` 噪声 与 全局归一化温度（`precipitation.py:31-109`）；只读取 `world.gamma_curve`、`world.curve_offset`、`world.layers["temperature"]`、尺寸；不读取 `elevation`、`ocean`、`watermap`、风向或经纬度/科氏力。
- README 的算法说明提到有 rain shadow（`README.md:17,214-218`），但代码中不存在任何对应分支；`manual/biomes.rst` 也只描述 Holdridge 两轴与 gamma 调温曲线，没有雨影章节。因此文档宣称与实现不一致，属于过时/愿景文案。
- 从设计角度，WorldEngine 用「温度调制后的噪声 + 分位湿度」替代了「水汽输送型降水」：成本低、无需迭代，但失去了迎风坡/内陆干旱/雨影等地理因果结构；这对自研 WorldBox-like 是最大的可升级点之一（见 Part 2 的迁移配方）。

---

## 3. 灌溉、湿度与气候分类

### 3.1 灌溉模拟（`IrrigationSimulation`）

`worldengine/simulations/irrigation.py:17-54`：

- `radius = 10`（`irrigation.py:21`），对每个格构造 21×21 的核：`logs(dx,dy) = ln(sqrt(dx²+dy²) + 1) + 1`（`irrigation.py:24-27`）。
- 用 `numpy.nditer` 遍历全图（`irrigation.py:32`）；**只有当中心格是海洋**（`if world.is_ocean((x,y))`，`:36`）时，读取 `world.layers["watermap"].data[y, x]`（`:49`），除以对应 `logs` 切片（`:45`），累加到以该格为中心的 21×21 窗口（`:48-50`）。
- 返回值初始化为 `numpy.zeros((height, width), dtype=float)`（`irrigation.py:29-30`），所以若所有海洋格的 `watermap` 都是 0，返回整个零矩阵。

### 3.2 为什么 `irrigation` 恒为 0（静态证明）

这是本专项最重要的新发现，需要把两段代码合起来看：

1. `WatermapSimulation._calculate` 中，`_watermap_data = numpy.zeros((H,W), float)`（`hydrology.py:59`）。
2. 所有水滴起点来自 `land_sample = world.random_land(n)`（`hydrology.py:67`），而 `random_land` 只在 `land = numpy.invert(self.layers["ocean"].data)` 为 True 的格上采样（`model/world.py:383-398`），因此起点一定是陆地格；循环还有 `if world.precipitations_at((x,y)) > 0` 过滤（`hydrology.py:72-73`）。
3. `droplet`（`hydrology.py:18-57`）在遍历 8 邻域时，对每个更低邻格 `p` 都有 `if not world.is_ocean(p):` 守卫（`hydrology.py:48`），之后才写入 `_watermap[py, px] += ql`（`:53`）与递归（`:55`）。`else` 分支的终点沉积 `_watermap[y, x] += q`（`:57`）只在当前格（递归链中始终为陆地，因为非陆地邻格被前述守卫拦下）执行。
4. 因此 `_watermap_data` **在所有海洋格上恒等于 0.0**（初始化为 0，且没有任何代码路径向海洋格写入）。
5. `IrrigationSimulation` 只对**海洋中心格**读取 `world.layers["watermap"].data[y, x]`（`irrigation.py:36,49`）。每次读取值都是 0.0，除以 `logs_relevant` 仍是 0，累加到 `values` 不改变任何元素。于是 `irrigation` 图层恒为 0。
6. `HumiditySimulation._calculate`（`humidity.py:15-36`）：
   ```
   data = (P*1.0 - I*3) / (1.0 + 3) = (P - 0) / 4 = P / 4
   ```
   而 `find_threshold_f(P/4, q, ocean)` 返回的阈值恰好等于 `find_threshold_f(P, q, ocean) / 4`（正数缩放保序）；`is_humidity_*` 的 `data ≥ th` 比较与 `P ≥ 4*th` 完全等价。因此**湿度 8 级分带在数学上等价于对降水层做 `humids` 分位分带**。

把上述推理写成一句话：**「灌溉」阶段的设计意图（沿海海洋水汽向内陆扩散、随距离衰减，再与降水加权合成湿度）在实现里因为「水只存在陆地、灌溉只从海洋取水」这一对互为镜像的过滤而完全没有生效；湿度阶段的减法、3 倍权重也从未起作用。** `[推断]`（静态不可达证明；可通过断言 `numpy.any(world.layers["irrigation"].data)` 为 False 或 `allclose(humidity, precipitation/4)` 来运行验证，本轮未运行项目代码。）

附带两个次级观察：
- 即便修好 `watermap` 的写入路径，`humidity.py:20-23` 里 `irrigationWeight=3` 是**减去**的（`P*1 - I*3`），语义上会让「靠近海洋/高灌溉」的格湿度更低，与「水汽多则湿润」直觉相反；如果自研迁移，需要把符号和归一化重新定义 `[推断]`。
- `IrrigationSimulation` 的计算开销不小：对每个海洋格做 21×21 切片累加，代价约 `O(#ocean × 441)`；在 512×512 且海洋占 60% 时约 7000 万次浮点/索引操作，而结果恒为 0 `[推断]`。对性能敏感的实现来说这是纯粹的浪费。

### 3.3 湿度层的量化语义与分位带

`worldengine/simulations/humidity.py:28-35`：

```
quantiles["12"] = find_threshold_f(data, humids[6], ocean)   # humids[6]=0.002
quantiles["25"] = find_threshold_f(data, humids[5], ocean)   # 0.014
quantiles["37"] = find_threshold_f(data, humids[4], ocean)   # 0.073
quantiles["50"] = find_threshold_f(data, humids[3], ocean)   # 0.236
quantiles["62"] = find_threshold_f(data, humids[2], ocean)   # 0.507
quantiles["75"] = find_threshold_f(data, humids[1], ocean)   # 0.778
quantiles["87"] = find_threshold_f(data, humids[0], ocean)   # 0.941
```

`humids` 默认 `[0.941, 0.778, 0.507, 0.236, 0.073, 0.014, 0.002]`（`cli/main.py:615`；`world_gen` 默认相同 `plates.py:98`）。注意键名与阈值大小是**反向**的：`"12"` 对应最湿润的顶部 0.2%，`"87"` 对应最干旱的底部 5.9%。`world.py:576-628` 的谓词方向为：

| 级别 | `world.py` 谓词 | 条件 | 默认占陆地比例（由 `humids` 推导） |
|---|---|---|---|
| superhumid | `is_humidity_superhumid` | `data ≥ q[12]` | `0.2%` |
| perhumid | `is_humidity_perhumid` | `q[12] > data ≥ q[25]` | `1.4-0.2 = 1.2%` |
| humid | `is_humidity_humid` | `q[25] > data ≥ q[37]` | `7.3-1.4 = 5.9%` |
| subhumid | `is_humidity_subhumid` | `q[37] > data ≥ q[50]` | `23.6-7.3 = 16.3%` |
| semiarid | `is_humidity_semiarid` | `q[50] > data ≥ q[62]` | `50.7-23.6 = 27.1%` |
| arid | `is_humidity_arid` | `q[62] > data ≥ q[75]` | `77.8-50.7 = 27.1%` |
| perarid | `is_humidity_perarid` | `q[75] > data ≥ q[87]` | `94.1-77.8 = 16.3%` |
| superarid | `is_humidity_superarid` | `data < q[87]` | `5.9%` |

（合计 100%；`humids[i]` 表示「从阈值往上有 `humids[i]` 比例陆地」，因此带边界是 `100-humids[i]` 的累计干侧比例。`[推导]`）

这套参数在原注释中被描述为「原本均分 12.5%，改成钟形曲线后效果更好」（`humidity.py:25-26`）。确实，带占比呈钟形（5.9/16.3/27.1/27.1/16.3/5.9/1.2/0.2），两端窄、中间宽。CLI `--humidity` 接受 7 个**自下而上累计**的数并做 `1 - x` 翻转（`cli/main.py:609-619`）。

关键结论：**由于 irrigation ≡ 0，湿度的 8 个分位阈值就是降水的分位阈值除以 4；群系的湿度轴实质上是「温度经 gamma 调制后的噪声的分位等级」。** 这让「湿度」层不包含任何距离海洋、蒸发、水汽或土壤信息。`manual/biomes.rst:39-43` 也明说分位是排名阈值而非物理湿度。`[推断]`（静态等价）。

### 3.4 Holdridge 式生命带：7 温度带 × 8 湿度级的查表

`manual/biomes.rst:11,28,37,39-43` 说明本项目采用 Holdridge 生命带的二维分类（温度轴 + 湿度/降水轴），但所有轴都是**无量纲分位**而非真实 °C/mm；因此它是「Holdridge 风格的查表」，不是严格生物气候学实现。`biome.py:25-111` 的嵌套 `if/elif` 就是这张 7×8 表的硬编码。完整映射如下（列 = 湿度从干到湿）：

| 温度带 \ 湿度 | superarid | perarid | arid | semiarid | subhumid | humid | perhumid | superhumid |
|---|---|---|---|---|---|---|---|---|
| polar | polar desert | ice | ice | ice | ice | ice | ice | ice |
| alpine | subpolar dry tundra | subpolar moist tundra | subpolar wet tundra | subpolar rain tundra | subpolar rain tundra | subpolar rain tundra | subpolar rain tundra | subpolar rain tundra |
| boreal | boreal desert | boreal dry scrub | boreal moist forest | boreal wet forest | boreal rain forest | boreal rain forest | boreal rain forest | boreal rain forest |
| cool | cool temperate desert | cool temperate desert scrub | cool temperate steppe | cool temperate moist forest | cool temperate wet forest | cool temperate rain forest | cool temperate rain forest | cool temperate rain forest |
| warm | warm temperate desert | warm temperate desert scrub | warm temperate thorn scrub | warm temperate dry forest | warm temperate moist forest | warm temperate wet forest | warm temperate rain forest | warm temperate rain forest |
| subtropical | subtropical desert | subtropical desert scrub | subtropical thorn woodland | subtropical dry forest | subtropical moist forest | subtropical wet forest | subtropical rain forest | subtropical rain forest |
| tropical | tropical desert | tropical desert scrub | tropical thorn woodland | tropical very dry forest | tropical dry forest | tropical moist forest | tropical wet forest | tropical rain forest |

（`biome.py:25-109`；polar 的 `is_humidity_superarid` 之外一律 ice，alpine 在 arid 之外走 `else`，等等。）

不变量与边界：
- 不同陆地群系共 **39** 个（2+4+5+6+7+7+8），加 `ocean` 共 40 个实际会输出的名字；`Biome` 注册表却包含 **41** 个名字——多出来的 `sea` 从未被 biome 模拟产出（只在着色表和测试对账里出现），而 `biome.py:110-111` 的 `else: "bare rock"` 会产出却**没有注册**（`Biome.by_name` 在未注册时直接 `raise Exception("No biome named 'bare rock'")`，见 `biome.py:27-30`；`World.biome_at` 的 `if b is None` 分支实际不可达；好在它只在温度谓词全部漏掉时才会出现，正常分带不会走到）。
- `ocean` 判定在温度之前（`biome.py:22-23`），因此海洋不受温度/湿度影响。
- 降水的 6 个 `temps` 阈值方向、湿度的 8 级比较全部是 `≥`/`<` 交替，边界值归入「较暖/较湿」一侧（如 `tropical: t ≥ th5`、`superhumid: data ≥ q12`）。
- 群系在 `numpy.zeros((H,W), dtype=object)` 的字符串数组里逐格写入（`biome.py:19-115`），内存与序列化都按字符串处理；`biome_cm` 是计数统计（`biome.py:112-114`），`cm` 返回时永远是空 dict（`biome.py:16` 定义后从未写入，它用于 verbose 打印而实际无内容）。这也是一个小的遗留缺陷。

### 3.5 Köppen、土壤与植被

- **Köppen 分类没有实现**。`manual/biomes.rst:19` 明确解释拒绝 Köppen 的理由：WorldEngine 只有年平均温度/降水，没有季节变化，而 Köppen 依赖最冷月/最暖月与季节降水分配；所以采用 Holdridge 二维表。全仓没有 Köppen 相关代码。
- **没有土壤层**。唯一类似「地下属性」的图层是 `permeability`（§4.4），它是纯噪声，无任何模拟或生物群系消费者；`manual` 也没有土壤分类。
- **没有植被层**。植被仅在绘图侧以装饰性图案出现（`drawing_functions.py` 的森林/热带雨林图章，依据的是 biome 分组掩码，不是生态模拟）；`biomes.scm`（435 行）是 GIMP Script-Fu 图层脚本，不参与运行时。古地图的 `BiomeGroup`（`worldengine/biome.py:41-99`，13 个分组）也只是给 `draw_ancientmap` 的掩码分组用。

---

## 4. 冰盖（`IcecapSimulation`）与渗透率（`PermeabilitySimulation`）

### 4.1 冰盖的常量与公式

`worldengine/simulations/icecap.py:17-93`：

| 名称 | 行 | 值 | 含义 |
|---|---|---|---|
| `max_freeze_percentage` | `:36` | `0.60` | 最冷的 x% 区域会完全冻结 |
| `freeze_chance_window` | `:39` | `0.20` | 可冻结区域中最暖的 x% 由 RNG 决定 |
| `surrounding_tile_influence` | `:42` | `0.5` | 邻域对冻结概率的修正幅度 |
| `temp_min` | `:45` | `temperature.min()` | 全图最低温（含海洋/陆地） |
| `freeze_threshold` | `:48,57` | `(polar_th - temp_min)*0.60` | 相对 `temp_min` 的冻结上限温差 |
| `freeze_chance_threshold` | `:58` | `freeze_threshold*(1-0.20)` | 保证冻结的温差上限 |
| `solid_map` | `:65` | `(T ≤ freeze_chance_threshold + temp_min) | ~ocean` | 陆地或「必冻海洋」视为固体 |
| 机会窗口 | `:73-75` | `T - temp_min < freeze_threshold` 时按 `interp` 给概率 | 见下 |
| 邻域修正 | `:80-87` | `count_nonzero(3×3 的 solid_map)`，减中心后映射到 `[-1,1]`，乘 0.5 加到 chance | 仅非边界格 |
| 随机判定 | `:89` | `rng.rand() <= chance` | 冻结 |
| 厚度 | `:91` | `freeze_threshold - (T - temp_min)` | 任意单位；越冷越厚 |

伪代码：

```
def icecap(world, seed):
    T, ocean = temperature, ocean
    tmin = T.min()
    polar_th = world.temperature_thresholds()[0][1]
    ft  = (polar_th - tmin) * 0.60
    fct = ft * 0.80
    ice = zeros(H, W); rng = RandomState(seed)
    solid = (T <= fct + tmin) | (~ocean)

    for y in range(H):
      for x in range(W):
        if not ocean[y, x]:              # 只考虑海洋格；河流/湖泊 TODO 未实现
            continue
        t = T[y, x]
        if t - tmin < ft:
            chance = interp(t, [tmin, fct, ft], [1.0, 1.0, 0.0])   # ← 量纲缺陷
            if 0 < x < W-1 and 0 < y < H-1:
                n = count_nonzero(solid[y-1:y+2, x-1:x+2]) - (1 if solid[y,x] else 0)
                chance += interp(n, [0, 8], [-1.0, 1.0]) * 0.5
            if rng.rand() <= chance:
                solid[y, x] = True
                ice[y, x] = ft - (t - tmin)
    return ice
```

### 4.2 量纲缺陷与「概率窗口被架空」的推导

代码在三处混用了绝对温度与相对温差：

- `solid_map`（`:65`）：`T <= freeze_chance_threshold + temp_min`，正确地把温差换回绝对温度。
- 条件（`:73`）：`t - temp_min < freeze_threshold`，正确地在温差域比较。
- **插值（`:75`）：`numpy.interp(t, [temp_min, freeze_chance_threshold, freeze_threshold], [1,1,0])`，第一个 xp 是绝对温度，后两个 xp 却是相对温差。**

正确的写法应为 `interp(t - temp_min, [0, fct, ft], [1,1,0])` 或 `interp(t, [temp_min, temp_min+fct, temp_min+ft], [1,1,0])`。当前写法只有在 `temp_min ≈ 0` 时才近似正确。更糟的是，`temperature` 可以取负值（纬度因子 `L=0` 的两极且噪声 `n<0` 时 `T = n/(13D) < 0`，山地再乘 `A(e)`），典型 `temp_min` 为负值。设 `tmin < 0`，则「所有满足 `t - tmin < ft` 的格都得到 chance=1」的条件是 `tmin + ft ≤ fct`（因为 `t < tmin + ft`，若该上界不超过插值点 `fct`，则全部落在 `[tmin, fct]` 的平坦段），等价于：

```
tmin + ft ≤ 0.8·ft  ⇔  tmin ≤ -0.2·ft  ⇔  tmin ≤ -0.12·(polar_th - tmin)
                     ⇔  tmin ≤ -0.136·polar_th   (近似)
```

只要最低温比「极地带阈值」暖不了多少（典型 `temp_min` 是负的，`polar_th` 是正的），该条件成立，于是：**所有满足 `t - temin < ft` 的海洋格在插值阶段全部拿到 `chance = 1.0`，`freeze_chance_window` 所设计的线性概率斜坡完全失效；唯一的随机性来自邻域修正——当某格周围 3×3 内没有其他 solid 格时 `chance` 被减 0.5（即 0.5 概率冻结），只要有一个固体邻居 `chance ≥ 1.0` 就必冻。** 由于扫描顺序是从上到下、从左到右，`solid_map` 就地更新（`:90`），冰会按扫描顺序「传染」并形成一块块；行序/列序变化会改变结果 `[推断]`。以上数值条件依赖实际 `polar_th`/`temp_min`，需运行验证，但从代码语义看这是稳健的近似结论。

另一个细节：陆地始终在 `solid_map` 中为 True（`:65` 的 `| ~ocean`），所以陆地邻格也会给海洋格贡献邻域修正，即使陆地本身不结冰。`[推断]`。

### 4.3 冰盖的语义总结

- 冰盖只出现在**海洋**格；陆地不结冰（陆地的「冰」由 polar 群系里的 `ice`/`polar desert` 表达，不走 `icecap` 层）。
- 冷源用的是 `polar` 温度阈值，但阈值是陆地分位（`temperature.py:19`），而 `temp_min` 取自全图；两者的口径混用会导致「最冷 60%」的绝对温差与海洋实际温度分布不一定对齐 `[推断]`。
- 厚度公式 `ft - (t - tmin)` 在 `t` 越冷时越大，最大约 `ft`；单位是温度任意单位，没有米/冰厚换算。
- 只用一个 `RandomState(seed)`，每格最多消耗 1 个 `rand()`，种子来自子种子槽 8（`generation.py:231,268`）。扫描顺序固定，结果对同一种子可复现。
- 注释里的 TODO（沙漠行星是否仍冻结、冻结河流/湖泊）说明这是半成品（`icecap.py:10-11`）。

### 4.4 渗透率（`PermeabilitySimulation`）

`worldengine/simulations/permeability.py:7-32`：

- `_calculate(seed, width, height)`：`base = RandomState(seed).randint(0,4096)`；`octaves=6`、`freq=64*6=384`；`snoise2(x/freq, y/freq, 6, base=base)`（`permeability.py:24-32`）。**没有 `n_scale`，没有左右环绕混合**，所以它与温度/降水的图案不同分辨率，且分辨率改变时图案会变（与那两层的分辨率归一化设计不一致）。
- 阈值 `low = find_threshold_f(perm, 0.75, ocean)`、`med = find_threshold_f(perm, 0.25, ocean)`、`hig = None`（`permeability.py:15-19`），按陆地分位。
- 它只被写入 `world.layers["permeability"]`，用于 protobuf 字段 21 与 HDF5 组、`World.has_permeability()`（`world.py:884-915`）与 `cli info`；**全仓没有任何气候、水文、群系或绘图代码读取它**（`grep` 仅见这些位置）。因此在行为上它是惰性层，只是为未来「土壤吸收/渗透」预留。若自研迁移，建议删除或明确让它参与下渗/径流分配，而不是保留无用层。

---

## 5. Part 1 小结：可直接带走的结论

1. **温度**只由「三角纬度 × 轴倾角平移 + 8 阶 simplex 噪声（占 1/13）+ 日距全局正缩放 + 仅山地分位以上的 /30 海拔衰减」构成；`distance_to_sun` 对分类结果无效，`--temps` 是自下而上的累计分位。
2. **降水**是 6 阶噪声乘 `t^1.25*0.8+0.2` 再全图归一到 `[-1,1]` 的有符号指数；没有雨影、风带、水汽、海拔或海距项，README 的 rain shadow 宣称不实。
3. **灌溉恒 0、湿度=降水/4**（静态推导），湿度 8 级就是降水的分位带；Holdridge 的 7×8 表给出 39 个陆地群系，注册表多一个未用的 `sea`、少注册了 `bare rock`。
4. **冰盖**只冻海洋，概率插值存在绝对温度/相对温差混用，在典型参数下会使 `freeze_chance_window` 的概率斜坡饱和为 1，只剩邻域修正提供随机性。
5. **渗透率**是 6 阶噪声的惰性层，无消费者；无土壤、无植被、无 Köppen。
6. 气候链的所有分类阈值都依赖 `find_threshold_f`（约 19 次全图掩码扫描/次，默认 full 世界约 22 次调用），且高程阈值未排除海洋；这些是性能与语义上的共同边界。

Part 2 将从 `erosion.py` 的水文/侵蚀开始，随后是 PyPlatec 接口与 `generation.py` 9 阶段/子种子表、protobuf/HDF5/绘图、关键数据结构字段表、自研 WorldBox-like 的科学化生成配方与避坑清单。
