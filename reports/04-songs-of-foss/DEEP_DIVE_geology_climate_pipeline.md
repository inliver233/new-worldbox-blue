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

---

## 3. 气候模拟：256×256 标量场规则模型（`sote/game/climate/`）

### 3.1 设计总览

气候不是逐 tile 解方程，而是在**独立的 256×256 等距圆柱格网**（65,536 个 `ClimateCell` Lua 表）上做一套“解析规则 + 若干次邻域平滑”的标量场推导，再把结果双线性插值 + 高程递减写回 1,004,672 个 tile。它没有任何迭代求解器（不是能量平衡/浅水方程），也没有水汽输运；风的“盛行方向”用两次反向一维扫描 + 纬度权重融合来廉价近似。

`ClimateCell` 字段（`sote/game/entities/climate-cell.lua:1-29, 39-78`）：`cell_id, elevation, water_fraction, january/july_temperature/rainfall/humidity/wind_speed, hadley_influence, med_influence, itcz_january, itcz_july, left_to_right_continentality, right_to_left_continentality, true_continentality, distance_to_sea, left_to_right_rain_shadow, right_to_left_rain_shadow, true_rain_shadow, saldo_north, saldo_south, water_tiles, land_tiles, cache[10]`。其中 `cache` 是 10 个槽位的复用数组（平滑时用 `cell.cache[1]` 暂存，`:13-19`），避免每次分配表。

坐标约定（`sote/game/climate/utils.lua`）：索引 1 基，`get_x_y(i)` 先减 1 再取 `x = i % 256, y = floor(i/256)`（`:39-44`）；`get_id(x,y) = x + y*256 + 1`（`:50-53`）；x 环绕 `get_x`（`:13-22`），y 截断 `get_y`（`:27-33`）；`longitude(x) = ((x+0.5)/N*2-1)*π`（`:58-64`）；`latitude(y) = -((y+0.5)/N - 0.5)*π`（`:69-74`，北纬为正）；`latitude_degrees` 同理 ×180（`:79-84`）。

### 3.2 预处理管线（`buffer-tile-data.lua:17-21` 的 `run_hex(world)`）

顺序固定：`reset-cell-data` → `calculate-grid-elevation` → `run_common`（`calculate-distance-to-sea` → `calculate-saldo` → `calculate-saldo-based-zones` → `calculate-continentality` → `post-process-tile-data`）→ `simulate_climate()`。逐步：

**(1) `reset-cell-data.run_hex(world)`**（`reset-cell-data.lua:3-27`）：`reset_climate_cells()` 重建 65,536 个 `ClimateCell`（注意它操作的是全局 `WORLD.climate_cells`，而非参数 `world` 的——生成期靠 `world.empty()` 已把 `WORLD` 换成同一个世界对象来“碰巧”成立，`:5-7`）；随后 `world.climate_cells[i+1] = ut.get_climate_cell(lat, lon)`（`:23-26`），即每个 hex tile 指向其所属气候格的引用。`ut.get_climate_cell`（`utils.lua:97-111`）按 `floor((0.5 + 0.5*lon/π)*N)`、`floor((0.5 + lat/π)*N)` 定位，双向 clamp 到 `[0,255]`。

**(2) `calculate-grid-elevation.run_hex(world)`**（`calculate-grid-elevation.lua:3-46`）：对每个 tile，`cell.elevation = world.elevation[i]`（`:35`，**覆盖**而非累加），统计 `land_tiles/water_tiles`；随后 `update_climate_cells()` 对所有格 `cell.elevation = cell.elevation / tt`（`:7`，`tt = land_tiles + water_tiles`），`water_fraction = water_tiles / tt`（`:8`）；空格按 `water_tiles=1, water_fraction=1`。**缺陷**：`elevation` 被“最后一个写入的 tile 高程 ÷ 格内 tile 总数”，不是格平均，普遍偏小（`size=183` 时每格约 15 个 tile，高程缩 15 倍）`[验证，代码事实]`。后果：`climate-simulation.lua:254-255` 的风速项 `(clamp(elevation,0,4500)/4500)^2` 几乎为 0；`calculate-continentality.lua:32,39` 的雨影高差 `delta_ele` 也偏小约 15 倍——这会使雨影效应整体偏弱。迁移时必须改为累加再除（`cell.elevation = cell.elevation + world.elevation[i]`），并考虑仅对陆地 tile 求平均。

**(3) `calculate-distance-to-sea.run()`**（`calculate-distance-to-sea.lua:3-100`）：多源 BFS。先把所有 `water_fraction > 0` 的格标记并入队（`:9-46`），随后出队直到队空：未标记的格出队后置 `marked`，检查已标记邻居取 `distance_to_sea + 1` 的最小值（`:58-97`），未标记邻居重新入队。复杂度 O(65536×8)。**缺陷**：`top_cell` 写成 `ut.get_id(right, up)`、`bottom_cell` 写成 `ut.get_id(right, down)`（`:84, 92`），与 `top_right_cell/bottom_right_cell` 重复，漏了正上/正下两个方向；结果是南北向距离被低估/偏斜 `[验证，代码事实]`。另注意队列是 `engine.queue`，同一格可能被多次入队，但 `marked` 保证只处理一次。

**(4) `calculate-saldo.run()`**（`calculate-saldo.lua:8-33`）：对每一列 `x`，累加 `val = (1 - water_fraction) * |sin(lat)| / N` 到 `saldo_north`（`l>0`）或 `saldo_south`，写回该列所有格。语义：每列陆地的“半球加权盈余”，用于把 ITCZ/Hadley/地中海带向陆地更多的一侧整体偏移。

**(5) `calculate-saldo-based-zones.run()`**（`calculate-saldo-based-zones.lua:9-66`）：`apply_saldo_based_variable(center, thickness, saldo_influence, mirror, apply)`：
```
cont = clamp(saldo_north - saldo_south, -0.22, 0.22) / 0.22   -- -1..1
dist = cont * cells_per_degree * saldo_influence              -- cells_per_degree = N/180
new_center  = N/2 + center*cells_per_degree + dist
mirr_center = N/2 - center*cells_per_degree + dist            -- mirror=true 时再用
y 在带内: influence = 1 - |center - y| / thickness
```
四条带：Hadley `center=24°, thickness=10, influence=6, mirror=true`（`:43-45`）；ITCZ 1 月 `center=-8°, thickness=15, influence=3, mirror=false`（`:47-49`）；ITCZ 7 月 `center=+8°, thickness=15, influence=-3`（`:50-52`）；地中海 `center=32°, thickness=8, influence=4, mirror=true`（`:59-61`）。之后 ITCZ 按 `dist_factor = min(N, distance_to_sea/0.1)/N` 衰减（`:53-57`，越靠海 `dist_factor` 越大→衰减越多→ITCZ 越弱），地中海按 `distance_to_sea/0.05`（`:62-65`）。注意 `influence` 在 `[0,1]`（带内线性），负的 `saldo_influence=-3` 只是把带中心往反方向移。

**(6) `calculate-continentality.run()`**（`calculate-continentality.lua:4-116`）：常量 `CONTINENTALITY_INCREASE=0.5, MAX_INC_ELE=10000, RAIN_SHADOW_DECREASE_RATE=30, RAIN_SHADOW_BASE_DECAY=6`（`:7-10`）。每行 `y` 做两遍扫描（`do_one`，`:16-80`）：先找行内第一个 `water_fraction>0` 的格作起点（`:19-26`；整行无水则陆地全 `cont=1, rs=0`，`:65-79`）；沿方向逐格：
- 水格：`cont = max(0, cont - (1/N)*0.5*4)`，`rs = max(0, rs - water_fraction*(1/N)*30)`，输出 `cont=0, rs=0`（`:41-52`；`:46` 的 `if cell.water_fraction == 0` 在 `water_fraction>0` 分支内恒假，是死分支）；
- 陆格：先输出当前 `cont/rs`，再 `cont = min(1, cont + (1/N)*0.5)`（`:53-57`）；
- 每步雨影：`delta = max(0, ele - prev_ele)`，`rs = clamp(rs + delta/10000, 0, 1)`，再 `rs = max(0, rs - (1/N)*6)`（`:59-63`）。

即“每经过 1 格陆地大陆度 +0.5/N，跨 1 格水 -2/N；每升高 1 单位雨影 +1/10000，每格基础衰减 6/N”。左→右写 `left_to_right_*`（`:83-89`），右→左写 `right_to_left_*`（`:91-97`）。最后按纬度融合（`:100-114`）：
```
scaled_lat = 6 * lat_deg / 90
w_LR = sigmoid(scaled_lat)^6 + sigmoid(-scaled_lat)^6
true_rain_shadow   = LR_rs*w_LR + RL_rs*(1 - w_LR)
true_continentality= (LR_cont*w_LR + RL_cont*(1 - w_LR)) * 2/3   -- 源码注释 "don't ask me why" (:113)
```
`w_LR` 在赤道附近≈1（信风自东向西→取左→右扫描结果，即从西岸向内陆推进）、中纬度≈0（西风自西向东→取右→左扫描结果，即从东岸向内陆推进），极地又≈1 `[推断，基于 sigmoid 形状]`。乘 2/3 是无解释的经验缩放。

**(7) `post-process-tile-data.run()`**（`post-process-tile-data.lua:4-63`）：`apply_from_closure` 对全格做 5 点均值（左/右/上/下/自身，x 环绕、y 截断）先写入 `cell.cache[1]` 再统一回写（Jacobi 式双缓冲）；对 `true_continentality`、`true_rain_shadow`、`med_influence` 各 **6 次**（`:27-43`）；然后 Hadley 先 `had *= (1 - clamp(left_to_right_continentality/0.025, 0, 1))` 再 `sqrt`（`:47-55`），再 6 次 5 点平滑（`:56-62`）。6 次 5 点平滑近似高斯模糊，扩散半径约 √6 ≈ 2.4 格（约 2.4×0.7° ≈ 1.7° 纬度 ≈ 190 km）`[推断]`。

### 3.3 气候合成公式（`sote/game/climate/climate-simulation.lua:35-274`）

常量（`:4-33`）：`BASE_TEMPERATURE_DEVIATION=0, BASE_RAINFALL_DEVIATION=0, AXIAL_TILT_TEMPERATURE_DEVIATION=0`（轴向倾角项被置 0 失效）；`HADLEY_CONTINENTALITY_DIVISOR=0.05, HADLEY_TEMPERATURE_IMPACT=6.0, OROGRAPHIC_LIFT_MULTIPLIER=1.0, ITCZ_RAINFALL_IMPACT=200.0`；`SEASONALITY_TEMPERATURE_BASE=400.0, SEASONALITY_RAINFALL_BASE=200.0`；`AXIAL_TILT_WINTER_TEMPERATURE_DIVISOR=1.0, SUMMER=30.0, WINTER_RAINFALL_DIVISOR=40.0, SUMMER=10.0`；`MEDITERRANEAN_SUBTRACTION_CONSTANT=0.05, MEDITERRANEAN_COAST_IMPACT_MULTIPLIER=1.0`；湿度 4 个（`HUMIDITY_DISTANCE_TO_SEA_DIVISOR=25, FACTOR=0.25, RAINFALL_DIVISOR=350, TEMPERATURE_DIVISOR=50`）；风速 9 个（`ELEVATION_CAP=4500, LATITUDE_DIVISOR=40, DISTANCE_TO_SEA_FACTOR=1, RAIN_SHADOW_FACTOR=3, ELEVATION_FACTOR=8, LATITUDE_FACTOR=1, CONTINENTALITY_FACTOR=1, HADLEY_FACTOR=5, MULTIPLIED_DISTANCE_AND_LATITUDE_FACTOR=2`）。

对每个格（`for i, cell in pairs(WORLD.climate_cells)`，`:39`）：

**预处理**（`:69-76`）：`hadley = (cell.hadley_influence)^0.25`（两次 `sqrt`）；`land_in_cell = 1 - water_fraction`；`rs_mult = max(0, 1 - true_rain_shadow)`；`itcz_jan = itcz_january * rs_mult`，`itcz_jul = itcz_july * rs_mult`。

**① 纬向基温（℃）**（`:79-114`）按 `|lat|` 分段线性，每段 `lower`（冬）/`higher`（夏）：

| |lat| 区间 | lower（冬） | higher（夏） |
|---|---|---|
| >80° | `-20 - (lat-80)*10` | `0 - (lat-80)*10` |
| 68.5–80° | `-10 → -20` | `10 → 0` |
| 59.5–68.5° | `-3 → -10` | `18 → 10` |
| 43.1–59.5° | `6 → -3` | `22 → 18` |
| 21–43.1° | `30 → 6` | `32 → 22` |
| 5–21° | `29 → 30` | `30 → 32` |
| 0–5° | `28 → 29` | `28 → 30` |

北半球 `jan_temp_base = lower`、`jul = higher`；南半球互换（`:104-114`）。轴向倾角偏差项恒为 0。

**② 基础降水** = 70 mm/月（1、7 月同），叠加 ITCZ：`rain_base += itcz_influence * 200`（`:117-128`）。`extra_deposit`（地形抬升）当前恒 0（`:73`，`:227-228` 加了个 0）。

**③ 大陆度季节性**（`:134-167`）：
```
f = true_continentality
is_tropics  = 1 - (sigmoid(7*lat)^6 + sigmoid(-7*lat)^6)   -- 赤道≈0.97，中高纬≈0
is_temperate= 1 - is_tropics
f = 16*f*f
if |lat| < 30: f *= |lat|/30
if |lat| > 75: f *= ((90-|lat|)/15)^3                       -- 极地涡旋区衰减
temp_diff = clamp(f * 400 * is_temperate, 0, 40) * (1 - hadley)
rain_diff = f * 200 * is_temperate
北半球: jan_temp -= temp_diff/1 ; jul_temp -= temp_diff/30 ; jan_rain -= rain_diff/40 ; jul_rain -= rain_diff/10
南半球: 1 月与 7 月角色互换
```
即内陆冬季大幅降温（/1）、夏季小幅降温（/30）；降水冬季少减（/40）、夏季多减（/10）——即“内陆夏季更干” `[代码事实；与真实大陆性气候夏季多雨相反，属经验调参]`。

**④ 内陆干燥**：`rain *= 1 - min(0.9, sqrt(true_continentality))`（`:175-178`）。
**⑤ 距海干燥**：`rain *= 1 - min(0.9, max(0, (distance_to_sea - 10)/75))`（`:181-182`）——距海 10 格内不干，85 格后封顶 -90%。

**⑥ 地中海气候**（`:189-206`）：`val = max(0, med_influence - 0.05)`；`q = left_to_right_continentality * 30`；`we_val = max(0, val*(1-q))`；若 `we_val < 0.1` 则 `ew_val = val^2 * min(1, val)`（即 val³ 量级）；北半球 1 月 `rain *= 1 + (we-ew)`、7 月 `*= 1 - (we-ew)`（南半球对调）。西岸（`q` 小）→ `we` 大 → 冬湿夏干；东岸 → `we` 小 → `ew` 主导 → 冬干夏湿。

**⑦ Hadley 带**（`:211-217`）：`cont_hadley_factor = min(1, true_continentality/0.05)`；`hadley = hadley * land_in_cell * (1 - max(0, itcz_jan+itcz_jul)) * cont_hadley_factor`；`temp += hadley * 6.0`；`rain *= 1 - hadley^0.25`。

**⑧ 雨影**：`rain *= rs_mult` **连续两次**（`:222-225`，等效平方；源码如此，疑似重复粘贴但形成非线性强化）。

**⑨ 写回**（`:234-237`）：`january/july_rainfall = clamp(rain, 0, 350)`；温度不截断；`january/july_temperature` 写回。

**⑩ 湿度**（`:244-248`）：`dist_factor = 1 - min(distance_to_sea/25, 1)`；`humidity = 0.25*dist_factor + 0.75*max(rain/350, min(1, 1 - temp/50))`。

**⑪ 风速（标量）**（`:254-272`）：`elev_factor = (clamp(cell.elevation,0,4500)/4500)^2`；`lat_factor = min(1, |lat|/40)`；`base_wind = dist_factor*1 + (1-rs_mult)*3 + elev_factor*8 + lat_factor*1 + true_continentality*1 + hadley*5 + dist_factor*lat_factor*2`；`itcz_factor = (1 - 0.9*(itcz_jan+itcz_jul)/2)^2`；`wind = base_wind * itcz_factor`；1 月与 7 月相同（`:271-272`）。

### 3.4 tile 采样与季节插值

`ut.get_tile_lerp_factors(lat, lon)`（`utils.lua:124-144`）把经纬度映射到 4 个格与双线性权重；`ut.get_climate_data(lat, lon, elevation)`（`:154-172`）对 1/7 月降水与温度做四格双线性，再减 **`TEMP_DELTA_PER_KM = 4.3` × elevation/1000**（`:168-171`，高程 1000 m 降 4.3℃）；`get_humidity_and_wind_speed`（`:181-194`）同理。`world:cache_climate_data()`（`sote/libsote/world.lua:384-397`）对 1M tile 各做一次 4 格插值写入 8 个 float。

季节插值：`world:get_temperature_for(ti, month) = lerp(jan, jul, 1 - |month-6|/6)`（`world.lua:408-410`），`get_rainfall_for`/`get_humidity_for` 同式并截断 ≥0（`:414-422`）。即 `month=0`（1 月）→因子 0→jan 值；`month=6`（7 月）→因子 1→jul 值。因此 12 个月温度/降水是**两段线性**（1→7 月升、7→1 月降），没有季风突变，也没有年际变化。

### 3.5 柯本分类（`sote/game/climate/koppen.lua`）

`KOPPEN` 列表 30 项含 `W`（水）与 `R`（错误占位，函数从不返回 `R`）（`:5-17`）；`KOPPEN_COLORS` 为 30 个 RGB 色表（`:19-49`）；`get_koppen(janT, julT, janR, julR, is_land)`（`:57-175`）：
- 非陆地 → `'W'`；
- `avgT = (janT+julT)/2`；`P_year = 12*(janR+julR)/2`（用两月均值×12 近似年降水）；
- `minT/maxT`；`driest = min(janR, julR)`；`winter_precip/summer_precip` 按 `janT < julT` 判定；
- 干燥线 `threshold_b = avgT*20`，`seasons_factor = summer/(summer+winter)`（`>=0.7` 加 280、`>=0.3` 加 140）——柯本干燥线两季变体；
- `P_year < threshold_b` → B；`< 0.5*threshold_b` → BW（`avgT>18` 为 `BWh` 否则 `BWk`），否则 BS（`BSh/BSk`）；
- `minT >= 18` → A：`driest>=60` → `Af`；`driest >= 100 - P_year/25` → `Am`；否则 `Aw`；
- `maxT > 10` → C（`minT >= -3`）或 D：冬雨占比 >0.7 → s；夏雨占比 >0.7 → w；否则 f；再按 `maxT > 22` → a、`>18` → b、否则 c；
- 否则 `maxT >= 0` → `ET`，`<0` → `EF`。

柯本只用于地图模式（`sote/game/map-modes/climate.lua:16-27` 的 `kopp.get_koppen`）与地块检查器（`tile-inspector.lua:709`），不参与任何模拟。

### 3.6 太阳辐照与“气候随时间变化”

`sun.yearly_irradiance(lat_deg)`（`sote/game/climate/sun.lua:12-23`）：`colat = π/2*(90-lat)/90`，返回 `max(0, -colat*(colat-3.1415) + 1.7)`，注释称抄自旧 C# 的抛物线近似（`:3-11`，并留有 `TODO: vary it based on cloud cover`）。仅用于 `plant-simulation` 光照乘子与 `gen-sediment-load` 有机质。

**随时间的气候变化：Lua 版没有。** 运行期 `WORLD:tick()` 的月度循环（`sote/game/entities/world.lua:368-689`）不含任何气候/水文/侵蚀重算；唯一的动态环境量是定居省份植被的线性弛豫（§8）。冰期信息只以 `ice_age_ice` 静态字段保留（来自世界生成时的 `process_age(AGE_TYPES.ice_age)`，§5）。DLL 参数里虽有 `iceAgeSeverity=1.0`，Lua 侧没有对应接口。若需要“气候漂移”，要么重跑 `climate-simulation.run_hex`，要么另写偏移层 `[推断]`。

---

## 4. 水文系统：按高程降序的多流向汇流 + 湖泊蓄水 + 河网拓扑（`sote/libsote/hydrology/`）

### 4.1 数据结构与不变量

`waterbody.lua:4-12` 的 `TYPES`：`ocean=0, sea=1, saltwater_lake=2, freshwater_lake=3, river=4, wetland=5, invalid=6`。水体对象字段（`:14-39`）：`id, tiles(Lua 数组), type, basin, water_level, river_slope, perimeter(Lua 哈希集合 ti→true), lowest_shore_tile, lake_open, source(数组), drain(水体引用), tmp_float_1, sand_load, silt_load, clay_load, mineral_load, organic_load`。`kill()` 清空但保留 `type/water_level/lowest_shore_tile/lake_open` 等字段（`:41-54`）供 id 回收复用；`world:create_waterbody` 优先从 `killed_waterbodies` 取 id（`sote/libsote/world.lua:500-514`），`kill_waterbody` 清 `waterbody_id_by_tile` 并排序回收表（`:526-534`），`merge_waterbodies(to, from)` 合并 tiles 与 perimeter 并 kill `from`（`:572-583`）。`build_perimeter` 收集所有邻接陆地格（`waterbody.lua:96-107`），`set_lowest_shore_tile` 取 perimeter 中 `true_elevation_for_waterflow` 最低者（`:110-122`）——这两个是湖泊“溢流口”的基础。

**`true_elevation` 的三种定义**（`sote/libsote/world.lua:432-467`），不同阶段用不同版本，是最易踩坑处：
- `update_true_elevation`（`:451-455`）：陆地 = `elevation + ice`；水面 = 水体 `water_level + ice + 0.0001`（`:442-449`）。用于水流汇流（`create_elevation_list`，`:469-472`）。
- `update_true_elevation_for_waterflow`（`:457-461`）：陆地 = `elevation + ice`；水面 = `elevation*0.001 + ice`（把深海深度压缩到 0.1% 量级，仍可比较冰盖高低，`:432-438`）。用于动态湖泊与冰川。
- `update_true_elevation_for_glaciation`（`:463-467`）：陆地 = `elevation`，水面 = 0。

### 4.2 初始水体与分类

- `gen-initial-waterbodies.run(world)`（`gen-initial-waterbodies.lua:8-37`）：对每个 `is_land == false` 且无有效水体的格，BFS 洪水填充整个连通水域，先全部建为 `ocean`（`:15`，注释“everything seems to start out as oceans?”），相邻判定只看 `is_land` 与是否已有有效水体。
- `def-prelim-waterbodies.run(world)`（`def-prelim-waterbodies.lua:3-16`）：`#tiles > 5000` → `ocean`，否则 `saltwater_lake`；`build_perimeter`、`set_lowest_shore_tile`、`water_level = 0`。阈值 5000 格 ≈ 全球 0.5% 的格数。

### 4.3 地表水量平衡（`calculate-waterflow.lua`，522 行）

`cwf.TYPES = {january=1, july=2, current=3, world_gen=4}`（`:4-9`）；常量 `MONTH_OF_FIRST_MELT = 3`、`SOIL_MOISTURE_MULTIPLIER = 4`（`:31-32`）。入口 `cwf.run(world, flow_type, month, year)`（`:489-517`）：清空临时数组（`tmp_float_1..4=0, tmp_bool_1=true`，`:15-21`）→ 清湖泊 `wb.tmp_float_1 = 0`（`:23-29`）→ `process_waterflow` 按 `tiles_by_elevation` **从高到低**逐格调 `process_tile_waterflow`（`:370-374`）→ `apply_waterflow` 按 `flow_type` 写 `jan/jul/water_movement`（`:377-391`，`world_gen` 与 `current` 都写 `water_movement`）→ 仅 `current` 再跑 `initialize_soil_moisture` → `soil_waterflow` → `apply_soil_moisture`（`:512-516`）。

`process_tile_waterflow`（`:51-365`）分支树（每格）：
1. 读 `is_land, jan/jul_rainfall/temperature, seasonal_rainfall/temperature/humidity, sand/silt/clay, total_soil`（`:54-69`）。
2. **降水→可动水 `tmp_float_2`**：
   - 有冰（`ice > 0`，`:89-111`）：`january` 模式且 1 月更暖 → `janR+julR`；`july` 且 7 月更暖 → 同；`world_gen` → `(janR+julR)/2`；`current` → 仅北半球月份 `3..8`（南半球 `(month+5)%12`）释放 `(250 + x^3) * 6 * (janR+julR) * (sin(π*(x-3+1)/7) / 946)`（`:106-108`，经验“融冰释放曲线”）。
   - 无冰且 `seasonal_temp <= 0`（`:113-132`）：陆地按 `temp_mult = min(1, temp/-10)` 把 `rain*temp_mult` 累进 `snow`，余下 `(1-temp_mult)` 进 `tmp_float_2`；水面调 `open_issues.add_sea_ice`（空实现，只置 `snow=0`，`:131`）。
   - 温暖（`:134-164`）：`january` → `janR`；`july` → `julR`；`world_gen` → `(janR+julR)/2`；`current` → `seasonal_rainfall`，且若 `snow>0` 融雪：`soil_depth_factor = total_soil<1000 ? 0.75*(total_soil/1000)+0.25 : 1`；`melt_mult = (sand%*0.65 + silt%*0.85 + clay%*1)/3`；`melt_qty = min(snow, (T*15 + T*snow*melt_mult) * soil_depth_factor)`（`:149-162`）。
3. **水面格**（`:182-206`）：`body.lake_open` 的湖 → 把 `tmp_float_1[ti] + tmp_float_2[ti]` 加到 `tmp_float_1[body.lowest_shore_tile]` 与 `body.tmp_float_1`；否则若为咸水/淡水湖 → 只累加 `body.tmp_float_1`；海洋不做任何事。**缺陷**：`:196` 的条件 `elseif body and body.type == wb_types.saltwater_lake or body.type == wb_types.freshwater_lake then` 因 `or` 优先级在 `body == nil` 时会访问 `body.type` 报错（Lua 的 `and` 优先于 `or`）——只有当无水体引用的水面格（如新淹没的湖格尚未登记）走到这里才会触发 `[推断，静态分析]`；应改为 `elseif body and (body.type == ... or body.type == ...)`。
4. **陆地格**（`:208-326`）：
   - 无冰时：`soil_depth_factor = min(total_soil, 1000)/1000`；`capacity = (sand%*0.25 + silt%*0.75 + clay%*1) * soil_depth_factor * 5000`（`:215-221`）存入 `tmp_float_3`；`organic_factor = open_issues.calc_organic_factor(soil_organics) = floor(organics/1000)^0.5 + 1`；多年冻土折减 `winter_depression_factor`（`wgu.winter_depression_factor(janT,julT)`：若 `winter<0` 且 `|winter|>|summer|` 返回 `(|winter|-|summer|)*2`，`world-gen-utils.lua:6-16`），若 `seasonal_temp - wdf < -10` 则 `permafrost_factor = 1 - clamp((T-wdf+10)/-10, ...)`（`:227-237`）；土壤水损失 `water_loss = soil_moisture * (1 - soil_depth_factor*(sand_factor+silt_factor+clay_factor)) * permafrost_factor`（`:239-251`，各质地系数 `sand%*(1-0.85/(org*12))`、`silt%*(1-0.25/(org*6))`、`clay%*(1-0.10/(org*6))`）；`current_saturation` 恒 0（`open-issues.lua:15-18`）；`infiltration = (sand%*0.9 + silt%*0.75 + clay%*0.1) * (1 - current_saturation)`（`:257`）；`rain_in = tmp_float_2 * infiltration * 4`；`moving_water_in = (tmp_float_1^0.6 / 4) * infiltration * 4`（`:258-262`）；若 `soil_moisture + total_water_added < capacity` 则全部入渗（`tmp_float_1 += tmp_float_2 - (rain_in+moving_water_in)/4`），否则填满容量、超出部分回到 `tmp_float_1`（`:268-274`）。
   - 有冰时：`tmp_float_1 += tmp_float_2`（`:279-282`）。
   - **蒸发**（`:289-302`）：仅 `tmp_float_1 < 6000` 且 `seasonal_temp > 0` 时 `evaporation_volume = sqrt(tmp_float_1)/seasonal_humidity`；源码注释：“Don't evaporate big rivers — we don't want to kill our Niles!”（`:292`）——≥6000 的大河永不蒸发。
   - **汇流**（`:304-325`）：`total_elevation_diff = Σ_{邻居 nti 且 tmp_bool_1[nti]} (true_elevation[ti] - true_elevation[nti])`；再按 `elev_diff/total * tmp_float_1[ti]` 分配给每个 `tmp_bool_1[nti]` 为真的邻居（这些是尚未处理的低邻居，因为降序遍历、已处理者 `tmp_bool_1=false`，`:52` 每格处理时置 false）。这就是“单趟 MFD（多流向按高差加权）”，复杂度 O(N×6)，无迭代、无汇流累积的二次遍历。

**土壤水侧向流**（仅 `current`）：`initialize_soil_moisture`（`:393-414`）：淡水湖格 `soil_moisture = wb.tmp_float_1^0.6`、咸水湖 `^0.55`，容量 `tmp_float_3 = 3000`；`soil_waterflow`（`:423-476`）：按降序遍历陆地与淡水湖格，找容量饱和度 `soil_moisture/tmp_float_3` 更低的邻居，`deficit_difference = 自身饱和度 - 邻居加权平均饱和度`，`water_up_for_grabs = deficit_difference * soil_moisture / 2`，按邻居亏缺占比转移；上坡方向乘 `elevation_mult = 0.75^(elev_diff/50)`（`:467-468`）；`apply_soil_moisture` 把 `tmp_float_4` 加回（`:478-483`）。源码注释承认“soil_waterflow 不区分 flow_type 是容易出错的隐患”（`:424-427`）。

**流量分级**（`sote/libsote/world-loader.lua:21-40` 的 `gen_water_movement_rank`）：`<100` 黏土红、`<500` 红、`<2000` 橙、`<6000` 黄、`<15000` 绿、`<100000` 青蓝、`<1000000` 深蓝、否则 7。生成期 `world_gen` 模式先以统一质地 `333/334/333` 跑一遍（`world-generator.lua:142-145`），所以这一遍的入渗/容量是“标准壤土”近似；真正带土壤质地的是最后 `recalc_waterflow` 的 `current/january/july` 三次（`:150-159`）。

### 4.4 动态湖泊（`gen-dynamic-lakes.lua`，379 行）

算法本质：把每格 `janR+julR` 作为可动水，沿坡面逐轮前沿推进，遇到局部洼地就蓄水成湖，水满则溢流/合并/扩湖，直到前沿为空。关键步骤：
- `find_start_tiles()`（`:19-45`）：`tmp_float_2 = janR + julR`（`<15` 时 ×0.75 模拟沙漠蒸散），`set_water_movement_for_lakes` 把水体格的 `water_movement` 清零（`open-issues.lua:29-31`），`true_elevation < 0` 跳过，把“没有更高邻居”的格作为 `water_flow_now` 初始前沿。
- `water_flow_from_tile_to_tile()`（`:47-143`）：按 `water_movement` 估额外蒸发（`<25` 加 1、`<20` 加 2、`<10` 加 3，乘两月湿度均值，`:51-64`），`water_to_give = max(0, tmp_float_2 - evap)`；有更低邻居（水体格用 `wb.water_level` 作高程）时按高差占比分配，进入水体的累加到 `nwb.tmp_float_1`，进入陆地的写入 `tmp_float_3[nti]` 并加入下一轮前沿 `water_flow_later`（每轮每格只加一次，`:89-117`）；**无更低邻居且无水体**时新建 `saltwater_lake`（`is_land[ti]=false`、邻格入 perimeter、`set_lowest_shore_tile`、`water_level = true_elevation_for_waterflow`、`tmp_float_1 += water_to_give`，`:122-138`）。
- `resize_lakes()`（`:256-273`）：每个非海洋且有 `tmp_float_1 > 0` 的水体，`water_to_disburse = tmp_float_1 / lake_divisor`（`lake_divisor = 20`，`:145`），清零 `tmp_float_1`，循环 `manage_expansion_and_drainage` 直到水用完。
- `manage_expansion_and_drainage(wb, water)`（`:171-254`）：`volume_to_fill = (lowest_shore_elev - water_level) * size`（`:174`，“高程差×格数”作为体积单位）；水不够 → `water_level += water/size` 返回 0（`:178-182`）；够 → 水位抬到最低岸格高程、扣掉体积，检查最低岸格邻居：若邻水体水位相等 → `merge_waterbodies` 并把该岸格并入（`:205-226`）；若存在更低邻居（非本湖）→ `lake_open = true`、`type = freshwater_lake`，剩余水 `×20` 写回岸格 `tmp_float_2` 与 `water_movement` 并加入下一轮前沿（`:229-246`，注释“Convert back to centimeters”说明 `lake_divisor` 是厘米/体积换算的阻尼）；否则把最低岸格并入湖体并继续（`:250-253`）。
- `prep_for_next_round()`（`:275-295`）：把本轮 `tmp_float_3` 累加到 `tmp_float_2` 与 `water_movement`，交换前沿列表。
- `dl.run`（`:317-358`）：先 `fill(tmp_bool_1, false)`；把恰好 `elevation == 0` 的格改为 `0.1`（`:322-326`）；`update_true_elevation_for_waterflow`；`find_start_tiles`；`water_flow_phase`；最后把湖体内所有格 `is_land = false`（`:351-357`）。源码大段注释（`:332-347`）说明了作者设计意图：世界生成期跑一次“类降雨侵蚀”确定河网与泥沙负荷，运行期每 tick 只做便宜得多的水量再分配，季节变化用 1 月/7 月两套降雨各跑一遍来推断河流季节性。

### 4.5 河网、流域、湿地（`gen-rivers.lua`，575 行）

`rivers.run(world)`（`:517-549`）复用临时数组：`true_lake = tmp_bool_1, true_river = tmp_bool_2, fork_count = tmp_int_1`，逐阶段计时。十阶段：

| 序 | 函数（行号） | 逻辑 | 阈值 |
|---|---|---|---|
| 1 | `construct_start_locations`（`:41-57`） | 遍历所有 `is_lake_or_ocean` 水体的 perimeter，`water_movement >= 6000` 的岸格进 `initial_candidates`；再把所有水体内格 `water_movement` 清零 | 河口 6000 |
| 2 | 堆排序（`:533-540`） | `heap_sort_indices_with_lambdas2` 按 `true_elevation` 升序排候选（最低河口先处理） | — |
| 3 | `construct_drainage_basins` → `process_drainage_basins`（`:59-109`） | 从河口向上游 BFS：无有效水体且 `water_movement > 2000` 且高程更高的陆格并入临时 `river` 水体；遇到淡水湖则记 `stored_bodies[nti]=nwb`、把格改指向当前盆地、`nwb.basin = wb` 并借湖出口继续上溯 | 2000 |
| 4 | `tag_and_prep_all_tributaries`（`:145-211`） | 找源头：`water_movement >= 6000`、`ice == 0`、有有效水体、且同水体内不存在更高且 ≥6000 的邻格；再把所有淡水湖 `lowest_shore_tile` 也作为候选标 `true_lake`；按高程升序排序；从每个候选沿“最低的下游水体格”（`find_path_using_waterbodies`，`:111-143`）走，沿途 `fork_count[ti] += 1` | 源头/干流 6000，支流 2000 |
| 5 | `kill_old_basins`（`:213-229`） | 把旧 `river` 水体成员记到 `watershed[ti]` 并销毁旧水体；海洋/咸水湖格 `fork_count = 1e6`、`true_river = true` | — |
| 6 | `split_river_up_into_tributaries` → `process_tributary`（`:270-317`） | 从每个候选沿 `watershed` 向下游走（`find_path_using_watershed`，`:231-268`，只走严格更低邻居，遇淡水湖直接跳到其 `lowest_shore_tile`，遇海洋/咸水湖终止）：只要 `fork_count[lowest_nti] == fork_count[ti]` 就同属一条支流；一旦分叉计数不同或已是 `true_river`，把已收集 `members` 建为一个独立 `river` 水体 | 分叉计数 |
| 7 | `reassign_proper_tile_waterbody_to_lakes`（`:319-351`） | 湖格重新指回湖水体；对 river 统计冰覆盖份额：`ice==0` 不计；`>1000`→2、`>500`→1.75、`>200`→1.5、`>100`→1.25、`>50`→1、`>25`→0.75、否则 0.51；加权和/总格数 `> 0.5` 则删除该河（冰下河不可见） | 0.5 |
| 8 | `connect_all_waterbodies`（`:353-439`） | river：首格邻域有高于首格高程的水体 → `source`；`lake_open = #source>0`；末格邻域选高程最低者（湖/海用 `water_level`，否则 `true_elevation`）作 `drain`，找不到 → `error("River ... does not feed into a waterbody")`（`:394`）；若 `drain` 是淡水湖则跳到湖出口所在水体（`:397-402`）。湖/海：perimeter 中高于 `water_level` 且有其他水体的格进 `source`；淡水湖以其出口所在水体为 `drain`，否则 `lake_open=false, drain=nil`（`:421-435`） | 拓扑不变量：唯一 drain、不自指 |
| 9 | `assigning_drainage_basin_value_to_rivers`（`:441-446`） | `wb.basin = watershed[wb.tiles[1]]` | — |
| 10 | `construct_wetlands`（`:448-514`） | 非水体格且 `water_movement > 2000`，6 邻中 ≥3 个是有效水体或 `water_movement > 2000` → 标 `true_river`（复用临时布尔）；再把相连的湿地格 BFS 成 `wetland` 水体（`lake_open=true`） | 2000 / ≥3 邻 |

**要点与坑**：(a) `gen-rivers` 的 `water_movement` 阈值 2000/6000 是整套水文/土壤/省份（`province-gen.lua:98` 的 `water_thre = 2000`）共享的“河”定义；(b) `connect_all_waterbodies` 的 `source/drain` 有向图在土壤阶段被 `weather_alluvial_texture.lua:29-57` 用来求“下游链长”（沿 drain 最多 1000 步，`current_wb.tmp_float_1 += 1`），并在 `:56` 遇到无 drain 时 `error("Drainage error: ...")`；(c) `reassign_proper_tile_waterbody_to_lakes` 删除冰下河后，下游水体 `source` 里可能残留已 kill 的水体引用，但后续 `weather_alluvial_texture` 只检查 `drain:is_valid()`，且 `kill()` 把 `id` 置 0（`waterbody.lua:42`）`[推断，影响有限]`；(d) `rivers.run` 把 `tmp_bool_1/2` 复用作 `true_lake/true_river`，调用方 `gen-dynamic-lakes` 已不再需要 `tmp_bool_1`，但 `dl.run` 末尾并没有为下一阶段重置它——`rivers.run` 开头显式 `fill(false)`（`:523-525`），所以安全。


