# Agent Note: 把逐格实时气候与侵蚀迭代留在生成期？（被否/踩坑路线）

Status: rejected — 在 100 万格上做实时逐格气候/侵蚀迭代的成本与收敛性不可接受，且与 FOSS 版以生成期一次性求解为准的架构冲突

## Problem

原版 C++ 世界生成器（`libSOTE.dll`，参数表见 `sote/libsote/libsote.lua:16-67`，含 `evaporationConstant`、`diffusionUpdatesPerClimateUpdate=3`、`diffusionStrength=1/80`、`evaporationConstant=5000`、`hadley*` 等）同时包含气候求解与地形生成；`README.md` 也把“Finish porting the worldgen out of C++”列为待办。在把世界生成迁到 Lua 的过程中，一个自然的想法是：既然要“活的世界”，不如让气候与侵蚀在水文/土壤阶段也持续迭代（甚至运行期按 tick 重算），让河流真正切出河谷、气候随地形变化。

## Proposal

（冻结保留：以下为该路线的设想，不是当前实现）

1. 在 1,004,672 个 tile 上直接保存并迭代温度/降水/湿度/风，逐轮用水汽平流/扩散（对应 `sote_params` 中 `diffusionUpdatesPerClimateUpdate`、`advectionStrength`、`passiveRainCoefficient`）求解，而不是先降到 256×256 粗格网再采样（现状见 `sote/game/climate/buffer-tile-data.lua:17-21`、`climate-simulation.lua:35-275`）。
2. 在汇流之后加入多轮“水蚀—搬运—堆积”迭代重塑高程，再重新汇流，直到收敛，并让运行期在玩家改地形或季节变化时重跑气候/水文。
3. 湖泊用真实体积积分随每 tick 入流/出流变化水位，而不是生成期一次性“前沿配水 + 体积填满”（`gen-dynamic-lakes.lua:171-254`）。

## Alternatives considered

- **现状方案（已实现）**：气候在 256×256 粗格网一次性求解后双线性上采样并叠 4.3℃/km 高程递减（`sote/game/climate/utils.lua:124-196`、`calc-continentality` 等 12 个模块）；水文为按高程排序单趟汇流（`sote/libsote/hydrology/calculate-waterflow.lua:51-367`）加生成期湖泊/河网（`gen-dynamic-lakes.lua`、`gen-rivers.lua`），运行期只做植被月度弛豫（`world.lua:412-415`）。**为何选它**：约 15 倍计算量差（65,536 格 vs 1,004,672 格）；无迭代收敛风险；窗口内代码注释明确写着放弃持续侵蚀：“Now we want to generate a new rivergen model that doesn't actively generate erosion but which still determines sediment load… because erosion isn't going to be reshaping the land and mucking everything up, so we don't need all of the conditional checks to make sure water is going backwards, blah blah blah.”（`sote/libsote/hydrology/gen-dynamic-lakes.lua` 末尾 River Plan 注释）。
- **继续把气候与侵蚀全部留在 C++ DLL**：最强理由——性能最高且与旧版结果一致；被否原因——DLL 仅 Windows、要求固定地址 `VirtualAlloc(0x8000000000, 0x5000002000, MEM_RESERVE, PAGE_EXECUTE_READWRITE)`（`sote/libsote/libsote.lua:125-154`）、源码不公开不可调参，且 2024 年的 `worldgen_12` 系列 PR 正把阶段 02 迁回 Lua（`sote/libsote/glaciation/glacial-formation.lua:3` 的移植注释）。
- **只保留运动学泥沙模型（已实现）**：不迭代改高程，而用 `water_movement` 与坡度计算可动泥沙并在下游 5% 沿途沉积、冲积扇与冲积土（`sote/libsote/soils/gen-sediment-load.lua:76-252`、`gen-alluvial-soils.lua:73-251`）。这是现状路线的“侵蚀替身”，只产生土壤/沉积物而不改高程。

## Risks

- 若未来重提“实时/迭代气候与侵蚀”，必须先满足：①把气候/水文移到 C#/Rust/C 等原生实现或至少 FFI 层并行化，否则 100 万格单线程 Lua 不可接受；②证明迭代收敛（当前 `calculate-waterflow.lua:326` 对 `total_elevation_diff == 0` 直接 `error`，`post-tectonic.lua:5-27` 靠微扰消平保证严格下降，说明现有算法对等高/平底极度敏感）；③为运行期修改地形准备增量重算契约（目前 `climate-simulation.run_hex` 直接操作全局 `WORLD.climate_cells`，见 `reset-cell-data.lua:5-11` 与 `game/climate/utils.lua:97-122`，无法局部重算）。
- 该路线最容易被“因为画面更好看/更真实”重新提出；重提前请先读本笔记与 [FFI SoA 分层管线](../../implemented/architecture/2026-12-17-ffi-soa-layered-worldgen.md) 中的代价清单。
