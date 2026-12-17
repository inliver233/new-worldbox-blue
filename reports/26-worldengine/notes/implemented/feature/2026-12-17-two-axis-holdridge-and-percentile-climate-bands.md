# Agent Note: 两轴 Holdridge 生命带与分位阈值气候分级

Status: implemented

## Problem

项目需要在不同板块种子、地图尺寸和气候参数下生成视觉与生态上都合理的生物群系分布。直接给温度/湿度设绝对阈值会随高度图分布漂移，还难以让用户通过参数控制“极地占多少、沙漠占多少”；而完整气候分类（如 Koppen）依赖季节与天气模拟，引擎没有季节系统（`manual/biomes.rst:19,35`）。此外，生物群系需要稳定的命名与序列化索引供 protobuf/HDF5 与下游读取，不能把分类逻辑散落在各处。

## Decision

生态分类是**两轴 Holdridge 生命带 + 基于陆地分位数的温度/湿度分级 + 元类注册的生物群系类表**，只依赖年均温度与年均湿度（无量纲）。

- **分位阈值工具**：`find_threshold_f(map_data, land_perc, ocean=None, max=1000.0, mindist=0.005)`（`worldengine/simulations/basic.py:47-85`）用掩码数组二分搜索；`count(e) = numpy.ma.masked_less_equal(mask, e).count()` 统计严格大于阈值的未掩码格，返回使比例 `land_perc` 的陆地高于该值的阈值。`find_threshold`（整型 0..255 版本）保留但未被使用（`basic.py:4-44`）。
- **温度带**：`TemperatureSimulation.execute` 对陆地计算 `t_th = [("polar", find_threshold_f(t, world.temps[0], ocean)), ..., ("tropical", None)]`（`simulations/temperature.py:18-26`），默认 `temps=[0.874,0.765,0.594,0.439,0.366,0.124]`（`model/world.py:87`）；CLI `--temps` 文档值为 `.126/.235/.406/.561/.634/.876`，传入时按 `1 - float(v)` 翻转（`cli/main.py:603-607`），与 manual “12.6% 陆地 Polar” 的说明一致（`manual/biomes.rst:41`）。`World.is_temperature_polar` 等用 `< th` / `>= th` 比较（`world.py:508-553`）。
- **湿度级**：`HumiditySimulation._calculate` 先合成 `data = (precipitation * 1.0 - irrigation * 3) / (1.0 + 3)`（`simulations/humidity.py:17-23`，注意 irrigation 为减号），再按 `humids=[0.941,0.778,0.507,0.236,0.073,0.014,0.002]`（`world.py:88`）用 `find_threshold_f` 生成 `quantiles["87","75","62","50","37","25","12"]`（`humidity.py:28-35`）。`World.is_humidity_superarid` 到 `superhumid` 用 `quantiles[...]` 比较（`world.py:576-628`），共 8 级。
- **Holdridge 查表**：`BiomeSimulation.execute(world, seed)`（`simulations/biome.py:10-116`）遍历每格：海洋→`"ocean"`；否则按 `polar → alpine → boreal → cool → warm → subtropical → tropical` 选择温度带，再在带内按湿度从干到湿的 `if/elif` 链映射为群系名：
  - polar：`superarid→polar desert`，其余→`ice`；
  - alpine：`subpolar dry tundra / moist tundra / wet tundra / rain tundra`（按 superarid/perarid/arid/其余）；
  - boreal：`boreal desert / dry scrub / moist forest / wet forest / rain forest`；
  - cool：`cool temperate desert / desert scrub / steppe / moist forest / wet forest / rain forest`；
  - warm：`warm temperate desert / desert scrub / thorn scrub / dry forest / moist forest / wet forest / rain forest`；
  - subtropical：`subtropical desert / desert scrub / thorn woodland / dry forest / moist forest / wet forest / rain forest`；
  - tropical：`tropical desert / desert scrub / thorn woodland / very dry forest / dry forest / moist forest / wet forest / rain forest`；
  - 全不匹配→`"bare rock"`（`:111`）。
  结果写入 `world.biome`（`numpy.zeros(..., dtype=object)`，源码注明内存较贵，`:18-19`），并统计 `biome_cm` 计数返回。
- **注册与索引**：`_BiomeMetaclass` 在类定义期把 `Biome` 子类按 `_un_camelize` 名称登记到 `_BiomeMetaclass.biomes`（`worldengine/biome.py:8-22`）；`Biome.by_name / all_names / name()`（`:25-38`）。`biome.py:102-264` 定义 41 个 `Biome` 子类（`Ocean`、`Sea` + 39 个陆地群系）与 13 个 `BiomeGroup` 子类（`:41-99`），并用多继承把群系归组（如 `PolarDesert(Biome, Iceland)`）。`biome_name_to_index/​biome_index_to_name` 使用 `sorted(_BiomeMetaclass.biomes.keys())`（`:271-284`），供 protobuf/HDF5 存整数索引。

## Alternatives considered

- **Koppen 气候分类**：分类更被认可，但需要季节降水/气温预测；manual 明确说明引擎没有季节天气模拟，温湿度只是年均值，因此放弃（`manual/biomes.rst:19,35`）。要引入 Koppen 必须先加季节循环与天气系统，成本远超收益。
- **完整三轴 Holdridge（加入潜在蒸腾/生物温度第三轴）**：更贴近原始模型，但现引擎没有辐射/蒸腾数据，第三轴只能由温度与降水伪算，重复计算且无法验证；manual 说明“only concerns itself with the temperature and precipitation axes”（`biomes.rst:11`），因此采用二维查表。
- **绝对温度/湿度阈值（或统一固定分位）**：绝对阈值在噪声/板块随机下会让极地或沙漠消失；固定分位不如“默认分位 + 用户可调 `--temps/--humidity` + gamma 曲线”灵活。当前实现让默认分布像地球（manual `:4,39-43`），但保留“钟形”分位（`humidity.py:25-26` 注释：原本均匀 12.5% 各档，改钟形效果更好）。
- **把生物群系写成纯数据表（JSON/CSV）并用普通函数查表**：更易改，但项目已有元类+类层次来表达群组（供古地图按 `BiomeGroup` 画图案，`drawing_functions.py:79-98`），且 `Biome.by_name` 返回对象供 `world.biome_at` 与 `is_iceland` 使用（`world.py:660-672`）。因此保留 OOP 注册表，分类规则仍硬编码在 `if/elif`。

## Consequences

- **收益**：任意种子/尺寸下都能得到比例受控的 39 类陆地群系；用户只调 6+7 个分位与 2 个曲线参数即可得到不同气候行星；元类注册让新群系定义即注册，多继承同时表达“生态身份 + 古地图图案群组”；名称↔索引测试锁定（`tests/biome_test.py:35-110`）保证存档索引稳定；`manual/biomes.rst` 给出较完整使用说明。
- **代价与已知上限**：源码 `"bare rock"` 没有对应 `Biome` 类，若温度/湿度判定全部落空会在 `biome_name_to_index`（protobuf 写，`world.py:245`）或 `draw_biome`（`draw.py:639`）抛异常；`Sea` 类从不被 `BiomeSimulation` 产出，仅为颜色/名称集合对齐存在（`tests/draw_test.py:79-80` 断言 `_biome_colors` 键等于 `all_names()`）；`humids` 键名方向与百分位相反（`"87"` 实为约 5.9 百分位，`humidity.py:28-35`），且 `humidity` 公式对 `irrigation` 取减号，物理语义与“近海更湿”相反或需重新标定；`biome` 用 `object` 字符串数组，内存与读写都慢；新增群系会改变排序索引，无迁移器；`cm = {}` 永远为空（`simulations/biome.py:16`）；没有季节/气候变化，群系是静态年均结果。
- **重访信号**：若需要季节/气候变化、农业/植被生长模拟、或大量自定义物种/群系，应把 `HOLDRIDGE` 二维表外置为数据文件、用 `uint8/uint16` 枚举存 biome 并保留“名称→稳定 id”显式表，同时修正湿度键名方向与 irrigation 符号。

## Verification

- `tests/biome_test.py:35-110` 逐项断言 0..40 的名称索引金值；`:128-131` 的 `test_locate_biomes` 只调用 `BiomeSimulation().execute(w, 28070)` 并标 `# TODO: do something to the result`（无断言）。
- `manual/biomes.rst:11-43` 说明二维 Holdridge、分位含义与默认值；`cli/main.py:603-619` 的 `1 - float(v)` 转换与 `world.py:87-88` 默认值可交叉验证分位方向。
- `rg -n "bare rock|class Sea|cm = \\{\\}" worldengine` 可复核上述缺口。
