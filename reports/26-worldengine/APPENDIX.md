# 26-worldengine 详实附录（APPENDIX）

> 配套文档：`REPORT.md`（主报告）、`SUMMARY.md`（导航摘要）、`READING_LOG.md`（逐文件精读台账）、`ESSENCE.md`（精华卡）、`notes/`（Agent Notes）。本附录汇总数据结构字段表、常量参数表、核心公式/伪代码、端到端调用链、证据锚点索引（≥30 条）、术语速查与未验证项，所有锚点均基于 `repos/26-worldengine` commit `3b9113e` 复核。

## A0. 全模块覆盖表

| 模块/目录 | 职责 | 关键文件（行数） | 是否精读 | 核心机制 | 可借鉴点 | 局限/风险 |
|---|---|---|---|---|---|---|
| `worldengine/` 顶层工具 | 装配与通用算法 | `plates.py`(141)、`generation.py`(270)、`step.py`(53)、`common.py`(191)、`simplex.py`(98)、`astar.py`(231)、`biome.py`(284)、`basic_map_operations.py`(24) | 全部全文 | PyPlatec 封装 + 地形预处理 + 噪声 + 可分离卷积 + A* + 元类注册 | 分阶段管线、子种子表、分位阈值、anti_alias/count_neighbours、float32 噪声移植 | `Step.plates()` 矛盾；basic_map_operations 死代码；A* 朴素实现 |
| `worldengine/simulations/` | 9 个生成模拟 + 阈值工具 | temperature(95)、precipitation(109)、erosion(393)、hydrology(80)、irrigation(54)、humidity(36)、permeability(32)、biome(116)、icecap(93)、basic(85) | 全部全文 | 温度/降水/河流侵蚀/雨滴水文/海陆距离/湿度/Holdridge/海冰 | 公式简单可解释、可按数据类型分阶段复用 | 大量 Python 逐格/递归；`is_applicable` 未调用；permeability 未消费；无雨影/季节 |
| `worldengine/model/world.py` | 世界状态容器与序列化 | `world.py`(915) | 全文 | `World.layers` dict + Layer 三种包装 + protobuf 读写 + 查询辅助 | 图层与阈值/分位同存同行；形状校验；坐标辅助 | biome 存 object 字符串；逐格 protobuf 读写；缺参数持久化；`width/height` 冗余 deprecated |
| `worldengine/cli/main.py` | CLI 入口 | `main.py`(783) | 全文 | argparse + 5 操作 + 种子/参数校验 + 默认 PNG 输出 + 手写 protobuf tag 校验 | 清晰的操作/参数分组；输出命名规则；verbose | `--step` 与 OPERATOR 重叠；`load_world` 仅 protobuf；`check_step` 死分支 |
| `worldengine/draw.py`、`drawing_functions.py` | 渲染 | draw(849)、drawing_functions(542) | 分段全文（颜色表抽样） | 图层→RGBA/灰度 PNG；卫星图；散点图；古地图像素图案 | 不依赖 PIL；blessed 回归；散点图 QA；古地图群组掩码防重叠 | 逐像素 Python；硬编码色表/阈值；precipitation 彩色图画湿度 |
| `worldengine/image_io.py` | 图像 I/O | `image_io.py`(296) | 全文 | `PNGWriter/PNGReader` 封装 pypng；`set_pixel` 补全通道；`flatten("C").tolist()` | 单一外部库出口，可替换；测试用读回 | `set_pixel` 慢；读取统一转 uint16 |
| `worldengine/hdf5_serialization.py`、`imex/` | 可选存取/导出 | hdf5(227)、imex(167) | 全文 | HDF5 group/dataset `write_direct`；GDAL ENVI 中转导出 | 双格式互操作；GDAL 重采样/归一化/裁剪 | 命名 `load_world_to_hdf5` 反向；CLI 未接 HDF5 读；GDAL 仅导出 elevation |
| `worldengine/protobuf/`、`World.proto` | 存档 schema | `World.proto`(116)、`World_pb2.py`(50) | 全文 | proto2 字段 1–36；Double/Boolean/Integer Matrix 行嵌套；magic/version | 显式字段号与可选字段；跨语言 | 生成版本 6.33.1 vs 依赖 >=4.21；无 raw/压缩；缺气候参数 |
| `tests/` | 测试 | 11 个 `*_test.py`（49 test 函数）+ blessed 生成脚本 | 全文 | blessed 图像逐像素；噪声金值；RNG 序列锁；biome 索引锁；海深矩阵 | 生成器回归三件套 | 依赖外部 `worldengine-data`；Windows skip；核心生成仅“不爆炸” |
| `manual/`、`docs/`、根目录文件 | 文档与构建 | README(376)、CHANGELOG(84)、biomes.rst(81)、cli.rst(100)、Biomes.html(26KB)、pyproject.toml、Dockerfile、setup_venv.sh、biomes.scm | 文档全文/摘要；Biomes.html 检索 | 用户手册、Holdridge 说明、CLI 选项、打包与 CI | Holdridge 分位语义解释；CI 矩阵 | README 宣称雨影不实；版本口径不一致；biomes.scm 无引用 |
| `.github/`、`bin/` | CI/容器 | ci.yml、release.yml、run_in_docker.sh | 摘要 | CI 三平台 × 3.11–3.14；Docker python:3.11-slim + hdf5 | 回归与 smoke 命令 | release.yml 未细读 |

## A. 核心数据结构字段表

### A.1 `World`（`worldengine/model/world.py:76-110`）

| 字段 | 类型 | 语义 | 内存布局/容器选型与原因 |
|---|---|---|---|
| `name` | `str` | 世界名（文件名基） | 单值；CLI 缺省 `seed_<N>`（`cli/main.py:572-575`） |
| `size` | `Size(width,height)`（`:10-19`） | 尺寸 | 两个 int；与扁平 `width/height` 冗余 |
| `seed` | `int` | 主种子（0..65535） | 参数校验 `cli/main.py:564-567`；protobuf 为 int32 |
| `temps` | `list[float]` 长度 6 | 温度分位（每项=高于阈值比例） | 默认 `[0.874,0.765,0.594,0.439,0.366,0.124]`（`:87`）；未持久化 |
| `humids` | `list[float]` 长度 7 | 湿度分位 | 默认 `[0.941,0.778,0.507,0.236,0.073,0.014,0.002]`（`:88`）；未持久化 |
| `gamma_curve` / `curve_offset` | `float` | 降水温度调制参数 | 默认 1.25 / 0.2（`:89-90`）；未持久化 |
| `generation_params` | `GenerationParameters(n_plates:int, ocean_level:float, step:Step)`（`:22-32`） | 生成元参数 | 只有 seed/n_plates/ocean_level/step.name 写入存档 |
| `layers` | `dict[str, Layer]` | 全部图层 | 键为字符串；每层独立 numpy 数组（按字段分数组/SoA 风格）；无 schema 校验 |
| `width,height,n_plates,step,ocean_level` | 扁平属性 | 兼容旧代码 | `# Deprecated`（`:104`），但全仓库仍大量使用 |

### A.2 Layer 家族（`world.py:35-73`）

| 类 | 字段 | 类型 | 使用图层 | 关键说明 |
|---|---|---|---|---|
| `Layer` | `data` | `numpy.ndarray` | `plates`(uint16)、`ocean`(bool)、`sea_depth`(float64)、`irrigation`(float64)、`river_map`、`lake_map`、`icecap`、`biome`(object/str) | 通用 2D 图层；`biome` 用 `dtype=object` 存字符串（`simulations/biome.py:18-19` 注释内存昂贵） |
| `LayerWithThresholds` | `data`, `thresholds` | ndarray + `list[(str, float|None)]`（elevation/precipitation/temperature/permeability）或 `dict[str,float]`（watermap） | `elevation`（sea/plain/hill/mountain）、`precipitation`（low/med/hig）、`temperature`（7 项）、`permeability`（low/med/hig）、`watermap`（creek/river/main river） | 阈值随数据走；`watermap` 阈值是 dict 但被同一类包装——类型不纯 |
| `LayerWithQuantiles` | `data`, `quantiles` | ndarray + `dict[str,float]` | `humidity` | 键 `"12","25","37","50","62","75","87"`；protobuf 存为 `DoubleQuantile{key:int,value:double}`（`world.py:169-174`），读回 `str(key)`（`:195-199`） |

### A.3 protobuf `World` 消息（`World.proto:1-116`，`world.py:216-370`）

| 字段号 | 字段 | proto 类型 | 可选 | 说明 |
|---|---|---|---|---|
| 1 | `worldengine_tag` | int32 required | 否 | “Woen” 打包（`world.py:207-209`） |
| 2 | `worldengine_version` | int32 required | 否 | `major<<24|minor<<16|patch<<8`（`world.py:211-214`） |
| 3–5 | `name`/`width`/`height` | string/int32/int32 | required | 世界标识 |
| 6 | `heightMapData` | DoubleMatrix | required | 高程 |
| 7–9 | `heightMapTh_sea/plain/hill` | double | required | 高程阈值 |
| 10 | `plates` | IntegerMatrix | required | 板块 id |
| 11–12 | `ocean` / `sea_depth` | BooleanMatrix / DoubleMatrix | required | 海洋与海深 |
| 13 | `biome` | IntegerMatrix | optional | 排序后名称索引 |
| 14 | `humidity` | DoubleMatrixWithQuantiles | optional | data + 7 quantiles |
| 15 | `irrigation` | DoubleMatrix | optional | 距海衰减场 |
| 16–18 | `permeabilityData` + `permeability_low/med` | DoubleMatrix + 2 double | optional | 未被消费但写入 |
| 19–22 | `watermapData` + `watermap_creek/river/mainriver` | DoubleMatrix + 3 double | optional | 雨滴水量图 |
| 23–25 | `precipitationData` + `precipitation_low/med` | DoubleMatrix + 2 double | optional | 降水 |
| 26–32 | `temperatureData` + `temperature_polar/alpine/boreal/cool/warm/subtropical` | DoubleMatrix + 6 double | optional | 温度 |
| 33 | `generationData` | GenerationData | optional | `seed,n_plates,ocean_level,step`（`World.proto:44-49`） |
| 34–35 | `lakemap` / `rivermap` | DoubleMatrix | optional | 湖泊 0.1 标记 / 河流累积降水 |
| 36 | `icecap` | DoubleMatrix | optional | 海冰厚度 |

嵌套：`DoubleMatrix{repeated DoubleRow rows=1}`、`DoubleRow{repeated double cells=1}`；另有 `BooleanMatrix/BooleanRow`、`IntegerMatrix/IntegerRow`、`ByteRow`（未用）。HDF5 层级见 `hdf5_serialization.py:9-109`（`general`、`elevation/data+thresholds`、`plates`、`ocean`、`sea_depth`、`biome`、`humidity/{data,quantiles}`、`irrigation`、`permeability/{data,thresholds}`、`watermap/{data,thresholds}`、`precipitation/{data,thresholds}`、`temperature/{data,thresholds}`、`icecap`、`lake_map`、`river_map`、`generation_params`）。

### A.4 生物群系注册表（`worldengine/biome.py`）

| 结构 | 类型 | 说明 | 锚点 |
|---|---|---|---|
| `_BiomeMetaclass.biomes` | `dict[str, type]` | 类名去驼峰（`TropicalRainForest`→`"tropical rain forest"`）→ 类；不含基类 `Biome` | `biome.py:13-22` |
| `BiomeGroup` 子类（13 个） | 类继承 | `BorealForest`、`CoolTemperateForest`、`WarmTemperateForest`、`TropicalDryForestGroup`、`Tundra`、`Iceland`、`Jungle`、`Savanna`、`HotDesert`、`ColdParklands`、`Steppe`、`CoolDesert`、`Chaparral` | `biome.py:41-99` |
| `Biome` 子类（41 个） | `Biome` + 群组多继承 | `Ocean`、`Sea` + 39 个陆地生物群系；按排序名映射 0..40 | `biome.py:102-264`；`tests/biome_test.py:35-110` |
| `biome_name_to_index` / `biome_index_to_name` | 函数 | 排序后列表线性查找；protobuf/HDF5 存档接口 | `biome.py:271-284` |

### A.5 温度/湿度/生物群系枚举速查

| 温度带（从冷到热） | 判定（`world.py:508-553`） | 湿度级（从干到湿） | 判定（`world.py:576-628`） |
|---|---|---|---|
| polar | `t < th[0]` | superarid | `t < quantiles["87"]` |
| alpine | `th[0] <= t < th[1]` | perarid | `quantiles["87"] <= t < quantiles["75"]` |
| boreal | `th[1] <= t < th[2]` | arid | `quantiles["75"] <= t < quantiles["62"]` |
| cool | `th[2] <= t < th[3]` | semiarid | `quantiles["62"] <= t < quantiles["50"]` |
| warm | `th[3] <= t < th[4]` | subhumid | `quantiles["50"] <= t < quantiles["37"]` |
| subtropical | `th[4] <= t < th[5]` | humid | `quantiles["37"] <= t < quantiles["25"]` |
| tropical | `t >= th[5]` | perhumid | `quantiles["25"] <= t < quantiles["12"]` |
| — | — | superhumid | `t >= quantiles["12"]` |

注：`quantiles` 键与分位方向相反：`"87"` 来自 `humids[0]=0.941`（94.1% 陆地高于阈值→约 5.9 百分位），“12” 来自 `humids[6]=0.002`（约 99.8 百分位）；极端带占比小（superhumid 约 0.2% 陆地，superarid 约 5.9%）。

## B. 关键常量与参数表

| 模块 | 常量/参数 | 默认值 | 锚点 |
|---|---|---|---|
| 板块 | sea_level / erosion_period / folding_ratio / aggr_overlap_abs / aggr_overlap_rel / cycle_count / num_plates | 0.65 / 60 / 0.02 / 1000000 / 0.33 / 2 / 10（CLI `-q` 1..100） | `plates.py:21-33`；`cli/main.py:541-542` |
| 几何 | ocean_border / 高度噪声 octaves、freq | `min(30, max(W/5,H/5))` / 8、128 | `generation.py:52,69-70` |
| 分位 | hill / mountain 比例；`find_threshold_f` 区间/精度 | 10% / 3%；[-1000,1000] / 0.005 | `generation.py:112-113`；`basic.py:47,85` |
| 海深 | max_radius / factors / anti_alias steps；harmonize shallow/mid、压缩因子 | 5 / [0,0.3,0.5,0.7,0.9] / 10；0.85·ocean_level、shallow/2、/5 | `generation.py:127-136,151,175,187` |
| 温度 | distance HWHM / tilt HWHM；d clamp、tilt clamp；噪声 octaves/freq；权重；海拔 denom/上限/最小因子 | 0.12 / 0.07；0.1、±0.5；8、128；12:1→/13；30、mtn+29、0.033 | `temperature.py:57-70,90-95` |
| 温度 | `temps` 默认；CLI `--temps` 默认串 | [0.874,0.765,0.594,0.439,0.366,0.124]；.126/.235/.406/.561/.634/.876（翻转） | `world.py:87`；`cli/main.py:400-406,603-607` |
| 降水 | octaves/freq/n_scale；gamma/offset；阈值 low/med | 6/384/1024/H；1.25/0.2；top 75%/30% | `precipitation.py:42-45,20-24`；`world.py:89-90` |
| 侵蚀 | RIVER_TH；源间距；侧蚀 maxRadius；半径与 curve；河图/湖值 | 0.02；9；40；2、0.2/0.05；累加降水、湖=0.1 | `erosion.py:21,156,299,350,367-371,70,381-394` |
| 水文 | 雨滴数 n；继续阈值；权重移位；分级阈值 | 20000；0.05；`<<2`；5%/2%/0.7% | `hydrology.py:13,32,52,77-79` |
| 灌溉 | radius；核 | 10；`ln(√(dx²+dy²)+1)+1` | `irrigation.py:21,27` |
| 湿度 | precipitationWeight / irrigationWeight；`humids` 默认；CLI 默认串 | 1.0 / 3；[0.941,0.778,0.507,0.236,0.073,0.014,0.002]；.059/.222/.493/.764/.927/.986/.998（翻转） | `humidity.py:17-18`；`world.py:88`；`cli/main.py:407-414,615-619` |
| 渗透率 | octaves/freq；阈值 low/med | 6/384；top 75%/25% | `permeability.py:27-32` |
| 冰盖 | max_freeze_percentage / freeze_chance_window / surrounding_tile_influence | 0.60 / 0.20 / 0.5 | `icecap.py:36-42` |
| 种子 | 子种子数 / 上限；CLI 种子上限；recursion_limit；宽高 | 100 / int32 max；65535；2000；512×512 | `generation.py:219-220`；`cli/main.py:329-363,564-567` |
| CLI | ocean_level；默认 world_format；export-format/datatype | 1.0；protobuf；PNG/uint16 | `cli/main.py:392-398,483-507,579-581` |
| 渲染 | NOISE_RANGE；高程分档 145/160/175/215；SAT_SHADOW_SIZE/MULTIPLIER；MOUNTAIN_COLOR 等 | 15；4 档；5、9；`(50,57,28)` | `draw.py:12-46` |
| 古地图 | border 邻域 6、9；山脉邻域 3、阈值 32、/4；各群组半径 r | 见左；tundra..savanna r=0，desert r=9，forest r=6 | `drawing_functions.py:69-72,385-386,498-509` |
| RNG | 主 seed → 100 子种子；SQL 上限 | 固定槽位 0..8、99 | `generation.py:218-233` |

## C. 核心算法伪代码/公式（≥3 段，真实逻辑转写）

### C.1 分位阈值 + Holdridge 温湿度带（`basic.py:47-85`、`temperature.py:18-27`、`humidity.py:28-35`、`simulations/biome.py:25-111`）

```python
# p = 陆地中“高于阈值”的目标比例；masked_less_equal(mask, e).count() 统计 >e 的未掩码格
def find_threshold_f(a, p, ocean=None, lo=-1000.0, hi=1000.0, eps=0.005):
    mask = numpy.ma.array(a, mask=ocean if ocean is not None else False, keep_mask=True)
    def count_gt(e): return numpy.ma.masked_less_equal(mask, e).count()
    desired = mask.count() * p
    while abs(hi - lo) >= eps:
        mid = (lo + hi) / 2.0
        if desired < count_gt(mid):    # 当前 >mid 的太多 → 提高阈值
            lo = mid
        else:
            hi = mid
    return lo if abs(desired - count_gt(lo)) < abs(desired - count_gt(hi)) else hi

t_th = [find_threshold_f(temp, temps[i], ocean) for i in range(6)] + [None]
h_q  = {k: find_threshold_f(humid, humids[i], ocean) for i, k in enumerate(["87","75","62","50","37","25","12"])}
# 温度带索引 temp_band ∈ 0..6；湿度级 humidity_band ∈ 0..7（干→湿）
biome_name = HOLDRIDGE[temp_band][humidity_band]   # 源码是嵌套 if/elif，见 simulations/biome.py:25-109
```

### C.2 温度与降水公式（`temperature.py:57-95`、`precipitation.py:31-109`）

```python
# 温度（全图向量化，float64）
d = max(0.1, rng.normal(1.0, 0.12 / 1.177410023)); d *= d            # 距离恒星，平方=反平方律
tilt = clip(rng.normal(0.0, 0.07 / 1.177410023), -0.5, 0.5)          # 轴倾角，±0.5≈90°
y_scaled = arange(H).reshape(-1, 1) / H - 0.5                         # -0.5..0.5
lat = numpy.interp(y_scaled, [tilt - 0.5, tilt, tilt + 0.5], [0.0, 1.0, 0.0], left=0.0, right=0.0)
n = snoise2(x * (1024/H) / 128, y * (1024/H) / 128, octaves=8, base=base)   # 左侧 1/4 做环绕混合
temp = (lat * 12 + n * 1) / 13.0 / d
drop = (elevation - mountain_level) / 30.0
altitude_factor = numpy.where(elevation > mountain_level + 29, 0.033, 1.00 - drop)
temp = numpy.where(elevation > mountain_level, temp * altitude_factor, temp)

# 降水（温度调制 gamma 曲线）
p_raw = snoise2(x * s / 384, y * s / 384, octaves=6, base=base)       # s = 1024/H；左侧 width/4 与 +width 环绕混合
p = (p_raw - p_raw.min()) / (p_raw.max() - p_raw.min())               # 0..1
t = (temp - temp.min()) / (temp.max() - temp.min())                   # 0..1
curve = numpy.power(t, gamma_curve) * (1 - curve_offset) + curve_offset   # γ=1.25, o=0.2
precip = p * curve
precip = ((precip - precip.min()) / (precip.max() - precip.min())) * 2 - 1 # 再归一化到 [-1,1]
```

### C.3 河流侵蚀（`erosion.py:75-394`）

```python
# 1) 每格 4 邻最陡下降（仅严格更低；wrap 时坐标取模）
flow[y, x] = argmin_dir(DIR_NEIGHBORS, key=lambda d: elevation[(y+d[1]) % H, (x+d[0]) % W])
# 2) 河源：每格沿流向把自身降水累加到下游；遇山地且累计流量≥0.02、且距已有源≥9 即登记
for each cell (x,y):
    wf[y,x] = precipitation[y,x]
    while flow[cur] != 0:
        wf[next] += precipitation[y,x]
        if is_mountain(cur) and wf[cur] >= 0.02 and all(dist(cur, s) >= 9 for s in sources):
            sources.append(cur); break
        cur = next
# 3) 对每个源追踪河道：汇入已有河 → 入海 → 最陡下降 → 否则同心圆(1..40)找最低 → A* 接地/跨图环绕接边 → 成湖
# 4) cleanUpFlow：celevation=1.0；沿河若 e <= celevation 则更新，否则 elevation=e=celevation（削平）
# 5) 河谷：对河格(rx,ry)半径2圆内高于河面的非河格：curve=0.2(邻1格)/0.05(距2格)；e += (e_river - e)*curve
# 6) rivermap：源头=wf；之后 rivermap[y,x] = precipitation[y,x] + rivermap[prev]
```

### C.4 雨滴水文与海冰概率（`hydrology.py:18-57`、`icecap.py:36-93`）

```python
def droplet(pos, q, water):
    pos_e = elevation[pos] + water[pos]; lowers = []; total = 0
    for p in neighbors8(pos):
        e = elevation[p] + water[p]
        if e < pos_e:
            dq = int(pos_e - e) << 2; dq = max(dq, 1)
            lowers.append((dq, p)); total += dq
    if lowers:
        for dq, p in lowers:
            if not is_ocean(p):
                ql = q * dq / total
                water[p] += ql
                if ql > 0.05: droplet(p, ql, water)
    else:
        water[pos] += q
# 20000 个随机陆地起点；阈值 creek/river/main = top 5%/2%/0.7% 陆地分位

# 海冰（仅海洋格）
Th = (temp_threshold_polar - temp_min) * 0.60
Tc = Th * (1 - 0.20)
solid = (temperature <= Tc + temp_min) | (~ocean)
for ocean cell (x,y) with T - temp_min < Th:
    chance = interp(T, [temp_min, Tc, Th], [1.0, 1.0, 0.0])
    k = count_nonzero(solid[y-1:y+2, x-1:x+2]) - (1 if solid[y,x] else 0)
    chance += interp(k, [0, 8], [-1, 1]) * 0.5
    if rng.rand() <= chance: solid[y,x] = True; icecap[y,x] = Th - (T - temp_min)
```

## D. 端到端调用链（`worldengine world -s 1 -n seed1`）

```
pyproject.toml:74  worldengine = worldengine.cli.main:main
  └─ cli/main.py:276 main()
       ├─ argparse 解析 :277-525；OPERATIONS 白名单 :37,550-554
       ├─ seed 校验 0..65535 :564-567；缺省 numpy.random.randint :569
       ├─ numpy.random.seed(seed) :570
       ├─ step = check_step(args.step) :577；temps/humids 翻转 :603-619
       └─ operation=="world" :679-700 → cli.generate_world :42-74
            └─ plates.world_gen :92-141
                 ├─ _plates_simulation :61-89
                 │    ├─ generate_plates_simulation :21-58
                 │    │    ├─ platec.create(seed, W, H, 0.65, 60, 0.02, 1e6, 0.33, 2, num_plates) :36-47
                 │    │    └─ while is_finished==0: step  :50-52
                 │    └─ World(...) + elevation/plates 写入 :77-88
                 ├─ center_land :113（generation.py:22-44，roll elevation+plates）
                 ├─ add_noise_to_elevation(base=global randint(0,4096)) :125-127（generation.py:68-74）
                 ├─ place_oceans_at_map_borders :134-135（generation.py:47-65）
                 ├─ initialize_ocean_and_thresholds :136（generation.py:103-118）
                 │    ├─ fill_ocean :77-100 → world.ocean
                 │    ├─ find_threshold_f(e, .10/.03) → e_th
                 │    ├─ harmonize_ocean :121-136 → 改海底 elevation
                 │    └─ sea_depth :144-193 → world.sea_depth
                 └─ generation.generate_world(world, step) :208-270
                      ├─ RandomState(w.seed).randint(0,int32max,100) → seed_dict :218-233
                      ├─ TemperatureSimulation.execute :235   （写 temperature）
                      ├─ PrecipitationSimulation.execute :237  （写 precipitation）
                      ├─ [if not include_erosion: return] :239-240
                      ├─ ErosionSimulation.execute :241        （原地改 elevation；写 river_map/lake_map）
                      ├─ WatermapSimulation.execute :245        （写 watermap；消耗全局 RNG n 次）
                      ├─ IrrigationSimulation.execute :248      （写 irrigation）
                      ├─ HumiditySimulation.execute :249        （写 humidity）
                      ├─ PermeabilitySimulation.execute :251    （写 permeability）
                      ├─ BiomeSimulation.execute :253           （写 biome）
                      └─ IcecapSimulation.execute :268          （写 icecap）
       ├─ 存档 cli/main.py:80-90：protobuf f.write(w.protobuf_serialize()) 或 save_world_to_hdf5
       └─ 渲染 cli/main.py:93-113：draw_ocean/precipitation/temperature/biome/simple_elevation
            └─ draw_*_on_file → PNGWriter.rgba_from_dimensions → 逐像素 set_pixel → img.complete()
               → image_io.py:216-232 png.Writer.write_array(f, array.flatten("C").tolist())
       可选图 :701-710（grayscale/rivers/scatter/satellite/icecaps）
```

## E. 证据锚点索引（≥30 条，逐条真实）

| # | 符号/主题 | 锚点 | 证据要点 |
|---:|---|---|---|
| 1 | `main` / `OPERATIONS` | `worldengine/cli/main.py:276`、`:37` | argparse 入口、五操作白名单 |
| 2 | `generate_world`（CLI） | `worldengine/cli/main.py:42-114` | 调 world_gen 后写存档 + 5 张 PNG |
| 3 | `load_world` / `__get_tag__` | `worldengine/cli/main.py:247-255`、`:218-244` | 手写 varint tag 校验，仅 protobuf |
| 4 | 全局种子 | `worldengine/cli/main.py:564-570` | 0..65535 校验、缺省随机、`numpy.random.seed(seed)` |
| 5 | `generate_plates_simulation` | `worldengine/plates.py:21-58` | platec.create/step/get_heightmap/get_platesmap |
| 6 | `world_gen` | `worldengine/plates.py:92-141` | 六步预处理与 9 阶段调用 |
| 7 | `center_land` / `place_oceans_at_map_borders` | `worldengine/generation.py:22-44`、`:47-65` | roll 居中；边界 `i/ocean_border` 压低 |
| 8 | `add_noise_to_elevation` | `worldengine/generation.py:68-74` | octaves 8、freq 128、2x/freq |
| 9 | `fill_ocean` / `initialize_ocean_and_thresholds` | `worldengine/generation.py:77-100`、`:103-118` | 边界 BFS；top10%/3% 阈值 |
| 10 | `harmonize_ocean` / `sea_depth` | `worldengine/generation.py:121-136`、`:144-193` | 海底压缩 /5；DP 距陆 5 圈 + factors + anti_alias 10 |
| 11 | `generate_world`（管线） | `worldengine/generation.py:208-270` | 100 子种子固定槽位；9 阶段顺序；只查两个 flag |
| 12 | `Step` | `worldengine/step.py:7-12,25-50` | 三标志；`plates()` 全置 True |
| 13 | `find_threshold_f` | `worldengine/simulations/basic.py:47-85` | `masked_less_equal(...).count()`；区间/精度 0.005 |
| 14 | `TemperatureSimulation` / `_calculate` | `worldengine/simulations/temperature.py:7,30-95` | 轨道高斯、lat interp、`(lat*12+n)/13/d²`、海拔 |
| 15 | `PrecipitationSimulation` / `_calculate` | `worldengine/simulations/precipitation.py:10,31-109` | 6 octave、环绕混合、`t^γ(1-o)+o`、归一化 |
| 16 | `ErosionSimulation` / `find_water_flow` | `worldengine/simulations/erosion.py:33,75-122` | 4 邻最陡、wrap |
| 17 | `river_sources` | `worldengine/simulations/erosion.py:125-173` | RIVER_TH=0.02、源距 9、山地限制 |
| 18 | `river_flow` / `findLowerElevation` | `worldengine/simulations/erosion.py:175-279`、`:294-338` | 汇合/入海/同心圆 radius≤40/A* |
| 19 | `cleanUpFlow` / `river_erosion` / `rivermap_update` | `worldengine/simulations/erosion.py:281-292,340-379,381-394` | 河床压平、curve 0.2/0.05、累加降水 |
| 20 | `WatermapSimulation` / `_watermap` | `worldengine/simulations/hydrology.py:6,17-80` | 20000 雨滴、`<<2`、`ql>0.05`、阈值 5/2/0.7% |
| 21 | `IrrigationSimulation` / `_calculate` | `worldengine/simulations/irrigation.py:4,13-54` | 半径 10 核 `ln(√(dx²+dy²)+1)+1`、切片累加 |
| 22 | `HumiditySimulation` / `_calculate` | `worldengine/simulations/humidity.py:4,15-36` | 权重 1:3 减法公式、7 分位 |
| 23 | `PermeabilitySimulation` | `worldengine/simulations/permeability.py:7,23-32` | 6 octave 噪声、top75%/25%；无消费者 |
| 24 | `BiomeSimulation` / `execute` | `worldengine/simulations/biome.py:4,10-116` | 7×8 嵌套分类、object 数组、bare rock |
| 25 | `IcecapSimulation` / `_calculate` | `worldengine/simulations/icecap.py:4,21-93` | 0.60/0.20/0.5、interp、邻域 solid、rng |
| 26 | `_BiomeMetaclass` / `Biome` / 索引 | `worldengine/biome.py:13-22,25-38,271-284` | 自动注册、去驼峰、排序索引 |
| 27 | `World` / Layer 家族 | `worldengine/model/world.py:35-73,76-110` | Layer/LayerWithThresholds/LayerWithQuantiles；layers dict |
| 28 | `World` 序列化 | `worldengine/model/world.py:131-149,207-214,216-370` | protobuf 读写、tag/version、has_* 条件字段 |
| 29 | `random_land` / `tiles_around` | `worldengine/model/world.py:383-398,414-425` | 全局 RNG 采样陆地索引；8 邻列表 |
| 30 | 温度/湿度判定 | `worldengine/model/world.py:508-628` | `is_temperature_*`、`is_humidity_*` 阈值比较 |
| 31 | `anti_alias` / `count_neighbours` | `worldengine/common.py:84-134,137-156` | 可分离 1D 卷积、循环边界、11 权重 |
| 32 | `snoise2` / `_noise2` | `worldengine/simplex.py:40-98` | float32 纯 NumPy simplex + fBm |
| 33 | `AStar` / `PathFinder.find` | `worldengine/astar.py:52-136,212-231` | 线性 open、4 邻、Manhattan、10000 上限 |
| 34 | `save_world_to_hdf5` / `load_world_to_hdf5` | `worldengine/hdf5_serialization.py:9-109,123-227` | HDF5 group/dataset；命名反向；缺气候参数 |
| 35 | `export` | `worldengine/imex/__init__.py:52-167` | GDAL ENVI 中转、resize/scale/subset |
| 36 | `PNGWriter` / `PNGReader` | `worldengine/image_io.py:32-270,272-296` | pypng 封装；`set_pixel` 补全；`flatten("C").tolist()` |
| 37 | `draw_satellite` / `draw_scatter_plot` | `worldengine/draw.py:380-494,642-755` | 高程分档噪声/平滑/光照；温度-湿度相图 |
| 38 | `draw_precipitation` | `worldengine/draw.py:544-578` | FIXME 彩色图画湿度；黑白才画降水 |
| 39 | `draw_ancientmap` | `worldengine/drawing_functions.py:358-560` | 群组掩码/字符画/边界缓存/山脉 |
| 40 | `_find_mountains_mask` / `_build_biome_group_masks` | `worldengine/drawing_functions.py:60-98` | 邻域 3 阈值 32 / 群组掩码阈值 5 |
| 41 | `World.proto` | `worldengine/World.proto:44-49,52-115` | GenerationData 4 字段；字段号 1–36 |
| 42 | benchmark/变更自述 | `CHANGELOG.md:1-19` | 0.20 海深/水文/古地图更快；0.19 3 倍提速/确定性/移除 pickle |
| 43 | blessed/金值测试 | `tests/draw_test.py:19-76`、`tests/simplex_test.py:209-240`、`tests/simulation_test.py:22-50` | 图像像素、噪声容差 1e-6、RNG 状态 98/59 |
| 44 | 文档与实现不一致 | `README.md:17,57,214,359`；`manual/biomes.rst:11-43`；`step.py:42-50` | 雨影不实、版本不一致、参数重现不完整 |

## F. 项目专有术语/枚举速查

| 术语 | 含义（源码语义） | 锚点 |
|---|---|---|
| PyPlatec / platec | 外部 C 扩展，板块构造模拟；`create/step/is_finished/get_heightmap/get_platesmap` | `plates.py:7,36-54` |
| `elevation` | 板块高度图 + 噪声，经侵蚀修改；阈值 `[sea, plain, hill, mountain]` | `plates.py:87`；`generation.py:114` |
| `plates` | 每格所属板块 id（uint16），`n_actual_plates = max+1` | `world.py:678-679` |
| `ocean` | 从地图边界经 8 邻 BFS 可达的 `<= sea_level` 区域（bool） | `generation.py:77-100` |
| `sea_depth` | 距陆 DP（≤5 格）+ 因子 + 平滑 + 归一化的 0..1 水深 | `generation.py:144-193` |
| `temperature` | 无量纲温度（纬度 12:噪声 1，/d²，海拔递减），7 带阈值 | `temperature.py:14-27,90-95` |
| `precipitation` | 无量纲降水量 `[-1,1]`（噪声 × 温度 gamma 曲线），low/med 阈值 top 75%/30% | `precipitation.py:20-24,99-107` |
| `watermap` | 雨滴模拟累积水量，阈值 creek/river/main river = top 5%/2%/0.7% 陆地 | `hydrology.py:77-79` |
| `river_map` / `lake_map` | 侵蚀阶段沿河累加降水的河流强度图 / 湖泊 0.1 标记图 | `erosion.py:70,72-73,381-394` |
| `irrigation` | 海洋水图经 `1/(ln(r)+1)` 半径 10 扩散到陆地的场 | `irrigation.py:27,45-50` |
| `humidity` | `(precip*1 - irrigation*3)/4` 的分位分级；8 级（superarid..superhumid） | `humidity.py:17-35` |
| `permeability` | 6 octave 噪声的土壤渗透率（top 75%/25%），当前未被消费 | `permeability.py:23-32` |
| `biome` | Holdridge 二维（温度带×湿度级）分类的 39 个陆地群系 + ocean/sea | `simulations/biome.py:10-116` |
| `icecap` | 仅海洋的结冰厚度；最冷 60% 冷区可结冰 + 邻域影响 | `icecap.py:36-93` |
| Holdridge life zones | 生命地带模型；本项目只取温度与降水两轴（无第三轴），年均值、无季节 | `manual/biomes.rst:11-19` |
| `Step` | 生成深度开关（plates/precipitations/full） | `step.py:1-53` |
| `LayerWithThresholds` / `LayerWithQuantiles` | 带阈值 list 或分位 dict 的图层容器 | `world.py:52-73` |
| sub-seed | 由主 seed 派生的 100 个 int32 之一，按固定槽位分给模拟 | `generation.py:218-233` |
| blessed images | `worldengine-data` 中锁定的参考 PNG，测试逐像素比较 | `tests/draw_test.py:19-76` |
| `is_iceland` / `BiomeGroup` | 用于古地图冰川与图案的群组抽象（多继承） | `world.py:667-672`；`biome.py:41-99` |
| sat view / ancient map | 卫星风格图 / 羊皮纸风古地图渲染 | `draw.py:380-494`；`drawing_functions.py:358-560` |

## G. 未验证项与待核验清单

1. **PyPlatec 内部**（高优先级）：C 源码不在仓库，`erosion_period/folding_ratio/aggr_overlap_abs/aggr_overlap_rel/cycle_count` 的真实数学含义、板块碰撞/俯冲/褶皱公式、网格分辨率、`is_finished` 的终止条件均未验证；只能确认参数透传（`plates.py:36-54`）。
2. **运行验证**：未实际运行 `worldengine world`/`pytest`/`world_gen`；所有性能、递归深度、`erosion.py:377` 触发、`"bare rock"` 触发、`humids` 权重/符号的物理效果、`find_threshold_f(e, 0.10)` 未传 ocean 的实际后果均为静态分析结论，标有 `[推断]`/`[归纳]`，需运行确认。
3. **基准数字**：`CHANGELOG.md:3-4,7,14` 的“海深/水文/古地图更快”“3 倍提速”无仓库内基准或测试数据佐证；未测量文件体积、峰值内存、各阶段耗时。
4. **外部数据**：`worldengine-data` 仓库的 `seed_28070.world` 与 blessed 图片、`tests/data` 依赖未读（不可访问）；`docs/Biomes.html` 只做关键字扫描；`biomes.scm` 无引用未读内容；外部 `worldengine-gui` 项目未读。
5. **版本/平台**：`World_pb2.py` 生成工具 6.33.1 与 `pyproject.toml:33` `protobuf>=4.21.0` 的兼容性未实测（`_runtime_version.ValidateProtobufRuntimeVersion` 可能要求匹配）；Windows 上 PyPlatec 稳定性问题未验证（`tests/generation_test.py:15`）。
6. **待核验清单（按影响排序）**：① 运行 `world_gen(64,64,seed)` 多次对比 `biome`/`temperature`/`river_map` 是否逐位可复现，以及不设全局 seed 时是否漂移；② 检查 `worldengine world -t plates` 是否真的产出全部图层；③ 用 `--temps/--humidity/-gv` 生成后 `info`/重新加载，确认参数丢失；④ 用 512² 世界测各阶段耗时与内存（`-v` 日志）；⑤ 检查 `HDF5` 导出后 `load_world_to_hdf5` 往返与 CLI 不支持的现状；⑥ 在 `humidity` 公式上尝试改加号/权重对群系分布的影响；⑦ 检查 `generation.py:112` 不传 ocean 时山线是否明显偏低；⑧ 验证 `World_pb2.py` 与安装的 protobuf 运行时版本兼容；⑨ 对 2048² 检查 `place_oceans_at_map_borders`、`erosion`、`hydrology`、`ancient_map` 的耗时与 `recursion_limit`；⑩ 验证 `draw_precipitation` 彩色与黑白输出差异及 `_biome_colors` 与 `Biome.all_names()` 测试在新增群系时的行为。

## H. 关键源码片段与逐段解读（补充）

### H.1 子种子表与阶段顺序（`worldengine/generation.py:215-270`）

```python
rng = numpy.random.RandomState(w.seed)
sub_seeds = rng.randint(0, numpy.iinfo(numpy.int32).max, size=100)
seed_dict = {
    "PrecipitationSimulation": sub_seeds[0], "ErosionSimulation": sub_seeds[1],
    "WatermapSimulation": sub_seeds[2], "IrrigationSimulation": sub_seeds[3],
    "TemperatureSimulation": sub_seeds[4], "HumiditySimulation": sub_seeds[5],
    "PermeabilitySimulation": sub_seeds[6], "BiomeSimulation": sub_seeds[7],
    "IcecapSimulation": sub_seeds[8], "": sub_seeds[99],
}
TemperatureSimulation().execute(w, seed_dict["TemperatureSimulation"])
PrecipitationSimulation().execute(w, seed_dict["PrecipitationSimulation"])
if not step.include_erosion:
    return w
ErosionSimulation().execute(w, seed_dict["ErosionSimulation"])   # 原地改 elevation
WatermapSimulation().execute(w, seed_dict["WatermapSimulation"])
IrrigationSimulation().execute(w, seed_dict["IrrigationSimulation"])
HumiditySimulation().execute(w, seed_dict["HumiditySimulation"])
PermeabilitySimulation().execute(w, seed_dict["PermeabilitySimulation"])
cm, biome_cm = BiomeSimulation().execute(w, seed_dict["BiomeSimulation"])
IcecapSimulation().execute(w, seed_dict["IcecapSimulation"])
```

逐段解读：第一行用主种子构造独立 `RandomState`，不触碰全局 RNG；第二行一次抽 100 个 32 位正整数，注释解释是为兼容 32 位 Windows NumPy 才限定 `int32` 上限（`generation.py:219`）；字典“键 = 类名”本身只是可读性，真正被使用的是固定下标，源码在 `:221` 用注释声明“0.19.0 之后不得改这里”，这是整个项目最重要的兼容性契约；随后十个阶段调用中，Temperature 与 Precipitation 无条件执行（只要 `include_precipitations` 为真），`include_erosion` 为假时在降水后提前返回，之后所有阶段无论 `include_biome` 是否为真都会执行。该片段也解释了为什么新增阶段应从 `sub_seeds[9..97]` 取槽位：0–8 与 99 已被旧世界的随机流占用，移动它们会让旧种子生成的每一张图都变样。代价是：阶段之间通过 `World` 的字符串键图层隐式传参，没有任何类型或存在性声明，若某人把 Erosion 调到 Watermap 之后，程序仍能跑但水文地形与旧结果完全不同，且不会有任何静态检查报警。

### H.2 分位阈值函数逐行解读（`worldengine/simulations/basic.py:47-85`）

```python
def find_threshold_f(map_data, land_perc, ocean=None, max=1000.0, mindist=0.005):
    height, width = map_data.shape
    mask = numpy.ma.array(map_data, mask=False, keep_mask=True)
    if ocean is not None:
        if ocean.shape != map_data.shape:
            raise Exception("Dimension of map_data and ocean do not match. ...")
        mask = numpy.ma.array(mask, mask=ocean, keep_mask=True)
    def count(e):
        return numpy.ma.masked_less_equal(mask, e).count()
    def search(a, b, desired):
        if a == b: return a
        if abs(b - a) < mindist:
            ca, cb = count(a), count(b)
            return a if abs(desired - ca) < abs(desired - cb) else b
        m = (a + b) / 2.0
        if desired < count(m): return search(m, b, desired)
        else: return search(a, m, desired)
    desired = mask.count() * land_perc
    return search(-max, max, desired)
```

要点：`numpy.ma.array(map_data, mask=False, keep_mask=True)` 先把整张图变成“无掩码”数组；传入 `ocean` 后把海洋格掩掉，`mask.count()` 就是剩余（陆地）格数；`masked_less_equal(mask, e)` 会把 ≤e 的格掩掉，因此 `.count()` 返回的是**严格大于 e 的未掩码格数**，而不是小于等于的格数——这一点是本函数最容易被误读的地方，也是本报告用 `manual/biomes.rst:41` 与 CLI `1-v` 翻转交叉验证的核心；`search` 是标准二分：若 `count(mid)` 比目标比例多，说明阈值取低了，于是把下界抬到 `mid`（`search(m, b, ...)`），反之压低上界；`mindist=0.005` 控制精度，对默认区间 `[-1000,1000]` 约需 19 次整图掩码计数，复杂度 `O(W·H·log(1/eps))`，一次生成里被调用十余次；异常分支只检查数组形状是否一致，没有检查 `ocean` 是否为布尔掩码。函数名里的 `_f` 表示浮点版，另有整型 0..255 版 `find_threshold`（`basic.py:4-44`），注释自问“never used anywhere?”，确实只有测试/旧代码引用。迁移时可以把 `masked_less_equal(...).count()` 换成 `(a[~mask] > e).sum()` 以提升可读性和速度，同时**务必传入 `ocean` 掩码**，否则海洋占比会污染陆地分位（当前 `generation.py:112-113` 就漏传了 ocean）。

### H.3 温度/降水流向与公式解读（`temperature.py:57-95`、`precipitation.py:49-107`）

温度段先抽两个高斯：轨道距离 `N(1, 0.12/1.1774)`，用 `max(0.1, d)` 防止进入恒星内部，再平方以配合反平方律；轴倾角 `N(0, 0.07/1.1774)` 截断在 ±0.5（90° 对应天王星式侧躺）。随后在纵向（y）构造 `y/height - 0.5`，用 `numpy.interp` 把“最热纬度”放在 `axial_tilt` 处、向上下各 0.5 线性降到 0：这给出了随倾角偏移的纬带，且没有三角函数开销。横向（x）用 8 octave simplex 噪声，坐标经 `n_scale=1024/height` 缩放，使 1024 高的地图上纹理频率固定，不同尺寸同种子地图纹理相近；对左侧 `width/4` 区域与平移 `+width` 的采样线性混合，让左右边缘接缝淡出。最终 `temp = (latitude_factor * 12 + n * 1) / 13.0 / distance_to_sun`：纬度项权重 12、噪声项权重 1，分子满分 13 再归一，再除以已平方的轨道距离；海拔只在 `elevation > mountain_level` 时生效，`drop = (e - mountain_level)/30`，但当 `e > mountain_level + 29` 时因子固定 `0.033`，避免负值/过冷。降水先以 6 octave、`freq=64*6`、相同 `n_scale` 与左侧环绕混合生成噪声，把降水与温度分别 min-max 归一化到 `[0,1]`，再乘 `curve = t^gamma_curve * (1 - curve_offset) + curve_offset`：`curve_offset=0.2` 让曲线下界不是 0，避免最冷格降水被乘成 0 而出现大片极地沙漠；相乘后整体重归一化回 `[-1,1]`，便于后续分位阈值与 UI 着色。两段都没有读取 `elevation` 的降水项、没有风向/季节/大气，因此“雨影”在代码层并不存在，这一点在迁移时必须视为待新增功能而不是现成能力。

### H.4 河流与雨滴的复杂度解读（`erosion.py`、`hydrology.py`）

`find_water_flow` 对除最后一行/列外的每格做一次 4 邻比较，`O(W·H)`；`find_quick_path` 在每步被反复调用（河源追溯与河道追踪都调用），每次也是 4 邻。真正的热点在 `river_sources`：它对每个格做一次“沿流向走到河源/尽头”的 `while`，并把该格降水加到路径上的每个下游格，若流向路径平均较长，总操作量是 `W·H·平均路径长`，最坏接近平方级；在 512×512 上通常可接受，但在 2048×2048 上会显著放大，且全是 Python 逐格操作。`river_flow` 的 `findLowerElevation` 每次卡住时扫描半径 1..40 的同心圆（最多约 1600 格），再用朴素 A* 找路径；A* 的 open 列表 `on` 每次线性找最小 `score`、`o.index(lid)` 也是线性，`find_path` 将迭代上限硬编码为 10000，意味着复杂地形上可能找不到而返回 `[]`，调用方随后把河流终点当湖处理或直接 `break`。`droplet` 的递归深度由 `ql > 0.05` 的流量衰减控制，每次分流都减少单滴水量，因此自然有界；但每步调用 `World.tiles_around` 会创建 9 元组列表并做边界判断，且 `watermap` 读取需经过 `World.is_ocean` 等 Python 方法，20000 滴的常数开销不可忽视。改进方向：把汇流改为按填洼后高程排序的拓扑累加，把雨滴改为显式栈并向量化邻域访问，把 A* 改为 `heapq` + 版本化节点表；这些改动会改变与旧 blessed 图的兼容性，因此原项目未做。

### H.5 A* 与古地图绘制的实现解读（`astar.py:35-136`、`drawing_functions.py:358-560`）

`astar.py` 中 `Node` 携带 `location`（`SQLocation{x,y}`）、`mCost`（从起点累加的移动成本）、`parent`、`score`（`mCost + 曼哈顿启发`）、`lid = y*width+x`；`AStar` 用 `on`（Node 列表）与 `o`（对应 lid 列表）维护 open、`c` 维护 closed；`_handle_node` 对 4 邻中每个新节点计算 `em_cost = |dx|+|dy|` 并把父节点的 `mCost` 加到当前节点自身的地图值上（即“进入该格要付该格高度”），若邻节点已在 open 且新 `mCost` 更低则替换，若在 closed 则跳过，若为目标则立即返回。由于启发式用曼哈顿距离而实际代价含非负高度值，该启发在某些地形上并不一致（可能高估），因此不保证严格最优，但测试迷宫（全 0/1 代价）给出的 39 点路径与期望完全一致。古地图方面：先把 `world.ocean` 用 `numpy.repeat` 放大 `resize_factor` 倍，再用 `count_neighbours(scaled_ocean)>0` 得到海岸线 `borders`；随后缓存 `border_neighbours[6]`、`border_neighbours[9]`（后续山体按需再缓存 `r`），用于“图案距离海岸太近就不画”的剪枝；生物群组掩码 `_build_biome_group_masks` 对每个 `BiomeGroup` 子类把其直接子类的 `world.biome == name` 累加，再用 `count_neighbours` 平滑并过滤 `>=5` 的连通块，再 `repeat(factor)` 放大；`_draw_biome` 遍历放大图，仅当掩码 >0 且（半径 0 或 `border_neighbours[r][y,x] <= 2`）时调用图案函数，并把已绘制区域 `y-r..y+r, x-r..x+r` 的掩码清零防止重叠；图案函数都是硬编码的像素偏移表（`_draw_forest_pattern1/2`、`_draw_desert_pattern`、`_draw_a_mountain`），完全不含外部素材；`_draw_glacier` 与 `_draw_shaded_pixel` 用确定性哈希式伪噪 `(x**int(y/5)+x*23+y*37+(x*y)*13)%75` 产生纹理。整个古地图本质上是一个“按掩码优先级顺序盖印章”的程序化绘画流程，优点是零美术依赖、输出可复现，缺点是与 `resize_factor`/像素尺寸强耦合且是 Python 循环。

## I. 两个取舍对照（该做什么 / 不该照抄什么，含代价）

| 维度 | 值得抄的做法（WorldEngine 的实现） | 不该照抄的做法（WorldEngine 的问题） | 代价/收益对照与自研选择 |
|---|---|---|---|
| 阶段调度与随机流 | 固定槽位子种子表 + 显式顺序，旧槽位不改（`generation.py:218-233`） | 把调度写死在 `generate_world` 且 `Step`/`is_applicable` 半成品（`step.py:42-50`、`generation.py:212,239`）；`permeability` 算了不用；全局 RNG 混用（`plates.py:126`、`world.py:395`） | 抄“冻结种子映射”保证兼容；把顺序与依赖做成可校验的 Stage 表并在每阶段显式检查开关；全项目只保留显式 `Generator`，去除模块级/全局随机，代价是重写调度（约 1–2 天）但换来可并行与可测试 `[推断]` |
| 气候分级 | 用分位阈值定义温度/降水分带、阈值随图层序列化（`basic.py:47-85`、`world.py:52-73`） | 分位函数漏传 ocean（`generation.py:112-113`）；湿度键名/百分位反向 + irrigation 减法语义反直觉（`humidity.py:20-35`）；Holdridge 写成 300 行嵌套 if/elif（`simulations/biome.py:25-109`） | 保留“分位+阈值随数据走”的思想，地图比例可控；把气候表外置为数据文件并统一“百分位/键名/方向”语义；把 `(temp_band, humidity_band)` 查表写成数组/枚举映射，改动成本低而可读性/可配置性显著提升 |
| 地形/水文算力 | 向量化噪声、温度、降水；可分离 1D 卷积 `anti_alias`/`count_neighbours` 不依赖 SciPy（`common.py:84-156`、`simplex.py:40-98`） | Python 逐格/递归做河流侵蚀、雨滴、冰盖、群系、绘图（`erosion.py:140-172`、`hydrology.py:18-57`、`icecap.py:67-91`、`draw.py:510-530`）；A* 线性 open 表 + 10000 步上限（`astar.py:65-136`）；半径 40 同心圆扫描（`erosion.py:294-338`） | 噪声/分位/阈值可直接照搬；河流/水文/冰盖/绘图必须向量化或改算法（D8+priority-flood、显式栈、按行 NumPy 写 RGB 缓冲）后再上大图；代价是结果与原 blessed 图不再逐像素一致，需要重建自己快照基线 |
| 存档与版本 | protobuf 显式字段号 + magic tag + 可选字段 + HDF5 备选（`World.proto:1-116`、`world.py:207-214`） | `GenerationData` 缺 temps/humids/gamma/offset/fade（`World.proto:44-49`）；版本字段只写不读、无迁移（`world.py:220,289-370`）；biome 索引随排序变化无迁移器；protobuf 逐格 Python 读写（`world.py:182-192,245`）；HDF5 读取未接 CLI | 抄“显式字段号+可选字段+magic tag+HDF5 双出口”；自研必须把全部生成参数、schema 版本、枚举名称表入档并提供 `migrate(old)->new`；读档按层懒加载或批量 `numpy.frombuffer`；代价是多写约 100–200 行迁移代码，但避免跨版本坏档 |
| 测试策略 | blessed 图像逐像素、噪声金值表、RNG 序列锁、biome 索引锁、固定离线世界（`tests/draw_test.py:50-76`、`tests/simplex_test.py:9-10`、`tests/simulation_test.py:22-50`、`tests/biome_test.py:35-110`） | 依赖外部 `worldengine-data`；Windows 跳过生成测试；`biome_test` 只调用不断言；`serialization_test:52` 注释全等断言；没有性能基准；`generation_test:17` 自注“Very stupid test” | 抄“快照+金值+RNG 锁”的组合，尤其对噪声/分位/单步迭代这种纯函数；把外部 fixture 纳入主仓或版本化子模块；用容器化/纯 NumPy 子集让 CI 全平台跑核心生成；为每阶段加耗时基准并设阈值 |

## J. 主报告 0–15 章锚点密度自查

| 章 | 主题 | 本章所用真实锚点（示例，均已在正文出现） | 是否 ≥3 条 |
|---:|---|---|---|
| 0 | 元信息与仓库速览 | `version.py:1`、`pyproject.toml:15,29-34`、`setup.py:31`、`README.md:57,70`、`Dockerfile:1`、`CHANGELOG.md:1-19` | 是 |
| 1 | 定位与架构总览 | `cli/main.py:37,42-114,276`、`plates.py:1-2,36-54`、`generation.py:22-44,208-270`、`world.py:131-370`、`pyproject.toml:74` | 是 |
| 2 | 模拟循环与调度 | `plates.py:50-52`、`generation.py:212-268`、`step.py:7-50`、`cli/main.py:564-570`、`tests/simulation_test.py:22-50` | 是 |
| 3 | 世界生成与环境模拟 | `generation.py:77-193`、`temperature.py:57-95`、`precipitation.py:31-109`、`erosion.py:75-394`、`hydrology.py:18-80`、`irrigation.py:13-54`、`humidity.py:15-36`、`simulations/biome.py:10-116`、`icecap.py:36-93`、`basic.py:47-85` | 是 |
| 4 | 实体/AI/任务（不适用） | `astar.py:35-136,212-231`、`basic_map_operations.py:4-24`、`erosion.py:216-268`、`tests/astar_test.py:16-60` | 是 |
| 5 | 宏观系统（不适用） | `world.py:685-878`、`simulations/biome.py:25-109`、`icecap.py:45-91`、`erosion.py:142-173`、`hydrology.py:70-73`、`humidity.py:20-23`、`cli/main.py:258-273` | 是 |
| 6 | 数据模型与结构 | `world.py:35-110,131-370`、`biome.py:13-38,271-284`、`common.py:159-191`、`World.proto:33-36,52-115`、`tests/serialization_test.py:19-55` | 是 |
| 7 | 架构范式与解耦 | `generation.py:235-268`、`simulations/biome.py:5-7`、`biome.py:13-38`、`plates.py:1-2`、`image_io.py:1-25`、`imex/__init__.py:1-7`、`common.py:84-156` | 是 |
| 8 | 性能/并发/GPU | `simplex.py:40-98`、`erosion.py:140-172,294-338`、`hydrology.py:18-57`、`astar.py:65-136`、`irrigation.py:14-17`、`icecap.py:21-26`、`draw.py:510-530`、`CHANGELOG.md:3-14` | 是 |
| 9 | 存档/序列化/Mod | `World.proto:44-49,52-115`、`world.py:207-214,216-370`、`cli/main.py:196-255`、`hdf5_serialization.py:9-109,123-227`、`imex/__init__.py:52-167`、`CHANGELOG.md:19` | 是 |
| 10 | 表现层与交互/网络 | `draw.py:380-494,544-578,642-755,817-849`、`drawing_functions.py:60-98,358-560`、`image_io.py:32-296`、`tests/draw_test.py:19-76`、`manual/gui.rst` | 是 |
| 11 | 迁移设计清单 | `generation.py:218-233`、`basic.py:47-85`、`temperature.py:57-95`、`precipitation.py:31-109`、`simulations/biome.py:10-116`、`erosion.py:37-394`、`world.py:35-110`、`astar.py:118-136` | 是 |
| 12 | 避坑与未竟 | `README.md:17,214,359`、`step.py:42-50`、`generation.py:212,239`、`draw.py:545`、`simulations/biome.py:111`、`erosion.py:377`、`drawing_functions.py:285-332`、`common.py:160-161`、`hdf5_serialization.py:123` | 是 |
| 13 | 关键源码导读 | 32 条 `path:line — 看点`，覆盖装配/算法/存档/CLI/测试 | 是 |
| 14 | 局限与未验证 | `plates.py:36-54`、`tests/draw_test.py:26-30`、`tests/generation_test.py:15`、`pyproject.toml:33`、`World_pb2.py:1-12` | 是 |
| 15 | 架构自测十问 | `cli/main.py:276,564-570`、`plates.py:36-54`、`generation.py:208-270`、`step.py:42-50`、`biome.py:13-38,271-284`、`hydrology.py:18-57`、`icecap.py:67-92`、`astar.py:65-136`、`cli/main.py:196-255`、`common.py:84-156` | 是（每问带 2–6 锚点） |
