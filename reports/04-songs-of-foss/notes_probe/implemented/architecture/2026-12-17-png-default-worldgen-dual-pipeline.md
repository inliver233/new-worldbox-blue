# Agent Note: 两条世界生成线：默认 PNG 读图可玩路径与 DLL 新行星 WIP 预览路径

Status: implemented

## Problem

仓库同时带有预编译 `libSOTE.dll` 与约 4,900 行 Lua 世界生成后处理，但可玩流程必须能在无 DLL 源码、非 Windows 环境也能进入游戏；同时 README 宣称“不包含原世界生成器”，与仓库内容矛盾。需要一个入口分流机制，让默认新游戏不依赖 DLL，又能保留新生成器供调试。

## Decision

入口按 `DEFINES` 的四个布尔/字符串标志分流（`sote/game/defines.lua:13-22`，默认 `world_gen = true, world_size = 410`）：

- **A 线（默认可玩）**：主菜单 “New game” 返回 `default`（`sote/game/scenes/main-menu/main.lua:24-29`），`sote/game/scenes/main-menu.lua:43-49` 置 `DEFINES.default = true` 后切到 `world-loader`；`sote/game/scenes/world-loader.lua:34-45` 选择 `wl.load_default`（`:103-413`）。它读取 `default/` 下 12 张 PNG（板块、1/7 月水流、高程、土壤 4 张、冰 2 张、岩性）逐 tile 写入运行期 `Tile` 对象，再在运行期重算气候→植被→群系→省份→资源→成本→水文→寻路→承载力→部落→教育（`:321-410`），完成后 `transition("game")`（`:65-66`）。
- **B 线（New planet WIP，仅 Windows）**：`main-menu.lua:49-54` 仅在 `love.system.getOS() == "Windows"` 时显示按钮；`sote/game/scene-manager.lua:10-12` 在非 Windows 下把 `wg` 置 `nil`。场景 `sote/game/scenes/world-gen.lua:90-139` 驱动 `sote/libsote/world-generator.lua` 的协程（`phase_01` DLL → `post_tectonic` → `phase_02` 17 步），完成后 `wl.load_maps_from(wg.world)` 把 hex SoA 搬进运行期 tile。但 `completed` 分支（`:304-345`）只提供球面预览与相机/地图模式按键，全文件无 `scene-manager`/`transition` 调用，因此 B 线止于预览。
- `DEFINES.world_gen = true` 时 `world-loader` 选 `wl.generate`（`:416-468`），它不读地形只重算气候/植被/群系/寻路/资源，但主菜单当前无入口返回 `generating`（`new-game.lua:38` 的 `generating` 已不被 `main.lua` 引用）。

## Alternatives considered

- **只保留 DLL 生成线** — 最强论据：与作者原版 C++ 生成器逐格一致（仓库还提供 CSV 覆盖与 `align_rng` 对拍通道），省去两套数据的维护。未被采用的原因：DLL 仅有 Windows 预编译版本，`libsote.init()` 在非 Windows 直接失败（`sote/libsote/libsote.lua:156-160`），且阶段 02 生成结果尚未接回游戏主循环；默认新游戏必须可玩。
- **只保留 PNG 读图线并删除 `libsote`** — 最强论据：一套数据源、无 DLL 依赖、无两套网格（Goldberg hex 与立方球）的坐标对齐复杂度。未被采用的原因：`libsote` 的 phase_02 是气候/水文/冰川/土壤算法的唯一实现，是移植与研究的资产，作者仍在用 “New planet (WIP)” 预览调试。

## Consequences

- **收益**：默认路径零 DLL 依赖即可进入游戏；`libsote` 管线保留为可单独对拍的实现，并在 `sote/libsote/world-loader.lua:169-230` 提供 hex→tile 搬运。
- **代价与已知上限**：两套网格（1,004,672 hex vs 1,008,600 立方球）靠经纬度与 `square_to_hex` 顺序对齐；A 线 PNG 土壤以“占比×深度(0–10)”存储而群系阈值按 0–1 占比设计，存在量纲不一致；A 线 `load_default` 读两次 `ice.png`（`world-loader.lua:297`）使 `ice_age_ice` 恒等于 `ice`；B 线完成后无进入游戏/保存出口。若要让 B 线可玩或统一两线数据模型，必须重访本决定。

## Verification

`sote/game/scenes/main-menu/main.lua:24-29` 返回 `"default"`；`sote/game/scenes/main-menu.lua:43-54` 分别设置 `DEFINES.default`/`transition("world-loader")` 与 `transition("world-gen")`；`rg -n "transition|scene-manager" sote/game/scenes/world-gen.lua` 无命中；`sote/game/scenes/world-loader.lua:321-410` 列出运行期重算调用序列。
