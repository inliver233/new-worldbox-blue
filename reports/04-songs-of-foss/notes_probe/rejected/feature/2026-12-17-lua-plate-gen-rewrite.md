# Agent Note: 用纯 Lua 重写板块构造生成器（plate-gen.lua）作为主生成路径

Status: rejected — 半成品且被 disable_plate_gen=true 禁用，全仓仅调试按钮可触发

## Problem

原 C++ 世界生成器以 Windows 预编译 `libSOTE.dll` 提供（`sote/libsote/libsote.lua:156-185`），板块划分、造山带与地形不可见也不可改。若能把板块生成用 Lua 重写，就能跨平台、可调参、可调试。

## Proposal

在 `sote/game/world-gen/plate-gen.lua`（583 行）中实现一套 Lua 板块生成器并替代 DLL 的构造阶段：

- 初始高程 `2000 * perlin(20, seed)^2.5 + 100`（`:41-50`）；
- 模板板块数：微板块 4+5、微板块簇 3 个（每簇 4–8 个）、小板块 6+3、大板块 2+2（`:18-27`）；`expansion_rate` 微 2–3、小 3–5、大 6–8（`:211-228`）；
- 随机选点并用大圆距离 `minimum_distance=3000 km` 做软约束（每次失败减 1 km，`:168-175`）；
- 势能扩散归属：`expansion_potential += expansion_rate*(elevation/1000)`，按未归属邻居数平分，势能 ≥ `value_to_overcome` 即并入（`:265-296`），单板块最多 20 个 phase、外层最多 200 轮（`:327, 344-345`）；
- 建边界后若某板块与单一邻板块的边界 ≥ `0.7 × 周长`（`envelopment_threshold`，`:36`）则判为被包围并整体并入邻板块，重算边界（`:420-470`）。

## Alternatives considered

- **继续使用 DLL 板块生成 + Lua 只做 phase_02** — 当时实际保留的路线。最强论据：DLL 内部含板块运动、热点、造山带、大陆架分带等完整模型（见 `sote/libsote/libsote.lua:16-67` 的 `sote_params` 50 项），Lua 草稿只做板块归属与包围吞并，没有聚合/张裂边界的高程增量，生成的地形只有 Voronoi 分区感；保留 DLL 可保持与原作者世界一致，并可用 CSV 覆盖对拍。

## Risks

- 文件以 `local disable_plate_gen = true`（`plate-gen.lua:14`）短路，实际只创建占位板块对象（`:205-242`），全仓仅在 dev 调试按钮 `gam.debug_ui` 的 “Run code” 中调用（`sote/game/scenes/game.lua:130, 258`）。
- 选点 `repeat ... until acceptable` 无硬上限（`:127-145` 的 `terminal_variable=500` 未跳出外层循环），启用后可能卡死。
- 缺少板块运动方向/速度对高程的作用、热点与造山带，无法产出山脉/岛弧。
- 若重提此方案，需先补齐“聚合/张裂边界高程增量 + 热点 + 造山带”并用原 DLL 输出做逐格对拍，且把选点改为软约束退火、加迭代上限。
