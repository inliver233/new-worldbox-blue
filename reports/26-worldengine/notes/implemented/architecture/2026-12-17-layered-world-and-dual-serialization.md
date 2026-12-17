# Agent Note: World.layers 图层字典与 protobuf/HDF5 双格式存档

Status: implemented

## Problem

世界生成产生十几种二维数据：高程、板块、海洋掩码、海深、温度、降水、河流、湖泊、水量、灌溉、湿度、渗透率、生物群系、冰盖。它们尺寸相同但 dtype 和语义不同（浮点标量、布尔、uint16 索引、对象字符串），还各自带有分类阈值或分位字典。下游（渲染、`ancient_map`、Python/Java 读取者、后续模拟）需要一个自描述、可稳定序列化且能按生成步骤裁剪字段的世界状态容器。如果数据与阈值分开或格式随阶段变化，读档后就得重算阈值，且跨语言读取会非常脆弱。

## Decision

世界状态是一个以**图层名 → `Layer` 实例**为条目的字典 `World.layers`（`worldengine/model/world.py:102`），图层统一为 `(height, width)` 的 NumPy 数组，访问约定 `[y, x]`；分类信息随图层一起存放并由专门子类包装：

- `Layer(data)`：`plates`（uint16）、`ocean`（bool）、`sea_depth`、`irrigation`、`river_map`、`lake_map`、`icecap`、`biome`（`dtype=object` 存 Python 字符串）。`world.py:35-49`。
- `LayerWithThresholds(data, thresholds)`：`thresholds` 是有序 `list[(name, value|None)]`（`elevation` 的 sea/plain/hill/mountain、`temperature` 的 7 项、`precipitation` 的 low/med、`permeability` 的 low/med）或 `dict[str,float]`（`watermap` 的 creek/river/main river）；`world.py:52-61`、`generation.py:114`、`temperature.py:18-26`、`hydrology.py:76-79`。
- `LayerWithQuantiles(data, quantiles)`：`humidity` 专用，`quantiles` 为 `dict[str,float]`，键是 `"12","25","37","50","62","75","87"`（`world.py:64-73`、`humidity.py:28-35`）。
- `World` 还保存 `name/size/seed/generation_params/temps/humids/gamma_curve/curve_offset`，以及 `# Deprecated` 的扁平 `width/height/n_plates/step/ocean_level`（`world.py:81-110`）。每个 property setter 校验 `data.shape == (height, width)` 并包裹对应 Layer（`world.py:685-878`）；`has_*()` 以 `'<key>' in self.layers` 判断阶段产物是否存在（`:884-915`）。
- **默认存档 protobuf**：`World.protobuf_serialize()`（`world.py:131-137`）→ `_to_protobuf_world()`（`:216-287`）写 schema `worldengine/World.proto`（proto2，字段 1–36）：`worldengine_tag`（“Woen” 打包）、`worldengine_version`（major/minor/patch 打包）、name/width/height、`heightMapData`+3 阈值、`plates`、`ocean`、`sea_depth`、可选字段 `biome`（排序后名称索引）、`humidity`（data+7 quantiles）、`irrigation`、`permeabilityData`+2 阈值、`watermapData`+3 阈值、`precipitationData`+2 阈值、`temperatureData`+6 阈值、`generationData{seed,n_plates,ocean_level,step}`、`lakemap`、`rivermap`、`icecap`（`World.proto:52-115`）。矩阵以 `repeated Row rows`（行内 `repeated cells`）存储；写入逐行 `row.tolist()`，biome 用 `numpy.vectorize(biome_name_to_index)`（`world.py:245`），读出逐格 Python 列表再转 `numpy.array`（`:182-192`）。
- **可选 HDF5**：`save_world_to_hdf5` 用 `h5py.File(..., libver="latest", mode="w")`，以 `general`、`elevation/data+thresholds`、`plates`、`ocean`、`sea_depth`、`biome`、`humidity/{data,quantiles}`、`irrigation`、`permeability/{data,thresholds}`、`watermap`、`precipitation`、`temperature`、`icecap`、`lake_map`、`river_map`、`generation_params` 组织，数组用 `write_direct`（`worldengine/hdf5_serialization.py:9-109`）；读取函数为 `load_world_to_hdf5`（`:123-227`）。
- **加载侧**：CLI `load_world(filename)` 手写 varint 读取首字段并校验 `worldengine_tag`，只支持 protobuf（`cli/main.py:196-255`）；`--hdf5` 仅在保存时生效（`:579-581`；HDF5 可用性由 import 成功决定，`:28-33,544-545`）。跨语言方面，README 指向 WorldEngine-Java 读 `.world`（`README.md:40-42`）。

## Alternatives considered

- **pickle 序列化**：实现最简单、可直接保存任意 Python 对象与 numpy 数组；但 0.19 已移除 pickle 读写（`CHANGELOG.md:19`），因为它绑定 Python/NumPy 版本、不安全且 Java 等语言无法读取，不能满足 README `:40-42` 的跨语言互操作。本仓库现只保留 protobuf 与 HDF5。
- **纯 JSON/CSV 或每层独立图片**：可读性好但文件体积大、浮点精度/行内结构低效，且会丢失 thresholds/quantiles 与 dtype 元数据；protobuf 的二进制行结构和 HDF5 的 dataset 更适合这种行列矩阵，故未采用。
- **跳过阈值/分位持久化、读档后重算**：能减少字段数，但重算需要完整重跑分位搜索且自定义 `--temps/--humids` 不在文件里，读档结果会漂移；选择把阈值/分位随数据写入字段（`World.proto:52-115`）。注意源码对此执行得不完整：气候超参数本身仍未被写入。

## Consequences

- **收益**：图层字典让阶段可以按名新增/覆盖数据而无需改 World 类结构；阈值和分位随数据行走，读档后 `is_temperature_*`、`is_humidity_*`、`is_mountain` 等查询可立即使用；protobuf 有显式字段号与 optional 字段，旧 `.world` 在缺失新字段时能按 `if p_world.xxx.rows` 分支加载（`world.py:320-368`）；HDF5 为科学计算/多语言读取提供第二出口。
- **代价与已知上限**：`generationData` 只有 seed/n_plates/ocean_level/step（`World.proto:44-49`，HDF5 `:103-108`），`temps/humids/gamma_curve/curve_offset/fade_borders` 均丢失，读档构造 `World` 时回落到默认值（`world.py:291-300`），因此 README `:359` 的“保存生成参数以重现世界”只对默认参数成立；`worldengine_version` 只写不读、无迁移逻辑（`world.py:220,289-370`）；HDF5 读取未接 CLI 且函数名语义反向；`watermap.thresholds` 为 dict 却被 `LayerWithThresholds` 包装（类型不纯）；`biome` 用 `object` 数组存字符串且索引由排序名决定（`biome.py:271-284`），新增群系会改变索引并破坏旧档（测试 `tests/biome_test.py:35-110` 只是把索引锁死，并无迁移）；protobuf 逐格读取/写入是 `O(W·H)` Python 调用，512² 以上存档/读档偏慢；所有矩阵是未压缩的 repeated 单元，文件体积随 W×H×层数线性增长。
- **重访信号**：需要支持非默认气候参数重放、新增群系/图层导致索引变化、或支持大于 2048² 世界时，应先补全 `GenerationData`（含 temps/humids/gamma/fade_borders）与显式 `schema_version` 迁移表，把 biome 改为 `uint16` 数组并保留名称表，同时用批量数组 API 改写矩阵读写。

## Verification

- `tests/serialization_test.py:19-31` 用 `world_gen(32,16)` 做 protobuf 往返并逐层比较（`assertEqual(w.layers[layer], ...)`），`:34-55` 做 HDF5 往返；但 `:52` 的 `# self.assertEqual(w, unserialized)` 被注释，整对象相等未验证。
- `tests/biome_test.py:35-110` 逐项断言 `biome_name_to_index`/`biome_index_to_name` 0..40；`tests/generation_test.py:43-201` 用固定 11×11 矩阵锁定海深。
- `rg -n "GenerationData|generation_params" worldengine` 可核对 `World.proto:44-49` 与 `hdf5_serialization.py:103-108` 的字段只有四项。
