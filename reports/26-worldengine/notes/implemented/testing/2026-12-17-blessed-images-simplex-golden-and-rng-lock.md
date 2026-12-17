# Agent Note: 用 blessed 图像、噪声金值与 RNG 序列锁住生成结果

Status: implemented

## Problem

WorldEngine 的输出是随机生成器（板块种子 + 多级噪声 + 随机雨滴 + 概率冰盖）叠加上百个浮点运算与像素配色，任何一处改动（NumPy 版本、浮点写法、循环顺序、RNG 调用次数、颜色常量）都可能让结果发生肉眼可见或难以察觉的变化。如果测试只断言“不崩溃”，重构绘图或重写水文时无法知道是否改变了已发布世界的视觉与存档兼容性；同时 PyPlatec 在不同平台结果不一致，现场生成 300×200 世界的测试无法跨平台稳定。项目需要可机械验证的“行为冻结”测试。

## Decision

测试采用**四类冻结策略**，配合 `tests/*_test.py` 的 unittest 风格与 `pytest` 入口（`pyproject.toml:83-87`）：

1. **blessed 图像逐像素回归**：`tests/blessed_images/generated_blessed_images.py:29-51` 用固定的 `seed_28070.world`（位于外部 `worldengine-data` 仓库）生成 13 张参考图（simple_elevation / elevation shadow & no_shadow / riversmap / grayscale_heightmap / ocean / precipitation / world / temperature / biome / scatter / satellite / ancientmap factor 3 / rivers factor 2）。`tests/draw_test.py:50-76` 的 `_assert_img_equal` 用 `PNGReader` 读 blessed 图并与绘制结果 `numpy` 数组逐元素比较（`cmp_array = blessed_img.array != drawn_image.array`），有任何差异即定位首个差异坐标并失败。覆盖 14 个 `test_draw_*`（`draw_test.py:79-175`）与 `tests/drawing_functions_test.py:17-35` 的 ancient map/rivers/gradient。
2. **纯函数数值金值**：`tests/simplex_test.py:1-10` 的 `GOLDEN` 表保存旧 `noise` C 扩展（1.2.2）的 2D simplex 输出，`TOLERANCE = 1e-6`；`:209-240` 逐项比对 `snoise2`，并断言数组输入与标量一致、输出有限且 `max(|v|) <= 1.0`、octaves<=0 抛 `ValueError`。`simplex.py:1-6` 说明移植保持 float32 逐位兼容。
3. **RNG 序列与确定性锁定**：`tests/simulation_test.py:9-50` 自述只测试“watermap 是否把 RNG 留在旧实现会留下的状态”，固定 `numpy.random.seed(12345)`、16×8 网格，先断言 `numpy.random.randint(0,100)==98`，运行 `_watermap(w, 200)` 后断言 `randint(0,100)==59`，并断言两个格值。`tests/biome_test.py:35-110` 逐项断言 41 个生物群系名称↔索引（0..40）永不变化；`tests/generation_test.py:43-201` 用 11×11 单岛期望矩阵锁定 `sea_depth`。
4. **离线固定世界规避平台差异**：`tests/data/data_generator.py:7-9` 注明“plate 模拟不在所有平台给出相同结果，所以测试应有公共数据而不是现场生成”；`world_gen` 测试在 Windows 上以 `PyPlatec has known issues on Windows` 跳过（`tests/generation_test.py:15`、`tests/cli_test.py:43,71,108`）。`tests/generation_test.py:19` 的“不爆炸”测试用 `world_gen("Dummy", 32, 16, 1, step=Step.get_by_name("full"))`；`:34-41` 另测 `center_land` 后边界平均高程不升。

## Alternatives considered

- **只写“冒烟测试”（运行不抛异常）**：成本最低，但无法防止颜色/群系/河网/存档索引的静默变化；项目已有可用的 blessed 数据与固定种子，升级为逐像素比较的收益明显高于维护成本，因此采用 blessed 图像。
- **在线生成回归世界（现场 `world_gen` 后比较）**：无需维护第二仓库的 `.world` 文件，但 PyPlatec 跨平台结果不一致、生成耗时大且 512² 不现实，测试会被平台差异淹没；选择从 `worldengine-data` 读取固定 `.world` 与参考图（CI 额外 checkout 该仓库，`.github/workflows/ci.yml`）。
- **容差比较（近似像素/RMSE）**：可减少不同 NumPy/PNG 库或 float 实现导致的误报，但会放过小幅但语义上不想要的改动（例如颜色变化、群系边界位移）；当前采用严格相等 + 仅对噪声金值用 `1e-6` 容差。
- **把 RNG 实现细节当黑盒、不做序列断言**：会让 `droplet` 的采样数/调用顺序改变时无人察觉，破坏旧种子世界的兼容；因此专门加 `test_watermap_rng_stability` 并在注释中写明“若将来要更正确的实现可以改，但会破坏兼容”。

## Consequences

- **收益**：任何对绘图、噪声、海深、水文、biome 索引的无意改动都会被像素/数值/断言捕获；明确的“冻结契约”（索引表、RNG 序列、种子槽位）让后续重构知道哪些兼容性不能碰；`simplex.py` 的移植可用金值表证明与 C 库一致。
- **代价与已知上限**：blessed 测试依赖外部 `worldengine-data` 仓库（测试 setUp 直接 `assertTrue(os.path.isdir(...))`，`tests/draw_test.py:24-30`），本地不 clone 该仓库则全部失败；严格逐像素比较对 NumPy 版本、PNG 编码/解码、浮点实现的差异敏感，可能出现与逻辑无关的失败 `[推断]`；Windows 跳过所有会生成世界的测试，核心管线回归覆盖不足；`tests/serialization_test.py:52` 的 `assertEqual(w, unserialized)` 被注释、`tests/biome_test.py:128-131` 的 `BiomeSimulation` 仅调用不断言、`tests/simulation_test.py:9-21` 自述不验证算法正确性；没有性能基准测试，CHANGELOG 的提速说法无回归保护。
- **重访信号**：若切换到不同的浮点/PNG 实现、支持新平台或把 `worldengine-data` 合并进主仓，应把严格像素比较改为“分层哈希快照 + 受控容差”，并为 `world_gen` 增加跨平台可运行的纯 NumPy 子集测试（可在无 PyPlatec 时用固定高程输入）；若要重构水文/侵蚀，应先决定是否继续保持旧 RNG 序列，再同步更新金值与 blessed 图。

## Verification

- 测试清单：`tests/draw_test.py:79-175` 14 个绘制测试；`tests/simplex_test.py:209-240` 4 个噪声测试；`tests/simulation_test.py:22-79` 3 个水文/采样测试；`tests/biome_test.py:35-131` 5 个群系测试；`tests/generation_test.py:15-201` 3 个生成测试；`tests/serialization_test.py:19-55` 2 个往返测试；合计 49 个 `def test_*`。
- `rg -n "windows|win32|skipif" tests` 可核对 Windows 跳过标记；`rg -n "TODO|FIXME" tests` 可核对测试侧遗留（如 `tests/biome_test.py:130`、`tests/drawing_functions_test.py:22`、`tests/serialization_test.py:52`）。
