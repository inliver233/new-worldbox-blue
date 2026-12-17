# Agent Note: 离线分阶段生成管线与冻结子种子表

Status: implemented

## Problem

WorldEngine 是一次性生成整颗行星的离线工具，不是带 tick 的实时模拟器。生成过程由板块、温度、降水、侵蚀、水文、灌溉、湿度、渗透率、生物群系、冰盖等多个数值阶段组成。若不显式规定阶段顺序与随机流归属，结果会随代码重排、新增阶段或库调用方是否设置全局种子而漂移，“同一种子生成同一世界”的承诺就无法维持；同时下游（存档、`ancient_map`、`civs` 类项目）依赖图层顺序和字段稳定。仓库需要一套让阶段可独立演化、种子可被版本锁定的调度结构。

## Decision

生成调度采用**硬编码顺序的离线管线 + 每阶段固定子种子槽位**，没有通用调度器、事件队列或 tick 循环。

- 入口 `plates.world_gen`（`worldengine/plates.py:92-141`）先调 `_plates_simulation`（`:61-89`）→ `generate_plates_simulation`（`:21-58`）：`platec.create(seed,width,height,sea_level=0.65,erosion_period=60,folding_ratio=0.02,aggr_overlap_abs=1000000,aggr_overlap_rel=0.33,cycle_count=2,num_plates=10)`，循环 `while platec.is_finished(p)==0: platec.step(p)`，取 `get_heightmap`/`get_platesmap`（`plates.py:36-54`）。唯一的迭代循环在这一外部 C 扩展里。
- 预处理固定为六步：`center_land`（`generation.py:22-44`）→ `add_noise_to_elevation`（`:68-74`）→ 可选 `place_oceans_at_map_borders`（`:47-65`）→ `initialize_ocean_and_thresholds`（`:103-118`，内部 `fill_ocean`、`find_threshold_f`、`harmonize_ocean`、`sea_depth`）→ `generate_world`（`generation.py:208-270`）。
- 后段 9 个阶段在 `generate_world` 中按依赖顺序写死调用：Temperature（`generation.py:235`）→ Precipitation（`:237`）→ 若 `not step.include_erosion` 返回（`:239-240`）→ Erosion（`:241`）→ Watermap（`:245`）→ Irrigation（`:248`）→ Humidity（`:249`）→ Permeability（`:251`）→ Biome（`:253`）→ Icecap（`:268`）。各阶段为 `XxxSimulation().execute(world, seed)`，原地修改 `world.layers` 或写入新 Layer，返回 `World` 或计数。
- 种子管理：`generate_world` 用 `rng = numpy.random.RandomState(w.seed)` 生成 `sub_seeds = rng.randint(0, numpy.iinfo(numpy.int32).max, size=100)`，把 `sub_seeds[0..8]` 分别分给 Precipitation/Erosion/Watermap/Irrigation/Temperature/Humidity/Permeability/Biome/Icecap，`""` 槽位取 `sub_seeds[99]`（`generation.py:218-233`）。源码注释规定“after 0.19.0 do not ever switch out the seeds here to maximize seed-compatibility”（`:221`）。
- CLI 负责外层种子契约：`-s/--seed` 校验 `0 <= seed <= 65535`，缺省 `numpy.random.randint(0, 65535)`，随后 `numpy.random.seed(seed)`（`worldengine/cli/main.py:564-570`）；默认世界名 `seed_<N>`（`:572-575`）。
- `Step`（`worldengine/step.py:7-12`）提供 `include_precipitations/include_erosion/include_biome` 三个 flag；`Step.get_by_name` 支持 `plates|precipitations|full`（`:15-22`）。`generate_world` 只检查前两个（`generation.py:212-213,239-240`），`include_biome` 仅被 CLI 用于是否绘制 `_biome.png`（`cli/main.py:105-108`）。
- 各阶段共享数值工具通过 `common.py`（`anti_alias`、`count_neighbours`、`_equal`）与 `simulations/basic.py`（`find_threshold_f`）复用；噪声由 `simplex.py` 的纯 NumPy 实现提供（`snoise2`，float32），不再依赖 `noise` 包（`simplex.py:1-6,76-98`）。

**事实与边界**：`Step.plates()` 实际把三个 flag 全置 True（`step.py:42-50`），`Step.plates() != Step.full()` 仅因 `name` 不同；因此 `-t plates` 仍跑完 9 阶段。单独只跑板块的入口是 `worldengine plates` 操作（`cli/main.py:142-167`）。全仓库没有任何位置调用 `is_applicable(world)`。

## Alternatives considered

- **让 `is_applicable(world)` 自动决定阶段是否运行并形成可插拔调度器**：每个模拟已经定义了 `is_applicable`（如 `temperature.py:8-12`、`precipitation.py:11-14`、`humidity.py:5-8`），看起来能自动跳过已满足阶段。但当前 `generate_world` 需要显式依赖顺序（降水必须在温度后，侵蚀与水文都依赖降水且水文在侵蚀改过的地形上运行），自动“缺什么补什么”无法表达“先侵蚀再水文”的顺序与“同一阶段在两处调用”的语义；而且 `Step` 的意图是允许用户停在中间步骤而非跳过缺失图层。因此调度保留硬编码顺序，`is_applicable` 成为未接线的方法。
- **把阶段注册进全局注册表 / 数据驱动配置（JSON/TOML 列阶段）**：能减少 `generation.py` 与 `cli/main.py` 的耦合，但项目只有 9 个固定阶段，引入配置解析、依赖图和错误处理会增加大量与“科学公式”无关的代码；同时存档只记录 `step.name` 而不记录阶段列表，旧版本无法理解新阶段。因此选择在 `generate_world` 直接实例化。
- **使用单一主 RNG 依次传递，或每个阶段都从 `w.seed` 重新取种子**：单一主 RNG 会让一个阶段多抽一次随机数就改变所有后续阶段结果；每阶段都从 `w.seed` 取相同值会造成阶段间随机相关性。折中是固定槽位子种子表（`generation.py:218-233`）。

## Consequences

- **收益**：阶段顺序与种子映射是显式、可审计、可版本冻结的；新增阶段可在 `sub_seeds[9..97]` 中取新槽位而不扰动旧阶段；`World` 图层作为唯一跨阶段状态，使驱动多张地图输出与两种序列化格式变得简单；测试可以把固定世界（`tests/data/data_generator.py:7-9`）与固定 RNG 序列（`tests/simulation_test.py:22-50`）当成回归基线。
- **代价与已知上限**：阶段之间没有显式接口契约，Erosion 直接原地改 `elevation`（`erosion.py:61-63,291,378`），所以阶段不能并行、不能回滚，调整顺序会静默破坏物理含义；`Step` 的 flags 与 `include_biome` 形成半成品开关（`step.py:42-50`、`generation.py:212,239`）；全局 RNG 仍被 `add_noise_to_elevation`（`plates.py:125-127`）与 `World.random_land`（`world.py:395`）使用，库调用者绕过 CLI 不设 `numpy.random.seed` 就不可复现；PyPlatec 跨平台结果不同（`tests/generation_test.py:15`），确定性承诺只在同平台同依赖版本下成立；`CHANGELOG.md:14` 的“100% reproducible”属于自述，仓库内无跨平台验证。
- **重访信号**：若新增阶段需要并行的数据流、若要支持 API 调用者可控的 `Generator`、或需要把生成参数全部写入存档并重放，应先把 `generate_world` 改为显式 Stage 描述（声明读/写图层、种子槽位、可跳过条件），再迁移旧阶段。

## Verification

- 读 `worldengine/generation.py:208-270` 可逐行核对阶段顺序与 `seed_dict` 槽位；`rg -n "is_applicable" worldengine` 只返回定义处，无调用点；`rg -n "include_biome" worldengine` 只在 `step.py`、`generation.py` 的 `Step` 定义与 `cli/main.py:105` 命中。
- 测试侧：`tests/generation_test.py:15-19` 在非 Windows 上跑 `world_gen("Dummy", 32, 16, 1, step=Step.get_by_name("full"))`；`tests/simulation_test.py:22-50` 断言固定种子下水文的 RNG 后续状态（98/59）与两个格值。
