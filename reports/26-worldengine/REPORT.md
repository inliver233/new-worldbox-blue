# 26-worldengine 深度调研报告：WorldEngine

## 0. 元信息与仓库速览

**仓库与版本**
- 项目 / 仓库 URL / 本地路径 / commit：WorldEngine（Mindwerks），https://github.com/Mindwerks/worldengine ，本地 `repos/26-worldengine`，commit `3b9113ecfad884cab4b32081d138a15e6262ada8`（2026-11-16T21:16:55+01:00，提交信息 “Drop Python 3.10, bump filelock to 4.2.10 (GHSA-v4x8-3wr5-3wq8)”）。本地仓库为**单提交快照**（`git log --oneline | wc -l` = 1），历史演化只能依赖 `CHANGELOG.md` 与代码注释还原，无法用 `git blame` 核对每行改动时间。
- 规模：仓库总计 80 个文件（不含 `.git`），其中 `.py` 49 个；`worldengine/` 包内 Python 源码约 6227 行（`wc -l worldengine/*.py worldengine/*/*.py`，含生成的 `protobuf/World_pb2.py` 50 行）。最大单文件为 `model/world.py` 915 行、`draw.py` 849 行、`cli/main.py` 783 行、`drawing_functions.py` 542 行、`simulations/erosion.py` 393 行。目录结构：根目录主要目录 5 个（`bin`、`docs`、`manual`、`tests`、`worldengine`），`worldengine/` 下含 5 个子包（`cli`、`imex`、`model`、`protobuf`、`simulations`）；测试共 11 个 `*_test.py`、49 个 `def test_*` 函数（`draw_test.py` 14 个、`cli_test.py` 7 个、`biome_test.py` 5 个、其余 1–4 个）。
- 版本与许可：`worldengine/version.py:1` 为 `__version__ = "0.20.0"`；`LICENSE.txt` 与 `pyproject.toml:14` 为 MIT；`pyproject.toml:17` 标注 `Development Status :: 4 - Beta`。运行时依赖：`PyPlatec==1.4.3`、`pypng>=0.20220715.0`、`numpy>=1.24.0`、`protobuf>=4.21.0`（`pyproject.toml:29-34`）；可选 `hdf5`（`Cython>=3.0.0` + `h5py>=3.10.0`）、`gdal`（`GDAL>=3.0.0`）、`dev`（`pyproject.toml:36-64`）。
- **版本/构建不一致（真实证据）**：`pyproject.toml:15` 要求 `requires-python = ">=3.11"`，`setup.py:31` 写 `"python_requires": ">=3.10"`，`README.md:57` 写“Python 3.9+ required”，`Dockerfile:1` 用 `python:3.11-slim`，`setup_venv.sh:15` 用 `PYTHON_VERSION="3.14"`，`README.md:70` 自注“Currently not yet released on pypi”；这些口径互相矛盾，安装前需以 `pyproject.toml` 为准。
- 维护状态与成熟度：活跃维护的离线生成工具。CI 覆盖 Ubuntu/macOS/Windows × Python 3.11–3.14（`.github/workflows/ci.yml`）并在 512×512 下做 CLI smoke test（`worldengine world -s 42 -n test_world -x 512 -y 512`）；最近提交在 2026-11。但 Windows 上 PyPlatec 被测试标记为“known issues”（`tests/generation_test.py:15`、`tests/cli_test.py:43,71,108`），`CHANGELOG.md` 显示 0.18→0.20 仍在大改（0.19 提速/确定性/HDF5/GDAL，0.20 海深/水文/古地图/BiomeGroup）。
- 一句话定位：一个用 Python + NumPy（板块模拟外包给 C 扩展 PyPlatec）做**离线、一次性、“科学化”行星生成**的程序：顺序执行板块、温度、降水、河流侵蚀、水文、湿度、渗透率、Holdridge 生命带、冰盖，输出 `.world` 数据文件（protobuf 默认 / HDF5 可选）与一组 PNG 地图（海洋、降水、温度、生物群系、高程、河流、灰度高度、卫星图、古地图、散点图、冰盖图）。

**调研方法与覆盖**：本报告逐行通读了以下 23 个核心源文件全文：`plates.py`、`generation.py`、`step.py`、`cli/main.py`、`model/world.py`、`simulations/{temperature,precipitation,erosion,hydrology,irrigation,humidity,permeability,biome,icecap,basic}.py`、`biome.py`、`common.py`、`simplex.py`、`astar.py`、`hdf5_serialization.py`、`imex/__init__.py`、`image_io.py`、`World.proto`、`basic_map_operations.py`、`version.py`、`__main__.py`；并通读/分段通读了 `draw.py`（849 行，仅颜色表未逐色核对）、`drawing_functions.py`（542 行）、`tests/*` 与 `manual/*.rst`。全模块覆盖表见 `APPENDIX.md` §A0，逐文件台账见 `READING_LOG.md`，精华卡见 `ESSENCE.md`，参数/公式/锚点索引附录见 `APPENDIX.md`，Agent Notes 见 `notes/`。所有关键锚点均已在源码中用 `rg`/`grep -n` 复核。

## 1. 项目定位与架构总览

### 1.1 解决的问题与设计目标

**自述定位（[自述]）**：`README.md:9-10` 称可生成“你自己的世界数据，包括若干图片（heightmap、biomes 等）”；`manual/index.rst` 自述目标是“最好的开源世界生成器”，强调可作 CLI、GUI 或其它程序的组件；`README.md:214` 与 `.github/copilot-instructions.md` 称“项目强调科学模拟而非游戏捷径”。**实际定位**：离线世界生成器与 Python 库，供下游文明模拟（`README.md:19` 提到 civs）、地图制作（README 提到 Widelands、Steam 游戏 AX:EL，`README.md:338-339`）或人工精修 `[归纳]`。它**没有**实时模拟、实体、玩家交互、网络或存档进度，GUI 在外部独立项目（`README.md:52`；`manual/gui.rst` 只有两行占位文本）。

### 1.2 顶层模块图与目录职责

```
              ┌────────────────────────── cli/main.py (argparse, 5 operations) ─────────────────────────┐
              │ world / plates / ancient_map / info / export                                                │
              └───────────────┬───────────────────────┬──────────────────────────────┬──────────────────────┘
                              ▼                       ▼                              ▼
                    plates.py (world_gen)      draw.py / drawing_functions.py    hdf5_serialization.py
                    ├─ generate_plates_simulation ──► PyPlatec (C, 外部)          imex/__init__.py (GDAL)
                    └─ generation.py                             │
                       ├─ center_land / add_noise / place_oceans │
                       ├─ initialize_ocean_and_thresholds        ▼
                       └─ generate_world ──► simulations/* ──► model/world.py (World.layers) ──► biome.py registry
                                                │                   ▲
                                                └─ type/threshold ◄─┘   step.py (Step flags)
                                                common.py / simplex.py / astar.py / basic.py(basic_map_operations)
                                                image_io.py (PNGWriter/PNGReader, 仅此引用 pypng)
```

| 路径 | 行数 | 职责 | 关键符号/锚点 |
|---|---|---|---|
| `worldengine/cli/main.py` | 783 | 参数解析、合法性校验、操作分发、默认 PNG 输出 | `main():276`、`generate_world():42`、`generate_plates():142`、`load_world():247`、`OPERATIONS:37` |
| `worldengine/plates.py` | 141 | 板块模拟封装 + 总装配 `world_gen`；唯一 `import platec` | `generate_plates_simulation():21`、`_plates_simulation():61`、`world_gen():92` |
| `worldengine/generation.py` | 270 | 地形预处理与后段管线编排 | `center_land():22`、`fill_ocean():77`、`initialize_ocean_and_thresholds():103`、`sea_depth():144`、`generate_world():208` |
| `worldengine/step.py` | 53 | 生成深度开关 | `Step:1`、`get_by_name():15`、`full():25`、`precipitations():35`、`plates():43` |
| `worldengine/model/world.py` | 915 | `World`/`Layer` 数据模型、protobuf 序列化、查询辅助 | `World:76`、`Layer:35`、`LayerWithThresholds:52`、`LayerWithQuantiles:64` |
| `worldengine/simulations/` | 1135 | 9 个模拟器（temperature 95、precipitation 109、erosion 393、hydrology 80、irrigation 54、humidity 36、permeability 32、biome 116、icecap 93 行）+ `basic.py` 85 | 各文件 `XxxSimulation.execute(world, seed)` |
| `worldengine/biome.py` | 284 | 41 个生物群系类、元类注册、群组、名称↔索引 | `_BiomeMetaclass:13`、`Biome:25`、`BiomeGroup:41`、`biome_name_to_index:271` |
| `worldengine/simplex.py` | 98 | 纯 NumPy 的 2D simplex 噪声（float32，逐位兼容旧 `noise`） | `_noise2():40`、`snoise2():76` |
| `worldengine/astar.py` | 231 | A* 寻路，仅被侵蚀模拟调用 | `AStar:52`、`SQMapHandler:153`、`PathFinder.find():212` |
| `worldengine/common.py` | 191 | verbose 开关、`anti_alias`、`count_neighbours`、`_equal`、`Counter` | `anti_alias():84`、`count_neighbours():137` |
| `worldengine/draw.py` / `drawing_functions.py` | 849 / 542 | 图层→PNG 配色、卫星图、散点图、古地图像素绘制 | `draw_satellite():380`、`draw_ancientmap():358` |
| `worldengine/image_io.py` | 296 | pypng 封装（唯一引用 `png` 的模块） | `PNGWriter:32`、`PNGReader:272` |
| `worldengine/hdf5_serialization.py` | 227 | 可选 HDF5 存取 | `save_world_to_hdf5():9`、`load_world_to_hdf5():123` |
| `worldengine/imex/__init__.py` | 167 | GDAL 栅格导出（ENVI 中转） | `export():52` |
| `worldengine/World.proto` / `protobuf/World_pb2.py` | 116 / 50 | 默认 `.world` 的 proto2 schema 与生成代码 | `World.proto:1-116` |
| 根目录 `biomes.scm` | 24525 字节 | 遗留 Scheme 文件，未被任何 Python 代码引用（`rg biomes.scm` 无命中） | 死资源 `[归纳]` |

**依赖方向观察**：`cli/main.py:7-26` 同时导入 `generation`（别名 `geo`）、`draw`、`imex`、`model.world`、`plates`、`step` 与可选的 `hdf5_serialization`；`plates.py:9-18` 反向从 `worldengine.generation` 导入 `Step, add_noise_to_elevation, center_land, generate_world, get_verbose, initialize_ocean_and_thresholds, place_oceans_at_map_borders`，而 `generation.py` 并不 import `plates`，所以 `generation` 是更底层的公共模块，`plates` 是装配层。`model/world.py:1-7` 依赖 `protobuf.World_pb2`、`biome`、`common`、`step`、`version`；`simulations/*` 依赖 `model.world` 仅通过 `World` 实例接口，不直接 import `World` 类（如 `erosion.py:5` 只 import `astar`，`temperature.py:1-4` 只 import `numpy`/`simplex`/`basic`）。`plates.py:1-2` 明确把 PyPlatec 隔离在单文件，理由是 Jython 无此 C 扩展。`image_io.py:1-14` 把图像库（pypng/Pillow）隔离在 `PNGWriter`/`PNGReader`，并规定坐标约定“WorldEngine 数组一律 `[y, x]`，仅读写 PNG 时才可能需要切换”。`cli/main.py:28-33` 用 `try/except ImportError` 把 HDF5 变成可选能力，`imex/__init__.py:1-7` 对 GDAL 做三级 import 回退。

### 1.3 一次完整运行的端到端调用链（输入 → 状态变更 → 渲染/存档）

以下以 `worldengine world -s 1 -n seed1`（默认 512×512、10 板块、full 步骤）为例，每一步都给出真实锚点，可直接用来对照调试：

1. **入口**：`pyproject.toml:74` 的 console script `worldengine = "worldengine.cli.main:main"`（或 `python -m worldengine` 经 `worldengine/__main__.py:1-8` 调 `main.main()`）。
2. **参数解析与全局随机种子**：`cli/main.py:276-525` 用 `argparse` 解析 `OPERATOR/FILE`、`-o/-n/--hdf5/-s/-t/-x/-y/-q/...`；`OPERATORS` 白名单为 `world|plates|ancient_map|info|export`（`:37,550-554`）；种子校验 `0 <= seed <= 65535`（`:564-567`），未给种子时 `numpy.random.randint(0, maxseed)`（`:569`）；随后**设置全局 RNG** `numpy.random.seed(seed)`（`:570`）；默认世界名 `seed_%i`（`:575`）；`step = check_step(args.step)`（`:577`）；`--temps/--humidity` 按 `1 - float(v)` 翻转（`:603-619`）；校验板块数 1–100（`:541-542`）。
3. **操作分发**：`operation == "world"` 打印参数摘要（`:623-655`），`set_verbose(args.verbose)`（`:677`），调用 `cli.generate_world(...)`（`:683-700`）。
4. **CLI 组装输出**：`cli/main.py:42-74` 调 `plates.world_gen(world_name, width, height, seed, temps, humids, num_plates, ocean_level, step, gamma_curve, curve_offset, fade_borders, verbose)`；`cli/main.py:60-74` 返回 `World`。
5. **板块阶段**：`plates.world_gen:109-111` → `_plates_simulation:61-89` → `generate_plates_simulation:21-58` 调 `platec.create(seed,width,height,sea_level=0.65,erosion_period=60,folding_ratio=0.02,aggr_overlap_abs=1000000,aggr_overlap_rel=0.33,cycle_count=2,num_plates=10)`（`:36-47`），`while platec.is_finished(p)==0: platec.step(p)`（`:50-52`），取 `hm=platec.get_heightmap(p)`、`pm=platec.get_platesmap(p)`（`:53-54`）。**状态**：`world.elevation = (numpy.array(hm).reshape(h,w), None)`、`world.plates = numpy.array(pm, dtype=uint16).reshape(h,w)`（`:87-88`）。
6. **地形预处理（状态连续修改 elevation/plates）**：`world_gen:113` `center_land(world)` 用行列和最小处 `numpy.roll` 高程和板块图（`generation.py:22-44`）→ `world_gen:125-127` `add_noise_to_elevation(world, numpy.random.randint(0,4096))` 给高程加 8 octave simplex 噪声（`generation.py:68-74`，消耗全局 RNG 一次）→ `world_gen:134-135` 可选 `place_oceans_at_map_borders` 压低边缘（`:47-65`）→ `world_gen:136` `initialize_ocean_and_thresholds(world)`（`generation.py:103-118`）：`fill_ocean` BFS 得 `ocean` 掩码（`:77-100`）、`find_threshold_f` 得 `hl/ml` 阈值（`:112-113`）、`harmonize_ocean` 改海底高程（`:121-136`）、写 `world.ocean` / `world.elevation=(e,e_th)` / `world.sea_depth`（`:116-118`，`sea_depth` 见 `:144-193`）。
7. **后段 9 阶段管线**：`world_gen:141` → `generation.generate_world(world, step)`（`:208-270`）：`RandomState(w.seed)` 生成 100 个 `int32` 子种子并写入固定 `seed_dict`（`:218-233`）→ Temperature（`:235`，写 `temperature`）→ Precipitation（`:237`，写 `precipitation`）→ 若 `not step.include_erosion` 返回（`:239-240`）→ Erosion（`:241`，**原地修改 elevation**，写 `river_map`、`lake_map`）→ Watermap（`:245`，写 `watermap`，消耗全局 RNG 20000 次采样）→ Irrigation（`:248`，写 `irrigation`）→ Humidity（`:249`，写 `humidity`）→ Permeability（`:251`，写 `permeability`）→ Biome（`:253`，写 `biome`）→ Icecap（`:268`，写 `icecap`）。
8. **存档**：回到 `cli.generate_world:80-90`，`filename = f"{output_dir}/{world_name}.world"`；`world_format=="protobuf"` 时 `f.write(w.protobuf_serialize())`（`:82-84`，内部 `World._to_protobuf_world`，`world.py:216-287`）；`"hdf5"` 时 `save_world_to_hdf5(w, filename)`（`:85-86`）。
9. **渲染**：`cli.generate_world:93-113` 依次调用 `draw_ocean_on_file`（`:94`）、`draw_precipitation_on_file`（`:99`）、`draw_temperature_levels_on_file`（`:102`）、`draw_biome_on_file`（`:107`）、`draw_simple_elevation_on_file(w, filename, sea_level=w.sea_level())`（`:112`）；每个 `*_on_file` 都新建 `PNGWriter.rgba_from_dimensions(w,h,filename)` → 逐像素 `target.set_pixel(x,y,color)` → `img.complete()`（`draw.py:763-766`；`image_io.py:216-232` `png.Writer.write_array(f, array.flatten("C").tolist())`）。
10. **可选附加图**：`cli/main.py:701-710` 按开关再画 grayscale（16bit 灰度，`draw.py:775-777`）、rivers（`:769-772`）、scatter（512×512，`draw.py:835-838`）、satellite（`:841-844`）、icecaps（`:847-849`）；最后 `main()` 打印 `...done`（`:764`）。若 `operation` 为 `info` 则只 `World.open_protobuf` 并打印摘要（`:746-748`）；`ancient_map` 只读 `.world` 调 `draw_ancientmap_on_file`（`:718-745`）；`export` 读 `.world` 后调 `imex.export`（`:749-760`）。

**关键结论**：整条链路只有两个“写入通道”——`World.layers[...]`（内存状态）与文件（`.world`/PNG）；没有事件队列、没有回滚、没有并发；任何阶段失败都会让进程直接抛出。`[归纳]`

## 2. 核心模拟循环与时间调度

### 2.1 没有实时主循环，只有两处“循环”

- **不适用 tick / 固定步长 / 分频更新 / 暂停加速**：项目没有游戏循环、没有 `tick/update`、没有时间步。唯一迭代推进的是外部板块库：`plates.py:50-52` `while platec.is_finished(p) == 0: platec.step(p)`，循环次数由 PyPlatec 内部 `cycle_count`/完成条件决定，本仓库无法看到步数上限；`platec.create` 的参数 `erosion_period=60`、`folding_ratio=0.02`、`aggr_overlap_abs=1000000`、`aggr_overlap_rel=0.33`、`cycle_count=2`、`num_plates=10`（`plates.py:22-33,36-47`）全部只是转发。其余 9 个模拟器均一次性 `execute(world, seed)`。
- **时间/阶段调度写法**：`generate_world` 是硬编码的顺序调用（`generation.py:235-268`），没有注册表、没有依赖图、没有优先级；`Step` 只是三个布尔开关（`step.py:7-12`）。因此“调度”本质是编译期写死的 DAG 线性化 `[归纳]`。

### 2.2 阶段顺序及其原因（源码依赖关系）

| 顺序 | 模拟器 | 读取图层 | 写入/修改图层 | 锚点 |
|---|---|---|---|---|
| 0 | `TemperatureSimulation` | `elevation`、`ocean`、`elevation.thresholds[2]` | `temperature(data, thresholds)` | `temperature.py:12-27`；`generation.py:235` |
| 1 | `PrecipitationSimulation` | `temperature`、`ocean`、`gamma_curve/curve_offset` | `precipitation(data, thresholds)` | `precipitation.py:15-28`；`generation.py:237` |
| 2 | `ErosionSimulation` | `elevation`、`precipitation`、`ocean` | **原地改 `elevation`**、`river_map`、`lake_map` | `erosion.py:37-73`；`generation.py:241` |
| 3 | `WatermapSimulation` | `elevation`（已改）、`ocean`、`precipitation`、全局 RNG | `watermap(data, {creek,river,main river})` | `hydrology.py:11-14,17-80`；`generation.py:245` |
| 4 | `IrrigationSimulation` | `watermap`、`ocean` | `irrigation` | `irrigation.py:9-54`；`generation.py:248` |
| 5 | `HumiditySimulation` | `precipitation`、`irrigation`、`ocean`、`humids` | `humidity(data, quantiles)` | `humidity.py:9-36`；`generation.py:249` |
| 6 | `PermeabilitySimulation` | 仅 `seed,width,height`、`ocean`（仅用于阈值掩码） | `permeability(data, thresholds)` | `permeability.py:12-32`；`generation.py:251` |
| 7 | `BiomeSimulation` | `ocean`、`temperature`、`humidity` 阈值辅助 | `biome`（object 数组） | `simulations/biome.py:10-116`；`generation.py:253` |
| 8 | `IcecapSimulation` | `ocean`、`temperature`、`temperature.thresholds[0]` | `icecap` | `icecap.py:17-93`；`generation.py:268` |

顺序的物理/数据依赖 `[归纳]`：降水要乘温度曲线 → 温度必须在降水前；河流侵蚀用降水作为流量 → 降水在侵蚀前；水量图在侵蚀改过的地形上撒雨滴 → 侵蚀在水文前；湿度 = 降水 − 灌溉（海水扩散）→ 水文在灌溉前、灌溉在湿度前；生物群系查温度×湿度 → 最后；海冰依赖温度与海洋 → 可放最后；渗透率与其它图层无关，放在生物群系前只是流水线位置（且从未被消费，见 3.7）。

### 2.3 种子派生、RNG 使用清单与确定性

`generation.py:215-233` 的实现是：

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
```

注释明确“0.19.0 之后不要换这里的种子映射以最大化种子兼容”（`generation.py:221`），且选择 `int32` 上限是照顾 32 位 Windows NumPy（`:219`）。**RNG 清单（真实证据）**：

| 位置 | RNG 类型 | 说明 | 锚点 |
|---|---|---|---|
| CLI 启动 | 全局 `numpy.random.seed(seed)` | 生成前设置；库调用者若绕过 CLI 需自行设置 | `cli/main.py:570` |
| 高程噪声 | 全局 `numpy.random.randint(0,4096)` | 作为噪声 base；注释自承“uses the global RNG; this is the very first call to said RNG” | `plates.py:125-127` |
| 温度/降水/渗透率/冰盖 | 局部 `RandomState(seed)` | 取 base 或高斯/随机数 | `temperature.py:34-35,61-65`；`precipitation.py:33-34`；`permeability.py:24-25`；`icecap.py:62,89` |
| 水文雨滴 | `world.random_land(n)` 内部全局 `numpy.random.randint` | 20000 个随机陆地起点；抽到时同时消耗全局 RNG | `world.py:383-398`；`hydrology.py:67-73` |
| 卫星图 | 局部 `RandomState(world.seed)` | 噪声与冰盖颜色变化 | `draw.py:389-391,413` |
| 古地图 | 局部 `RandomState(world.seed)` | 森林/沙漠旁路图案 50% 切换 | `drawing_functions.py:369,413` |
| 古地图山体（未启用） | 全局 `numpy.random.randint(-2,2)` | `_dynamic_draw_a_mountain` 标注 TODO 未完成、未被调用 | `drawing_functions.py:285-332` |

**可复现性边界**：测试数据脚本注明“plate 模拟在不同平台结果不同，所以测试用离线数据而非现场生成”（`tests/data/data_generator.py:7-9`），且 `world_gen` 测试在 Windows 跳过（`tests/generation_test.py:15`）；`tests/simulation_test.py:9-50` 固定 `numpy.random.seed(12345)` 并断言水文后 `randint(0,100)` 分别等于 98、59，用于锁住 RNG 消耗序列——说明**水文结果与全局 RNG 状态强绑定**。`CHANGELOG.md:14` 自述“World-generation is now deterministic, i.e. generation is 100% reproducible”，该承诺只在同平台、同依赖版本、且经 CLI 设种子的前提下成立 `[归纳]`。

### 2.4 `Step` 开关的真实行为（含触发器）

- `Step.__init__` 默认 `include_plates=True, include_precipitations=False, include_erosion=False, include_biome=False`（`step.py:7-12`）；`Step.precipitations()` 仅 `include_precipitations=True`（`:35-40`）；`Step.full()` 三者全 True（`:25-32`）；**`Step.plates()` 同样把三者全部置 True**（`:42-50`），与名字及 `copilot-instructions.md` 的“plates: Only plate simulation”相悖。
- `generate_world` 只在入口检查 `if not step.include_precipitations: return w`（`generation.py:212-213`）与 `if not step.include_erosion: return w`（`:239-240`）；`include_biome` 从未被检查。因此：`-t precipitations` → 只跑温度+降水后返回；`-t plates` 与 `-t full` 跑相同 9 个阶段，仅 `world.step.name` 不同（`Step.__eq__` 比较 `__dict__`，名字不同故 `Step.plates() != Step.full()`，`step.py:52-53`）；真正只跑板块的入口是 `worldengine plates` 操作（`cli/main.py:142-167`），它直接调 `generate_plates_simulation` 并画 `plates_<name>.png`、居中后画 `centered_plates_<name>.png`（`:154-167`），并构造 `GenerationParameters(num_plates, -1.0, "plates")`（`:156`，注意 `step` 传的是字符串而非 `Step` 对象，仅用于显示）。`cli/main.py:170-176` 的 `check_step` 对未知名字其实不会返回 `None`（`Step.get_by_name` 直接抛异常），其 `if step is None` 分支为死代码 `[归纳]`。

## 3. 世界生成与环境模拟

### 3.1 管线总览与后处理细节

```
PyPlatec(C) 板块模拟 ──► elevation（float 高度图）, plates（uint16 板块 id 图）
   │ center_land：行/列和最小处 numpy.roll 平移（elevation 与 plates 同步）
   │ add_noise_to_elevation：+ 8 octave simplex 噪声（base 来自全局 RNG 的 0..4095）
   │ place_oceans_at_map_borders：四边 ocean_border 圈线性压向 0
   │ fill_ocean：边界 ≤ sea_level 的格子 8 邻域 BFS 得 ocean bool 掩码
   │ find_threshold_f：陆地 top 10% → hill、top 3% → mountain
   │ harmonize_ocean：海底起伏相对 midpoint 压缩 5 倍
   │ sea_depth：距陆 DP（≤5 圈）+ 因子表 + anti_alias×10 + 归一化
   ▼
Temperature → Precipitation → Erosion → Watermap → Irrigation → Humidity → Permeability → Biome → Icecap
```

- **center_land**（`generation.py:22-44`）：`y_sums = data.sum(1)`（沿 x 求和）、`x_sums = data.sum(0)`；取 `argmin` 得 `y_with_min_sum`、`x_with_min_sum`；`numpy.roll(data, -y_with_min_sum + latshift, axis=0)` 再 `numpy.roll(..., -x_with_min_sum, axis=1)`；`plates` 做同样滚动。`latshift = 0` 是预留但未启用的纬度平移（`:36`）。注意 `data.sum(1)` 对高程是带符号求和，若板块高度图含大量负值，`argmin` 选出的行未必是“海最多”的行，不过它对齐到“高程和最小”的纬度带，与注释“put as much ocean as possible at the borders”在大多数情况一致 `[推断]`。
- **add_noise_to_elevation**（`:68-74`）：`octaves=8, freq=16.0*octaves=128`；`x = arange(width)`，`y = arange(height).reshape(-1,1)`；`n = snoise2(x/freq*2, y/freq*2, octaves, base=seed)`（`x/freq*2 = x/64`），`elevation += n`。因 `snoise2` 输出约 `[-1,1]`（`tests/simplex_test.py:228-232` 断言绝对值 ≤1），噪声对海拔是 ±1 量级扰动；相比 `platec.get_heightmap` 输出量级（地球尺度 ×2000 的注释见 `plates.py:48`）这是小扰动 `[推断]`。
- **place_oceans_at_map_borders**（`:47-65`）：`ocean_border = int(min(30, max(world.width / 5, world.height / 5)))`；对每条边 `i in range(ocean_border)`：`place_ocean(x, i, i)` 与对边 `height-i-1`，即最外圈乘 `0/ocean_border=0`，往内线性递增到 `(ocean_border-1)/ocean_border`。512×512 时 `ocean_border=min(30, 102.4)=30`，四边 30 格被压成倾向海洋的斜坡。默认开启，可用 `--not-fade-borders` 关闭（`cli/main.py:433-435`）→ `fade_borders=False`（`plates.py:104,134-135`）。
- **fill_ocean**（`:77-100`）：先把四边所有 `elevation[0,x] <= sea_level`、`elevation[h-1,x] <= sea_level`、`elevation[y,0] <= sea_level`、`elevation[y,w-1] <= sea_level` 的格子放入 `to_expand`；然后以 `for t in to_expand:` 列表当队列（Python `for` 遍历时 append 会继续遍历新元素，等价 BFS/DFS 混合），若格未标记则 `ocean[ty,tx]=True` 并把 `_around(tx,ty)` 中 ≤ sea_level 的 8 邻格加入。源码 `# TODO: Make more use of numpy?`（`:77`）。**语义**：只有与地图边界连通的低地才是海洋，内陆低洼盆地是“低于海平面的陆地”。
- **阈值与海深**：`hl = find_threshold_f(e, 0.10)`（带 ocean 参数的版本在 `sea_depth` 等处用；此处不传 ocean，注释写“the highest 10% of all (!) land”，但实际未掩码海洋，见 `:112-113` 的注释与代码差异——`find_threshold_f(e, 0.10)` 没有传 `ocean`，所以是在**全部格子**而非仅陆地上取分位！源码注释“all (!) land”自相矛盾，`[归纳]` 这是一个值得注意的微妙点：若海洋占多数，hill/mountain 阈值会偏低，导致更多陆地被划为山地）。`sea_depth` 的 `next_land_dynamic`（`:151-170`）以 `next_land[numpy.logical_not(ocean)] = 0` 为源，逐 `dist in range(5)` 找 `next_land == dist` 的索引，向 8 邻域把未赋值格标为 `dist+1`；即切比雪夫距离 1..5，离陆 >5 的海洋格保持 -1，不乘距离因子（`factors` 索引只在 `dist>0` 时访问 `factors[dist-1]`，-1 不进入分支，`:183-186`）。随后 `anti_alias(result, 10)`（`common.py:84-134`：每次 `result = original*(3/11)` + 可分离 3×3 核卷积 + 把原图×(2/11) 加回，合计 11 权重；循环边界手工 pad）与 min-max 归一化（`:187-193`）。测试逐格核对 11×11 单岛期望矩阵（`tests/generation_test.py:43-201`）。
- **harmonize_ocean**（`:121-136`）：`shallow_sea = ocean_level * 0.85`、`midpoint = shallow_sea / 2.0`；`ocean_points = (elevation < shallow_sea) & ocean`；`shallow_ocean = (elevation < midpoint) & ocean_points` → `elevation[shallow_ocean] = midpoint - (midpoint - e)/5`；`deep_ocean = (elevation > midpoint) & ocean_points` → `elevation[deep_ocean] = midpoint + (e - midpoint)/5`。把 `[0, 0.85]` 的水下起伏压到 `[midpoint±0.085]` 附近，海底更平。

### 3.2 温度模拟（`simulations/temperature.py`，共 95 行）

- **输出带**：`execute`（`:12-27`）调用 `_calculate(world, seed, e, ml)`，`ml = world.start_mountain_th()` 即 `elevation.thresholds[2][1]`（`world.py:431-432`）；阈值列表 `[("polar", find_threshold_f(t, world.temps[0], ocean)), ("alpine", ..., temps[1]), ("boreal", temps[2]), ("cool", temps[3]), ("warm", temps[4]), ("subtropical", temps[5]), ("tropical", None)]`（`:18-26`），写入 `world.temperature = (t, t_th)`。`world.temps` 默认 `[0.874, 0.765, 0.594, 0.439, 0.366, 0.124]`（`world.py:87`）。`find_threshold_f(t, p, ocean)` 返回“使陆地中恰有比例 p 的元素 > 阈值”的值（`basic.py:47-85`），因此 `temps[0]=0.874` 意味着 87.4% 陆地较暖、12.6% 陆地较冷 → Polar 占约 12.6%，与 `manual/biomes.rst:41` 的“first point of separation is at 12.6%”吻合 `[归纳]`。
- **轨道参数**（`:37-66`）：`distance_to_sun_hwhm = 0.12`、`axial_tilt_hwhm = 0.07`；`distance_to_sun = rng.normal(loc=1.0, scale=0.12/1.177410023)`（1.1774 = sqrt(2 ln 2)），`max(0.1, d)` 后 `d *= d`（准备用平方反比）；`axial_tilt = rng.normal(scale=0.07/1.177410023)`，`min(max(-0.5, tilt), 0.5)`。注释给出 HWHM 到 10% 高度的估算 `HWHM * 1.8226`（`:48-50`）。
- **空间场**（`:68-90`）：`border=width/4`，`octaves=8`，`freq=16.0*octaves=128`，`n_scale=1024/height`；`x=arange(width)`、`y=arange(height).reshape(-1,1)`、`y_scaled = y/height - 0.5`；`latitude_factor = numpy.interp(y_scaled, [axial_tilt-0.5, axial_tilt, axial_tilt+0.5], [0.0,1.0,0.0], left=0.0, right=0.0)`——最热纬度随轴倾角偏移（tilt ∈ [-0.5, 0.5]，`y_scaled ∈ [-0.5,0.5]`，当 tilt=±0.5 时峰值落在极点，模拟侧躺行星）；`snoise2((x*n_scale)/freq, (y*n_scale)/freq, octaves, base=base)` 生成 `n`，并对 `x <= border` 用 `snoise2(((x*n_scale)+width)/freq, ...)` 做 `n*wrapped*(x/border)` 线性混合以左右环绕（`:86-88`）。
- **公式**（`:90-95`，可直接抄录的核心逻辑）：

```python
temp = (latitude_factor * 12 + n * 1) / 13.0 / distance_to_sun   # distance_to_sun 已平方
drop = (elevation.astype(float) - mountain_level) / 30
altitude_factor = numpy.where(elevation > (mountain_level + 29), 0.033, 1.00 - drop)
return numpy.where(elevation > mountain_level, temp * altitude_factor, temp)
```

  解读：无量纲温度 `temp ∈ [0, ~1]`（纬度项权重 12、噪声项权重 1，总分 13 再除 `d²`，`d` 典型 1）；海拔仅在山线以上生效，线性递减率 `1/30` 每高程单位，山线以上 29 单位以上恒取 0.033（预置上限）。**实现细节问题**：`drop` 用 `mountain_level`（top 3% 分位）当参考而非海平面，导致“山线以下不降温”，且海拔效应依赖地图分位（同样的绝对高度在不同地图山线不同）`[归纳]`；`distance_to_sun` 通过高斯 `scale=HWHM/1.1774` 得到大量约 0.9–1.1 的乘数，但**每个世界只抽一次全局 `d`**，影响是全图统一缩放温度，不产生纬度梯度；没有季节循环、没有大气/洋流 `[归纳]`。

### 3.3 降水模拟（`simulations/precipitation.py`，共 109 行）与“雨影”核查

- **接口**：`execute`（`:15-28`）调 `_calculate(seed, world)`，阈值 `("low", find_threshold_f(pre_calculated, 0.75, ocean))`、`("med", ..., 0.3, ocean)`、`("hig", None)`，写入 `world.precipitation = (pre_calculated, ths)`；值域 `[-1, 1]`（`:32,107`、`world.py:763`）。
- **步骤**（`:31-109`）：
  1. `rng = numpy.random.RandomState(seed); base = rng.randint(0,4096)`（`:33-34`）；
  2. 读 `curve_gamma = world.gamma_curve`、`curve_bonus = world.curve_offset`（默认 1.25 / 0.2，`world.py:89-90`、`plates.py:102-103`）；
  3. `border = width/4`，`octaves=6`，`freq=64.0*octaves=384`，`n_scale=1024/float(height)`（`:40-45`）；
  4. `y_sampled = (y*n_scale)/freq`，`precipitations = snoise2((x*n_scale)/freq, y_sampled, octaves, base=base).astype(float)`；
  5. 环绕：`wrapped = snoise2(((x*n_scale)+width)/freq, y_sampled, ...)`，`numpy.where(x < border, precipitations*x/border + wrapped*(border-x)/border, precipitations)`（`:56-61`）；
  6. 归一化：`t = (temperature.data - min_temp)/temp_delta`，`p = (precipitations - min_p)/precip_delta`（`:64-73`）；
  7. 温度调制：`curve = numpy.power(t, curve_gamma) * (1 - curve_bonus) + curve_bonus`，`precipitations = numpy.multiply(p, curve)`（`:99-100`）；源码约 20 行注释（`:77-97`）解释为何乘曲线并加偏移：避免 `t=0` 时降水乘 0 造成过多 Polar Desert，`curve_offset=0.2` 让曲线下界为 0.2；
  8. 重归一化到 `[-1, 1]`：`(((pre - min)/(max-min))*2) - 1`（`:102-107`）。
- **雨影核查（重要）**：`README.md:17` “Worlds are generated using plate simulations, erosion, rain shadows, Holdridge life zones model…”、`README.md:214` “precipitations are calculated considering latitude and rain shadow effects”、`.github/copilot-instructions.md` “Precipitation → considering rain shadow effects and ocean proximity”。但 `precipitation.py` 全文只引用 `temperature` 与自身噪声，**不读取 `elevation`/风向/山脉/海洋距离**；全仓库 `rg -i "shadow|wind|latitud"`（排除 HTML/JS）只命中：本文件无、`erosion.py:129` 注释“Using the wind and rainfall data”（实际只用降水）、`temperature.py:75-77` 的 `latitude` 注释（温度用）、`draw.py:43-46,467-494` 的卫星图光照阴影（渲染用）。**结论：当前 0.20.0 未实现地形雨影/焚风/信风带，“雨影”是文档遗留宣称**；降水也没有显式纬度梯度（仅通过温度曲线间接）。迁移时如需雨影，可在 `PrecipitationSimulation` 后加一个“沿盛行风方向抬升凝结/背风下沉”的独立步骤 `[推断]`。

### 3.4 侵蚀与河流模拟（`simulations/erosion.py`，共 393 行，全项目最复杂模块）

- **入口与常量**：方向表 `NORTH=[0,-1], NORTH_EAST=[1,-1], EAST=[1,0], SOUTH_EAST=[1,1], SOUTH=[0,1], SOUTH_WEST=[-1,1], WEST=[-1,0], NORTH_WEST=[-1,-1], CENTER=[0,0]`；`DIR_NEIGHBORS=[N,E,S,W]`（用于流向/汇流）、`DIR_NEIGHBORS_CENTER=[CENTER,N,E,S,W]`（编码 0..4）（`erosion.py:8-19`）；`RIVER_TH = 0.02`（`:21`）；`__init__` 设 `self.wrap = True`（`:34-35`）。`execute`（`:37-73`）分配 `water_flow`、`water_path`（int）、`river_map`、`lake_map` 四个 `(height,width)` 数组与 `river_list`/`lake_list`，然后五步：
- **步骤 1：`find_water_flow`**（`:75-122`）：`for x in range(width-1): for y in range(height-1)`（注意最后一行/列不设流向），`find_quick_path([x,y], world)` 在 4 邻中找 `elevation < lowest_elevation` 的最低邻格（严格小于），返回 `[tx,ty]` 或 `[]`；若存在则 `flow_dir=[tx-x,ty-y]` 并在 `DIR_NEIGHBORS_CENTER` 里查编码写入 `water_path[y,x]`（0 表示 CENTER/无流向，1..4）。`find_quick_path` 中 `if not self.wrap and not world.contains(temp_dir): continue`，坐标经 `overflow(tx,width)=tx % width` 环绕（`:24-25,109-120`）；当 `world.contains(temp_dir)` 时 `pass` 是残留空分支（`:117-118`），不影响逻辑。
- **步骤 2：`river_sources`（静态方法）**（`:125-173`）：

```python
for y in range(0, world.height - 1):
    for x in range(0, world.width - 1):
        rain_fall = world.layers["precipitation"].data[y, x]
        water_flow[y, x] = rain_fall
        if water_path[y, x] == 0:
            continue
        cx, cy = x, y
        neighbour_seed_found = False
        while not neighbour_seed_found:
            if world.is_mountain((cx, cy)) and water_flow[cy, cx] >= RIVER_TH:
                for seed in river_source_list:
                    if in_circle(9, cx, cy, seed[0], seed[1]):
                        neighbour_seed_found = True
                if neighbour_seed_found:
                    break
                river_source_list.append([cx, cy])
                break
            if water_path[cy, cx] == 0:
                break
            dx, dy = DIR_NEIGHBORS_CENTER[water_path[cy, cx]]
            nx, ny = cx + dx, cy + dy
            water_flow[ny, nx] += rain_fall      # 把当前格降水累加到下游
            cx, cy = nx, ny
return river_source_list
```

  即“每格沿流向把自身降水加到所有下游格”，直到遇到第一个**山地且累计流量 ≥0.02**的格子作为河源（并检查与已有河源距离 <9 格则跳过）；只有山地才做源，意味着平原长河必须有山源 `[归纳]`。`river_sources` 在 `execute:49` 调用，但 `water_flow` 是局部传入的 0 数组，被本函数填充（`execute:49` 之前 `water_flow` 未被其他代码写）。
- **步骤 3：`river_flow`**（`:175-279`）从河源追踪单条河：
  - 先检查 4 邻是否有已生成的河（`for river in river_list: if [ax,ay] in river`），若命中则把已有河从交点起的尾巴拼到当前 `path` 并返回（汇合，`:186-200`）；这是 `O(len(river_list)·len(river))` 的列表成员查找。
  - 若 `world.is_ocean((x,y))` 结束（`:203-204`）；否则 `find_quick_path` 走最陡下降（`:207-212`）。
  - 否则 `findLowerElevation(current_location, world)`（`:294-338`）以 `currentRadius=1..maxRadius=40` 的同心圆（`in_circle` 过滤，`overflow` 环绕）找**圈内最低的更低格**，一旦找到立即返回 `(isWrapped, destination)`；`wrapped` 列表记录目标是否越界（`:330-331`）。
  - 有更低目标且非环绕 → `worldengine.astar.PathFinder().find(elevation, current, lower_elevation)` 找路径并追加（`:214-223`；注意 `if lower_path:` 否则 `break`）。
  - 有更低目标且环绕 → 复杂修补（`:224-270`）：`max_radius=40`；若 `x<0 or y<0 or x>width or y>height` 直接抛 `Exception("BUG: fix me...")`（`:231-232`）；判断 `in_circle(max_radius, cx, cy, lx, cy)`/`in_circle(max_radius, cx, cy, cx, ly)` 区分 x 轴环绕还是 y 轴环绕，把目标移到对侧边缘、`ly=(cy+ly)//2` 等，对边缘做 A*、追加跳点 `[nx,ny]`，再对原目标做 A*（`:234-270`）；若第一步 A* 失败则登记为湖泊并 `break`（`:257-260`）。
  - 全失败则 `lake_list.append(current_location); break`（`:272-274`）。
- **步骤 4：`cleanUpFlow` + `river_erosion` + `rivermap_update`**：
  - `cleanUpFlow(river, world)`（`:281-292`）：`celevation=1.0`；沿河每格 `relevation`，若 `<= celevation` 更新 `celevation`，否则**把该格高程直接改为 `celevation`**——强制河床单调不升。注意初始 `celevation=1.0` 相当于假设所有河源海拔 ≤1.0（ocean_level）`[归纳]`。
  - `river_erosion(river, world)`（`:340-379`）：对河中每格 `(rx,ry)`，在 `x in [rx-2, rx+1]`、`y in [ry-2, ry+1]`（`radius=2`，实际是 4×4 方块再用 `in_circle(2,...)` 过滤）内对非河格、且 `elevation[y,x] > elevation[ry,rx]` 的格子：`adx=|rx-x|, ady=|ry-y|`，`curve = 0.2 if adx==1 or ady==1 else 0.05 if adx==2 or ady==2 else 1.0`；`diff = e_river - e_cell`（负值）；`newElevation = e_cell + diff*curve`（向河面抬升，形成山谷坡）；若 `newElevation <= river` 则打印“newElevation is <= than river, fix me...”并把 `newElevation = world.layers["elevation"].data[r, x]`（`:375-377`，`r` 是列表、`x` 是外层残留循环变量——**潜在 bug**，触发条件为 `diff*curve` 使得抬升后仍不高于河面，即 `e_cell` 与河面差小于 0 时不会进入该分支（前面已要求 `e_cell > river`），实际只有当 `e_cell > river` 但 `curve` 计算异常时才可能；常态不触发 `[推断]`）。
  - `rivermap_update(river, water_flow, rivermap, precipitations)`（`:381-394`）：`isSeed=True`；源头 `rivermap[y,x]=water_flow[y,x]`；之后每格 `rivermap[y,x] = precipitations[y,x] + rivermap[py,px]`（`px,py` 为上一格）；返回 None。
  - `execute:66-70`：对 `lake_list` 每点 `lake_map[ly,lx] = 0.1  # TODO: make this based on rainfall/flow`。
- **复杂度判断**：`river_sources` 外层 `W·H` 格，每格沿流向最坏走 `O(WH)` → 最坏 `O((WH)²)`（实际流向都以 DAG 终止，且路径常短，但无记忆化/无汇流累积数组，纯 Python 循环是性能热点 `[推断]`）；`river_flow` 每条河每步可能做半径 40 同心圆扫描（最多 40²≈1600 格/步）与 A*（open 列表线性扫描，10000 步上限，`astar.py:125-136`）；`river_erosion` 每河格 16 格邻域；整体为 `O(河长 × 常数)` 加上述 A*。测试没有侵蚀数值正确性断言，只有 `simulation_test.py` 测水文。

### 3.5 水文/水量图模拟（`simulations/hydrology.py`，共 80 行）

- **入口**：`WatermapSimulation.execute(world, seed)`（`:11-14`）调 `_watermap(world, 20000)`，写 `world.watermap = (data, thresholds)`；`is_applicable` 要求 `has_precipitations() and not has_watermap()`（`:7-9`，未使用）。
- **递归雨滴 `droplet(world, pos, q, _watermap)`**（`:18-57`）：

```python
if q < 0: return
x, y = pos
pos_elev = world.layers["elevation"].data[y, x] + _watermap[y, x]
lowers, min_higher, min_lower, tot_lowers = [], None, None, 0
for p in world.tiles_around((x, y)):                 # 8 邻域，越界跳过
    px, py = p
    e = world.layers["elevation"].data[py, px] + _watermap[py, px]
    if e < pos_elev:
        dq = int(pos_elev - e) << 2                   # 高度差 × 4 取整
        if min_lower is None or e < min_lower:
            min_lower = e
            if dq == 0: dq = 1
        lowers.append((dq, p)); tot_lowers += dq
    else:
        if min_higher is None or e > min_higher: min_higher = e
if lowers:
    f = q / tot_lowers
    for lower in lowers:
        s, p = lower
        if not world.is_ocean(p):
            px, py = p
            ql = f * s
            going = ql > 0.05
            _watermap[py, px] += ql
            if going: droplet(world, p, ql, _watermap)
else:
    _watermap[y, x] += q
```

  要点：(a) 比较的是“高程 + 已累积水量”，水多也会抬高水面；(b) `dq = int(Δe) << 2` 即高度差×4 的整数权重（注释代码里 `# 0.25` 被改为移位），同一邻格权重与高度差线性；(c) 按 `q/tot_lowers` 比例分流，只有 `ql > 0.05` 才继续下流，否则原地留下（避免无限细分）；(d) 若没有更低邻格则全部沉积在当前格；(e) `tiles_around` 用 `World.tiles_around(pos, radius=1)`（`world.py:414-425`），每调用生成 Python 列表；源码标 `# TODO: switch to numpy`（`:28`）。
- **采样与阈值**：`_watermap_data = numpy.zeros((h,w), float)`（`:59`）；`land_sample = world.random_land(n)`（`:67`，`world.py:383-398`：`land = numpy.invert(ocean)`，`land_indices=numpy.transpose(numpy.nonzero(land))`，`for i in range(0, 2n, 2): r_num = numpy.random.randint(0, len(land_indices))`，`result[i+1], result[i] = land_indices[r_num]`，即返回长度 `2n` 的 `[x,y]` 交错数组；全海洋时返回 `(None,None)`，`:69` 判 `land_sample[0] is not None`）；对 `precipitations_at((x,y)) > 0` 的点调用 `droplet(..., precipitations_at, ...)`（`:70-73`）；`thresholds["creek"] = find_threshold_f(data, 0.05, ocean=ocean)`、`"river" 0.02`、`"main river" 0.007`（`:77-79`），即 5%/2%/0.7% 陆地高于阈值。`tests/simulation_test.py:22-50` 用 16×8 固定在 (4,4)=0.0、(3,5)=4.20750776 并校验 RNG 后状态，说明算法对随机序列高度敏感。

### 3.6 灌溉、湿度、渗透率

- **灌溉（距海衰减核）** `IrrigationSimulation`（`simulations/irrigation.py:13-54`）：
  - 常量 `radius = 10`（`:21`）；预计算 `d = numpy.arange(-radius, radius+1, dtype=float)`、`x,y = numpy.meshgrid(d,d)`、`logs = numpy.log1p(numpy.sqrt(x*x + y*y)) + 1`（`:24-27`，即 `ln(√(dx²+dy²)+1)+1`）；
  - 输出 `values = zeros((height,width))`；用 `numpy.nditer(values, flags=["multi_index"], op_flags=["readonly"])` 遍历每个索引（`:32-33`）；仅当 `world.is_ocean((x,y))`：算切片边界 `tl_v=(max(x-radius,0), max(y-radius,0))`、`br_v=(min(x+radius,width-1), min(y+radius,height-1))`，及核切片 `tl_l=(max(radius-x,0), max(radius-y,0))`、`br_l=(min(radius-x+width-1, 2*radius), min(radius-y+height-1, 2*radius))`（`:38-42`）；`values[tl_v[1]:br_v[1]+1, tl_v[0]:br_v[0]+1] += watermap[y,x] / logs[tl_l[1]:br_l[1]+1, tl_l[0]:br_l[0]+1]`（`:45-50`）。**方向**：从海洋格向周围陆地叠加，距离越远核越大、贡献越小；核矩阵固定 21×21，边界处裁剪与核对齐用 `tl_l/br_l` 反推（`:41-42`）。性能注释：`iterations: width * height`、永久内存 `width*height*sizeof(float)`（`:14-17`）。**未调用 `execute` 的 `seed`**（方法参数未用）。
- **湿度** `HumiditySimulation`（`humidity.py:15-36`）：`precipitationWeight=1.0, irrigationWeight=3`；`data = (precipitation*1.0 - irrigation*3)/(1.0+3)`（`:20-23`）。符号为**减**：高 `irrigation`（近海/多水）会降低 `data`。随后 `ocean = world.layers["ocean"].data`，`quantiles["12"]=find_threshold_f(data, humids[6]=0.002, ocean)`、`"25"`←`humids[5]=0.014`、`"37"`←`0.073`、`"50"`←`0.236`、`"62"`←`0.507`、`"75"`←`0.778`、`"87"`←`0.941`（`:28-35`，默认 `humids=[0.941,0.778,0.507,0.236,0.073,0.014,0.002]`，`world.py:88`）。由于 `find_threshold_f` 的 p 是“高于阈值的比例”，`quantiles["87"]` 实际是第 5.9 百分位（94.1% 陆地高于它），`World.is_humidity_superarid` 判定 `t < quantiles["87"]` → 最干 5.9% 陆地；`is_humidity_perhumid` 用 `quantiles["25"]`（t 在 [12th?..]）——键名与百分位方向相反，读代码时极易报错 `[归纳]`。`World.py:570-628` 的 8 个 `is_humidity_*` 方法全部以 `t < th_max` 或 `th_max > t >= th_min` 比较，`superhumid: t >= quantiles["12"]`（`world.py:624-628`，`quantiles["12"]` 对应 0.2% 高于阈值 → 最高 0.2% 陆地，即 superhumid 仅 0.2% `[归纳]`；manual 默认 `.059/.222/.../.998` 即 5.9% 起、最高 0.2% 的钟形分布）。
- **渗透率** `PermeabilitySimulation`（`permeability.py:23-32`）：`rng=RandomState(seed)`，`base=rng.randint(0,4096)`；`octaves=6, freq=64.0*octaves=384`；`snoise2(x/freq, y/freq, octaves, base=base).astype(float)`（**无 `n_scale`、无环绕混合、无高程关系**）；阈值 `low=find_threshold_f(perm,0.75,ocean)`、`med=0.25`。全仓库 `rg permeability` 显示只被本文件、`generation.py:13,251`、`world.py` 的 property `:822-837` 与 `has_permeability` `:902-903`、protobuf/HDF5 序列化、`cli/main.py:270` 的 info 打印引用，**没有任何气候/生物群系/渲染函数读取其值**（draw.py 无引用）→ 预留未用图层。

### 3.7 Holdridge 生命带与冰盖

- **模型边界（[自述]）**：`manual/biomes.rst:11-19`：“Worldengine implements a version of the Holdridge life zones model… only concerns itself with the temperature and precipitation axes”，并说明不用 Koppen 是因需要季节天气而本引擎无季节、温湿度均为年均值（`:19,35`），“works largely in unitless numbers”（`:37`）；默认分位 `--temps .126/.235/.406/.561/.634/.876` 与 `--humidity .059/.222/.493/.764/.927/.986/.998` 控制各带比例（`:39-43`）。
- **分类实现** `simulations/biome.py:10-116`：`assert seed is not None`（`:11`，seed 未实际使用）；`ocean = world.layers["ocean"].data`；`biome = numpy.zeros((height,width), dtype=object)`（注释“this is still kind of expensive memory-wise”，`:18-19`）；双循环 `for y in range(height): for x in range(width):`：若 `ocean[y,x]` → `"ocean"`；否则依次 `if w.is_temperature_polar((x,y)): ... elif w.is_temperature_alpine ... elif boreal ... elif cool ... elif warm ... elif subtropical ... elif tropical ... else "bare rock"`；每带内再按 `w.is_humidity_superarid/perarid/arid/semiarid/subhumid/humid/perhumid` 的 `if/elif` 顺序（`superhumid` 用最后的 `else`）映射到生物群系字符串；同时 `biome_cm[biome[y,x]] += 1` 统计计数（`:112-114`），`w.biome = biome`（`:115`），返回 `(cm, biome_cm)`（`cm` 始终是空 dict `{}`，`:16`，疑似遗留）。完整映射可归纳为下表（每格温度带 × 湿度级，斜杠表示按湿度从干到湿的类别）：

| 温度带（`world.py:508-553` 判定） | 湿度级映射（干→湿，`simulations/biome.py:25-111`） |
|---|---|
| polar（t < th[0]） | superarid→polar desert；其余（含 perarid..superhumid）→ice |
| alpine（th[0] ≤ t < th[1]） | superarid→subpolar dry tundra；perarid→subpolar moist tundra；arid→subpolar wet tundra；其余→subpolar rain tundra |
| boreal（th[1] ≤ t < th[2]） | superarid→boreal desert；perarid→boreal dry scrub；arid→boreal moist forest；semiarid→boreal wet forest；其余→boreal rain forest |
| cool（th[2] ≤ t < th[3]） | superarid→cool temperate desert；perarid→cool temperate desert scrub；arid→cool temperate steppe；semiarid→cool temperate moist forest；subhumid→cool temperate wet forest；其余→cool temperate rain forest |
| warm（th[3] ≤ t < th[4]） | superarid→warm temperate desert；perarid→…desert scrub；arid→…thorn scrub；semiarid→…dry forest；subhumid→…moist forest；humid→…wet forest；其余→…rain forest |
| subtropical（th[4] ≤ t < th[5]） | superarid→subtropical desert；perarid→…desert scrub；arid→…thorn woodland；semiarid→…dry forest；subhumid→…moist forest；humid→…wet forest；其余→…rain forest |
| tropical（t ≥ th[5]） | superarid→tropical desert；perarid→…desert scrub；arid→…thorn woodland；semiarid→tropical very dry forest；subhumid→…dry forest；humid→…moist forest；perhumid→…wet forest；其余→…rain forest |
| 无匹配 | `"bare rock"` |

- **注册表与序列化**：`biome.py:13-22` 元类 `_BiomeMetaclass.__new__` 把每个 `Biome` 子类按 `_un_camelize(name)`（`re.sub` 拆分 CamelCase 并 lowercase，`biome.py:8-10`）登记到 `_BiomeMetaclass.biomes`，排除基类 `Biome`；`Biome.by_name(name)` 实例化对应类（`:26-30`），`all_names()` 排序返回（`:32-34`），`name()` 返回去驼峰名（`:36-38`）。`biome.py:102-264` 定义 41 个 `Biome` 子类（2 个无陆地对应：`Ocean`、`Sea`，39 个陆地生物群系）与 13 个 `BiomeGroup` 子类（`BorealForest`、`CoolTemperateForest`、`WarmTemperateForest`、`TropicalDryForestGroup`、`Tundra`、`Iceland`、`Jungle`、`Savanna`、`HotDesert`、`ColdParklands`、`Steppe`、`CoolDesert`、`Chaparral`，`biome.py:41-99`），生物群系用多继承同时归组（如 `class PolarDesert(Biome, Iceland)`，`:110-115`）。`biome_name_to_index` 对 `sorted(_BiomeMetaclass.biomes.keys())` 线性查找返回下标（`:271-277`），`biome_index_to_name` 反向（`:280-284`）；`tests/biome_test.py:35-110` 锁死 0=boreal desert … 40=warm temperate wet forest 共 41 项。**风险**：`"bare rock"` 没有对应类，若温度阈值比较因 NaN/极端值全部落空，`biome_name_to_index` 会在 protobuf 序列化（`world.py:245`）或 `draw_biome`（`draw.py:639`）处抛异常 `[推断]`；`Sea` 类存在但 `BiomeSimulation` 只输出 `"ocean"`，`Sea` 成为仅用于绘制颜色表对齐的占位（`draw_test.py:79-80` 断言 `Biome.all_names() == sorted(_biome_colors.keys())`，故 `_biome_colors` 也含 `"sea"`，`draw.py:53`）。
- **冰盖** `IcecapSimulation._calculate`（`icecap.py:21-93`）：`ocean = world.layers["ocean"].data`、`temperature = ...`；常量 `max_freeze_percentage=0.60`（最冷的 60% 冷区可能结冰）、`freeze_chance_window=0.20`（可结冰区最暖 20% 由 RNG 决定）、`surrounding_tile_influence=0.5`（邻格冻结提升概率的权重，`:36-42`）；`temp_min = temperature.min()`；`freeze_threshold = world.layers["temperature"].thresholds[0][1]`（polar 阈值，`:48`）；换算 `freeze_threshold = (freeze_threshold - temp_min)*0.60`、`freeze_chance_threshold = freeze_threshold*(1-0.20)`（`:57-58`）；`solid_map = (temperature <= freeze_chance_threshold + temp_min) | (~ocean)`（`:65`）；`icecap = numpy.zeros((h,w), float)`、`rng = RandomState(seed)`（`:61-62`）；逐 `y,x`：若 `world.is_ocean((x,y))` 且 `t - temp_min < freeze_threshold`：`chance = numpy.interp(t, [temp_min, freeze_chance_threshold, freeze_threshold], [1.0,1.0,0.0])`；若非边界（`0<x<width-1 and 0<y<height-1`）统计 `surr_tiles = solid_map[y-1:y+2, x-1:x+2]` 的 `numpy.count_nonzero`，减去自身（`chance_mod -= 1 if solid_map[y,x] else 0`），`chance_mod = numpy.interp(chance_mod, [0, surr_tiles.size-1], [-1.0,1.0])`，`chance += chance_mod*0.5`；`if rng.rand() <= chance: solid_map[y,x]=True; icecap[y,x] = freeze_threshold - (t - temp_min)`（`:67-92`）。厚度是“越冷越厚”的线性刻度（任意单位）；只作用于海洋，不冻结河流/湖泊（TODO `:11,71` 注释里列出未处理源头），`TODO` 沙漠行星阈值、动态阈值未定（`:10,49`）。`IcecapSimulation.is_applicable` 只要求 `has_ocean() and has_temperature()`（`:14-15`），未使用。

### 3.8 关键常量与参数汇总表（全部来自源码）

| 类别 | 常量/参数 | 默认值 | 位置 |
|---|---|---|---|
| 板块 | sea_level / erosion_period / folding_ratio / aggr_overlap_abs / aggr_overlap_rel / cycle_count / num_plates | 0.65 / 60 / 0.02 / 1000000 / 0.33 / 2 / 10（CLI -q 校验 1..100） | `plates.py:21-33`；`cli/main.py:541-542` |
| CLI | width / height / seed 范围 / recursion_limit / ocean_level | 512 / 512 / 0..65535 / 2000 / 1.0 | `cli/main.py:329-363,392-398,564-567` |
| 地形 | 高程噪声 octaves / freq | 8 / 128 | `generation.py:68-74` |
| 边界 | ocean_border | min(30, max(W/5, H/5)) | `generation.py:52` |
| 分位 | hill / mountain | top 10% / top 3%（实现为全图分位，见 3.1 注） | `generation.py:112-113` |
| 分位 | find_threshold_f 搜索区间/精度 | [-1000,1000] / 0.005 | `basic.py:47,85` |
| 海深 | next_land max_radius / factors / anti_alias steps | 5 / [0.0,0.3,0.5,0.7,0.9] / 10 | `generation.py:151,175,187` |
| 海深 | harmonize shallow / midpoint | 0.85·ocean_level / shallow/2，压缩 /5 | `generation.py:127-136` |
| 温度 | distance HWHM / tilt HWHM / clamp / 噪声 octaves/freq | 0.12 / 0.07 / d≥0.1, tilt∈[-0.5,0.5] / 8,128 | `temperature.py:57-70` |
| 温度 | 纬度权重:噪声权重 / 海拔 denom / 上限 / 海拔上限 | 12:1 → /13 / 30 / 0.033 / mountain+29 | `temperature.py:90-95` |
| 温度 | temps 默认六分位 | [0.874,0.765,0.594,0.439,0.366,0.124] | `world.py:87` |
| 降水 | octaves / freq / n_scale / gamma / offset | 6 / 384 / 1024/H / 1.25 / 0.2 | `precipitation.py:42-45`；`world.py:89-90` |
| 降水 | low/med 阈值 | 陆地 top 75% / 30% | `precipitation.py:20-24` |
| 侵蚀 | RIVER_TH / 源间距 / findLowerElevation maxRadius / 侧蚀 radius 与 curve | 0.02 / 9 / 40 / 2 与 0.2,0.05 | `erosion.py:21,156,299,350,367-371` |
| 水文 | 雨滴数 n / 流量继续阈值 / dq 移位 / 分级阈值 | 20000 / 0.05 / <<2 / 0.05,0.02,0.007 | `hydrology.py:13,32,52,77-79` |
| 灌溉 | radius / 核 | 10 / ln(√(dx²+dy²)+1)+1 | `irrigation.py:21,27` |
| 湿度 | precipWeight / irrigationWeight / humids 默认 | 1.0 / 3 / [0.941,0.778,0.507,0.236,0.073,0.014,0.002] | `humidity.py:17-18`；`world.py:88` |
| 渗透率 | octaves / freq / 阈值 | 6 / 384 / top 75%,25% | `permeability.py:27-32` |
| 冰盖 | max_freeze_percentage / freeze_chance_window / surrounding_tile_influence | 0.60 / 0.20 / 0.5 | `icecap.py:36-42` |
| 摘要种子 | 子种子数组 size / 上限 | 100 / int32 max | `generation.py:219-220` |
| CLI 附加 | 默认 world_format / --not-fade-borders / --bw / export-format / datatype | protobuf / True / False / PNG / uint16 | `cli/main.py:483-507`；`generation.py:47-65` |
| 渲染 | NOISE_RANGE / 高程分档 145,160,175,215 / 卫星光照 SAT_SHADOW_SIZE, MULTIPLIER | 15 / 4 档 / 5,9 | `draw.py:12-46` |
| 渲染 | 古地图边界邻域半径 / 山脉阈值 | 6,9 / 邻域和 ≥32 且 /4 | `drawing_functions.py:385-386,69-72` |
| 渲染 | 散点图尺寸 / 古地图 resize 默认 | 512 / 1 | `draw.py:835-837`；`draw.py:817-827` |

### 3.9 可复现的科学化世界生成算法清单（逐阶段公式/实现）

1. **板块构造**：外部 PyPlatec（`platec.create/step/get_heightmap/get_platesmap`），参数转发见上表；产物 `elevation`（float，reshape 后 `(height,width)`）与 `plates`（uint16，`plates.py:53-54,87-88`）。本仓库无板块边界识别、无碰撞/俯冲公式可读。
2. **地形居中**：`center_land` 行列和 argmin + `numpy.roll`（`generation.py:22-44`）。
3. **地形噪声**：`elevation += snoise2(x/64, y/64, octaves=8, base=seed)`（`generation.py:68-74`；`simplex.py:76-98` 的 fBm：persistence=0.5、lacunarity=2.0、`amp_max` 归一化、float32）。
4. **边界海洋化**：线性乘子 `i/ocean_border`（`generation.py:47-65`）。
5. **海洋洪泛**：边界 BFS 8 邻（`generation.py:77-100`）。
6. **地貌分位**：`find_threshold_f(e, 0.10/0.03)`（`generation.py:112-114`；`basic.py:47-85`）。
7. **海底平整**：`harmonize_ocean` 双向压缩 /5（`generation.py:121-136`）。
8. **距陆海深**：DP 8 邻 + 因子表 + `anti_alias(…,10)` + min-max（`generation.py:144-193`；`common.py:84-134`）。
9. **温度**：轨道高斯 `d~N(1,0.12/1.1774)` 平方、`tilt~N(0,0.07/1.1774)` clamp、`lat=interp(y/H-0.5,[tilt-0.5,tilt,tilt+0.5],[0,1,0])`、`T=(lat·12+n)/13/d²`、山线以上 `T·(1-(e-mtn)/30)`（≥mtn+29 取 0.033）（`temperature.py:57-95`）。
10. **温度阈值**：`find_threshold_f(T, temps[i], ocean)`（`temperature.py:18-26`）。
11. **降水底图**：6 octave simplex（`freq=384`，`n_scale=1024/H`）+ 左 1/4 环绕混合（`precipitation.py:42-61`）。
12. **温度—降水耦合**：`p·(t^γ(1-o)+o)` 后归一化 `[-1,1]`（`precipitation.py:71-107`）。
13. **河流流向/源**：最陡下降 4 邻 + 沿路径累加降水 + 山地且 ≥0.02 且源距 ≥9（`erosion.py:75-173`）。
14. **河道路径**：最陡下降、汇入已有河、同心圆找更低（≤40）+ A* 接地、环绕接边、失败成湖（`erosion.py:175-338`；`astar.py:118-136,203-231`）。
15. **河谷侵蚀**：`cleanUpFlow` 单调化 + 半径 2 侧壁 `e += (river_e-e)·curve`（`erosion.py:281-379`）。
16. **河图流量**：沿河 `rivermap = precip + prev`（`erosion.py:381-394`）。
17. **水文雨滴**：20000 起点、8 邻 `dq=Δe·4` 权重分流、`ql>0.05` 递归、无更低则沉积（`hydrology.py:17-80`）。
18. **水网分级**：top 5%/2%/0.7%（`hydrology.py:77-79`）。
19. **海陆距离场**：`ln(√(dx²+dy²)+1)+1` 半径 10（`irrigation.py:13-54`）。
20. **湿度**：`(precip·1 - irrigation·3)/4` + 7 个陆地分位（`humidity.py:15-36`）。
21. **渗透率**：6 octave simplex（`permeability.py:23-32`，未使用）。
22. **Holdridge 分类**：7 温度带 × 8 湿度级嵌套 if/elif（`simulations/biome.py:10-116`）。
23. **海冰**：最冷 60% 海洋可结冰、3×3 邻域 solid 修正 ±0.5、`rng.rand()<=chance`、厚度线性（`icecap.py:36-93`）。

## 4. 实体、AI 与任务系统

**结论：不适用**。WorldEngine 没有实体/单位/国家/AI 任务系统；“实体”只有 `World` 一个聚合对象与 `Layer` 数组。为满足“逐文件精读”要求，本节仍对仓库中唯一与搜索/空间相关模块给出证据与设计评估：

1. **`astar.py`（231 行）逐结构**：`Node` 字段 `location`（SQLocation）、`mCost`（累计移动成本，初始为该高度图节点值）、`parent`（父节点）、`score`（f = mCost + 曼哈顿启发）、`lid`（`y*width + x` 唯一 id）（`astar.py:35-49`）；`Path(nodes, total_cost)`（`:21-32`）；`AStar(mh)` 维护三个 Python 列表 `o`（open 的 lid 列表）、`on`（open 的 Node 列表）、`c`（closed 的 lid 列表）（`:59-63`）；`_get_best_open_node` 线性扫描 `on` 取最小 `score`（`:65-73`）；`_handle_node` 用 `self.o.index(node.lid)` 从 open 移除（O(n)），对邻接节点：若为目标直接返回；若 `lid in c` 跳过；若 `lid in o` 比较 `mCost` 决定是否替换；否则追加（`:91-116`）；`find_path(from, to)` 从起点入 open，循环 `counter > 10000` 即放弃（`:125-136`）；`_trace_path` 从终点沿 parent 回溯 `nodes.insert(0, n)` 返回 `Path`（`:75-89`）。
2. **地图适配与启发式**：`SQMapHandler(map_data, width, height)` 把 `height_map.flatten("C")` 的 1D 数组当方形地图（`astar.py:156-167,218`）；`SQLocation` 仅存 `x,y` 并按坐标判等（`:139-150`）；`get_adjacent_nodes` 只扩展上下左右 4 邻（`:169-188`）；`_handle_node` 里 `em_cost = |dx|+|dy|` 曼哈顿距离，`n.mCost += from_node.mCost`，`n.score = n.mCost + em_cost`（`:190-199`）。注意：`get_node` 的 `d = self.m[(y*self.w)+x]` 把**高程值直接当节点自身移动成本**，再累加；因此路径倾向绕开高地（高度越高越贵），与文档“find path through mountain/hills between villages”的意图一致（`:10-12`）；但曼哈顿启发在“高度代价非 0/1 且不可负”下不保证最优（启发可能大于真实剩余成本，`[推断]`），`tests/astar_test.py:16-60` 用 20×20 迷宫（第 10 行除 (18) 外全为 1.0，其余 0）验证一条 39 点路径。
3. **死代码模块 `basic_map_operations.py`（24 行）**：只定义 `distance(pa,pb)`（欧氏距离）与 `index_of_nearest(p, hot_points, distance_f=distance)`（线性扫描最近热点，返回索引或 None）（`:4-24`）。全仓库仅 `tests/basic_map_operations_test.py:3` import 它，`worldengine/` 内无任何调用——是历史遗留通用工具 `[归纳]`。
4. **无 AI/群体/任务**：没有需求、行为树、GOAP、事件队列、工作队列或空间索引；`astar` 仅服务于 `erosion.river_flow` 的“接地/环绕”路径（`erosion.py:216-218,256,266-268`）。若要迁移其寻路，需要替换 open 表为 `heapq`、为节点加版本/去重以减少 `list.index`，并把“高度成本”改成地形移动代价表 `[推断]`。

## 5. 宏观系统

**结论：不适用（无文明/国家/文化/经济/贸易/人口/战斗/健康系统）**。本项目唯一的“宏观层”是行星环境图层及其派生分类，可以被视为自研游戏“世界初始化时的宏观环境状态”。逐项证据：

1. **宏观数据全部是栅格图层**：`World.layers` 是字典，键包括 `elevation`、`plates`、`ocean`、`sea_depth`、`temperature`、`precipitation`、`river_map`、`lake_map`、`watermap`、`irrigation`、`humidity`、`permeability`、`biome`、`icecap`（由各 setter 写入，`world.py:685-878`）；每层一张 `(height,width)` numpy 数组，没有“国家/城市/人口”对象。
2. **“生态/气候”宏观耦合点**：温度+湿度→Holdridge 群系（`simulations/biome.py:25-109`）；温度→海冰（`icecap.py:45-91`）；降水+高程→河流侵蚀（`erosion.py:142-173`）；降水+高程→径流（`hydrology.py:70-73`）；水图→海洋距离湿润度→湿度（`humidity.py:20-23`）；elevation 阈值→地形等级（`world.py:431-488`）。这些耦合全部发生在**一次性生成期**，没有运行时反馈回路（例如无蒸发/云/洋流迭代）。
3. **下游接口**：`README.md:19` 提到 civs 项目可在生成世界上模拟文明；`README.md:40` 称 Java 程序可通过 WorldEngine-Java 读取 `.world`；`cli/main.py:37` 的 `info` 操作打印图层存在性（`:258-273`），`export` 导出高程（`:749-760`）；`World` 的查询辅助 `is_land/is_ocean/elevation_at/precipitations_at/temperature_at/humidity_at/biome_at/contains_creek/river/main_river/watermap_at/n_actual_plates`（`world.py:400-680`）就是给下游模拟器读环境用的只读 API。**没有**宏微观时间尺度耦合、没有经济/政治规则、没有存档增量。对自研 WorldBox-like 的启示：把 WorldEngine 输出当作“静态环境底图 + 气候带元数据”，文明/生态运行时应另行建实体系统，不要期待它提供宏观历史演化。

## 6. 关键数据模型与数据结构

### 6.1 `World` 字段表（`worldengine/model/world.py:76-110`）

| 字段 | 类型/容器 | 语义 | 内存布局/选型说明 |
|---|---|---|---|
| `name` | `str` | 世界名（文件名基） | CLI `-n` 或 `seed_<N>`（`cli/main.py:572-575`） |
| `size` | `Size`（`width,height` 两个 `int`，`world.py:10-19`） | 世界尺寸 | 与扁平 `width/height` 冗余；`Layer` 数组总是 `(height,width)` |
| `seed` | `int`（0..65535） | 主种子 | CLI 校验（`cli/main.py:564-567`）；protobuf `GenerationData.seed` 为 `int32` |
| `temps` | `list[float]` 长度 6 | 温度分位（每项为“高于阈值比例”） | 默认 `[0.874,0.765,0.594,0.439,0.366,0.124]`；未序列化（见 9） |
| `humids` | `list[float]` 长度 7 | 湿度分位 | 默认 `[0.941,0.778,0.507,0.236,0.073,0.014,0.002]`；未序列化 |
| `gamma_curve` / `curve_offset` | `float` | 降水温度调制曲线参数 | 默认 1.25 / 0.2；未序列化 |
| `generation_params` | `GenerationParameters`（`n_plates:int, ocean_level:float, step:Step`，`:22-32`） | 生成元参数 | 仅 `seed/n_plates/ocean_level/step.name` 进 `GenerationData` |
| `layers` | `dict[str, Layer]` | 所有图层 | 键为字符串（见下）；每层持有独立 numpy 数组，“按字段分数组”（SoA 风格）`[归纳]` |
| `width,height,n_plates,step,ocean_level` | 扁平属性（`int/Step/float`） | 兼容旧代码 | 源码标 `# Deprecated`（`:104`），但全仓库仍大量使用 `world.width/height/n_plates/ocean_level` |

**Layer 家族字段表（`world.py:35-73`）**：

| 类 | 字段 | 类型/结构 | 使用图层 | 说明 |
|---|---|---|---|---|
| `Layer` | `data` | `numpy.ndarray` | `plates`、`ocean`、`sea_depth`、`irrigation`、`river_map`、`lake_map`、`icecap`、`biome` | `biome` 为 `dtype=object` 的字符串数组；`plates` uint16；`ocean` bool；其它 float64 |
| `LayerWithThresholds` | `data` + `thresholds` | ndarray + `list[tuple[str, float|None]]` | `elevation`（4 项：sea/plain/hill/mountain）、`precipitation`（low/med/hig）、`temperature`（7 项）、`permeability`（low/med/hig）、`watermap`（3 项字典？见注） | 注意 `watermap` 的阈值实际是 `dict {'creek','river','main river'}` 而非 list，但 `World.watermap` setter 仍用 `LayerWithThresholds(data, thresholds)` 包装（`:839-854`），`draw`/`contains_*` 用字典索引，`protobuf` 用 `thresholds["creek"]`（`world.py:258-262`），而 `LayerWithThresholds.__eq__` 对 list/dict 都支持（`common._equal`）；这是“类型不纯”的数据结构 |
| `LayerWithQuantiles` | `data` + `quantiles` | ndarray + `dict[str,float]` | `humidity` | 键为 `"12","25","37","50","62","75","87"`；protobuf 用 `int(k)` 存 `DoubleQuantile.key`（`world.py:169-174`），读回 `str(key)`（`:195-199`） |

**内存布局与容器选型（证据+评估）**：所有 `World.layers` 数组在 setter 中强制 `data.shape[0]==height and data.shape[1]==width`（`world.py:696-700,709-712,722-728,737-741,750-755,769-772,787-790,799-802,816-819,833-836,850-853`，多数抛 `Exception`；elevation 还校验期望 `%d x %d` 报错格式）；数组为 numpy C 连续二维 `float64`（默认），访问用 `[y,x]`，方法用 `(x,y)` 元组——两种坐标约定并存，注释明确提示（`image_io.py:10-13`；`.github/copilot-instructions.md` “Coordinate Systems”）。选 `dict[str, Layer]` 而不是固定 struct 的好处是阶段可按需添加图层、序列化按 `has_*` 判断字段是否存在（`world.py:884-915`）；代价是无类型检查、键名硬编码、任何阶段都可覆盖他人图层。

### 6.2 生物群系注册表与阈值/分位容器

- `_BiomeMetaclass.biomes: dict[str, type]`：类定义期登记（`biome.py:13-22`）；`Biome.by_name(name)` 每次实例化（`:26-30`）；`Biome.all_names()` 排序（`:32-34`）。排序后索引用于 protobuf/HDF5，测试锁定（`tests/biome_test.py:35-110`）。
- `thresholds` 采用**有序 list of tuples** 便于按温度/降水等级顺序索引（`temperature.py:18-26`、`precipitation.py:20-24`、`world.py:303-309`），而 `quantiles` 用 `dict[str,float]` 便于按标签查（`humidity.py:28-35`）；`World.is_humidity_*` 依赖字母/数字标签做比较（`world.py:576-628`），因此标签不是装饰而是接口约定。
- `World.__eq__` 用 `common._equal` 递归比较 `__dict__`，数组用 `numpy.array_equiv`，float 用 `numpy.allclose`，list/tuple 逐项，dict 逐键（`world.py:115-116`；`common.py:159-191`）；`Layer.__eq__` 对 `data` 与 thresholds/quantiles 同样比较（`world.py:39-73`），测试据此断言 protobuf/HDF5 往返后 `World` 相等（`tests/serialization_test.py:19-31,34-55`）。`_equal` 注释自承“This is probably not a very good idea”并标 TODO 移除（`common.py:160-161`）。
- `World.n_actual_plates()` 返回 `plates.max()+1`（`world.py:678-679`），说明板块 id 从 0 连续编号；`level_of_mountain(pos)` 返回 `elevation - mountain_level`（`:459-465`）被古地图用于山体高度（`drawing_functions.py:526`）；`is_low_mountain` 阈值 `mountain_level+2.0`、`is_high_mountain` `mountain_level+4.0`（`world.py:448-476`），全仓库仅用于潜在下游查询，生成管线未用 `[归纳]`。

### 6.3 关键代码片段（protobuf 矩阵写读，≤30 行）

```python
# world.py:151-166
@staticmethod
def _to_protobuf_matrix(matrix, p_matrix, transformation=None):
    m = matrix
    if transformation is not None:
        t = numpy.vectorize(transformation)
        m = t(m)
    for row in m:
        p_row = p_matrix.rows.add()
        # numpy 标量类型 protobuf 无法直接消化，先 tolist()
        p_row.cells.extend(row.tolist())
# world.py:182-192
@staticmethod
def _from_protobuf_matrix(p_matrix, transformation=None):
    matrix = []
    for p_row in p_matrix.rows:
        row = []
        for p_cell in p_row.cells:
            value = transformation(p_cell) if transformation else p_cell
            row.append(value)
        matrix.append(row)
    return matrix
```

写入时逐行 `rows.add()` + `cells.extend(row.tolist())`，biome 用 `numpy.vectorize(biome_name_to_index)` 把名称转索引（`world.py:245`）；读出时逐行逐格 Python 列表，最后 `numpy.array(...)`（`world.py:303,313-317,...`）。对 512×512 世界这是 26 万+ 次 Python 循环调用，是加载/保存的性能点 `[推断]`。

## 7. 架构范式与解耦机制

1. **范式构成**：OOP 数据模型（`World`/`Layer`/`Biome`/`Simulation` 类）+ 顺序管线（`generation.py:235-268`）+ 函数式 NumPy 数值计算（`simplex.py`、`temperature.py:73-95`、`precipitation.py:49-107`）；无 ECS、无 Actor、无事件总线、无插件框架、无 JSON/TOML 世界规则（`pyproject.toml` 只是打包配置）。`[归纳]`
2. **“可插拔”只是接口形态**：所有模拟器都有 `execute(world, seed)` 与 `is_applicable(world)`（`temperature.py:8-12`、`precipitation.py:11-14`、`humidity.py:5-8`、`hydrology.py:7-9`、`irrigation.py:5-8`、`permeability.py:8-10`、`simulations/biome.py:5-7`、`icecap.py:13-15`；erosion 无 `is_applicable`——`erosion.py:33-37` 只有 `__init__/execute`），但 `rg is_applicable` 只在定义处出现，**从未被调度器调用**；`generate_world` 直接写死实例化顺序。新增阶段必须改至少 6 处：新 simulation 文件、`generation.py` 导入与调用、`World` 的 property/setter/has_*、protobuf `.proto` 字段号+重新生成、`hdf5_serialization.py`、测试与可能的 `draw.py`/CLI。扩展成本高 `[归纳]`。
3. **唯一的自动扩展机制**：生物群系元类注册（`biome.py:13-38`）；但新增生物群系仍需同步 `_biome_colors`/`_biome_satellite_colors`（`draw.py:51-146`）与 `tests/biome_test.py` 索引表（因为索引基于排序名，新增会改变所有后续索引并破坏旧存档）。`BiomeGroup` 通过类继承层次配置（`biome.py:102-264`；CHANGELOG 0.20 “BiomeGroups are now configurable via the class hierarchy”）。
4. **隔离缝（可替换后端）**：(a) `plates.py:1-2` 隔离 PyPlatec；(b) `image_io.py:1-25` 的 `PNGWriter`/`PNGReader` 是唯一 import `png` 的地方，文件头声明“若替换库只需改 `PNGWriter.complete/prepare_array`、`PNGReader.__init__`”；(c) `simplex.py` 自包含纯 NumPy 噪声，移除 `noise` 依赖（`simplex.py:1-6`），测试金值 `tests/simplex_test.py:11-206` 校验；(d) `imex/__init__.py:1-7,61-63` 对 GDAL 延迟失败；(e) `cli/main.py:28-33` 对 HDF5 可选导入。这些做法可直接借鉴到自研引擎“外部依赖薄封装”`[归纳]`。
5. **共享数值工具**：`common.anti_alias(map_in, steps)`（`common.py:84-134`）实现：`map_part = (2.0/11.0)*map_in`；每步 `result = original*(3.0/11.0)`，在 4 边手工复制循环边界（`numpy.append`/`numpy.insert`，`result[0,:]`、`result[:,0]`，`:110-114`），先按行 `for y in range(height+2): result[y,1:-1] = numpy.convolve(result[y,:], [w,w,w], "valid")` 再按列 `for x ...: result[1:-1,x] = numpy.convolve(result[:,x], kernel, "valid")`，裁掉边界 `result[1:-1,1:-1]`，`result += map_part`（`:101-129`）；`kernel = [-1/√3]*3` 的 2D 外积乘 3/11 等价于 9 邻均匀核 1/11（`:93-99` 注释）。`count_neighbours(mask, radius)` 用同风格可分离卷积 `kernel = [w]*radius+[w]+[w]*radius`，`f=2*radius+1`，`result = mask*f` 卷积后 `-mask`（`:137-156`）。两者被海深、古地图、绘图复用（`generation.py:187`；`drawing_functions.py:69,91,385-386,469`）。这是仓库中最干净的算法复用。
6. **状态可变性与测试友好性**：所有模拟原地改写 `world`（`plates.py:87-88`；`erosion.py:61-73,291,378`；`hydrology.py:13-14` 等），返回值有的为 None、有的返回计数（`simulations/biome.py:115-116`）；调用顺序必须手写正确，不可重入；好处是无需归约合并、内存只保留一份图层，代价是难以并行/回滚 `[归纳]`。

## 8. 性能优化、并发与 GPU

### 8.1 并发与硬件的真实状况

- **单线程单进程，无 GPU**：`pyproject.toml:29-34` 运行依赖仅 PyPlatec/pypng/numpy/protobuf，无 multiprocessing/threading/joblib/numba/cupy；全仓库 `rg "thread|multiprocessing|ProcessPool|gpu|cuda"` 在 `worldengine/` 无命中（仅有 `cli/main.py:357-363` 的 `recursion_limit` 与注释）。`README.md` 也未提及并行或 GPU。唯一“外部加速”是 PyPlatec 的 C 扩展与 NumPy 向量化。
- **CHANGELOG 宣称与实际**：`CHANGELOG.md:3-4,7` 0.20 称“Calculation of sea depth is now faster”“Hydrology simulation is now faster”“Ancient map is now faster”；`CHANGELOG.md:14` 0.19 称“Speed of generation increased by almost a factor of 3 (due to update to Platec and making heavy use of numpy)”。仓库中**没有 benchmark 脚本或数值**（`rg benchmark|perf` 无命中），无法验证倍数；只能从源码注释看到优化意图：`generation.py:145-149` 海深注释“there might be even faster ways but it does the trick”，`hydrology.py:61-65` 说明为匹配旧实现保留全局 RNG 行为、`140-141` 冰盖注释记录迭代次数与内存，`irrigation.py:14-17` 记录一次生成/`width*height` 次迭代/永久 `width*height*sizeof(float)`，`icecap.py:21-26` 同类注释。
- **性能实测缺失**：`cli/main.py:45-58` 的 verbose 计时以 `time.time()` 打印各阶段耗时（如 `plates.py:55-57` “...plates.generate_plates_simulation() complete. Elapsed time ... seconds.”，`generation.py:242-243` “...erosion calculated”，`precipitation.py:26-28` “...precipitations calculated. Elapsed time ... seconds.”，`temperature.py` 无计时，`drawing_functions.py:395-399,419-424` 对古地图每个群组计时），是唯一可自测手段。

### 8.2 NumPy 使用清单与 Python 热点表

| 阶段/模块 | NumPy 向量化部分（锚点） | 仍为 Python 逐格/递归的部分（锚点） | 复杂度/风险 `[推断]` |
|---|---|---|---|
| 噪声 `simplex.py` | `_noise2`/`snoise2` 整数组 float32 运算（`simplex.py:40-98`） | 无 | `O(octaves·W·H)`，8 octave 对 512² 约 200 万次角计算，快 |
| 地形预处理 `generation.py` | `center_land` 的 sum/roll（`:26-42`）、`add_noise` 坐标网格（`:68-74`）、`harmonize_ocean` 布尔掩码（`:130-136`）、`sea_depth` 的 `anti_alias`/归一化（`:187-193`） | `place_oceans_at_map_borders` 四边循环（`:57-65`）、`fill_ocean` 的 BFS 列表循环（`:92-99`）、`next_land_dynamic` 的 `for y,x in indices` 逐格 8 邻（`:159-170`）、`sea_depth` 的 `for y/for x` 乘因子（`:181-185`）、阈值二分的 NumPy 掩码计数（`basic.py:61-62`） | 海深 DP 最坏 `O(5·W·H·9)` Python 循环；512² 约 1100 万次内层操作 `[推断]` |
| 温度 `temperature.py` | 全部数值向量化：`numpy.interp`（`:79-81`）、`snoise2`（`:84-87`）、`numpy.where` 海拔（`:94-95`） | 无（仅阈值二分） | 快 |
| 降水 `precipitation.py` | 全部向量化：`snoise2`、`numpy.where` 环绕（`:56-61`）、`numpy.power`/`multiply`（`:99-100`） | 无 | 快 |
| 侵蚀 `erosion.py` | 仅数组分配与 `rivermap_update` 少量索引（`:38-43,381-394`） | `find_water_flow` 双循环（`:79-90`）、`river_sources` 双循环+沿路径 `while`（`:140-172`）、`river_flow`/`findLowerElevation` 同心圆双循环（`:307-333`）、`river_erosion` 4×4 循环（`:348-378`）、`cleanUpFlow` 线性（`:284-292`） | 最坏接近 `O((W·H)²)`；A* 每次 `list.index`/线性选最小 `O(open)`，`find_path` 上限 10000（`astar.py:125-136`） |
| 水文 `hydrology.py` | 仅 `zeros` 初始化与阈值 `find_threshold_f`（`:59,77-79`） | 递归 `droplet`（`:18-57`）与 `tiles_around` 列表生成（`world.py:414-425`）；20000 起点循环（`:70-73`） | 最坏每滴 `O(路径长·8 邻)`，递归深度可能触发 `recursionlimit`（CLI 默认 2000，`cli/main.py:362`） |
| 灌溉 `irrigation.py` | 核 `meshgrid`+`log1p`（`:24-27`）、切片整块 `+=`（`:48-50`） | `numpy.nditer` 逐索引 + `if world.is_ocean`（`:32-52`） | `O(W·H·(ocean 比例)·21²/4)`，海洋格多时显著 |
| 湿度 `humidity.py` | 全部向量化 `(precip*1 - irrig*3)/4`（`:20-23`） | 7 次阈值二分（NumPy 掩码） | 快 |
| 渗透率 `permeability.py` | 全部向量化 | 无 | 快 |
| 生物群系 `simulations/biome.py` | 无（`biome = zeros(dtype=object)`） | 双循环 `for y/for x` + 大量 Python 方法调用 `w.is_temperature_*`/`is_humidity_*`（`:20-114`），每格最多 7+8 次 Python 函数调用 | 512² 约 26 万格 × ~15 调用；`object` 数组字符串慢且占内存 |
| 冰盖 `icecap.py` | `logical_or`、切片 `count_nonzero`、`interp`（`:65,81-87`） | 双循环 `for y/for x`（`:67-91`） | 仅海洋格，但 512² 仍逐格 Python |
| 绘图 `draw.py`/`drawing_functions.py` | `elevation_color`/`get_normalized_elevation_array`/`add_colors`（`draw.py:150-260`）、`count_neighbours`（`drawing_functions.py:69,91,385-386`）、`anti_alias` 通道（`:469`） | 绝大多数 `draw_*` 是 `for y/for x: target.set_pixel(...)`（`draw.py:395-405,510-530,557-578,612-640`；`drawing_functions.py:406-431,520-543`）；`PNGWriter.set_pixel` 每次做 tuple 长度判断与 list 构造（`image_io.py:176-214`） | 2048² 图像 400 万次 Python `set_pixel`，很慢 `[推断]` |
| 序列化 `world.py` | 写 protobuf 时 `row.tolist()`（C 层快） | 读 protobuf 双循环 Python 列表（`:182-192`）；biome 写时 `numpy.vectorize(biome_name_to_index)`（`:245`） | 往返 `O(W·H)` Python 调用 |

### 8.3 内存与数据量

- 典型图层：512×512 `float64` = 2 MiB/层；9 个后段阶段 + elevation/ocean/sea_depth/plates/river_map/lake_map 等约 15 层 ≈ 30 MiB 起步；`biome` 为 `object` 数组（每元素 8 字节指针 + 共享字符串对象，字符串内容只存一份由 intern/常量池复用，实际约 2 MiB 指针表 + 少量字符串 `[推断]`）；`PLATE` 图 uint16 为 0.5 MiB；2048×2048 时单层 float64 32 MiB，全套 15 层约 480 MiB `[推断]`。`CHANGELOG.md:10` 称 0.19 改为大量 NumPy；`tests/generation_test.py:19` 只测 32×16，CI smoke 512×512（`.github/workflows/ci.yml`），README 示例 2048×2048 并称“could take a few minutes”（`README.md:188`）。
- **对象池/脏标记/增量更新/LOD**：均无。`World` 每次完整重算，渲染一次性全图；`anti_alias` 每次 `_anti_alias_step` 还拷贝 `result = original * (3/11)`（`common.py:104` 注释自承“this also makes a copy which might actually be superfluous”）。`Layer` 的 `min()/max()` 每次对全数组求值（`world.py:45-49`），温度和降水代码中多次调用 `min/max`（`precipitation.py:64-69`；`temperature.py` 无），属于一次性成本可接受 `[推断]`。
- **并行化的自然切入点 `[推断]`**：各阶段内部除全局 RNG 的 `add_noise`/`random_land` 外无跨阶段写冲突；若改成分块/多进程，需先替换 `World.random_land` 的全局 RNG（改为每滴独立种子）与 `add_noise_to_elevation` 的 base，否则破坏确定性；水文 `droplet` 对共享 `_watermap` 的递归写入也需改成顺序安全的汇流算法或按块隔离。`numpy` 的 threading 不在项目控制范围。

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 默认 protobuf 格式（`.world`）与 schema 字段表

`.world` 文件默认由 `World.protobuf_serialize()` 生成（`cli/main.py:81-84`；`world.py:131-137`），消息定义位于 `worldengine/World.proto`（proto2，`package World`，116 行），生成代码 `worldengine/protobuf/World_pb2.py`（Protobuf Python 运行库标注 6.33.1，`World_pb2.py:1-12`；更新脚本 `worldengine/updating_protobuf_format.sh` 存在）。字段表（字段号来自 `World.proto:52-115`，序列化/反序列化代码 `world.py:216-370`）：

| 字段号 | 字段 | 类型 | 必填/可选 | 内容/说明 |
|---|---|---|---|---|
| 1 | `worldengine_tag` | `int32` | required | `ord("W")<<24 + ord("o")<<16 + ord("e")<<8 + ord("n")`，即 ASCII “Woen” 大端打包（`world.py:207-209`） |
| 2 | `worldengine_version` | `int32` | required | `major<<24 + minor<<16 + patch<<8`（`world.py:211-214`），0.20.0 → `0x00140000` |
| 3-5 | `name` / `width` / `height` | `string` / `int32` / `int32` | required | 世界标识与尺寸 |
| 6 | `heightMapData` | `DoubleMatrix` | required | 高程 `(height,width)` 行→`cells` |
| 7-9 | `heightMapTh_sea/plain/hill` | `double` | required | 高程阈值三档（sea/plain/hill；mountain 无上界） |
| 10 | `plates` | `IntegerMatrix` | required | 板块 id（uint16 源，protobuf `int32` 存） |
| 11-12 | `ocean` / `sea_depth` | `BooleanMatrix` / `DoubleMatrix` | required | 海洋 bool 掩码、归一化海深 |
| 13 | `biome` | `IntegerMatrix` | optional | 排序后 `biome_name_to_index` 索引（`world.py:244-245`） |
| 14 | `humidity` | `DoubleMatrixWithQuantiles` | optional | `quantiles: repeated DoubleQuantile{key:int32,value:double}` + `rows`（`World.proto:33-36`） |
| 15 | `irrigation` | `DoubleMatrix` | optional | 海洋扩散场 |
| 16-18 | `permeabilityData` + `permeability_low/med` | `DoubleMatrix` + 2 `double` | optional | 渗透率（未使用但写入） |
| 19-22 | `watermapData` + `watermap_creek/river/mainriver` | `DoubleMatrix` + 3 `double` | optional | 雨滴水量图与 3 个阈值 |
| 23-25 | `precipitationData` + `precipitation_low/med` | `DoubleMatrix` + 2 `double` | optional | 降水 `[-1,1]` 与 2 阈值 |
| 26-32 | `temperatureData` + `temperature_polar/alpine/boreal/cool/warm/subtropical` | `DoubleMatrix` + 6 `double` | optional | 温度与 6 个阈值（tropical 无上界） |
| 33 | `generationData` | `GenerationData{seed,n_plates,ocean_level,step}`（`World.proto:44-49`） | optional | **不含 temps/humids/gamma_curve/curve_offset/fade_borders** |
| 34-35 | `lakemap` / `rivermap` | `DoubleMatrix` | optional | 湖泊 0.1 标记图、河流累积降水图 |
| 36 | `icecap` | `DoubleMatrix` | optional | 海冰厚度（任意刻度） |

矩阵在 proto 里的嵌套：`DoubleMatrix{ repeated DoubleRow rows = 1 }`、`DoubleRow{ repeated double cells = 1 }`；还有 `BooleanMatrix/BooleanRow`、`IntegerMatrix/IntegerRow`、`ByteRow`（proto 定义了但 Python 端未用，`World.proto:5-32`）。每行独立 `repeated`，行内无压缩、无固定长度校验；写入 Python 端逐个 `p_row.cells.extend(row.tolist())`（`world.py:158-166`），读出逐格追加到 Python list 再转 `numpy.array`（`:182-192,303`）。**没有 raw-bytes 打包或压缩字段**，所以 512×512×多 double 图层文件体积显著（估算与实测均未做，见 14）。

**可选性判定**：`World._to_protobuf_world` 用 `has_biome()/has_humidity()/has_irrigation()/has_permeability()/has_watermap()/has_lakemap()/has_rivermap()/has_precipitations()/has_temperature()/has_icecap()`（`world.py:244-285`；这些方法检查 `layers` 字典键，`world.py:884-915`），因此按 `step` 不同（如只跑到 precipitations）可产出不同子集字段。注意 `has_lakemap()` 检查键 `"lake_map"`、`has_rivermap()` 检查 `"river_map"`（`:908-913`），而属性 setter 写入的键也是 `"river_map"`/`"lake_map"`（`:857-870`）；CLI `print_world_info` 只打印部分 `has_*`，没有 lake/river（`cli/main.py:267-273`）。

**加载与校验流程**：`cli/main.py:196-244` 手写 `__get_last_byte__`（读 1 MiB 块）、`__varint_to_value__`（递归累加 `varint[0]+128*...`）、`__get_tag__`（跳过首字节“应为 8”，再读 varint）与 `__seems_protobuf_worldfile__`；`load_world(filename)`（`:247-255`）先校验 tag 再 `World.open_protobuf`，任何异常统一 `raise Exception("Unable to load the worldfile as protobuf file")`。**局限**：(a) 只支持 protobuf，HDF5 没有加载分支（`:247-255` 全文）；(b) `__get_tag__` 跳过首字节依赖 `worldengine_tag` 字段号 1 的 wire key 为 `0x08`（`World.proto:52` 且 field 1 是 varint），若 proto 字段号调整会误判 `[推断]`；(c) 手写 varint 解析对多字节 tag 递归（`:206-215`），大版本号也适用，但无长度/schema 校验；(d) `worldengine_version` 读入后未用于兼容分支（`_from_protobuf_world` 未读取，`world.py:289-370`）——版本字段写了但**未做迁移** `[归纳]`。

### 9.2 HDF5 格式（可选）

`--hdf5` 控制 `world_format="hdf5"`（`cli/main.py:579-581`）并调用 `save_world_to_hdf5(w, filename)`（`:85-86`）；`HDF5_AVAILABLE` 由 `from worldengine.hdf5_serialization import save_world_to_hdf5` 是否成功决定（`:28-33`），不可用时 `usage(error="HDF5 requires the presence of native libraries")`（`:544-545`）。`save_world_to_hdf5`（`hdf5_serialization.py:9-109`）用 `h5py.File(filename, libver="latest", mode="w")`，结构：

| 组/数据集 | dtype/shape | 内容 | 锚点 |
|---|---|---|---|
| `general/worldengine_version,name,width,height` | 属性/标量 | 版本与尺寸 | `:12-16` |
| `elevation/data` + `elevation/thresholds/{sea,plain,hill}` | float64 `(h,w)`；标量 | 高程与 3 阈值 | `:18-24` |
| `plates` | `uint16 (h,w)` | 板块 id | `:26-27` |
| `ocean` / `sea_depth` | `bool_` / `float64 (h,w)` | 海洋、海深 | `:29-33` |
| `biome` | `uint16 (h,w)` | 双循环逐格 `biome_name_to_index` | `:35-39` |
| `humidity/{data,quantiles/<k>}` | float64 / 标量 | 湿度与分位 | `:41-47` |
| `irrigation` / `permeability/{data,thresholds/low,med}` | float64 | 灌溉、渗透率 | `:49-59` |
| `watermap/{data,thresholds/{creek,river,mainriver}}` | float64 | 水量图 | `:61-68` |
| `precipitation/{data,thresholds/{low,med}}` | float64 | 降水 | `:70-76` |
| `temperature/{data,thresholds/{polar,alpine,boreal,cool,warm,subtropical}}` | float64 | 温度 | `:78-89` |
| `icecap` / `lake_map` / `river_map` | float64 | 冰盖、湖、河 | `:91-101` |
| `generation_params/{seed,n_plates,ocean_level,step}` | 标量 | 同 protobuf，同样缺气候参数 | `:103-108` |

读取函数 `load_world_to_hdf5(filename)`（`:123-227`，命名与语义相反，应为 “load_world_from_hdf5”）按 `if "biome" in f.keys()` 等条件加载；`_from_hdf5_quantiles` 把键 `p_quantile.title()`（如 `"12"`）转回（`:112-116`）；biome 用双循环 `biome_index_to_name`（`:159-168`）。**CLI 未接入** HDF5 读取，`cli/main.py:247-255` 的 `load_world` 只读 protobuf；因此 `worldengine info x.hdf5`、`ancient_map` 都不能读 HDF5（需库调用 `load_world_to_hdf5`）。`tests/serialization_test.py:33-55` 用 `world_gen(32,16)` 生成后保存到临时文件再 load 并逐层比较，但最后 `# self.assertEqual(w, unserialized)` 被注释掉（`:52`），说明 World 全等未验证 `[归纳]`。

### 9.3 GDAL 导出链路

`imex/__init__.py:52-167` 的 `export(world, export_filetype="GTiff", export_datatype="float32", export_dimensions=None, export_normalize=None, export_subset=None, path="seed_output")`：
1. 若 `gdal is None` 打印“Cannot export: please install pygdal.”并 `sys.exit(1)`（`:61-63`）；`final_driver = gdal.GetDriverByName(export_filetype)` 不存在则退出（`:65-68`）；`gdal_mapper` 把 `esat→n1`、`gtiff→tif`、`jpeg→jpg`、`terragen→ter` 等 12 个短名映射到后缀（`:35-49,71-73`）。
2. datatype 字符串映射到 `(bpp, numpy_type, gdal_type)`：支持 uint8/int8/byte/char（GDAL 无 int8 用 `GDT_Byte`）、uint16、uint32、int16、int32/int、float32/float、float64，未知抛 `TypeError`（`:81-110`）。
3. `elevation = numpy.copy(world.layers["elevation"].data).astype(numpy_type)`（`:113-116`，注释“no rounding performed”其实 astype 截断 `[归纳]`）。
4. 用 `tempfile.mkstemp()` 建临时 ENVI 文件，`gdal.GetDriverByName("ENVI").Create(inter_file, width, height, 1, gdal_type)` + `band.WriteArray(elevation)`，关闭后再 `gdal.Open(inter_file)`（`:118-129`）。
5. 若 `export_dimensions` 或 `export_normalize`，`gdal.Translate("", intermediate_ds, format="MEM", width=..., height=..., scaleParams=[[min,max,min_norm,max_norm]], resampleAlg=gdal.GRA_CubicSpline)`（`:136-157`）；若 `export_subset` 再 `gdal.Translate(..., srcWin=export_subset)`（`:160-161`）。
6. `final_driver.CreateCopy("%s-%d.%s" % (path, bpp, export_filetype), intermediate_ds)`（`:163`），删临时文件（`:165-167`）。CLI 默认 `--export-format PNG --export-datatype uint16`（`cli/main.py:483-499`），输出 `path = f"{output_dir}/{world.name}_elevation"`（`:759`）。**注**：`imex/__init__.py:14-22` 顶部还给出 CLI 用法示例（`worldengine export seed_24106.world --export-format envi --export-datatype float32` 等），但 `export` 读取的是 elevation 图层，全部导出只有高程，无其它图层。

### 9.4 确定性、回放与参数持久化缺口

- **没有回放/快照系统**；`generationData` 持久化不完整：`World.proto:44-49` 只有 `seed, n_plates, ocean_level, step`；`hdf5_serialization.py:103-108` 亦然。自定义 `temps/humids/gamma_curve/curve_offset` 不在任何文件中；`_from_protobuf_world` / `load_world_to_hdf5` 构造 `World` 时用构造函数默认 `temps/humids`（`world.py:291-300`；`hdf5_serialization.py:126-139`），因此**用 `--temps/--humidity/-gv/-go` 生成后用 `info`/`ancient_map`/`export` 重新加载，得到的 `World` 气候参数是默认值**（绘制群系仍用已存的 biome 图层所以显示不变，但若重新跑模拟或 scatter 图会不一致）`[归纳]`。这也意味着 `README.md:359` 的“saving the generation parameters in the generated world (so that we can use it to generate the same world again)”只对默认参数成立。`step.include_*` 未存储，只存 `step.name`，而 `Step.get_by_name("plates")` 返回全开的 `Step.plates()`（`step.py:15-22,42-50`）。
- **版本兼容**：biome 索引排序表测试锁定（`tests/biome_test.py:35-110`）；`worldengine_version` 写入但不检查；HDF5 不存版本字段在 `generation_params` 里而是 `general/worldengine_version`（`hdf5_serialization.py:13`）且读取时未验证；protobuf proto2 optional 字段保证旧 `.world` 可读新代码（缺字段走 `if p_world.xxx.rows` 分支，`world.py:320-368`）。
- **Mod/数据驱动**：无 Mod 加载器、无外部 JSON/XML/Lua 规则；可配置项仅 CLI 参数 + 代码默认值。`biomes.scm` 是未引用的遗留文件；`docs/Biomes.html` 仅静态文档。跨语言互操作只有 `.world` 格式约定（`README.md:40-42`，Java 库 WorldEngine-Java）。

## 10. 表现层与交互/网络

### 10.1 渲染链路与图层→颜色映射

渲染完全离线、与模拟解耦：输入是 `World`（只读层）与 `PNGWriter` 画布；`draw.py:763-849` 的 `draw_*_on_file` 是薄包装（建画布→调用绘制函数→`img.complete()`），GUI（外部项目）可复用不带 `_on_file` 的 `draw_xxx(world, target)` 版本（`draw.py:643-645` 文档字符串明确“can be used on a generic canvas (either an image to save on disk or a canvas part of a GUI)”，`manual/index.rst` 也宣传 GUI/CLI/组件三种用法）。所有颜色映射表都是模块级 Python dict（`_biome_colors` 41 项、`_biome_satellite_colors` 约 40 项，`draw.py:51-146`），`draw_test.py:79-80` 断言 `Biome.all_names() == sorted(_biome_colors.keys())`，将生物群系注册表与绘图色彩表用测试绑死。

| 输出 | 函数（锚点） | 规则/算法 |
|---|---|---|
| 海洋图 | `draw_ocean(ocean,target)`（`draw.py:533-541`） | 海=蓝 `(0,0,255)`，陆=青 `(0,255,255)` |
| 简单高程图 | `draw_simple_elevation(world,sea_level,target)`（`:327-359`） | 陆/海分别 min-max 归一化：`elev_delta_land=(max-min)/11`，海洋 `c=(e-min_sea)/delta_sea`，陆地 `c=(e-min_land)/delta_land+1`；再经 `elevation_color(c, sea_level)`（`_elevation_color` 多段分段线性色带，`:150-197`）→ RGB×255 |
| 带阴影高程图 | `draw_elevation(world,shadow,target)`（`:497-530`） | 海蓝；陆地灰 `c=255 - ((e-min)*255)/delta`，shadow 时若左上方 `[y-1,x-1]`、`[y-2,x-2]`、`[y-3,x-3]` 更高则依次减 15/10/5，下限 0 |
| 降水图 | `draw_precipitation(world,target,bw)`（`:544-578`） | **源码 FIXME `:545`：彩色模式实际按湿度分级着色**：`is_humidity_superarid`→`(0,32,32)` … `superhumid`→`(0,255,255)` 共 8 级；黑白模式用 `precipitation["data"]` 的 min/max 经 `numpy.interp` 映射 0–255 灰（`:549-559`） |
| 温度图 | `draw_temperature_levels(world,target,bw)`（`:595-628`） | 彩色：polar 蓝紫→tropical 红 `(255,0,0)` 7 级；黑白：`temperature["data"]` 在 `[thresholds[0], thresholds[5]]` 上 interp 0–255 |
| 生物群系图 | `draw_biome(world,target)`（`:630-640`） | 直接 `_biome_colors[biome[y,x]]` |
| 综合图 | `draw_world(world,target)`（`:581-593`） | 陆地 `_biome_colors[biome.name()]`（经 `Biome.by_name` 实例化），海洋用 `sea_depth*200+50` 决定蓝色通道 `(0,0,255-c)` |
| 河流图 | `draw_riversmap(world,target)`（`:361-369`） | 底图海白陆黑，再 `draw_rivers_on_image` 用 `river_map>0` 画 `(0,0,128)`、`lake_map!=0` 画 `(0,100,128)`（`drawing_functions.py:40-54`） |
| 灰度高度 | `draw_grayscale_heightmap`（`:372-377`） | `PNGWriter.grayscale_from_array(elevation, scale_to_range=True)` 16bit 灰度（`image_io.py:63-71,158-164`） |
| 散点图 | `draw_scatter_plot(world,size=512,target)`（`:642-755`） | 温度 x（下轴）湿度 y；先全白，把 Holdridge 不存在的格子涂灰（5×5 个湿度区间 × 温度阈值，`:663-688`）；画 6 条温度阈值黑线（`:691-695`）与 7 条湿度分位黑线（`:696-701`）；画 gamma 曲线红线 `y=size-1 * (x/(size-1))^γ*(1-o)+o`（`:703-709`）；遍历所有陆地格按温度/湿度各自着红/蓝分量 `(r,128,b)` 打点（`:713-755`） |
| 卫星图 | `draw_satellite(world,target)`（`:380-494`） | ① 归一化陆地/海洋高程 `get_normalized_elevation_array`（`:237-260`，陆 128..255、海 0..127）；② 每格 `get_biome_color_based_on_elevation`：取 `_biome_satellite_colors[biome]`，陆格加 `rng.randint(-15,15,size=3)` 噪声，按 elev>215 加 `(10,6,10)` 并与 `MOUNTAIN_COLOR (50,57,28)` 平均、>175 加 `(-4,-12,-4)` 并平均、>160 加 `(-3,-10,-3)`、>145 加 `(-2,-6,-2)`，再加 `int(elev/10)` 统一亮度（`draw.py:12-46,262-325`）；③ 冰盖格覆写为带 ±30 随机变化的近白 `(225..255,225..255,255)`（`:408-416`）；④ 3×3 陆格/冰盖邻域 RGB 均值平滑（`:418-447`）；⑤ 河流/湖泊偏色 `RIVER_COLOR_CHANGE=(-12,-12,4)` / `LAKE_COLOR_CHANGE=(-12,-12,10)`（`:35-36,449-464`）；⑥ 山体明暗：对每陆格取西北方向 `n=1..5` 对角线前 5 格高程均值，`difference=当前-均值`，`adjusted=difference*9` 加到 RGB 并 clip 0..255（`:466-494`） |
| 古地图 | `draw_ancientmap(world,target,...)`（`drawing_functions.py:358-560`） | 见 10.2 |
| 冰盖图 | `draw_icecaps_on_file`（`draw.py:847-849`） | `icecap` 数组 16bit 灰度按范围缩放 |

### 10.2 古地图（`drawing_functions.py:358-560`）逐段精读

- **入口参数**：`draw_ancientmap(world, target, resize_factor=1, sea_color=(212,198,169,255), draw_biome=True, draw_rivers=True, draw_mountains=True, draw_outer_land_border=False, verbose=get_verbose())`（`:358-368`）；`rng = numpy.random.RandomState(world.seed)`（`:369`）；`land_color=(181,166,127,255)`（`:374` 标 TODO 是否入参）。
- **边界与掩码**：`scaled_ocean = world.ocean.repeat(resize_factor, 0).repeat(resize_factor, 1)`（`numpy.repeat` 放大，`:377`）；`borders = numpy.zeros((resize_factor*H, resize_factor*W), bool); borders[count_neighbours(scaled_ocean) > 0] = True; borders[scaled_ocean] = False`（海洋紧邻陆地的一圈当海岸线，`:379-381`）；缓存 `border_neighbours[6] = numpy.rint(count_neighbours(borders, 6))`、`[9] = ...(borders, 9)`（`:384-386`）；可选 `draw_outer_land_border` 时再迭代 2 次 1 邻域生成外边界（`:388-397`）。
- **山脉掩码** `_find_mountains_mask(world, factor)`（`:60-77`）：`_mask[elevation > get_mountain_level()] = 1.0`，`_mask[ocean] = 0`；`_mask[_mask>0] = around(count_neighbours(_mask, 3)[_mask>0], 6)`；`_mask[_mask < 32.000000001] = 0.0`；`_mask /= 4.0`；`.repeat(factor,0).repeat(factor,1)`。注意用 `count_neighbours(radius=3)` 的 7×7 邻域和做“山体规模”，阈值 32（49 格中的 32 格），再 /4 作为宽度 w（二值 0 或 6.25–12.25）；源码注释“this is fast but not 100% precise / subsequent steps are fiendishly sensitive to these precision errors / therefore the rounding”（`:66-70`）。
- **生物群组掩码** `_build_biome_group_masks(world, factor)`（`:79-98`）：遍历 `BiomeGroup.__subclasses__()`（13 个群组），对每个群组累加其直接子类生物群系所在格（`group_mask[world.biome == _un_camelize(biome.__name__)] += 1.0`），`count_neighbours(group_mask)` 平滑，`<5.000000001` 置 0，再 `repeat(factor)` 放大；返回 `{group_name: mask}`。这解释了为什么 `biome.py` 中生物群系要用多重继承（`Biome, Iceland` 等）挂到群组。
- **着色**：`border_color=(0,0,0,255)`、`outer_border_color = gradient(0.5, 0, 1.0, border_color_rgb, sea_color_rgb)`（`:435-436`）；低分辨率 `channels = zeros((4, H, W), int)` 填 `land_color`/`sea_color`（`:438-446`）；`channels.repeat(resize_factor,1).repeat(resize_factor,2)` 放大到高分辨率（`:449`）；写外边界/边界色（`:451-456`）；对前 3 个通道（不含 alpha）`anti_alias_channel(channels[c], 1)` 平滑 1 步（`:467-470`）；`target[:, :, c] = channels[c]`（`:473-474`）。`PNGWriter.__setitem__` 直接写底层数组（`image_io.py:265-269`）。
- **群组图案绘制**（`:476-509`）：先画冰盖：`if not borders[y,x] and world.is_iceland((int(x/factor), int(y/factor))): _draw_glacier(target, x, y)`（`:483-486`）——`Iceland` 子类为 `PolarDesert, Ice`（`biome.py:110-115`），`World.is_iceland` 遍历 `Iceland.__subclasses__()`（`world.py:667-672`）。然后按顺序调用 `_draw_biome(name, func, w, h, r, alt_func)`（`:498-509`）：tundra(0,0,r=0)、cold parklands(0,0,0)、steppe(0,0,0)、chaparral(0,0,0)、savanna(0,0,0)、cool desert(8,2,r=9)、hot desert(8,2,r=9)、boreal forest(4,5,r=6)、cool temperate forest(4,5,r=6,alt=forest2)、warm temperate forest、tropical dry forest group、jungle。`_draw_biome` 内部（`:406-433`）：遍历放大后每格，若 `biome_masks[name][y,x] > 0` 且（`r==0 or border_neighbours[r][y,x] <= 2`）：若 `alt_func` 存在且 `rng.random_sample() > 0.5` 用 alt，否则用 `_func`；然后把 `biome_masks[name][y-r:y+r+1, x-r:x+r+1] = 0.0` 清空邻域，防止图案重叠。图案函数（`:101-283`）是硬编码像素偏移的“字符画”：`_draw_forest_pattern1/2` 用 `c`（深色）与 `c2`（浅色）把 20+ 个相对坐标写成树形像素；`_draw_desert_pattern` 写 20+ 沙丘像素；`_draw_shaded_pixel` 用确定性伪噪 `nb = (x**int(y/5) + x*23 + y*37 + (x*y)*13) % 75` 减去基色；`_draw_glacier` 返回 `(255-b,255-b,255,255)`；`_draw_cold_parklands` 同理。`gradient(value, low, high, low_color, high_color)`（`:21-32`）线性插值 RGBA，用于山体明暗面（`:345-350`）。
- **山体绘制**（`:512-545`）：遍历放大图每格，若 `mountains_mask[y,x] > 0`：`w = mountains_mask[y,x]`（6.25..12.25 或 0），`h = 3 + int(world.level_of_mountain((int(x/factor), int(y/factor))))`（`:526`），`r = max(int(w/3*2), h)`；若 `r not in border_neighbours` 则现算 `numpy.rint(count_neighbours(borders, r))` 缓存；`if border_neighbours[r][y,x] <= 2: _draw_a_mountain(target, x, y, w=w, h=h)` 并清空 `mountains_mask[y-r:y+r+1, x-r:x+r+1]`（`:527-538`）。`_draw_a_mountain`（`:335-355`）用 `for mody in range(-h,h+1)` 画金字塔左右坡面：`bottomness=(mody+h)/2/w`，`leftborder=int(bottomness*w)`，`darkarea=int(bottomness*w/2)`，左侧 `gradient(itx, darkarea, leftborder, (0,0,0),(64,64,64))`，中部 `gradient(itx,-darkarea,lightarea,(64,64,64),(128,128,128))`，右侧用 `land_color` 擦出轮廓，右边缘 `mcr=(75,75,75,255)`。注意代码左坡用 `x - itx`、中部却用 `x + itx`（`:346-350`），左右不完全对称（看起来像“光从左/右侧来”的风格化处理），且 `_dynamic_draw_a_mountain`（`:286-332`）带随机抖动的版本标 TODO 未启用且右坡引用残留 `itx` 变量（`:332`）`[归纳]`。
- **河网**（`:511-512`）：`draw_rivers_on_image(world, target, resize_factor)`（`:40-54`）把 `river_map>0` 的格（放大 `factor×factor` 块）画 `(0,0,128,255)`、`lake_map!=0` 画 `(0,100,128,255)`。
- **性能特征**：`border_neighbours` 半径缓存只对 6/9（及现算山体 r），但对每个群组仍双循环 `resize_factor*H × resize_factor*W`；`resize_factor=3` 时是 9 倍像素；有 `verbose` 分阶段计时（`:419-424,543-548`）。`draw_test.py:166-175` 用 blessed `ancientmap_28070_factor3` 逐像素锁定。

### 10.3 pypng 封装与图像 I/O（`image_io.py`）

- `PNGWriter` 字段：`img`（`None`，首次 complete 时建 `png.Writer`）、`array`（numpy 数组）、`filename`、`channels`（1–4）、`height/width`（取自 `array.shape[0/1]`）、`grayscale`、`channel_bitdepth`（默认 8；灰度默认 16）、`has_alpha`、`palette`（`image_io.py:91-112`）。
- 构造器：`from_dimensions` 校验 `1<=channels<=4`、channels==1 用 2D `(h,w)`、其它 `(h,w,c)`，`numpy.zeros(dtype=get_dtype(bitdepth))`（`:114-138`）；`from_array` 可选 `scale_to_range` 线性缩放到 `2**bitdepth-1` 并 `numpy.rint(...).astype(...)`（`:140-173`）；`get_dtype` 规则 `8 < bitdepth <= 16 → uint16 else uint8`（`:234-239`）。
- `set_pixel(x, y, color)`（`:176-214`）：若 `color` 是长度不足 `channels` 的 tuple/list，按 1/2/3 元组补齐（灰度复制到 RGB，alpha 补 255）；非可迭代标量同样扩充；最终 `self.array[y, x] = color`。文档警告“Passing in shorthand color-tuples for larger images on a regular basis might result in a very noticeable performance penalty”（`:186-187`）。`complete`（`:216-232`）懒创建 `png.Writer(width, height, greyscale, bitdepth=channel_bitdepth, alpha, palette)`，`open(filename, "wb")` 后 `write_array(f, prepare_array(array))`；`prepare_array` 返回 `array.flatten("C").tolist()`（pypng 需要 boxed-row flat-pixel 格式，`:241-260`）。
- `PNGReader`（`:272-296`）：`png.Reader(filename).asDirect()` 返回 `(width, height, rows, meta)`；`self.array = numpy.vstack(tuple(map(numpy.uint16, pngdata[2])))`，若 `meta["planes"]>1` 再 `reshape(height, width, -1)`；仅测试使用；`__eq__` 用 `numpy.array_equiv`。注意将所有像素类型转 `uint16`，读取 8bit 图也能比较但内存加倍 `[归纳]`。
- 输出命名与操作：`world` 操作总是输出 `<name>.world`、`<name>_ocean.png`、`<name>_elevation.png`，`include_precipitations` 时加 `_precipitation.png`/`_temperature.png`，`include_biome` 时加 `_biome.png`（`cli/main.py:81-113`）；额外开关 `--gs`→`<name>_grayscale.png`、`-r`→`<name>_rivers.png`、`--scatter`→`<name>_scatter.png`、`--sat`→`<name>_satellite.png`、`--ice`→`<name>_icecaps.png`（`:701-710`）；`plates` 操作输出 `plates_<name>.png`、`centered_plates_<name>.png`（`:161-167`）；`ancient_map` 默认 `ancient_map_<world.name>.png`（`:734-736`），`-f` 缩放因子（`:447-456`）、`--sea_color blue|brown` 映射到 `(142,162,179,255)`/`(212,198,169,255)`（`:722-727`）。`draw_ancientmap_on_file` 用 `width*resize_factor` 建画布（`draw.py:817-832`）。

### 10.4 交互与网络

- **无 GUI 代码**：`manual/gui.rst` 只有“GUI / Ok, you prefer graphical interfaces: we got you covered.”两行；`README.md:52,125` 指向外部 `worldengine-gui`（Qt）。CLI 输出全部 stdout print（参数摘要 `cli/main.py:623-655`，各阶段 verbose 计时由各模块自行 print，`common.py:18-36` 的 `get_verbose/set_verbose/print_verbose` 全局开关）。
- **无网络/多人/回放**：全仓库无 socket/http/django/flask/requests 依赖；没有同步、预测回滚、锁步。唯一可交换物是 `.world` 与 PNG 文件；跨语言靠 protobuf/HDF5 标准格式（`README.md:40-42`）。
- **测试与视觉回归**：`tests/draw_test.py:50-76` 的 `_assert_img_equal` 读 `worldengine-data/tests/images/<name>.png` 与绘制结果 `numpy` 数组逐元素比较，不同则报首个差异像素坐标；`tests/blessed_images/generated_blessed_images.py:29-51` 用固定 `seed_28070.world` 生成全部 blessed 图（含 ancientmap factor 3、rivers factor 2）。`tests/cli_test.py:28-115` 覆盖参数错误、warnings、烧烟测试（`test_smoke_full` 16×16 跑 `-r -v --gs --scatter`），但大量测试在 Windows 跳过。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

以下按 Must / Should / Nice 分组，每条给“机制—为什么—落地要点—来源锚点—适配代价”。WorldEngine 的定位是**开档前的地形/气候/生态生成器**，不是运行时模拟引擎；迁移时应把它当“世界初始化管线 + 图层模型 + 2D 渲染工具库”来用。

### Must

1. **分阶段管线 + 每阶段子种子冻结**
   - 为什么：各阶段独立可测、改一阶段不扰动其它阶段、种子兼容可锁定。目前实现在 `generation.py:218-233`（100 个 int32 子种子按固定槽位分配给 9 个模拟），顺序固定在 `:235-268`。
   - 落地要点：定义 `STAGES = [("temperature", TemperatureStage), ...]` 与 `sub_seed(master_seed, idx) = RandomState(master_seed).randint(0, 2**31-1, size=100)[idx]`；把索引表写进版本常量，改表即 bump 版本；每阶段只读写声明的图层。
   - 来源：`generation.py:215-233`；适配代价：低（~50 行 + 调度器）。
2. **分位阈值分类（`find_threshold_f`）**
   - 为什么：绝对阈值在任意种子/尺寸/气候参数下会导致“没有山/没有热带”；分位保证地图比例可控且可调（`--temps/--humidity` 就是分位）。实现见 `basic.py:47-85`：掩码数组 + 二分，`masked_less_equal(mask, e).count()` 统计 `>e` 的未掩码元素，p 是“高于阈值比例”，精度 `mindist=0.005`、区间 `[-1000,1000]`。
   - 落地伪代码：
     ```python
     def percentile_threshold(a, p, mask_ocean):
         vals = a[~mask_ocean]; target = len(vals) * p; lo, hi = vals.min(), vals.max()
         while hi - lo > 1e-3:
             mid = (lo + hi) / 2
             if (vals > mid).sum() > target: lo = mid     # 需提高阈值 > mid 的比例下降
             else: hi = mid
         return (lo + hi) / 2
     ```
   - 注意 `generation.py:112-113` 当前调用 `find_threshold_f(e, 0.10)` 没传 `ocean`，迁移时应传陆地掩码，避免海洋占比影响山线。来源：`basic.py:47-85`；`generation.py:112-114`；`temperature.py:18-26`；适配代价：低。
3. **温度模型（纬度插值 + 轨道噪声 + 海拔递减）**
   - 为什么：公式简单、向量化、可解释；`temperature.py:57-95` 的 `T=(lat·12+n)/13/d²` 与 `interp(y/H-0.5,[tilt-0.5,tilt,tilt+0.5],[0,1,0])` 能产生随轴倾角偏移的热带与极地带。
   - 落地要点：自研若追求真实，把参考高程改为海平面、lapse rate 改真实值（如 6.5°C/km）、加季节（倾角决定年振幅）；若求快可直接抄 float32 向量化；`n_scale=1024/height` 保证同种子不同尺寸纹理一致（`temperature.py:71`、`precipitation.py:45`）。
   - 来源：`temperature.py:29-95`；适配代价：低。
4. **降水 = 噪声底图 × 温度 gamma 曲线（并自行补雨影）**
   - 为什么：`precipitation.py:99-107` 用 `curve = t^γ·(1-o)+o` 乘归一化噪声并重归一化到 `[-1,1]`，保证冷区不过度干旱；gamma/offset 可配置（CLI `-gv/-go`，`cli/main.py:416-432`）。但现实现没有雨影/风向/高程降水，README 宣称不实（`README.md:214`；`precipitation.py` 无 elevation 读取）。
   - 落地要点：在温度之后加“盛行风 + 水汽递减 + 山地抬升/背风沉降”阶段：给每个纬度带定风向，沿风向上游累积水汽、每格按高程抬升凝结，背风侧按 `exp(-Δh/H)` 蒸发递减；输出后仍用 gamma 曲线与分位阈值。来源：`precipitation.py:31-109`；适配代价：中（新增算法）。
5. **Holdridge 二维生命带查表 + 稳定 ID 注册表**
   - 为什么：`simulations/biome.py:10-116` 的 7 温度带 × 8 湿度级嵌套表把气候直接映射为 39 个生态群系，数据驱动友好；`biome.py:13-38` 的元类自动注册 + `biome_name_to_index` 排序（`:271-284`）保证序列化索引稳定（测试锁定 `tests/biome_test.py:35-110`）。源码问题：`"bare rock"` 无注册类（`simulations/biome.py:111`）、`object` 数组存字符串、湿度级标签与百分位反向。
   - 落地要点：用 `dtype=np.uint8` 存枚举 ID；把 `(temp_band, humidity_band) -> biome_id` 放外部 JSON/数组；湿度阈值键改用真实百分位；保留 `BiomeGroup` 层级供古地图/统计。来源：`simulations/biome.py:10-116`；`biome.py:13-38,102-284`；适配代价：低。
6. **河流/水量双轨（或 D8+填洼替代）**
   - 为什么：`ErosionSimulation` 提供河网、河谷侵蚀与 `river_map`（`erosion.py:37-394`）；`WatermapSimulation` 提供 20000 雨滴径流累积与分级 `creek/river/main river`（`hydrology.py:17-80`）。两者共同决定河流视觉、湿度（经灌溉）与地貌层次。
   - 落地要点：若地图 >1024²，建议改为**优先队列 D8/D-infinity 汇流 + 洼地填充**：① 计算每格最陡下降邻格与落差；② 用 priority-flood 填洼得 `filled_elev`；③ 按 `filled_elev` 降序拓扑累加 `flow_acc`（`flow_acc[cell] = rain + Σ upstream`）；④ 河阈值用分位或幂律；⑤ 河道侵蚀用 `Δh = k·(flow_acc)^m·slope^n` 或保留源码的半径 2 侧壁线性方案（`erosion.py:340-379`）。这样从 `O((WH)²)` 降到 `O(WH log(WH))` `[推断]`。来源：`erosion.py:75-394`；`hydrology.py:18-80`；适配代价：中。
7. **实体图层容器 + 阈值/分位随数据走**
   - 为什么：`World.layers` 字典 + `Layer/LayerWithThresholds/LayerWithQuantiles`（`world.py:35-110`）让分类阈值与数据一同序列化，读档后不需重算；代价是键名硬编码、无 schema。
   - 落地要点：定义 `LayerSpec(name, dtype, default, persist=True, kind=DATA|THRESHOLDS|QUANTILES)` 注册表；`World` 持 `layers: dict[LayerId, np.ndarray]` + `meta`；提供 `world.at(layer, x, y)` 统一 `[y,x]` 坐标，禁止 `(x,y)/( y,x)` 混用；来源：`world.py:35-110,685-878`；适配代价：低。
8. **跨阶段可复现的随机策略**
   - 为什么：源码混用全局 RNG（`plates.py:126`、`world.py:395`）与局部 `RandomState`（`temperature.py:34` 等），导致不用 CLI 就不可复现；`cli/main.py:570` 的全局 seed 是隐性契约。
   - 落地要点：所有随机只接受显式传入的 `np.random.Generator`；为每个阶段创建 `SeedSequence(master).spawn()`；禁止模块级 `numpy.random.*`；把水文采样也改成局部 RNG（会改变旧结果，但新项目无需兼容）。来源：`generation.py:218-233`；`cli/main.py:564-570`；`tests/simulation_test.py:22-50`；适配代价：低。

### Should

9. **距陆海深梯度（海底层次）**：`generation.py:144-193` 的 DP 距陆 + 因子表 + `anti_alias` + 归一化；可换成两遍距离变换（BFS/EDT）O(WH) 得到更平滑海深；来源 `generation.py:144-193`、`common.py:84-134`；适配代价：低。
10. **海冰扩散模型**：`icecap.py:36-93` 的“最冷 60% + 邻域固体数修正 + 概率判定”可直接用于极地海洋；注意只判海洋、不冻结湖河（TODO）；来源 `icecap.py:21-93`；适配代价：低。
11. **可分离核平滑与邻域计数**：`common.anti_alias`（`common.py:84-134`）与 `count_neighbours`（`:137-156`）纯 NumPy、循环边界，可用于海岸线检测、群系边界、噪声平滑；移植时注意 `anti_alias` 每步有 copy 可优化；适配代价：低。
12. **海水距离衰减场 `1/(ln(r)+1)`**：`irrigation.py:24-50` 的 21×21 核；在自研中可做“距海湿润度/盐度/风暴衰减”，但注意当前 `humidity.py:20-23` 用 `precip*1 - irrigation*3` 的减号，语义反直觉，迁移时先确定“近海更湿还是更干”，建议把 irrigation 改成正贡献并重新标定权重；适配代价：低。
13. **程序化古地图/卫星图/散点图渲染**：`drawing_functions.py:109-283,358-560` 的像素图案与 `draw.py:380-494,642-755` 的卫星/散点图完全不依赖 PIL；对 2D 游戏地图表现层很有参考价值（尤其 `count_neighbours` 防重叠、`resize_factor` 放大、字符画式群组图案）；适配代价：中（需把 512–2048 像素级 Python 循环换成 NumPy 或 GPU 批处理）。
14. **GDAL 栅格导出**：`imex/__init__.py:52-167` 的 ENVI 中转、重采样、归一化、裁剪，适合把高程图交给地形工具链；适配代价：低（可选依赖）。

### Nice

15. **Blessed 图像回归测试**：`tests/draw_test.py:50-76` + `tests/blessed_images/generated_blessed_images.py`；对固定种子世界快照比对，防止测试重构改变视觉效果；迁移时可用哈希/像素容差；代价低。
16. **纯 NumPy 噪声移植与金值回归**：`simplex.py:1-98`、`tests/simplex_test.py:11-240`；消除 C 扩展依赖、跨平台一致；代价低但需保留原始金值。
17. **RNG 消耗序列测试**：`tests/simulation_test.py:22-50` 固定 RNG 状态并断言值，锁定“与旧实现完全一致”的兼容性；新项目可改为快照测试；代价低。

## 12. 避坑、失败教训与未竟之处

### 12.1 文档/实现不一致（有锚点）

1. **“雨影效应”不存在**：`README.md:17,214` 与 `.github/copilot-instructions.md` 宣称降水考虑雨影/海洋邻近；`precipitation.py:31-109` 只用噪声与温度；`rg -i "shadow"` 只命中渲染的卫星阴影（`draw.py:43-46`）。触发条件：任何人按 README 以为雨影已存在而直接调参数 → 发现背风坡依然湿润。`[归纳]`
2. **`Step.plates()` 与文档不符**：`step.py:42-50` 把 `include_precipitations/include_erosion/include_biome` 全置 True；`generate_world` 只检查 `include_precipitations` 与 `include_erosion`（`generation.py:212,239`），不检查 `include_biome`；CLI `-t plates` 实际跑完整管线；`.github/copilot-instructions.md` 写“plates: Only plate simulation”（过时）。真正只跑板块用 `worldengine plates` 操作（`cli/main.py:142-167`）。
3. **Python 版本三处不一致**：`pyproject.toml:15` >=3.11、`setup.py:31` >=3.10、`README.md:57` 3.9+；`setup_venv.sh:15` 用 3.14；`Dockerfile:1` 用 3.11-slim。
4. **`.github/copilot-instructions.md` 多处过时**：提及 `World.from_pickle_file`（0.19 已移除 pickle，`CHANGELOG.md:19`）、“protobuf 3.0.0a3 exact version required”（实际 `pyproject.toml:33` protobuf>=4.21，`World_pb2.py` 由 6.33.1 生成）、“noise: Perlin/Simplex noise (package noise)”（已由 `simplex.py` 取代）、“precipitation considering rain shadow effects”、`tests/blessed_images/` 本地存图（实际从 `worldengine-data` 仓库读 `../../worldengine-data/tests/images`，`tests/draw_test.py:26-30`）。
5. **`draw_precipitation` 彩色模式画的是湿度**：`draw.py:545` 源码自注 `# FIXME we are drawing humidity, not precipitations`，随后 `:561-578` 全部用 `world.is_humidity_*`。黑白模式才是降水数据（`:549-559`）。
6. **README `saving the generation parameters` 不完整**：`README.md:359` 自称保存生成参数以重生成同一世界，但 `GenerationData` 只有 `seed,n_plates,ocean_level,step`（`World.proto:44-49`；`hdf5_serialization.py:103-108`），`temps/humids/gamma_curve/curve_offset/fade_borders` 都未存，重载用默认 `World` 构造参数（`world.py:291-300`）。
7. **`README.md:70` 自述未发布 PyPI**，但安装说明同时给出 `pip install worldengine`；`pyproject.toml` 已具打包配置——以源码安装为准。
8. **`manual/cli.rst:19` 的 `--hdf5` 说明写成“save world using protocol buffer format [default: protocol buffer format]”**，明显复制粘贴错误（实际是 HDF5）。

### 12.2 代码级 TODO/FIXME/遗留与触发条件（真实证据）

全仓库 `worldengine/` 共 25 处 `TODO|FIXME`（不含 tests）。逐项挑出会真正坑人的：

| 锚点 | 原文/现状 | 触发条件/后果 |
|---|---|---|
| `generation.py:77` | `def fill_ocean(...)  # TODO: Make more use of numpy?` | 逐格 BFS，大图慢；不影响正确性 |
| `generation.py:174` | `# possible TODO: make this a parameter`（海深 factors） | 因子表写死；改海深层次需改源码 |
| `generation.py:247` | `# FIXME: create setters`（Irrigation 等直接 `world.xxx =` 实际已有 setter，注释过时） | 仅注释遗留 |
| `erosion.py:70` | `lake_map[ly,lx] = 0.1  # TODO: make this based on rainfall/flow` | 所有湖泊等强显示，无法区分大湖/小泽；湖泊无面积/水位 |
| `erosion.py:225-232` | `# TODO: make this more natural`；环绕时若坐标越界 `raise Exception("BUG: fix me...")` | 当 `wrap=True` 且 `current_location` 越界（`x<0 or y<0 or x>width or y>height`）会抛异常；正常流程经 `overflow` 一般不会触发 `[推断]` |
| `erosion.py:377` | `newElevation = world.layers["elevation"].data[r, x]` | 当侧壁抬升后仍 `<= river`（极少，源码条件为 `e_cell > river` 且 `diff*curve` 为负却算得 ≤ river 时）进入打印分支，`r` 是 `[rx,ry]` 列表作行索引且 `x` 为泄漏变量 → 抛 `IndexError/TypeError` `[推断]` |
| `erosion.py:35` / `:109-120` | `self.wrap=True` 全局环绕；`if world.contains(temp_dir): pass` 空分支 | 地图边界既被 `place_oceans_at_map_borders` 强制成海洋，又允许河流环绕跨边；语义不一致 |
| `hydrology.py:28` | `for p in world.tiles_around((x, y)):  # TODO: switch to numpy` | 雨滴每步生成 Python 邻域列表，是最大热点之一 |
| `hydrology.py:61-65` | 注释：`_watermap` 间接调用全局 RNG，为不污染外部依赖保持旧行为 | 若调用方未设全局 seed 或改变 `random_land` 实现，水文结果与 RNG 状态变化（`tests/simulation_test.py:22-50` 锁死） |
| `temperature.py:64` | `# TODO: an atmosphere would soften the effect of distance_to_sun by *some* factor` | 无大气/温室；距离只影响全图温度 |
| `icecap.py:10-11,49` | `# TODO: Find out if a desert planet could still freeze...` / `# TODO: Freeze rivers etc.` / `# TODO: find and pick most appropriate threshold` | 冰盖只作用于海洋；阈值固定取 polar 带 |
| `simulations/biome.py:111` | `biome[y, x] = "bare rock"` 无对应注册类 | 若温度/湿度所有 `is_*` 均 False（正常不会，因 `is_temperature_*` 覆盖全部实数）→ 序列化/绘图抛异常 |
| `simulations/biome.py:16` | `cm = {}` 永远为空 dict 被返回 | 调用方（`generation.py:253-257`）打印 `cm` 循环 0 次，无影响但误导 |
| `draw.py:545` | `# FIXME we are drawing humidity, not precipitations` | 降水彩色图实际是湿度图 |
| `drawing_functions.py:285-332` | `# TODO: complete and enable this one`；`_dynamic_draw_a_mountain` 右坡用泄漏 `itx`、用全局 `numpy.random.randint` | 未被调用；若启用会 IndexError/不可复现 |
| `drawing_functions.py:259,265` | `# c2 = (219,220,200,255)  # TODO: not used?` | 冷/热沙漠颜色相同、未使用浅色，仅遗留 |
| `common.py:160-161` | `# This is probably not a very good idea. # TODO: Remove and replace calls with specific comparisons.`（`_equal` 用递归） | 仅影响测试/`__eq__` |
| `basic.py:4` | `def find_threshold(map_data, land_percentage, ocean=None):  # never used anywhere?` | 整型阈值版（搜索 0..255）未被调用；`find_threshold_f` 才被用 |
| `cli/main.py:327-328` | `# TODO --step appears to be duplicate of OPERATIONS. Especially if ancient_map is added to --step` | `-t` 与操作符语义重叠，易误用 |
| `world.py:104-109` | `# Deprecated` 扁平 width/height 等，但全仓库仍大量使用 | 重构 risk |
| `world.py:667-672` | `is_iceland` 每次遍历 `Iceland.__subclasses__()` | 仅渲染调用，O(2) 很小 |
| `hdf5_serialization.py:123` | 函数名 `load_world_to_hdf5` 语义相反 | API 误用风险；CLI 未接 HDF5 读取（`cli/main.py:247-255`） |

### 12.3 架构/性能坏味道（不要照抄）

1. **硬编码顺序与键名**：`generation.py:235-268` 把 9 个阶段写死；`seed_dict` 以类名为键（`:222-233`）；新增阶段必须同步改 5+ 文件。
2. **全局状态与隐式 RNG**：`common.py:10` 的模块级 `verbose`；`plates.py:126`、`world.py:395`、`drawing_functions.py:326` 的全局 `numpy.random`；`cli/main.py:570` 的全局 seed 是隐性契约。
3. **Python 逐格循环做重活**：`erosion.py:79-90,140-172,307-333`、`hydrology.py:18-57`、`icecap.py:67-91`、`simulations/biome.py:20-21`、绘图 `set_pixel`（`draw.py:510-530` 等）。
4. **数据结构类型不纯**：`watermap` 的 thresholds 是 dict 但被 `LayerWithThresholds` 包装；`humidity` 的 quantiles 键是字符串却来自整数语义；`biome` 用 `object` 数组存字符串；`World` 同时暴露 `size` 与 deprecated `width/height`。
5. **序列化用逐格 Python 循环**：`world.py:182-192`、`world.py:245`（`numpy.vectorize` 仍是 Python 调用）、`hdf5_serialization.py:35-39,159-168` 双循环；可改为映射表查表向量化。
6. **文档与测试漂移**：`tests/generation_test.py:17` `# FIXME: remove me when proper tests are in place`；`tests/biome_test.py:128-131` 对 `BiomeSimulation` 只调用不检查；`tests/drawing_functions_test.py:22-24` 只调用不比对；`tests/serialization_test.py:52` 注释掉 `assertEqual(w, unserialized)`；`tests/simulation_test.py:9-21` 自述“does not test if implementation is actually correct”。
7. **边界/环绕假设不统一**：`place_oceans_at_map_borders` 强制边缘海洋（`generation.py:47-65`）vs `ErosionSimulation.wrap=True`（`erosion.py:35`）的横向环绕；`center_land` 的 `latshift=0` 预留未用（`generation.py:36`）。

## 13. 关键源码导读路径

按阅读顺序（先装配、后算法、再存档与渲染）：

1. `worldengine/plates.py:21-58` — `generate_plates_simulation`：PyPlatec 转发全部默认参数与 `while is_finished/step` 循环。
2. `worldengine/plates.py:61-141` — `_plates_simulation` 构造 `World`、`world_gen` 六步预处理装配。
3. `worldengine/generation.py:22-65` — `center_land`、`place_oceans_at_map_borders` 的边界处理。
4. `worldengine/generation.py:68-136` — 噪声、`fill_ocean` 洪泛、`initialize_ocean_and_thresholds`、`harmonize_ocean`。
5. `worldengine/generation.py:144-193` — `sea_depth` DP + 因子表 + `anti_alias`。
6. `worldengine/generation.py:208-270` — `generate_world`：子种子表与 9 阶段顺序（管线核心）。
7. `worldengine/step.py:1-53` — `Step` 开关（注意 `plates()` 的真实行为）。
8. `worldengine/simulations/temperature.py:29-95` — 轨道、纬度插值、噪声、海拔公式。
9. `worldengine/simulations/precipitation.py:15-109` — 降水噪声 + 环绕 + 温度 gamma 调制（确认无雨影）。
10. `worldengine/simulations/erosion.py:37-73,75-173,175-279,281-394` — 侵蚀五步（流程、河源、选线、河谷、河图）。
11. `worldengine/astar.py:35-136,153-231` — `Node/AStar/SQMapHandler/PathFinder` 与 10000 步上限。
12. `worldengine/simulations/hydrology.py:11-80` — 20000 雨滴递归、分级阈值、RNG 约束注释。
13. `worldengine/simulations/irrigation.py:13-54` — 海洋距离衰减核切片累加。
14. `worldengine/simulations/humidity.py:15-36` — 权重 1:3 的减法湿度合成与 7 分位。
15. `worldengine/simulations/permeability.py:23-32` — 独立噪声图层（未被消费）。
16. `worldengine/simulations/biome.py:10-116` — Holdridge 7×8 嵌套分类全文。
17. `worldengine/biome.py:8-38,102-264,271-284` — 去驼峰、元类注册、41 群系与多重继承群组、排序索引。
18. `worldengine/simulations/icecap.py:21-93` — 海冰概率/邻域/厚度。
19. `worldengine/simulations/basic.py:47-85` — `find_threshold_f` 掩码二分（分位语义）。
20. `worldengine/model/world.py:35-116,131-370,431-505,508-628,685-915` — Layer 家族、protobuf 读写、山脉/温度/湿度判定、property setter 与 `has_*`。
21. `worldengine/model/world.py:207-214` — `worldengine_tag`/`__version_hashcode__`。
22. `worldengine/World.proto:1-116` — `.world` schema 字段号与 `GenerationData`。
23. `worldengine/hdf5_serialization.py:9-109,123-227` — HDF5 保存/读取（注意函数命名与 CLI 未接）。
24. `worldengine/cli/main.py:37-214,276-764` — 参数、`generate_world`、`generate_plates`、手写 tag 校验、五操作。
25. `worldengine/common.py:61-156` — `anti_alias` 可分离卷积与 `count_neighbours`。
26. `worldengine/simplex.py:1-98` — float32 纯 NumPy simplex 与 fBm。
27. `worldengine/imex/__init__.py:52-167` — GDAL 导出链路。
28. `worldengine/image_io.py:32-296` — `PNGWriter`/`PNGReader` 与 pypng 调用。
29. `worldengine/draw.py:380-494,544-578,642-755,817-849` — 卫星图、降水（湿度）图、散点图、古地图包装。
30. `worldengine/drawing_functions.py:60-98,109-355,358-560` — 山脉/群组掩码、字符画图案、古地图主循环。
31. `tests/draw_test.py:19-76`、`tests/blessed_images/generated_blessed_images.py:29-51` — blessed 图像回归机制。
32. `tests/simulation_test.py:9-50`、`tests/simplex_test.py:1-206`、`tests/biome_test.py:35-110` — RNG/噪声/生物群系索引兼容锁定。

## 14. 局限与未验证项

- **外部依赖未读**：PyPlatec（`platec.create/step/is_finished/get_heightmap/get_platesmap`）的 C 源不在仓库，板块运动、碰撞、俯冲、褶皱、`erosion_period/folding_ratio/aggr_overlap_abs/aggr_overlap_rel/cycle_count` 的内部语义无法验证；只能确认接口与参数透传（`plates.py:36-54`）。`worldengine-data` 仓库的 `seed_28070.world` 与 blessed 图像未读（测试从 `../../worldengine-data/...` 读取，`tests/draw_test.py:26-30`）；外部 `worldengine-gui` 未读；`docs/Biomes.html`（26 KB）仅做标题/关键字扫描未精读；`biomes.scm` 未读（无引用）。
- **未运行/未实测**：遵守只读纪律未运行项目、测试或 `world_gen`，所有性能、递归深度、`erosion.py:377` 触发、`"bare rock"` 触发、复杂环绕异常均为静态分析推断，已标 `[推断]`；未做文件体积/内存/耗时实测。`CHANGELOG` 的“3 倍提速”“100% 可复现”“水文更快”等为项目自述（[自述]），无仓库内基准佐证。
- **仍需复核的静态推断**：(a) `basic.py:61-62` 中 `numpy.ma.masked_less_equal(mask, e).count()` 统计“未掩码（>e）”元素数——依据 NumPy 掩码 API 语义，且与 `manual/biomes.rst:41` 默认 `temps` 的 12.6% 冷区描述、CLI 的 `1-v` 翻转互相印证；(b) `generation.py:112-113` 的 `find_threshold_f(e, 0.10)` 未传 `ocean` 是否导致山线偏低于预期，取决于板块高度图分布（海洋占多数时全图 top10% 可能落在海底，实际 hill/mountain 阈值会偏低，需运行验证）；(c) `humidity.py` 的减法权重与 `humids` 键名方向；(d) `draw_ancientmap` 在 `draw_outer_land_border=True` 时 `outer_borders` 变量在 `for i in range(2)` 只有循环内赋值，若循环 0 次不存在——但 `range(2)` 恒定 2 次，安全 `[推断]`；(e) `erosion.py:356-358` 的 `if [x,y]==[0,0]: continue` 写的是“ignore center”但实际判断坐标原点而非当前河道格，可能是笔误，影响极小 `[归纳]`。
- **未展开的细节**：`draw.py:1-150` 的颜色常量表只抽样核对；`drawing_functions.py:109-180` 的 `_draw_forest_pattern1/2` 像素偏移未逐点核对；`tests/cli_test.py` 的 smoke 测试依赖外部 `worldengine-data` 数据，本地无法断言通过；`setup_venv.sh`、`tox.ini`、`Dockerfile`、`bin/run_in_docker.sh`、`.pre-commit-config.yaml` 只读了摘要。整体上核心生成、模型、序列化、CLI、渲染主干已逐行覆盖并带真实锚点，未发现隐藏的其它气候或板块实现。
- **锚点自查说明**：报告与 APPENDIX 中的 `路径:行号` 均基于本仓库 commit `3b9113e` 的静态快照；行号可能随上游提交漂移，引用时以符号名（`generate_world`、`find_threshold_f`、`BiomeSimulation.execute` 等）为准。

## 15. 架构自测：十个必须能回答的问题

以下十题按“入口链—状态顺序—扩展方式—实体/AI—寻路—随机—存档—性能—扩展点”排列，逐题给出带锚点的直接答案；其中本项目不存在的实体/AI 机制明确回答“不适用”，并给出最接近的替代机制与证据，避免把“没有”写成含糊的推测。

**Q1：入口到第一份模拟状态（“第一帧”）的完整调用链是什么？**
`pyproject.toml:74` 的 `worldengine = "worldengine.cli.main:main"`（或 `worldengine/__main__.py:1-8`）→ `cli/main.py:276` `main()`：argparse 解析（`:277-525`）、`numpy.random.seed(seed)`（`:570`）、`step = check_step(args.step)`（`:577`）、`world` 操作调 `cli.generate_world`（`:683-700`）→ `cli.generate_world:42-74` 调 `plates.world_gen` → `plates.py:109-111` → `_plates_simulation:61-89` → `generate_plates_simulation:21-58`：`platec.create(...)`（`:36-47`）、`while platec.is_finished(p)==0: platec.step(p)`（`:50-52`）、`get_heightmap/get_platesmap`（`:53-54`）→ 写 `world.elevation`/`world.plates`（`:87-88`）→ `world_gen:113` `center_land` → `:125-127` 加噪 → `:134-136` 边界海洋化与 `initialize_ocean_and_thresholds` → `:141` `generation.generate_world` 进入第一段正式模拟 Temperature（`generation.py:235`）。这条链每步都在第 1.3 节列有状态变化。

**Q2：一次 step/tick 的状态变化顺序与系统依赖是怎样的？**
没有游戏 tick/固定时间步；唯一的迭代是 PyPlatec 的 `while is_finished/step`（`plates.py:50-52`）。世界生成是一次性批处理：`generation.generate_world:218-233` 用 `RandomState(w.seed)` 生成 100 个 `int32` 子种子并写给 Temperature/Precipitation/Erosion/Watermap/Irrigation/Humidity/Permeability/Biome/Icecap；随后按固定顺序调用 `execute(world, seed)`（`:235-268`）。各阶段的读写与依赖表见第 2.2 节：Temperature 读 elevation/ocean 写 temperature；Precipitation 读 temperature 写 precipitation；Erosion 读 precipitation 原地改 elevation 写 river_map/lake_map；Watermap 读 elevation/precipitation 写 watermap；Irrigation 读 watermap/ocean 写 irrigation；Humidity 读 precipitation/irrigation 写 humidity；Permeability 仅用 seed/尺寸写 permeability；Biome 读 ocean/temperature/humidity 写 biome；Icecap 读 ocean/temperature 写 icecap。每步返回 `World` 或修改其 `layers` dict，无事件队列、无回滚、无分频更新；`Step` 开关只在 `generation.py:212-213,239-240` 处检查（见 Q9/2.4）。

**Q3：新增“元素/物种/建筑/物品/事件”要改哪些文件、走什么注册或数据流程？**
本项目没有元素/物种/建筑/物品/事件系统，最接近的“可注册内容”是生物群系、图层、模拟阶段与 CLI 参数，各自的改动清单为：(a) **新增生物群系**：在 `biome.py:102-264` 加 `class Xxx(Biome, Group)`（元类 `biome.py:13-22` 自动登记，去驼峰名 `:8-10`），必须在 `draw.py:51-93` 的 `_biome_colors` 与 `:101-146` 的 `_biome_satellite_colors` 加同名颜色（`tests/draw_test.py:79-80` 断言二者键集合等于 `Biome.all_names()`），并在 `simulations/biome.py:25-109` 的分类 if/elif 中产出该名字；由于 `biome_name_to_index` 基于排序列表（`biome.py:271-284`），新名字会改变后续索引，必须更新 `tests/biome_test.py:35-110` 的金值并 bump 存档版本（当前版本只写不校验，`world.py:220,289-370`）。(b) **新增数据图层**：在 `World` 加 property/setter 与 `has_*`（`world.py:685-915`）、避免 `LayerWithThresholds` 类型不纯、在 `World.proto:52-115` 追加新字段号（现有最大 36，`icecap`）、重新生成 `World_pb2.py`、在 `world.py:216-287,289-370` 增删序列化、`hdf5_serialization.py:9-109,123-227` 同步、`cli/main.py:258-273` 的 info 可选打印。(c) **新增模拟阶段**：在 `simulations/` 加 `XxxSimulation`（需 `execute(world, seed)`；`is_applicable` 目前从未被调用，不能依赖它自动接线）、在 `generation.py:1-15` 导入并在 `:235-268` 按依赖插入调用；子种子用 `sub_seeds[9..97]`（旧槽位不可改，`generation.py:221-233`），`step.py` 若要分步控制需新增 flag 并在 `generate_world` 显式检查（现有 `include_biome` 就没检查）。(d) **新增 CLI 参数**：在 `cli/main.py:276-525` 加 argument、校验（`:541-620`）、传参链 `main→generate_world→world_gen`（`:683-700`；`plates.py:92-105`）。(e) **没有物品/事件/实体的注册表或数据驱动配置**，没有 JSON/Lua/XML，也不存在 `Mods/` 目录；`rg "mod|plugin|register"` 仅命中 Biome 元类与 protobuf 注册。

**Q4：典型智能体从感知到行动/完成任务的决策链是什么？**
不适用：无智能体、感知、行为树/GOAP/效用 AI。最接近“逐步决策”的两段代码是：(a) `WatermapSimulation.droplet`（`hydrology.py:18-57`）——每滴“感知”8 邻格 `elevation + watermap`，挑选更低邻格，按 `dq = int(pos_elev - e) << 2` 权重把水量 `q` 分流，`ql > 0.05` 则递归“行动”到邻格，否则停留；无更低则把 `q` 沉积到当前格（`:56-57`），20000 粒独立采样（`:13,67-73`）；(b) `IcecapSimulation._calculate`（`icecap.py:67-92`）——每个海洋格读取温度、算 `chance`（`interp` 返回 1..0）、用 3×3 `solid_map` 邻域固体数修正 ±0.5（`:80-87`），再由 `rng.rand() <= chance` 决定是否“行动”（结冰）；(c) `ErosionSimulation.river_flow`（`erosion.py:175-279`）——每步检查邻河/入海/最陡下降/同心圆找更低/A* 绕路/成湖。三者都是标量/栅格规则，没有目标、记忆或规划。

**Q5：实体如何存储、索引、查找、销毁？**
不适用：没有实体表、ID 池、句柄或组件。世界状态只有 `World.layers: dict[str, Layer]`（`world.py:102,685-878`），每层一个 `(height,width)` NumPy 数组（第 6 章字段表）；查找靠直接坐标索引 `data[y,x]` 或 `is_ocean((x,y))`/`elevation_at` 等辅助（`world.py:400-675`）。“销毁”只有图层被重新赋值覆盖（setter 替换 Layer 对象，`:685-878`）；`biome` 用 `dtype=object` 存字符串（`simulations/biome.py:18-19`），无 `Biome` 实例池；唯一带“索引”结构的是 `World.random_land` 临时构造 `numpy.transpose(numpy.nonzero(land))` 的陆地索引表用于采样（`world.py:388-397`），以及 `astar` 的 `lid = y*width + x`（`astar.py:39-43,167`）。

**Q6：寻路/空间查询怎么做？复杂度与缓存如何？**
寻路由 `astar.PathFinder.find(height_map, source, destination)`（`astar.py:212-231`）完成：`height_map.flatten("C")` 交给 `SQMapHandler`（`:156-167,218-220`）；`Node{location,mCost,parent,score,lid}`（`:35-49`）；`AStar` 用三个 Python 列表 `on/o/c` 做 open/closed（`:59-63`），`_get_best_open_node` 每次线性扫描（`:65-73`），`_handle_node` 用 `o.index(lid)` 删除（`:91-116`），4 邻扩展（`:169-188`），启发为曼哈顿距离 `em_cost=|dx|+|dy|`，节点代价直接取高度图值并累加 `mCost`（`:190-199`），`find_path` 有 `counter > 10000` 保险丝（`:125-136`）。调用点只有 `erosion.river_flow` 的接地/跨图环绕路径（`erosion.py:216-218,256-268`）。空间查询：`World.tiles_around(pos, radius=1, predicate=None)` 每次生成 8 邻 Python 列表（`world.py:414-425`），被水文 `droplet` 每步调用（`hydrology.py:28`，标 TODO）；`findLowerElevation` 用半径 1..40 的同心圆逐圈扫描（`erosion.py:294-338`）；`in_circle(radius,cx,cy,x,y)` 平方距离判定（`:28-30`）；`erosion.river_flow` 的汇合检查是 `[ax,ay] in river` 逐条河线性查找（`:191-200`）。缓存只有古地图 `border_neighbours[6]/[9]/[r]` 对 `count_neighbours(borders, r)` 的字典缓存（`drawing_functions.py:383-386,529-530`）；没有四叉树/网格桶/距离场索引。

**Q7：世界如何生成、随机性/种子如何管理？**
生成管线见 Q1/Q2 与第 3 章 23 条算法清单：PyPlatec 板块→居中→8 octave 噪声→边界海洋化→BFS 海洋→分位 hill/mountain→海底平整→距陆海深→9 阶段气候/侵蚀/水文/群系/冰盖。种子：CLI 种子范围 `0..65535`，缺省随机并打印/命名（`cli/main.py:564-575`），生成前 `numpy.random.seed(seed)`（`:570`）；`generation.py:218-233` 由 `RandomState(w.seed)` 派生 100 个 int32 子种子并按冻结槽位分给 9 个模拟（注释要求 0.19.0 后不改映射，`:221`）；各模拟自建 `RandomState(seed)`（`temperature.py:34`、`precipitation.py:33`、`permeability.py:24`、`icecap.py:62`、`draw.py:389`、`drawing_functions.py:369`）。全局 RNG 仍被 `add_noise_to_elevation`（`plates.py:125-127`）、`World.random_land`（`world.py:395`）与未启用的 `_dynamic_draw_a_mountain`（`drawing_functions.py:326`）使用，`tests/simulation_test.py:22-50` 固定全局 RNG 序列断言水文后状态；PyPlatec 跨平台不一致（`tests/data/data_generator.py:7-9`）。

**Q8：存档/读档/版本迁移覆盖哪些状态、如何保持一致？**
覆盖：elevation+3 阈值、plates、ocean、sea_depth、biome（整数索引）、humidity（data+7 quantiles）、irrigation、permeability+2 阈值、watermap+3 阈值、precipitation+2 阈值、temperature+6 阈值、lake_map、river_map、icecap、generationData{seed,n_plates,ocean_level,step}（`World.proto:52-115`；`world.py:216-287`）；HDF5 同构（`hdf5_serialization.py:9-109`）。一致性机制：protobuf 首字段 magic `worldengine_tag`（`world.py:207-209`）由 `cli/main.py:196-255` 手写 varint 校验；biome 索引由排序注册表 + 测试锁定（`biome.py:271-284`；`tests/biome_test.py:35-110`）；序列化/反序列化往返测试逐层比较（`tests/serialization_test.py:19-31,34-55`，但 `World` 全等断言被注释 `:52`）。缺口：未保存 `temps/humids/gamma_curve/curve_offset/fade_borders`（`World.proto:44-49`；`hdf5_serialization.py:103-108`）；`worldengine_version` 写入（`world.py:220`）但未读取/无迁移分支（`:289-370`）；HDF5 读取函数名 `load_world_to_hdf5` 且未接入 CLI（`cli/main.py:247-255`）；biome 新类别会改索引，没有迁移器。

**Q9：最大性能瓶颈在哪、作者用什么手段解决（证据）？**
瓶颈是 Python 逐格/递归热路径（第 8.2 节表）：`erosion.river_sources` 全图沿流向累加（最坏 `O((WH)²)`，`erosion.py:140-172`）、`findLowerElevation` 半径 40 扫描（`:294-338`）、朴素 A*（open 线性扫描 + `o.index` + 10000 步上限，`astar.py:65-136`）、`hydrology.droplet` 递归 + 每步 `tiles_around` 列表（`hydrology.py:18-57`，`:28` TODO）、冰盖/生物群系双循环（`icecap.py:67-91`；`simulations/biome.py:20-114`）、绘图逐像素 `set_pixel`（`draw.py:510-530` 等；`image_io.py:176-214`）。作者手段：把噪声/温度/降水/湿度/灌溉核/海深后处理/抗锯齿改成 NumPy 向量化（`simplex.py:40-98`、`temperature.py:73-95`、`precipitation.py:49-107`、`humidity.py:20-23`、`irrigation.py:24-50`、`generation.py:187-193`、`common.py:84-156`）；用可分离 1D 卷积避免 SciPy（`common.py:80-82`）；`simplex.py` 用纯 NumPy float32 替换 `noise` C 扩展（`simplex.py:1-6`）；`anti_alias`/`count_neighbours` 复用；`CHANGELOG.md:3-4,7,14` 自述海深/水文/古地图/生成提速与“3 倍”但仓库无基准脚本；CLI 默认 512×512、可调 `--recursion_limit`（`cli/main.py:329-363`）；没有多线程/GPU。

**Q10：若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？**
(a) **生成后编辑**：直接改 `World.layers[...]` 的 NumPy 数组（例如 `world.layers["elevation"].data[y,x] += 5`），再调 `draw_*` 或 `protobuf_serialize`；但注意阈值（`elevation.thresholds`）与 ocean/biome 不会自动重算，需要重跑对应模拟（各 `Simulation().execute(world, seed)` 可直接调用，`is_applicable` 只是装饰）。 (b) **插入新生成阶段**：新写 `simulations/xxx.py` 的 `XxxSimulation.execute(world, seed)`，在 `generation.py:235-268` 中选依赖位置插入，子种子取 `sub_seeds[9..97]`（不可改 0..8 与 99 的既有映射，`generation.py:222-233`）；若需开关，在 `step.py` 加 flag 并在 `generate_world` 显式 `if`（不要只加 flag，`include_biome` 就是反例）。 (c) **改输出/新图**：在 `draw.py` 加 `draw_xxx(world,target)` 并注册到 `cli/main.py:701-710` 的开关或 `*_on_file`；若用 GUI，外部项目可复用不带 `_on_file` 的函数。 (d) **新 CLI 操作**：在 `cli/main.py:37` 的 `OPERATIONS` 白名单加名字，在 `:679-762` 加分支，复用 `load_world`（仅 protobuf）或 `World.open_protobuf`。 (e) **新存档图层**：`World.proto` 追加字段号 37+，改 `world.py` 序列化分支、`hdf5_serialization.py`、`tests/serialization_test.py`。 (f) **新物种/群系**：走 `Biome` 元类 + 颜色表 + 分类表 + 索引测试（见 Q3）。 (g) **不要走的路**：`is_applicable` 自动调度未接线（全仓库无调用）、`Step.plates()` 不可信、`permeability` 状图层无消费者——扩展前先接调度或删死代码以免被误导。

**自测结论**：WorldEngine 是一个“**离线管线式世界生成库**”，精华集中在（a）分阶段独立子种子与分位阈值思想、（b）温度/降水/Holdridge/河流/水文/海冰的可复现近似公式、（c）干净的 2D 图层容器与 protobuf/HDF5 存档、（d）不依赖 PIL 的卫星图与古地图程序化绘制、（e）blessed 图像 + RNG/噪声金值测试。其短板是文档夸大（雨影）、半成品开关（`Step.plates`）、未使用的 `permeability`/`is_applicable`、Python 逐格性能、参数持久化不完整与跨平台不可复现。对自研 WorldBox-like，建议把它定位为“开档前地形/气候生成器 + 2D 渲染参考”，管线、分位气候、Holdridge、河流/水量、存档与测试策略均可迁移，但运行时模拟、实体 AI 与文明系统必须另行设计。
