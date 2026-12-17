# 04-songs-of-foss 专项深挖：地质—气候—水文—土壤—生态生成管线（Part 1 / 2）

> 本文是 `reports/04-songs-of-foss/REPORT.md` 的独立专项补充文档，不改动主报告。主题：Songs of the Eons v0.3 FOSS（LÖVE2D / LuaJIT）的世界生成管线顺序、板块与地形后处理、气候模拟、水文、冰川、土壤沉积、生态群系、数据布局、时间尺度与迁移设计。
> 路径均相对于仓库根 `repos/04-songs-of-foss/`，即 `sote/...`。锚点格式 `路径:行号`。凡标 `[推断]` 者为基于代码的推断，未实机运行验证；标 `[验证]` 者为本文用只读脚本/数学枚举复核过的结论。
> 本轮精读（Read 全文）核心文件：`libsote/libsote.lua`(420)、`libsote/world-generator.lua`(292)、`libsote/world.lua`(760)、`libsote/world-allocator.lua`(524)、`libsote/icosa-defines.lua`(131)、`libsote/hex-utils.lua`(314)、`libsote/world-gen-utils.lua`(134)、`libsote/world-loader.lua`(451)、`libsote/post-tectonic.lua`(34)、`libsote/gen-rocks.lua`(32)、`libsote/rock-type.lua`(20)、`libsote/rock-layers.lua`(94)、`libsote/rock-qualities.lua`(153)、`libsote/randomness.lua`(70)、`libsote/heap-sort.lua`(152)、`libsote/profiling-helper.lua`(40)、`libsote/debug-control-panel.lua`(45)、`game/climate/*.lua`(12 个全部)、`game/ecology/*.lua`(3 个全部)、`libsote/hydrology/*.lua`(7 个核心 + open-issues + test)、`libsote/glaciation/glacial-formation.lua`(793) 与 `open-issues.lua`(165)、`libsote/soils/*.lua`(9 个核心 + open-issues)、`game/raws/biomes-loader.lua`(476)、`game/raws/biomes.lua`(111)、`game/world-gen/province-gen.lua`(586)、`game/world-gen/plate-gen.lua`(583)、`game/world-gen/spawn-tribes.lua` 关键段、`game/entities/world.lua` 关键段、`game/entities/tile.lua` 关键段、`game/entities/climate-cell.lua`(81)、`game/scenes/world-gen.lua`、`game/scenes/world-loader.lua`、`game/scenes/main-menu.lua`、`game/scenes/main-menu/main.lua`、`game/scene-manager.lua`、`game/economy/diet-breadth-model.lua` 关键段。

---

## 0. 与主报告的关系：本轮新增与两处纠偏

主报告 §3 已给出气候/水文/冰川/土壤的模块级概览。本专项在其基础上做了四类增量工作：(1) 把 phase_02 的 25 个子阶段按源码逐行顺序还原为可施工的调用链与依赖表；(2) 对关键数值做了独立枚举复核（网格格数、共享索引去重、SoA 内存、三角形→六边形映射覆盖）；(3) 逐模块抄录常量与公式并整理完整参数表；(4) 发现并标注主报告未覆盖或表述不准确的若干事实，最重要的是以下两条纠偏：

- **纠偏 1：群系判定不是“第一个匹配者胜出”，而是“最后一个匹配者覆盖”。** `sote/game/ecology/recalculate-biomes.lua:18-109` 的循环 `for _, b in pairs(RAWS_MANAGER.biomes_load_order) do` 中，条件不满足时 `goto continue`，满足时执行 `t.biome = b`（`:106`）并**继续循环**（没有 `break`）。因此最终 `t.biome` 是 `biomes_load_order` 中**最后一个**条件全满足的群系；`rocky-wasteland` 排在首位（`sote/game/raws/biomes-loader.lua:430`）且无任何阈值，作用是“兜底默认值”——先赋一个默认，再被更具体的群系不断覆盖。列表末尾是 `bog/marsh/swamp`（`:469-471`，要求 `marsh == has_marsh`），由于 `has_marsh` 在 v0.3 中只有初始化 `false`（`sote/game/entities/tile.lua:70`）而从未被置真（全仓 `rg has_marsh\\s*=` 仅此一处），三个湿地群系实际上永远不命中 `[验证]`。`load_order` 的语义是“越靠后优先级越高”，与注释/主报告的说法相反，迁移时若照抄顺序会得到完全不同的群系分布。
- **纠偏 2：“New game”默认走 PNG 读图路径，不跑 `libsote` 世界生成。** 主菜单“New game”返回 `default`（`sote/game/scenes/main-menu/main.lua:24-29`），随后 `main-menu.lua:43-49` 置 `DEFINES.default = true` 并切到 `world-loader` 场景；`world-loader.lua:34-45` 据此选 `wl.load_default`，该协程从 `default/*.png` 读板块/水文/高程/土壤/冰/岩性（`world-loader.lua:129-320`），然后**只**重算气候→植被→群系→省份→资源→成本→水文→寻路→承载力→部落→教育（`:321-410`）。真正调用 `libsote.world-generator` 的是“New planet (WIP)”按钮（`main-menu.lua:49-54`，仅 Windows 可见，因 `scene-manager.lua:10-12` 在非 Windows 下把 `wg` 置 nil）。`wl.generate()`（`world-loader.lua:416-468`，`DEFINES.world_gen = true` 时使用）虽然存在，但主菜单无入口调用它（`new-game.lua` 返回 `generating` 的分支已不被 `main.lua` 引用）`[验证]`。因此评估“世界生成管线”时应区分两条线：A 线（默认可玩）：PNG 导入 + 运行期重算气候/生态；B 线（WIP）：DLL 板块地形 + Lua phase_02 全套地质气候水文土壤。本专项主体写 B 线，并在 §10 给出 A 线端到端链。

**复核结果汇总（只读 Python 枚举/算术，非运行项目代码）**

| 项目 | 源码公式/常量 | 复核结果 | 结论 |
|---|---|---|---|
| Goldberg 网格格数 | `tile_count = size*size*30 + 2`（`sote/libsote/world.lua:46`） | `size=183 → 1,004,672`；20 面各 50,509 个合法 `(q,r)` 共 1,010,180 个 `(q,r,face)` 三元组 | 共享去重 5,508 = 棱 30×(183-1)=5,460 + 顶点 12×4=48 `[验证]` |
| 共享键期望值 | `_check_collisions` 的 `expected = (3 + 0.5*(3*(s-1)^2 + 3*(s-1) + 2) + 3*(s-1)) * 20`（`world.lua:667-668`） | `= 1,010,180`，与枚举值完全一致 | 哈希表 `coord` 的条目数=去重前三元组数；每格 `coord` 存 1 个键（共享格最后一次写入的键相同值） `[验证]` |
| SoA 常驻内存 | `world:new` 47 个 `ffi.new` 数组（`world.lua:55-106`） | 231 B/tile × 1,004,672 ≈ **221.3 MB**（含临时数组；不含 `coord` Lua 哈希表与水体表） | 其中 `neighbors` 6×4B=23.0 MB、24 个 float=92.0 MB、7 个 int/uint=26.8 MB `[验证]` |
| 立方球运行期 tile 数 | `6 * world_size^2`（`sote/game/entities/world.lua:163-165`），默认 `world_size=410`（`sote/game/defines.lua:18`） | 1,008,600；与 B 线 1,004,672 相差 0.4% | 两套网格规模刻意对齐，便于一一映射 `[验证]` |
| 气候格网 | `climate_grid_size = 256`（`sote/game/entities/world.lua:95`） | 65,536 格，为 tile 数的 1/15.3 | 粗格求解+双线性上采样 `[验证]` |
| 三角形→六边形映射 | `hex-utils.lua:30-50` 两个分支 | 枚举 `ws=3/5/10` 全部三角（81/225/900 个）：0 个越界；合法 `(q,r)` 全部被命中；每格 1/3/6 个三角形 | 五边形格=3 个三角、棱格=3 个、内部=6 个，覆盖完备 `[验证]` |

---

## 1. 两套网格与数据布局：Goldberg 多面体（生成期）与立方球（运行期）

### 1.1 为什么有两套网格

B 线世界生成在“二十面体 20 面 × 每面六边形网格”拼成的球面（Goldberg 多面体，12 个五边形 + 其余六边形）上进行，全部用 FFI 定长数组存 SoA；运行期游戏则用 6 面立方球网格，每个 tile 是一个 Lua 表对象（`Tile` 类）。两套网格在 `sote/game/scenes/world-gen.lua:21-28` 的 `map_tiles_to_hex()` 中通过**经纬度**对齐：对每个运行期 `WORLD.tiles` 取 `tile:latlon()`，调 `hex.latlon_to_hex_coords(lat, lon, wg.world.size)` 得到 `(q,r,face)`，再用 `wg.world:cache_square_ti_by_hex_coords(q,r,face)`（`sote/libsote/world.lua:276-278`）把六边形 tile 索引按顺序压入 `square_to_hex` 数组；之后 `wl.load_maps_from(wg.world)`（`sote/libsote/world-loader.lua:169-230`）按 `world:get_tile_coord(tile.tile_id)`（`world.lua:280-282`）逐格搬运。

**风险点（迁移必看）**：`square_to_hex` 是 `table.insert` 追加的 Lua 数组，依赖 `WORLD.tiles` 的 `pairs` 遍历顺序与 `tile_id` 顺序一致。`WORLD.tiles` 由 `for tile_id = 1, 6*ws*ws do table.insert(...) end` 构造（`sote/game/entities/world.lua:115-117`），是 1 基连续数组，`pairs` 对连续数组按 1..N 顺序遍历（LuaJIT 行为），所以目前 `square_to_hex[tile_id]` 恰好对位 `[推断]`；一旦 `WORLD.tiles` 改为哈希或中途删除元素，映射就会静默错位。更稳妥的写法是直接 `square_to_hex[tile.tile_id] = ti` 而非 `insert`。另外 `map_tiles_to_hex` 没有校验 `latlon_to_hex_coords` 返回的 `(q,r)` 是否 `is_valid`（见 §1.4 的 `[验证]`）。

### 1.2 Goldberg 网格分配（`world-allocator.lua`）

- 尺寸与坐标：轴向坐标 `(q, r)`，`s = -(q + r)`；合法条件 `q - s <= size and r - q <= size and s - r <= size`（`sote/libsote/world.lua:113-116`）；棱 `is_edge` 为三条等式之一（`:118-121`），次棱 `is_subedge` 为 `== size-1`（`:123-126`），五边形 `is_penta` 为 `q == size or r == size or s == size`（`:128-131`），次五边形 `is_subpenta` 同理 `size-1`（`:133-136`）。每个 `(q,r)` 在 20 个面上各有一格，但棱/顶点格通过共享索引合并。
- 分配算法 `wa.allocate(size, seed)`（`sote/libsote/world-allocator.lua:477-523`）：先 `world:new` 建 SoA，再 `init_world` 把所有合法 `(q,r,face)` 键设为 `-1`（`:401-415`），`build_icosa(size)` 为 20 面各建 3 条棱的 `neighbor_face/neighbor_edge`（来自 `icosa-defines.lua:77-98` 的 `face_neighbors` 表）；随后按 `q→r→face` 顺序遍历，给每格赋递增索引 `index`：
  - 普通内部格：`next_index = index + 1`（`:501`）；
  - 棱格：`resolve_index_for_edge(q,r,face,icosa,index)`（`:148-163`）用 `resolve_tile_indices_for_edge`（`:118-140`）算出本面棱序号 `ti` 与对面棱序号 `nti`，若 `edge.tiles[ti] ~= -1` 说明对面已分配，直接复用同一索引且不递增；否则记录到本面与对面两个棱表并 `index+1`；
  - 顶点五边形：`resolve_index_for_penta`（`:100-110`）通过 `icosa.faces[face].vertices[icosa_vertex_index(q,r,size)]`（`:73-78`，`q==size→1, r==size→2, q==-size→3`）映射到 12 个顶点槽位 `icosa.vertices[1..12]`，首次遇到时记录索引并 `index+1`，其余 4 个相邻面复用。
  - 最终格数 = 1,004,672（`size=183`），与 `world.lua:46` 的 `30*size^2+2` 一致 `[验证]`。
- 邻接表 `build_neighbors(world)`（`:417-471`）：普通内部格用 6 个方向 helper `north(q+1,r-1) / northeast(q+1,r) / southeast(q,r+1) / south(q-1,r+1) / southwest(q-1,r) / northwest(q,r-1)`（`:199-236`）同面计算；棱格前 3 个邻居在本面、后 3 个经 `neighbor_face_edge_at` 跨面换算（`resolve_neighbors_for_edge`，`:307-334`）；次棱 5+1（`:340-363`）；次五边形 4+2（`:371-399`）；最后单独为 12 个五边形顶点收集 5 个相邻面的次五边形作为邻居（`:448-470`）。全部写入扁平 `int32_t neighbors[tile*6 + 0..5]`，五边形第 6 项为 `-1`，`neighbors_count` 据此返回 5 或 6（`sote/libsote/world.lua:205-207`）。
- 坐标哈希：`_key_from_coord(q,r,face)` = `(q+size) << 16 | (r+size) << 5 | face`（`world.lua:140-146`），把三元组压成一个 32 位整数作 Lua 表键；`world:check()`（`:659-702`）验证键数等于 1,010,180 且索引均在 `[0, tile_count-1]`。
- `coord_by_ti`（`world.lua:50, 257-261`）的 `map_hex_coords()` 在仓库中**没有任何调用者**（`rg map_hex_coords` 仅定义处）`[验证]`，属于预留/死代码。

### 1.3 SoA 字段清单（`sote/libsote/world.lua:55-106`）

| 类别 | 字段（类型） | 语义 |
|---|---|---|
| 拓扑 | `neighbors`(int32×6)、`waterbody_id_by_tile`(uint32)、`tiles_by_elevation`(uint32)、`tiles_by_elevation_for_waterflow`(uint32) | 邻接、水体归属、高程排序索引（后两者实际只重建 `tiles_by_elevation`，见 `:469-472`） |
| 几何/地质 | `colatitude`(f)、`minus_longitude`(f)、`elevation`(f)、`true_elevation`(f)、`hilliness`(f)、`rock_type`(u8)、`volcanic_activity`(i16)、`is_land`(bool)、`plate`(u8)、`rock_layer`(u16) | 阶段 01 从 DLL 取回；`true_elevation` 为多义派生量（陆地=高程+冰、水面=水位+冰） |
| 气候 | `jan/jul_rainfall`(f)、`jan/jul_temperature`(f)、`jan/jul_humidity`(f)、`jan/jul_wind_speed`(f)、`jan/jul_water_movement`(f)、`water_movement`(f) | `cache_climate_data` 从 256 格双线性写回 |
| 冰冻 | `ice`(u16)、`ice_age_ice`(u8)、`snow`(f) | 当前冰盖/冰期冰盖/积雪 |
| 土壤 | `sand/silt/clay/soil_organics/mineral_richness`(u16)、`soil_moisture`(f) | 质地与养分 |
| 临时 | `tmp_float_1..5`、`carry_float_1`、`tmp_bool_1..3`、`tmp_int_1..4` | 全管线复用；`carry_float_1` 专存冰川/沙丘/火山共用的 `slope_retention_factor`（`glacial-formation.lua:751`） |

**容器选型原因**：1M 级格网若每格一个 Lua 表（约 100+ 字节表头+字段槽），单是表结构就会到数百 MB 且 GC 压力大；SoA 定长数组零 GC、可按整数索引直接遍历、临时缓冲全预分配避免反复分配。代价是：所有算法只能按 `ti = 0..tile_count-1` 线性扫描（没有空间索引），字段复用导致“哪个阶段写了 `tmp_float_2`”难以追踪（冰川、湖泊、沉积各自把 `tmp_float_2` 当不同含义），且 u16 截断（`soil_organics`、`sand/silt/clay`）会在多次累加后丢精度——`sote/libsote/hydrology/open-issues.lua:33-36` 的 `calc_organic_factor = floor(soil_organics/1000)^0.5 + 1` 就是为兼容原 C++ 的 ushort 截断而保留的怪式。

### 1.4 坐标映射 `hex-utils.lua` 的数值复核

`latlon_to_hex_coords(lat, lon, ws)`（`sote/libsote/hex-utils.lua:55-107`）：把经纬度转单位球笛卡尔坐标（注意 `:56-57` 先 `colat = lat_to_colat(-lat)` 再 `colat = pi - colat`，等价于把 love2d 的 y 轴翻转回来），对 20 个面中心 `icosa_defines.centers` 求点积取**最小**者（`:73-80`）；再把点投影到该面平面（`:97`），求重心坐标 `weight1..3` 映射到三角坐标 `(tri_x, tri_y)`，最后 `get_triangle_coords`（`:14-23`）与 `triangle_coords_to_hex_coords`（`:30-50`）把 `3*ws × 3*ws` 的三角网格折算成轴向 `(q,r)`。我用只读 Python 按源码逐行复刻后验证：`ws=3/5/10` 时全部有效三角形映射到合法 `(q,r)`，覆盖全部合法 `(q,r)`，无越界 `[验证]`。但把 `hex_coords_to_latlon`（`:269-313`，含 262 行的 `get_base_latlon` 硬编码面旋转表）与正向函数做往返测试时，12 个随机点往返偏差 16°–138° `[验证]`——说明反向函数要么坐标系约定不同（`get_base_latlon` 用的是 0 基 `f` 与不同的面编号），要么本身有错。好消息是**全仓只有 `latlon_to_hex_coords` 被调用**（`world-gen.lua:24`、`libsote/world-loader.lua:318`），`hex_coords_to_latlon` 无调用者（`world-allocator.lua:506` 的调用被注释掉），所以该不一致不影响现行管线；迁移时不要顺手搬 `hex_coords_to_latlon`，直接用正向映射+查表即可。

`dump_maps_from`（`sote/libsote/world-loader.lua:261-450`）用 2000×1000 等距圆柱逐像素调 `latlon_to_hex_coords` 导出高程/岩性/1 月降水/水流/水体/流域 PNG，是验证网格映射的现成对拍手段（`debug.save_maps = true` 时启用，`sote/libsote/debug-control-panel.lua:25`）。

---

## 2. 世界生成总管线：状态机、DLL 阶段与 25 步 phase_02

### 2.1 状态机与协程

`sote/libsote/world-generator.lua:4-17` 定义 `wg.states`：`idle=0, init=1, phase_01=10, cleanup=11, post_tectonic=12, phase_02=13, constraints_failed=99, error=999, completed=1000`。入口 `wg.get_gen_coro(seed)`（`:242-291`）是一个协程，按序：

1. `wg.init()` → `libsote_cpp.init()`：非 Windows 直接失败（`sote/libsote/libsote.lua:156-160`）；`init_mem_reserve()`（`:125-152`）调 `kernel32.VirtualAlloc(0x8000000000, 0x5000002000, MEM_RESERVE, PAGE_EXECUTE_READWRITE)` 要求恰好拿到该固定地址，否则失败并 `VirtualFree`，并用 `ffi.gc` 注册释放；然后 `ffi.load(bins_dir .. "libSOTE.dll")`、`LIBSOTE_Init(err_msg, logs/libSOTE/log.txt)`（`:164-185`）。固定地址预留 + 约 320 GB 保留区间（`0x5000002000` ≈ 343 GB 虚拟地址，未提交）说明 DLL 内部大量使用固定基址指针/指针压缩 `[推断]`。
2. `phase_01`：`libsote.worldgen_phase01_coro(seed)`（`libsote.lua:318-353`）：`set_sote_params(seed)` 把 `sote_params` 50 项逐项 `LIBSOTE_SetVar(err_msg, 3, desc, &cval)`（`:226-251`，`desc = {1, 0, index}`）；`LIBSOTE_StartTask(init_world=1)`；协程每帧轮询 `LIBSOTE_IsRunning()` 并读 `LIBSOTE_GetLoadMessage` 打印进度；结束 `LIBSOTE_WaitEndTask`。
3. `generate_world(seed)`（`:355-395`）：`world-allocator.allocate(world_size, seed)` 建网格；对每个合法 `(q,r)`×20 面调 `get_tile_data`（`:280-314`）读 7 个量：`latitude(40,余纬)`、`longitude(41,取负)`、`elevation(1)`、`rugosity(43)`、`rock_type(35)`、`volcanic_activity(5)`、`plate(15)`；`is_land = elevation > 0`（`:307`）；坐标编码 `hex_coord_to_hex_number(face,q,r)` = `0x80000000 | (face<<26) | ((r & ~0x7FF)<<13) | (q & ~0x7FF)`（`:202-213`，`min_int = -2^31`）。写入 `world:set_tile_data(-r, -q, face, data)`（`world.lua:244-255`，`minus_longitude = -longitude`）。
4. `cleanup`：`libsote.clean_up_coro()`（`:397-418`）`LIBSOTE_StartTask(clean_up=6)`，释放 DLL 内部内存。
5. `post_tectonic`：`post-tectonic.run(wg.world)`。
6. `check_constraints()` 恒 `return true`（`world-generator.lua:114-116`），`constraints_failed` 重试路径目前是死分支。
7. `phase_02`：`gen_phase_02()`（`:171-225`）同步执行全部 Lua 后处理。

**DLL 参数表（`sote_params`，`libsote.lua:16-67`）的板块/地形/气候三组解读**

- 板块与构造：`SuperOceans=2, SuperContinents=1, MajorPlates=4, MinorPlates=11, MinorOceanPlates=8, majPlateExpansion=4, minPlateExpansion=3, plateRandomness=50, PlateSpeed=1.0, PercentCrust=40`。说明原 C++ 生成器是“少量主板块+若干次板块+大洋小板块+超大陆/超级大洋种子”的模板化板块构造；`PercentCrust=40` 为陆地地壳比例。
- 热点/地形：`MajorHotspots=4, ModerateHotspots=6, MinorHotspots=15, HotspotWidth=1.0`（火山热点 3 档）；`OldMountains/OldHills/AncientMountains/MountainPasses/MountainWidth/BeltLength/BeltFrequency` 全 1.0（造山带、老山、丘陵、鞍部、山宽、山带长度/频率的倍率）；`LargeIslandArcs=2.0, SunkenContinents=0.0`；`ContinentalShelves/ContinentalSlopes/AbyssalPlains` 各 1.0（大陆架/陆坡/深海平原倍率）。
- 气候求解器（C++ 版）：`evaporationConstant=5000.0, rainfallMultiplier=1.0, vapourAbsorptionFactor=0.00175, backgroundGreenhouseEffectFactor=0.21, rainfallThreshold=0.99, diffusionUpdatesPerClimateUpdate=3, diffusionStrength=1/80, passiveRainCoefficient=0.1, advectionStrength=0.4, iceCapCorrection=0.09, hadleyDrynessFactor=0.75, hadleyTemperatureImpact=0.75, hadleyTargetTemperature=306.15K, hadleyMinLat=0.349066rad(20°), hadleyMaxLat=0.6108655rad(35°), iceAgeSeverity=1.0, initialClimateTicks=SKIPPED`。从参数名可判定原 C++ 版是一套“蒸发→水汽吸收（指数衰减）→平流（advection）→扩散（diffusion）迭代 + Hadley 干燥/增温带”的二维水汽-温度输运求解器，迭代 3 次扩散；而 Lua 版（§3）是**纯规则表/标量场的一次性解析模型**，两者不是同一算法 `[推断，基于参数名]`。DLL 内还保留 `is_ice_age`/`volcanic_activity` 输出（§5 冰期冰盖用到），说明原版把冰期与热点火山都纳入了构造阶段。

**注意**：`generate_world` 对每个 `(q,r)` 做 20 次 FFI 取数 × 7 次 `LIBSOTE_GetVar`，`size=183` 时约 101 万次格数据获取（`20 × 50,509`），每次跨 FFI 调用 + Lua 表分配 `tile_data = {}`（`:281`），是 phase_01 取数的主要开销；且 `debug-control-panel.lua:11-15` 的 `align_to_sote_coords` 只在调试时启用，否则使用 `world-allocator.lua` 自生成的邻接（若与 DLL 内部邻接顺序不一致，水流/冰川等对邻居顺序敏感的算法会与原作者结果不同 `[推断]`——`randomness.lua` 的 `rng:random_int_max(num_neighs)` 起始方向依赖 `neighbors` 数组顺序，`glacial-formation.lua:228-231`）。

### 2.2 phase_02 完整顺序（`sote/libsote/world-generator.lua:171-225` 逐行）

| 序 | 阶段（profiling 名） | 调用 | 输入（读取的 SoA） | 输出（写入的 SoA/对象） | 关键外部依赖 |
|---|---|---|---|---|---|
| 1 | `gen-rocks` | `libsote.gen-rocks.run` | `rock_type, is_land, plate, seed` | `rock_type`(补 `acid_volcanics`)、`rock_layer` | `rock-layers.lua`、`pcg_hash` |
| 2 | `gen-climate` | `libsote.gen-climate.run` → `climate-simulation.run_hex(world)` + `world:cache_climate_data()` | `elevation, is_land, colatitude, minus_longitude` | `jan/jul_rainfall/temperature/humidity/wind_speed` | 全局 `WORLD.climate_cells`（256² 个 Lua 表） |
| 3 | `initial_waterbodies` | `gen-initial-waterbodies` + `def-prelim-waterbodies` | `is_land` | `waterbodies`、`waterbody_id_by_tile`、`perimeter`、`lowest_shore_tile` | BFS 洪水填充 |
| 4 | `initial_waterflow` | 设 `sand/silt/clay=333/334/333` → `create_elevation_list()` → `waterflow.run(world_gen)` → 清零土壤 | `elevation, ice, jan/jul_rainfall/temperature/humidity`、临时土壤质地 | `water_movement`、`true_elevation`、`tiles_by_elevation` | 堆排序 O(N log N) |
| 5 | `gen-bias-matrix` | `soils.gen-bias-matrix.run` | — | `tmp_float_2 = tmp_float_3 = 1`（占位） | 原偏置矩阵未完成 |
| 6 | `gen-parent-material` | `soils.gen-parent-material.run` | `rock_type, jan/jul_temperature, jan/jul_rainfall, water_movement, elevation, tmp_float_2/3` | `sand/silt/clay`(u16)、`mineral_richness` | 岩石特征表 |
| 7 | `glacial-formation` | `glaciation.glacial-formation.run` | 气候、`true_elevation`、`rock_type`、`waterbodies`、`mineral_richness` | `ice`、`ice_age_ice`、`silt`、`mineral_richness`（化学风化扣减+冰川粉砂） | 全局 RNG `world.rng` |
| 8 | `gen-dynamic-lakes` | `hydrology.gen-dynamic-lakes.run` | `jan/jul_rainfall`、`water_movement`、`true_elevation`、`waterbodies` | 新 `saltwater_lake/freshwater_lake` 水体、`water_level`、`lake_open`、`is_land`（被淹格变 false）、`water_movement` | 多轮前沿推进 |
| 9 | `gen-rivers` | `hydrology.gen-rivers.run` | `water_movement`、`true_elevation`、`waterbodies`、`ice` | `river/wetland` 水体、`source/drain/basin`、`water_movement`（水体内清 0） | 堆排序候选 |
| 10 | `gen-volcanic-silt` | `soils.gen-volcanic-silt.run` | `rock_type`、`slope_retention_factor` | `silt`、`mineral_richness` | 1% 概率火山灰源 |
| 11 | `gen-sand-dunes` | `soils.gen-sand-dunes.run` | `water_movement`、风、质地、坡度、`slope_retention_factor` | `silt`、`mineral_richness` | RNG 扩散 |
| 12 | `thinning-silts` | `soils.thinning-silts.run` | `true_water_for_tile`、`silt`、`sand/clay` | `silt`、`mineral_richness` | 纯函数 |
| 13 | `gen-bedrock-buffer` | `soils.gen-bedrock-buffer.run` | `is_land, sand/silt/clay/mineral_richness` | 同字段（100 轮 1/7 扩散） | 最重 O(100×N×6) |
| 14 | `gen-sediment-load` | `soils.gen-sediment-load.run` | 质地、`mineral_richness`、`water_movement`、`true_elevation`、`waterbodies`、气候、`colatitude` | `soil_organics`、质地、`mineral_richness`、`wb.sand/silt/clay/mineral/organic_load` | 多轮前沿推进 |
| 15 | `weather_alluvial_texture` | `soils.weather_alluvial_texture.run` | `wb.sand/silt/clay_load`、`wb.water_level`(改作平均流量)、`wb.river_slope`、`wb.drain` | `wb.silt_load`、`wb.sand_load`、下游 `*_load` | 沿 drain 链 1000 步 |
| 16 | `gen-alluvial-soils` | `soils.gen-alluvial-soils.run` | 坡度、`waterbodies`、`wb.*_load`、`wb.water_level` | 质地、`mineral_richness` | RNG 洪水扩散 |
| 17 | `recalc_waterflow` | `create_elevation_list()` → `waterflow.run(current)` → `run(january)` → `run(july)` | 最终地形/土壤/水体/雪 | `water_movement`、`jan/jul_water_movement`、`soil_moisture`、`snow` | 3 次全图重算 |

`initial_waterbodies`、`initial_waterflow`、`glaciers`、`recalc_waterflow` 四个函数内部再用 `prof.profile_and_get` 细分计时（`world-generator.lua:128-169`）；`profiling-helper.lua:3-7` 用 `os.clock()` 计 CPU 时间并打印毫秒。`debug-control-panel.lua:5-8` 提供 4 个 CSV 覆盖开关（`use_sote_climate_data/ice_data/soils_data/water_movement`），`world-generator.lua:42-108` 从 `d:\temp\sote\<seed>\*.csv` 读入原 C++ 版输出逐格覆盖——这是移植对拍的“黄金数据”通道，配合 `glaciation.align_rng`/`soils.align_rng`（`glacial-formation.lua:753-756`，RNG 种子改为 `world.seed + 19832`）保证与原版逐格一致 `[归纳]`。

### 2.3 `post-tectonic.lua`：无等高不变量

`pt.run(world)`（`sote/libsote/post-tectonic.lua:28-32`）循环 `fix_elevation` 直到没有相邻等高对：若某格与任一邻格 `elevation` 完全相等，就给该格 `+ rng:random()*0.001`（`:15-18`），并计数。`elevation` 是 `float`，`0.001` 量级在 `elevation` 动辄 0–8000 时接近 float 精度边缘，但通常足以打破相等 `[推断]`。该步骤是后续一切“按高程降序单趟汇流”（§4）的前提：降序处理时更高邻居已处理（`tmp_bool_1 = false`）、更低邻居尚未处理（`tmp_bool_1 = true`），`calculate-waterflow.lua:307-325` 只把水给 `tmp_bool_1[nti]` 为真的邻居；若存在等高，则 `total_elevation_diff == 0` 触发 `error("Total elevation difference is 0!")`（`:320`）。`gen-dynamic-lakes.lua:322-326` 还把恰好等于 0 的 `elevation` 改为 `0.1`（避免海平面格卡在 `is_land = elevation > 0` 的边界）。

### 2.4 遗留的 `plate-gen.lua`：原版板块构造的 Lua 草稿

`sote/game/world-gen/plate-gen.lua`（583 行）是作者尝试用 Lua 重写板块生成器的半成品，`disable_plate_gen = true`（`:14`）使其只走占位分支（直接创建 4+5+6+3+2+2=22 个板块对象，`:205-242`），且全仓只在 dev 调试按钮 `gam.debug_ui` 的“Run code”里被调用（`sote/game/scenes/game.lua:130, 258`）`[验证]`。但它暴露了原 C++ 板块生成器的工作方式，值得作为“自研板块生成”的参考：

- **模板数量**（`:18-27`）：`num_micro_plates=4, num_micro_ocean_plates=5, num_micro_clusters=3, num_small_plates=6, num_small_ocean_plates=3, num_large_land_plates=2, num_large_ocean_plates=2`；`expansion_rate` 微 2–3、小 3–5、大 6–8（`:211-228`）；`speed_floor=2, speed_ceiling=12`（`:31-32`）；`envelopment_threshold=0.7`（`:36`）。
- **初始地形**：每格 `elevation = 2000 * perlin(20, seed)^2.5 + 100`（`:41-50`），`value_to_overcome=1`。
- **选点**：板块起点随机抽 tile，要求两两大圆距离 ≥ `minimum_distance=3000 km`（`Tile:distance_to` 用 Vincenty 公式 ×6371，`sote/game/entities/tile.lua:540-567`），且 `minimum_distance` 每失败一次减 1（`:168-175`），因此是“软约束退火”；微板块聚成 cluster（距中心 ≤1500 km，簇内 4–8 个，`:100-149`）。原版代码存在无上限 `repeat` 死循环风险（`:127-145` 只有 `terminal_variable=500` 计数但未跳出外层 repeat），主报告已指出 `[归纳]`。
- **板块扩张**：`expansion_potential` 按 `expansion_rate * (elevation/1000)` 注入（`:205-225`），每 phase 把势能平分给尚未归属板块的邻居（`:265-286`），势能 ≥ `value_to_overcome` 即并入并扣减（`:290-296`），直到 `phase > 20` 或前沿空（`:327`）；外层 `terminal_variable=200` 轮封顶（`:344-345`）。
- **边界与吞并**：`plate_edge`=有外板块邻居的格，`plate_boundaries`=与每个邻板块相邻的边格列表（`:360-420`）；若某板块与某一邻板块的边界长度 ≥ `0.7 × 周长`，判定为被包围板块，将其全部 tile 并入包围者并删除，然后重算边界（`:420-470`）。这正是“微板块聚簇→地中海式小板块”的机制雏形。

**迁移价值**：这套“Perlin 初始高程 + 势能扩散归属 + 包围吞并”的板块划分算法复杂度仅 O(N × 邻居)，没有物理模拟，适合作为 WorldBox-like 的“板块归属/造山带骨架”廉价替代；但要补上真正的聚合/张裂边界高程增量（本文件没有），否则只得到 Voronoi 式板块分区。

