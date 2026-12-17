# Agent Note: 仅对单格水文做黄金值回归测试，并用 open-issues 模块承载移植分歧

Status: implemented

## Problem

2024 年世界生成从 C++ 迁回 Lua，水文/冰川/土壤公式有大量与单位、取整、顺序相关的细节，任何一处偏差都会在 100 万格上放大成不同的大陆与河流；而完整世界生成耗时且依赖 Windows DLL（`libsote.init` 在非 Windows 直接失败，`sote/libsote/libsote.lua:156-185`），不方便每次改动都跑全图对拍。需要一种低成本即可发现“单格公式回归”的测试手段，以及一种记录“与原版不一致之处”的机制。

## Decision

- **测试框架**：`sote/test/lovetest.lua:18-35` 在启动参数含 `-t`/`--test` 时扫描 `sote/test/` 下的 `test-*.lua` 并 `lunatest.suite`；`sote/test/lunatest.lua`（1,142 行）是自带的 xUnit 风格断言框架；`sote/main.lua:155-168` 检测到测试标志后运行 `lovetest.run()`。仓库当前唯一的测试文件 `sote/test/test-hydrology.lua:1-5` 仅调用 `libsote.hydrology.test-waterflow.test_worldgen_waterflow()`。
- **黄金值单格测试**：`sote/libsote/hydrology/test-waterflow.lua` 不跑真实世界，而是 `world_allocator.allocate(3, 12177)` 建一个极小网格（`size=3`），手工写入第 0 格的 `jan_rainfall=18.3124`、`jul_rainfall=8.616516`、`jan_temperature=-7.025959`、`jul_temperature=-0.7689381`、`sand=333, silt=334, clay=333` 等输入，调用导出的单格入口 `waterflow_calc.test_tile(0, world, flow_type, month, 0)`（对应 `sote/libsote/hydrology/calculate-waterflow.lua:519-521` 的 `cwf.test_tile`），对 `tmp_float_2`、`snow`、`tmp_float_1`、`soil_moisture` 用 `1e-5` 误差断言精确值（`:28-50`）；`c1` 代码路径因当前不可达被留空（`:21-24`）。
- **open-issues 隔离**：`sote/libsote/hydrology/open-issues.lua`、`sote/libsote/glaciation/open-issues.lua`、`sote/libsote/soils/open-issues.lua` 把“与原版可能不同/未确定”的小函数集中，逐条注释，例如：
  - `hydrology/open-issues.lua:10-12` `add_sea_ice` 未实现（只把 `snow` 置 0）；
  - `:15-18` `current_saturation` 恒返回 0（注释：“the formula in the original is overriden by 0, for as yet unknown reasons”）；
  - `:20-25` 记录 `waterflow` rank 7 的取值与“set_water_movement_for_lakes 把已算出的水流清零”的困惑；
  - `soils/open-issues.lua:8-10` 说明偏置矩阵未完成，`:17-20` 说明湿地阈值取 1500 而非原版 15000；
  - `glaciation/open-issues.lua:38-…` 的 `move_material` 提供 `use_original` 两个分支。
- **对拍 RNG**：`glacial-formation.lua:26` `use_original = true`；`:739-742` 与 `gen-alluvial-soils.lua:228-230` 在 `debug-control-panel` 的 `align_rng` 为真时改用 `randomness:new(world.seed + 19832)`，便于对齐原 C++ 的随机序列。

## Alternatives considered

- **为整条生成管线做快照/端到端对拍测试** — 最强理由：能一次性覆盖气候-水文-冰川-土壤的所有交互，最接近“结果等价于原版”。否定原因（据现状推断）：完整生成依赖 `libSOTE.dll`（仅 Windows、固定虚拟地址 `VirtualAlloc(0x8000000000, …)`，`sote/libsote/libsote.lua:125-154`），且全图生成耗时长（`gen-bedrock-buffer.lua:34-90` 100 轮扩散等），在 FOSS 仓库里不适合作为默认测试；仓库当前也只有单格测试。
- **放弃原版口径，完全按新公式重写并只做性质测试（守恒/单调性）** — 最强理由：维护成本低、不背历史包袱。实际代码选择保留 `use_original` 开关与 open-issues 注释（`glacial-formation.lua:26`、各 `open-issues.lua`），说明作者仍在“尽量贴合原版”的阶段。
- **为每个阶段分别写黄金值测试** — 最强理由：覆盖面比单格水文大得多。现实只存在水文单格测试；属未做的事情，不是被明确否掉的路线。

## Consequences

- **收益**：单格黄金值测试运行极快、不依赖 DLL（`world_allocator.allocate` 为纯 Lua），能在改 `calculate-waterflow.lua` 的取整/顺序/常量时立刻发现偏差；`cwf.test_tile` 的导出（`calculate-waterflow.lua:519-521`）就是为了这种测试而留的入口；open-issues 让后来者知道哪些公式是“原版如此”哪些是“移植者修正”。
- **代价与已知上限**：①测试面极窄——气候（`climate-simulation.lua` 等 12 个文件）、冰川、土壤、湖泊、河流、经济、AI 均无测试；②`test_c1` 留空（`:21-24`），说明测试依赖的代码路径本身会随改动消失；③open-issues 没有对应断言，修正与否靠人读注释；④`use_original`、`align_rng` 为模块级状态/调试面板开关，不会自动被 CI 跑；⑤没有 CI 配置文件（仓库无 `.github/` 等）。
- **重访信号**：若要对气候/湖泊/河流做重构，应先为每个阶段补“小网格（size=3~8）+ 固定输入 + 黄金输出”测试，并把 `open-issues` 中的每条差异变成显式测试用例或删除注释。
