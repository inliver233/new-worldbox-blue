# Agent Note: Irrigation 恒为零与湿度核退化为降水/4

Status: implemented

## Problem

`IrrigationSimulation` 的意图是让海洋水汽影响近岸湿度：它遍历全图，对每个海洋格读取 `world.layers["watermap"].data[y, x]`，按距离衰减核累加到 21×21 邻域（`worldengine/simulations/irrigation.py:36-50`）。但 `WatermapSimulation` 的雨滴只在陆地格写入 `_watermap`：起点来自 `random_land`（只采陆地，`worldengine/model/world.py:383-398`），递归目标在 `worldengine/simulations/hydrology.py:48` 显式排除海洋，终点沉积 `:57` 也只发生在陆地路径上。结果是 `watermap[ocean]` 恒为 0，`IrrigationSimulation` 读到的永远是 0，整个 `irrigation` 图层恒为零；随后 `HumiditySimulation` 计算 `(precipitation*1.0 - irrigation*3)/4`（`worldengine/simulations/humidity.py:20-23`）实际等于 `precipitation/4`。

## Decision

把这一「镜像过滤」缺陷记录为当前实现的真实行为：**灌溉阶段是空操作，湿度 8 级分位轴在数学上等价于降水的分位轴（阈值缩小 4 倍）**。推理链：

1. `_watermap_data = numpy.zeros((H,W))`（`hydrology.py:59`）；
2. 所有起点为陆地（`hydrology.py:67,72`）；所有写入路径带 `not world.is_ocean(p)` 守卫（`:48`）或在陆地上执行（`:57`）；
3. 因此海洋格 `watermap == 0.0`；
4. `IrrigationSimulation` 只对海洋中心格取 `watermap[y,x]`（`irrigation.py:36,48-50`），故 `values ≡ 0`；
5. `humidity = P/4`，`find_threshold_f(P/4, q, ocean) = find_threshold_f(P, q, ocean)/4`（正缩放保序），`is_humidity_*` 比较等价于对降水做同样分位切分。

同时记录两个次级问题：即使修复写入路径，`humidity.py:20-23` 里的 `- irrigation*3` 符号也会让「近海/高灌溉」湿度更低，语义与直觉相反；该阶段对每个海洋格做 21×21 切片开销约 `O(#ocean×441)`，结果却是全零。

## Alternatives considered

- **修 `hydrology`：让雨滴在海洋格也沉积**，使 `IrrigationSimulation` 能读到海水累计量。改动小，但会让 `watermap` 海洋格被 20000 滴填充、干扰现有阈值（阈值用 ocean 掩码，只算陆地）与测试锁定的 `watermap` 数值，且仍保留 `-3*I` 的符号问题。
- **重定义灌溉为「距水距离」**：用距离变换计算每个陆地格到海洋/湖泊的距离，按 `exp(-d/d0)` 衰减，再与降水按正权重合成湿度。更贴近「水汽向内陆衰减」的意图，但这是一次行为变更，需同时更新 `humidity` 分位阈值、群系分布与金标图。
- **删除灌溉与湿度层，直接把降水分位作为 Holdridge 湿度轴**：最小实现、与当前等价行为一致；但会破坏 `World.proto`/HDF5 的可选字段与 `draw_precipitation` 对 humidity 的依赖，且失去未来扩展点。
- **保持现状不动**：符合「不改动主报告/不改代码」的探针任务边界；但需在文档中明确 README 与 `manual/biomes.rst` 对湿度/灌溉的暗示不可信。

## Consequences

- 当前所有世界的群系湿度轴只由降水分位决定，`humids` 默认七个切分点的带占比（superarid 5.9%、perarid 16.3%、arid 27.1%、semiarid 27.1%、subhumid 16.3%、humid 5.9%、perhumid 1.2%、superhumid 0.2%）直接就是降水分位带占比。
- `irrigation` 图层在 `.world` 与 HDF5 中仍占一份 `W×H` float 存储（protobuf 字段 15、HDF5 `irrigation`），但永远全 0。
- 若后续按 Alternatives 修复，必须同时改 `humidity.py` 的符号/权重并重跑群系/散布图/古地图测试，否则 `humidity` 与 `biome` 会与旧种子彻底不兼容。
- `draw_precipitation` 的彩色模式实际画湿度（`worldengine/draw.py:545,563-578`）；由于 `H=P/4` 它目前与降水图等价，修复灌溉后该图将不再是降水图，需同步修正绘图。

## Verification

- 静态链：`hydrology.py:48-57`（只写陆地）、`irrigation.py:36-50`（只读海洋）、`humidity.py:20-23`（`-3*I`）。
- 建议运行断言：生成 full 世界后检查 `not numpy.any(w.layers["irrigation"].data)` 且 `numpy.allclose(w.layers["humidity"].data, w.layers["precipitation"].data/4)`；或对 `IrrigationSimulation._calculate` 传入 `watermap` 海洋格全 0 的 mock 世界，验证输出全 0。
- 相关测试：`tests/simulation_test.py:22-50` 只锁 `WatermapSimulation` 的 RNG/数值，未覆盖 irrigation/humidity 语义。
