# Agent Note: 世界生成以 FFI SoA 数组与固定阶段管线承载百万格环境（最值得抄的架构决策）

Status: implemented

## Problem

Songs of the Eons 要在一张约 100 万格（生成期 `30*183^2+2 = 1,004,672` 格，运行期 `6*410^2 = 1,008,600` 格）的球面上生成并保存十余个相互依赖的环境标量场：高程、岩性、岩层、板块、温度、降水、湿度、风速、水流、冰、雪、土壤质地、有机质、矿质、土壤水。若每格建一个带几十个字段的 Lua 表并逐格迭代，LuaJIT 下的缓存局部性与 GC 都会成为瓶颈；若把各物理过程揉进一个巨型循环，则阶段顺序与中间数据不可验证、不可替换。

## Decision

生成期采用 **结构数组（SoA）+ FFI 定长数组 + 固定顺序阶段管线**：

- `sote/libsote/world.lua:6-10` 的 `allocate_array(name, size, type)` 用 `ffi.new(type .. "[?]", size)` 分配定长数组；`world:new`（`:38-111`）一次分配约 45 个数组（高程、气候端点、土壤、冰、水体 id、`tmp_float_1..5`、`tmp_bool_1..3`、`tmp_int_1..4` 等），tile 下标为 0 基 C 下标。
- 邻接表扁平化为 `int32_t[tile_count * 6]`，五边形格第 6 项为 -1，由 `world:neighbors_count`（`:205-207`）区分 5/6 邻；排序遍历用 `uint32_t` 索引数组 + 迭代堆排（`sote/libsote/heap-sort.lua:111-160`，`world:create_elevation_list`，`world.lua:469-472`），按高程降序单趟扫描（`world:for_each_tile_by_elevation`，`:475-479`）。
- 阶段由 `wg.states` 状态枚举（`sote/libsote/world-generator.lua:4-17`）与 `wg.get_gen_coro`（`:242-286`）驱动，phase_02 的固定顺序写在 `gen_phase_02`（`:171-227`）：`gen-rocks → gen-climate → 初始水体 → 初始水流 → 母质与冰川 → 动态湖泊 → 河流 → 火山灰/沙丘/减薄/基岩缓冲/泥沙/冲积质地/冲积土 → recalc_waterflow`。每个阶段是 `xxx.run(world)`，开头 `fill_ffi_array` 清零借用的 `tmp_*` 数组。
- 阶段间顺序靠 `post-tectonic.lua:5-27` 的“相邻等高 +rng*0.001 迭代消平”保证：降序遍历时高邻居必已处理、低邻居必未处理，汇流方向严格下降。
- 预编译 `libSOTE.dll` 的构造/地形/原始气候阶段（参数见 `sote/libsote/libsote.lua:16-67`）先通过 FFI 逐格取回 7 个字段写入 Same SoA 数组（`libsote.lua:355-395`、`world:set_tile_data`，`:244-255`），之后完全转由 Lua 处理。

## 与其他笔记的关系

与本决策配套的两条下游实践见 [粗格气候格网与双季外推](../feature/2026-12-17-coarse-climate-grid.md) 与 [按高程排序的水文管线](../feature/2026-12-17-elevation-ordered-hydrology.md)；对应的被否路线见 [运行时逐格实时气候与侵蚀](../../rejected/architecture/2026-12-17-realtime-per-tile-climate-erosion.md)。

## Alternatives considered

- **在 100 万格 Lua 对象表上直接做生成（类似运行期 `Tile` 的做法）** — 最强理由：与运行期实体模型统一、代码最直观、字段可按名访问。否定原因：同仓的运行期 `sote/game/entities/world.lua:65-125` 只为已定居省份的月度细算维护 Lua 表对象；生成期需要全图多轮扫描（冰川 25/10 轮、湖泊多轮、基岩缓冲 100 轮、泥沙前沿），纯 Lua 表的字段访问与 GC 代价不可接受，且无法用 `ffi.cast` 指针批量写纹理（`sote/game/scenes/game.lua:2547`、`:2610-2613`）。
- **把全部生成留在 C++（`libSOTE.dll`）** — 最强理由：性能最高，且与原版行为天然一致；README 路线图也写有“Finish porting the worldgen out of C++”。否定原因（据仓库证据可推断）：DLL 仅 Windows（`libsote.init` 在 `ffi.os ~= "Windows"` 时直接失败，`sote/libsote/libsote.lua:157-160`）、要求固定虚拟地址 `VirtualAlloc(0x8000000000, 0x5000002000, …)`（`:125-154`）、源码不可见导致无法迭代气候/水文/土壤公式；因此 2024 年的 `worldgen_12` 系列改动持续把阶段 02 迁回 Lua（`sote/libsote/glaciation/glacial-formation.lua:3` 等移植注释）。
- **用通用 ECS/第三方数据列库（如 Lua 的 ECS 或 C 侧数组库）** — 最强理由：可复用组件遍历/查询设施。现实是仓库未引入此类依赖，仅在 `cpml` 用第三方数学库；否定原因无直接记录，属于由依赖清单（`sote/licensed_libraries_and_assets.txt`）反推的未采用路线，不排除只是作者偏好手写 `ffi.new`。

## Consequences

- **收益**：全图 45 个数组一次分配、零 GC；`for_each_tile` 是 `for ti = 0, tile_count - 1`（`sote/libsote/world.lua:168-172`）；单趟高程排序汇流、前沿多轮扩散都能在 LuaJIT 下承受；每阶段可独立计时（`run_with_profiling`，`sote/libsote/profiling-helper.lua:36-40`）、可独立禁用调试；调试热图直接写 `debug_channels` 的 `uint8_t` 数组（`world.lua:12-36`）。
- **代价与已知上限**：①阶段间存在**隐式暂存区契约**（`tmp_bool_1` 在河流阶段是 `true_lake`、在水量平衡阶段是“未处理”、在冰川阶段是 `glacial_seed`），新增阶段或漏清零会静默污染下一阶段；②0 基 SoA 与 1 基运行期 `Tile.tile_id` 混用，需 `get_elevation_by_index(index) = elevation[index-1]` 这类桥接（`sote/libsote/world.lua:314-316`）；③固定 6 槽邻接与五边形特例使“统一 6 邻”假设易崩；④性能并非免费：`gen-bedrock-buffer.lua:34-90` 的 100 轮扩散、`plant-simulation.lua:38-500` 对百万 Lua 表的逐格计算仍是瓶颈。
- **重访信号**：如果要把世界生成移植到 C#/Rust 或需要同时运行多个世界，应先把 `tmp_*` 改成带类型的阶段局部缓冲并把 `world` 作为显式参数传递，否则隐式依赖与全局单例会让并发/测试不可行。
