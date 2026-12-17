# Agent Note: 气候管线参数路由、子种子表与全局 RNG 的隐性依赖

Status: implemented

## Problem

WorldEngine 的「同 seed 同世界」承诺依赖三条隐式链路：子种子表（`generation.py:218-233`）、各 stage 对 `seed` 的实际使用情况，以及混入全局 `numpy.random` 的两个函数（`add_noise_to_elevation` 的 base 与 `world.random_land`）。同时，参数 `ocean_level` 在 `world_gen` 中看似贯通，实际没有传到海平面计算。这些点分散在 6 个文件，文档与 CLI 帮助都未说明，容易被误认为「所有 stage 都由 seed 决定」或「`--ocean_level` 可改变海陆比例」。

## Decision

按源码实际路由记录如下，不修改代码：

- **子种子表**：`rng = RandomState(w.seed); sub_seeds = rng.randint(0, int32.max, size=100)`（`generation.py:218-233`）。槽位：Precipitation 0、Erosion 1、Watermap 2、Irrigation 3、Temperature 4、Humidity 5、Permeability 6、Biome 7、Icecap 8、`""` 为 99。映射顺序与执行顺序不同（Temperature 先执行但用槽 4），且 0.19.0 后禁止重排（注释 `:221`）。
- **实际使用 seed 的 stage**：Temperature（base/日距/倾角，`temperature.py:34-35,61-66`）、Precipitation（base，`precipitation.py:33-34`）、Permeability（base，`permeability.py:24-25`）、Icecap（`RandomState(seed).rand()`，`icecap.py:62,89`）。Erosion 不用（`erosion.py:37`）；Watermap 只 `assert seed is not None` 后用全局 RNG（`hydrology.py:11-14,67`）；Irrigation/Humidity/Biome 不用 seed（Humidity/Biome 仅 assert）。
- **全局 RNG 序列**：CLI `numpy.random.seed(seed)`（`cli/main.py:570`，未给 `-s` 时先在第 569 行抽一次 `randint(0, 65535)` 选 seed）→ `add_noise_to_elevation(world, numpy.random.randint(0,4096))`（`plates.py:125-127`，1 次）→ Watermap 的 `world.random_land(20000)`（`world.py:394-396`，20000 次 `randint`）。库调用方不播种全局 RNG 时，同 `world.seed` 不可复现（`tests/data/data_generator.py:6-8,17-20` 明确提示，`tests/simulation_test.py:22-50` 以 RNG 锁 98/59 与数值锁住这一序列）。
- **`ocean_level` 断点**：`world_gen` 把 `ocean_level` 写入 `GenerationParameters`（`plates.py:81`），但 `generate_plates_simulation(seed,width,height,num_plates=…)` 调用处（`plates.py:75`）不含它（C 库 `sea_level` 固定默认 0.65，`plates.py:25`）；随后 `initialize_ocean_and_thresholds(world)`（`plates.py:136`）无参，使用默认 `ocean_level=1.0`（`generation.py:103`）。`--ocean_level` 仅进 `world.ocean_level` 元数据与 `generationData.ocean_level`。
- **`Step` 路由**：`Step.plates()` 与 `Step.full()` 都把 `include_precipitations/erosion/biome` 置 True（`step.py:42-50`）；`generate_world` 只检查 `include_precipitations`（`:212-213`）与 `include_erosion`（`:239-240`），`include_biome`/`include_plates` 从未在生成链中读取；`is_applicable()` 从未调用。

## Alternatives considered

- **彻底局部 RNG**：用 `SeedSequence(seed).spawn(stages)` 或命名派生替代全局 RNG，能消除隐式依赖；但会改变所有旧种子的 `add_noise_to_elevation` base 与雨滴起点，破坏现有黄金测试与兼容性。可在新版本 schema 中开启。
- **修 `ocean_level` 贯通**：把 `ocean_level` 传进 `initialize_ocean_and_thresholds` 并让 PyPlatec `sea_level` 与之对齐；会改变所有非默认 `--ocean_level` 调用的结果，且需决定 PyPlatec 0.65 与 world 1.0 的量纲换算；当前保留元数据语义，只在文档中记录。
- **保持现状**：作为专项探针不改代码；把路由表、RNG 序列与断点写进文档与 Agent Note，供后续修复/迁移时参考。

## Consequences

- 相同 `world.seed` 的两个库调用可能得到不同世界，除非调用方先 `numpy.random.seed(seed)`；CLI 可复现，但复现性依赖 `numpy.random` 的实现稳定。
- 只重排/替换一个 stage 的 seed 槽或修改 `add_noise_to_elevation`/`random_land` 的调用次数，都会让所有旧种子世界变化；`generation.py:221` 的兼容性注释明确把它列为契约。
- `--ocean_level` 不改变海陆比例/generate 结果；`Step("plates")` 实际跑完整 9 阶段；`include_biome=False` 仍会生成 biome 层，只是 CLI 不画 `_biome.png`。
- Temperature 的 `distance_to_sun` 虽是随机抽样，但对分位带/群系/冰盖无影响（所有阈值按分位求得，全局正缩放相消），只有绝对温度值/灰度图/散点图受影响 `[推断]`。

## Verification

- 静态：`generation.py:218-233,235-268`；`hydrology.py:11-14,67`；`world.py:394-396`；`plates.py:75,136`；`generation.py:103`；`step.py:42-50`。
- 运行检查：两次直接调用 `world_gen(...)`（不调用 `numpy.random.seed`）比较 `layers["elevation"]` 应不同；在调用前加 `numpy.random.seed(seed)` 后应相同；对比 `Step.get_by_name("plates").__dict__` 与 `Step.full().__dict__` 应相等。
- 用不同 `--ocean_level` 生成同 seed 世界，比较 `layers["ocean"].data` 与 `elevation` 阈值应相同（当前实现下）`[推断]`。
