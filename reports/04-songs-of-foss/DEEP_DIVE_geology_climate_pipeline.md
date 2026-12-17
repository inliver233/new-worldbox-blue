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

### 4.6 水文模块的测试现状

全项目唯一的自动化测试是 `sote/test/test-hydrology.lua` → `sote/libsote/hydrology/test-waterflow.lua`（131 行）：用 `world_allocator.allocate(3, 12177)` 建 272 格的小世界（`3*3*30+2`），对单格 `ti=0` 调 `cwf.test_tile`（`calculate-waterflow.lua:519-521`）并对 `tmp_float_2/snow/tmp_float_1/soil_moisture` 做黄金值断言（`error_margin = 1e-5`，`:9`）。只有 `test_c2`（陆地冰点以下→雪+部分径流+入渗，`:28-51`）和 `test_c9`（陆地温暖，`:95-118`）在 `test_worldgen_waterflow` 中启用；`test_c4`（淡水湖出流）写了但未启用（`:59-87`），`test_c1/c3/c6` 为空壳（注释“not yet reachable / depends on neighboring tiles”）。该测试是移植对拍的锚点：`test_c9` 里 `jan_temperature = 1857414` 明显是原 C++ 数据异常值，但算法仍能算出确定结果，说明作者用“原版输出黄金值”而非“物理正确”来锁定回归 `[归纳]`。

---

## 5. 冰川模拟（`sote/libsote/glaciation/glacial-formation.lua`，793 行）

### 5.1 两期冰盖与 14 步流程

`gf.run(world)`（`:731-792`）：绑定 11 个临时数组到 SoA 临时字段（`glacial_seed=tmp_bool_1, already_added=tmp_bool_2, ice_flow=tmp_float_2, ice_moved=tmp_float_3, texture_material=tmp_float_4, material_richness=tmp_float_5, distance_from_edge=tmp_int_1, invasion_ticker=tmp_int_2, silt_storage=tmp_int_3, mineral_storage=tmp_int_4, slope_retention_factor_storage=carry_float_1`，`:741-751`）；全部清零；`update_true_elevation_for_glaciation()`（水面高程按 0）；先 `process_age(AGE_TYPES.ice_age)`（历史冰期冰盖 → `ice_age_ice`），再 `process_age(AGE_TYPES.game_age)`（当前冰盖 → `ice`）；随后 `cull_back_silt_based_on_moisture_and_slope()` 与 `assign_ice_biomes_and_set_variables()`。`process_age` 的 14 步（`:600-618`）：

1. **`create_glacial_start_locations(is_ice_age)`**（`:57-85`）：冰期 `ice_age_factor=-10, seed_threshold=0`；非冰期 `+5, -15`。`avg_temp = janT + julT + factor`（`open-issues.lua:8-10` 注释“strange way to average”——直接相加两月温度）；`avg_temp >= threshold` 或 `waterbody_size >= 20000`（暖大洋/大湖阻挡冰川）则跳过；`ice_depth = avg_temp * -0.25 * (janR + julR/80)`（`open-issues.lua:13-15`，7 月降水仅除 80，注释说 Calandiel 建议直接平均两月）；`> 0` 即设为种子并写 `ice_flow`。
2. **`find_glacial_perimeter`**（`:87-111`）：与种子相邻的格为 1 环，`distance_from_edge = 1`。
3. **`find_distance_of_each_glacier_tile_from_edge`**（`:113-171`）：从 1 环向外做前沿扩散，常量 `elevation_factor=500, base_expansion=100, expansion_threshold=300`；每格累计 `invasion_ticker[nti] += floor(base_expansion / max(500, true_elev[nti])/500)`，超过 300 时纳入冰川并记 `distance_from_edge = expansion_ticker`（当前层号）。即低地（≤500 m）每轮 +100，3 轮过阈；5000 m 高地每轮 +10，30 轮——**用“高程惩罚的扩散轮数”近似冰川沿地形推进的距离**，低地冰川扩张快、高地慢 `[归纳]`。
4. **`calculate_initial_ice_depth`**（`:173-184`）：`ice_flow[ti] = ice_flow[ti] * distance_from_edge[ti] / 4`（`open-issues.lua:23-31` 注释：原名“initial ice depth”，原版代码有一堆无用语句，意图不明）。
5. **`sort_glacial_seeds`**（`:186-216`）：按 `distance_from_edge` 从大到小（核心→边缘）分桶排序，未用 `table.sort`（因为桶序稳定且避免比较器开销）。
6. **`ice_expansion_loops(is_ice_age)`**（`:268-287`）：普通 25 轮、冰期 10 轮；前 `floor(n/10)` 轮开 `boost_ice`。每轮对每个种子 `process_ice_expansion`（`:218-266`）：可流动条件 `(ice_flow >= 25 and is_land) or (not is_land and ice_flow > -elevation)`（`:219-221`）；`ultimate_elevation = true_elevation + ice_flow`；用 `rng:random_int_max(num_neighs)` 随机起点轮转邻居（`:228-231`）；若本格 `ultimate_elevation > 邻格`：`elevation_diff = 差`，`ice_available = ice_flow/3`，`max_to_give = diff/2`，`ice_to_give = min(max_to_give, ice_available)`；向边缘移动（`distance_from_edge[ti] > distance_from_edge[nti]`）且 boost 轮时 `+ ice_flow/40`，否则 `ice_to_give /= 3`（`:241-247`）；转移并累计 `ice_moved[nti]`，新格加入种子表（`:249-262`，源码注释自问“adding to the table we are iterating over (is it safe or not?)”——LuaJIT 对 `ipairs` 遍历中 `table.insert` 到尾部是定义良好的，新元素会被继续遍历，作者称已验证）。
7. **`set_permanent_ice_variables(is_ice_age)`**（`:289-333`）：冰期 `ice_age_ice = clamp(floor(ice_flow/100), 1, 250)`；非冰期 `world.ice = ice_flow`（u16 截断）。冰期时对所有陆地且 `ice_age_ice <= 50` 的格做**化学风化**：`chemical_weathering = max(1, (janR+julR)/40)`；火山岩修正 `basic_volcanics 0.3 / mixed 0.5 / acid 0.65`（`:311-320`）；`ice_age_inhibitor = 1 - ice_age_ice/50`；`material_removed = mineral_richness * (1 - 1/chemical_weathering) * ice_age_inhibitor`；`mineral_richness = floor(mineral_richness - material_removed)`（`:322-325`）。
8. **`creating_material_from_glacial_action`**（`:337-351`）：对每个种子，取岩石特征（`rock_qualities.get_characteristics_for_rock` 返回 `sand,silt,clay,mineral_richness,mass_conversion,weathering_rate`）：`texture_material = ice_moved * rock_mass_conversion * rock_weathering_rate / 100`；`material_richness = texture_material * mineral_richness / 100 / 2`（冰川粉砂养分减半）。
9. **`push_material_to_the_melt_zones`**（`:353-372`）→ `open_issues.move_material`（`open-issues.lua:38-94`）：按 `distance_from_edge` 从大到小，把磨蚀物沿“更靠近边缘”的邻居推下去，份额 `ice_moved[ti] / total_ice_movement`，`total_ice_movement = 1 + Σ_{更近邻} ice_moved[nti]`（`:42-50`，`use_original=true`，`:26`；注释说初值 1 是原版怪癖，影响不显著）。
10. **`remove_ineligible_ocean_ice_tiles`**（`:374-396`）：保留 `texture_material > 0`、水体规模 `< 20000`、当前有冰的格为融冰格 `melt_tiles`；其余清 `glacial_seed/texture_material/material_richness`；`open_issues.remove_already_added` 按原版把 `already_added` 全部清零（`:98-104`）。
11. **`construct_glacial_melt_provinces_and_disperse_silt`**（`:504-583`）：对每个融冰格，`create_melt_province`（`:398-435`）向外 BFS 最多 50 环（`default_province_size=50`，`:408`）组成融冰省；`identify_edge_tiles_and_update_province_status`（`:437-466`）统计 perimeter 并收集邻接的无冰格到 `tiles_influenced`（若整个融冰省都被冰覆盖则 `kill_province` 跳过）；合计 `total_material/total_richness`；`sample_expansion = floor(total_material^0.25) + 5`，>75 时软封顶 `75 + floor(sqrt(sample_expansion-75))`（`:536-540`）；`expand_melt_province`（`:468-502`）随机扩张：每环对每邻居 `rng:random_int_max(100)`，冰期冰邻格 `<20` 才吸收、其他 `<50`（`:479-483`），吸收时 `invasion_ticker[nti] = expansion_tick`；最后按 `invasion_ticker / total_points` 把总粉砂与总矿质分摊到 `silt_storage/mineral_storage`（`:551-567`）。`use_original=true` 使 `adjust_material_for_province_size_*` 的“现代 +province_size*2000+10000”增强被禁用（`open-issues.lua:114-135`）。
12. **`cull_back_silt_based_on_moisture_and_slope`**（`:620-718`，两期冰盖之后统一执行）：`steepest_face` = 最大正高差；`slope_retention_factor = steepest_face>0 ? min((10/steepest_face)^2, 1) : 1`（`:647`，注释：原版在平地会除零）；写 `slope_retention_factor_storage[ti]`（供后续火山灰/沙丘复用）；`wind_factor = 0.35 + 0.65*(1 - min(jan_wind/25, 1))`；`true_water_calc = (janR+julR)*wind_factor*permeability`（仅陆地，`:654-660`）；`temp_factor` 由 `calculate_temp_factor_for_retention_mult`（`open-issues.lua:149-164`，10 档分段，峰值在 20–30℃ 为 1.5，< -20 或 ≥70 为 0）；`retention_multiplier = min((true_water_calc/60)^2 * slope_retention_factor * temp_factor, 1)`；按粉砂量四档 `50/200/1000/5000` 分段用不同幂次保留：≤50 全留；50–200 乘 `r^0.25`；200–1000 乘 `r^0.75`；1000–5000 乘 `r^1`；>5000 段再对 `(new_silt - 5000)*r^2 + (new_silt-1000)*r`（`:668-673`，注释“suspicious … Demian 记得是有意为之，偏向特定结果”）；> `silt_limit=10000` 时 `10000 + (x-10000)^0.8` 收敛（`:690-692`）；矿质按 `altered_silt/original_silt` 等比缩放（`:694-697`）。
13. **`assign_ice_biomes_and_set_variables`**（`:720-729`）：当前无冰的格把 `silt_storage`、`mineral_storage` 加到 `world.silt` 与 `world.mineral_richness`。
14. `reset_variables`（`:585-597`）：清 8 个临时数组与列表（`silt_storage/mineral_storage` 不清，因为要在两期之间累积）。

### 5.2 参数与迁移评注

- 冰期与当前冰盖用**同一套 14 步**，仅 4 个常量不同（`ice_age_factor`、`seed_threshold`、`ice_expansion_loops` 轮数、写入字段 `ice_age_ice` vs `ice`）。这意味着“历史冰期”只是把当前冰川算法在更冷阈值下再跑一遍，输出压缩成 u8（`ice_flow/100`，上限 250）。
- `ice` 是 `uint16_t`（`world.lua:83`），`ice_flow` 是 float，赋值时隐式截断（`:303`）。
- 复杂度：第 3 步前沿扩散与第 6 步 `ice_expansion_loops` 都是 O(冰川格 × 邻居 × 轮数)，25 轮 × 6 邻；第 11 步每个融冰格 BFS 50 环 + 随机扩张 `sample_expansion` 轮（封顶约 `75+√k` 轮），是冰川阶段最重部分；由于 `use_original=true`，整段结果与原 C++ 版逐格对拍（`glaciation.align_rng` 开关可切到 `seed+19832` 对齐 RNG）。
- **迁移价值**：“冰量势能 + 高程惩罚扩散 + 融冰省 + 按坡度/水热保留率衰减的粉砂”是一条完整的“冰川→黄土/粉砂源”链路，在 WorldBox 尺度下可大幅简化（如只保留 1–3 步：种子→扩散→保留），但它解释了“为什么温带平原土壤肥沃”：冰川磨蚀粉砂在湿润缓坡保留、干旱陡坡被吹走。

---

## 6. 土壤、沉积与风化（`sote/libsote/soils/`，10 个模块）

### 6.1 岩性—土壤质地基础表

`rock-type.lua:4-19` 定义 14 种 `rock_type`（`no_type=0, acid_plutonics=3, sandstone=4, siltstone=5, mudstone=7, limestone=10, limestone_reef=12, basic_volcanics=22, basic_plutonics=23, mixed_volcanics=24, mixed_plutonics=25, acid_volcanics=26, slate=27, marble=28`）；`rock-layers.lua:9-77` 把 28 种 `Bedrock`（`sote/game/raws/bedrocks-loader.lua`，`Bedrock:new` 28 次）按 `igneous_extrusive`（酸度 `<0.33/<0.66/else` → basic/mixed/acid volcanics）、`igneous_intrusive`、`sedimentary`（`clastic` 按 `grain_size` `<0.33/<0.66/else` → mudstone/siltstone/sandstone；非碎屑→limestone）、`metamorphic_marble/slate`、`oceanic`（→`no_type`）、`sedimentary_ocean_deep/shallow`（→`limestone_reef`）归入各层列表；`gen-rocks.lua:13-20` 对每格用 `pcg_hash(rock_type + plate + seed) % #rock_layers[rock_type] + 1` 确定性选一个具体基岩层。

`rock-qualities.lua:28-134` 的 12 种岩石特征（沙/粉砂/黏土 %、`mass_conversion`、`weathering_rate`、`mineral_nutrients`）：

| rock_type | sand | silt | clay | mass_conv | weather_rate | minerals |
|---|---|---|---|---|---|---|
| limestone | 45 | 30 | 25 | 25 | 1 | 40 |
| mudstone | 20 | 10 | 70 | 100 | 1 | 60 |
| siltstone | 30 | 45 | 25 | 100 | 1 | 30 |
| sandstone | 75 | 15 | 10 | 100 | 0.7 | 40 |
| slate | 40 | 5 | 55 | 100 | 0.7 | 75 |
| marble | 40 | 30 | 30 | 20 | 1 | 50 |
| acid_plutonics | 70 | 10 | 20 | 100 | 0.5 | 80 |
| mixed_plutonics | 65 | 0 | 35 | 100 | 0.75 | 120 |
| basic_plutonics | 25 | 0 | 75 | 100 | 0.8 | 150 |
| acid_volcanics | 40 | 30 | 30 | 100 | 0.8 | 80 |
| mixed_volcanics | 20 | 45 | 35 | 100 | 0.9 | 110 |
| basic_volcanics | 10 | 45 | 45 | 100 | 1 | 150 |

### 6.2 各模块公式

- **母质风化**（`gen-parent-material.lua`）：常量 `base_weathering=1, base_ice_wedging=3, global_ice_wedging_intensity=15, biological_tuning_factor=200, weathered_volume_tuner=10`（`:14-18`）。对每个陆地格（`:64-104`）：冰劈风化 `(3 + min(|janT|,|julT|))/15`（仅当两月温度跨 0℃，`:21-27`）；流水风化 `water_movement^(1/3)/10 + total_rainfall/100`（`soils/open-issues.lua:4-6`，注释“NEEDS REVISION BASED ON ELEVATION CHANGE”）；生物风化 `1 + total_rainfall/200`（`:36-39`）；`weathering_multiplier = 1 + 冰劈 + 流水 + 生物`；`base_weathered_rock = mult * 10`；`final = base * rock_mass_conversion * rock_weathering_rate`（`:79-85`）；按 `apply_bias` 调砂/粉砂/黏土比例（`sand_clay_bias = tmp_float_2` 恒 1 → 永远“偏砂”，`soils/open-issues.lua:8-13`；`silt_multiplier = tmp_float_3` 恒 1）；写入 `sand/silt/clay += pct/100 * final`，`mineral_richness += floor(mineral * final / 100)`（`:98-101`）；非火山岩养分再乘坡度风化因子 `max((max_drop/100)^0.5, 0.75)`（`:41-50, 83`）。
- **火山灰**（`gen-volcanic-silt.lua`）：`MAX_ITERATIONS=35, VOLCANO_SPLOOGE_TUNER=50`（`:14-15`）。对 `rock_type` 为 mixed/basic volcanics 的格各以 1% 概率成为喷发源（`:105-113`）；`expand_from_tile`（`:17-73`）最多 35 轮随机扩张（每步每邻居 0.5 概率扩散、否则原地停留），记录剩余轮数 `distance_factor`；结束时陆地受影响格 `local_silt = silt_qty * 50 * (100*distance_factor/35) * slope_retention_factor / 100`（`:61-64`），mixed 源 `silt_qty=2`、basic 源 `=1`，`mineral_qty = mineral_nutrients/100`（`:115-116`）。
- **沙丘**（`gen-sand-dunes.lua`）：`DUNE_DEATH_SIZE=8, SUPER_DUNE_THRESHOLD=100, DUNE_SILT_TUNER=1`（`:21-23`）。起点条件（`:317-355`）：陆地、`true_water ≤ 40`（`true_water = (janR+julR+max(0,sqrt(wm)-10)) * wind_factor * perm_dune`，`wgu.permiation_calc_dune` 与 `permiation_calc` 不同的分段乘法表，`world-gen-utils.lua:54-82`）、`sand_dune_composite = (true_water+30)*sand_factor ≤ 9`（`sand_factor` 随砂占比 >55/>70/>90 各 ×0.5）且平均坡度 <25。BFS 聚团（`:206-254`），`trimmed_dune` 反复剪掉邻居 <2 的格，剩余 <8 整丘消亡（`:25-72`）；`num_sources = max(1, floor(#dune/100))`；`silt_produced = #dune / num_sources`；扩散半径 `floor(sqrt(min(#dune,100)))*12 + 15`（`:258-260`）；每源随机 0.5 概率扩散 `silt_dispersal_range` 轮（`process_dune_source`，`:164-204`），沉积 `settled_silt = silt_produced * tag_num * slope_retention_factor / range`（`:272`）；矿物价值按沙丘内各岩石类型占比×`mineral_nutrients` 加权再除 `max(1, avg_rainfall/40)`（`calculate_dune_mineral_value`，`:74-162`）。
- **粉砂减薄**（`thinning-silts.lua:5-29`）：陆地格 `w = true_water_for_tile`（`world-gen-utils.lua:87-95` = `(janR+julR+max(0,sqrt(wm)-10)) * wind_factor * perm`，`wind_factor = (1-min(25,jan_wind)/25)*0.65+0.35`）；`w ≤ 60` 乘 `w/60`；`≤30` 再乘 `(w/30)^2`；`≤15` 再乘 `(w/15)^2`；矿质按剩余比例缩放。
- **基岩缓冲扩散**（`gen-bedrock-buffer.lua:34-91`）：`tiles_to_expand = 100` 轮；每轮每个陆地格把 `floor(sand/(num_neighs+1))`（粉砂/黏土/矿质同）分给每个陆地邻居并从自身扣除，暂存到 `tmp_int_1..4`，第二轮循环统一加回。这是**全管线最重的 O(100 × 陆地格 × 6)** 扩散；源码注释“More is technically better, but will become costly quickly”（`:22`）；按 30% 陆地 ≈ 30 万格计，约 1.8 亿次邻居读写 + 4 个整数除法/格/轮 `[推断]`。
- **泥沙负荷与有机质**（`gen-sediment-load.lua`）：常量 `BASE_ORGANIC_PRODUCTION=100, MATERIAL_SLOPE=100`（`:32-33`）。`calculate_organics`（`:35-74`）：`soil_organics[ti] = floor(100 * (min(true_water,300)/50) * ((mineral/total)/0.6)^0.5 * temp_factor * irradiance * wetland_modifier)`，`temp_factor` 由 `wgu.temperature_factor_for_tile`（有冰 0，否则 `max(0,(janT+julT)/2/15)+0.1`，`world-gen-utils.lua:100-111`），`wetland_modifier`：河/湿地 `water_movement` >1e6→×3、>1e5→×2、>15000→×1.5、>1500（`lowest_wetland_thresh`）→×1.25（`:55-69`）。`calculate_material_to_move`（`:76-125`）：`gross = Σ_{低邻} wm*(elev_diff/total_diff)*(elev_diff/100)`；`slope_weathering = max((steepest_face/100)^0.5, 0.75)`；`gross *= slope_weathering * (total_material/gross)^0.5`；按质地占比得 `moving_sand/silt/clay`，`moving_minerals` 同比例，`moving_organics = gross * (soil_organics/gross)^0.5`（`:106-118`）。`propagate_drainage`（`:150-227`）：从局部高点（无更高邻居）沿低邻按高差份额逐轮传递；每经过无冰格存留 5%（`stash += floor(moving*0.05)`，`:204-209`）；进入非湿地水体积入 `wb.*_load`（`:323-332` 末尾汇总）。`apply_dropped_material`（`:229-252`）：单格沉积 >20000 时按 `20000 + (x-20000)^0.8` 收敛；矿质按新旧总量比例缩放。
- **冲积质地风化与搬运**（`weather_alluvial_texture.lua`）：`prep_waterbodies`（`:9-60`）：river 的 `river_slope = ((首格 elevation - 末格 elevation)/#tiles)/10`（`:17-20`），`wb.water_level = Σ water_movement / #tiles`（`:23-27`，此处把 `water_level` 复用作“年平均流量”）；随后对每个可排水淡水湖/河沿 `drain` 链最多 1000 步给 `wb.tmp_float_1 += 1`（`:31-59`）。`process_waterbody_drainage_and_degradation(count)`（`:64-94`）：按下游链长从小到大处理；对 river，`for _ = 1, #wb.tiles do sand_friction = temp_sand/wb.water_level; sand_converted = temp_sand * sand_friction * wb.river_slope / 700; temp_sand -= sand_converted; extra_silt += sand_converted end`（`:77-82`，`BASE_SILTATION_TUNER=700`，`:62`）；`silt_load += floor(extra_silt)`；然后 `wb.drain.*_load += wb.*_load`（`:88-92`）。**注意**：这里 `wb.drain` 可能为 nil（无出口的淡水湖 `lake_open=false, drain=nil`），但函数开头只过滤了 `(type ~= freshwater_lake or not lake_open) and type ~= river`（`:69`），即 `lake_open=false` 的淡水湖会被 `return`，安全；river 在 `connect_all_waterbodies` 保证有 drain，否则 error。
- **冲积土**（`gen-alluvial-soils.lua`）：`thin_soils`（`:20-35`）：`erosion_factor = min(1, 50/steepest_face)`，按坡度削薄砂/粉砂/黏土并等比缩养分。`flood_banks`（`:136-155`）：对 river/freshwater_lake/saltwater_lake，`water_height = river ? floor((wb.water_level/100)^0.5) : floor((total_body_material/200)^0.5)`（`:141`）；从每个河道格（或湖 perimeter 格）调 `flood_from_tile`（`:82-134`）：BFS 最多 20 环（`:94`），`process_ring_tile`（`:41-80`）对邻格算 `penetration`：普通格 `floor(elev_diff) + 穿透 + floor(elev_diff*0.5*ring) + ring*20 + random(4,15)`，河/湿地格 `+2`（`ring>2` 再加 `standard*0.5`）；`temp_penetration` 取 `min`；环结束时累加到 `tile_penetration`。结束后 `base_dispersed_material = total_body_material^0.5`，按 load 占比分摊，受影响格按 `scaled_contribution = 1 - min(penetration, water_height)/water_height` 加权沉积（`:112-130`）。`scale_and_set_soils`（`:159-208`）：沉积总量 > `SCALING_THRESHOLD=30000` 时按 `(x-30000)^0.8` 收敛，再按比例写回 `sand/silt/clay/mineral_richness`。

### 6.3 土壤阶段的参数/坑速记

- 数值都是 u16（`world.lua:86-91`），多次累加会饱和/回绕风险：`sand/silt/clay` 单格在 `gen-bedrock-buffer` 100 轮扩散中每轮扣 `floor(x/7)`，若邻格均为陆地会收敛到 ~0 分配；但 `gen-parent-material` 的 `final_weathered_rock` 与 `gen-sediment-load` 的 `apply_dropped_material` 有 `^0.8` 收敛，避免单格爆表。
- `gen-bias-matrix.lua:46-53` 的占位（`tmp_float_2 = tmp_float_3 = 1`）导致 `gen-parent-material` 的 `sand_clay_bias` 恒为 1（正→永远偏砂），原版“偏置矩阵”从未完成——这是一个“参数已接好但数据是占位”的典型坑。
- `open-issues` 文件模式：`hydrology/open-issues.lua`、`soils/open-issues.lua`、`glaciation/open-issues.lua` 把“与原 C++ 版不一致/原版怪癖/未实现”集中成函数，让移植代码保持与原版行为一致并可单独审阅；迁移到自研时可直接丢弃或重写这些函数。

---

## 7. 生态与群系（`sote/game/ecology/`，3 个文件）

### 7.1 植被功能型（`plant-simulation.lua:38-575`）

`gen.run()` 遍历 `WORLD.tiles`（Lua 表对象，1M 级——与 libsote SoA 不同，这是运行期 `Tile` 对象），对每个 tile：

1. 输入：`tile.ice`、`soil_depth = sand+silt+clay`、质地占比、`tile.soil_minerals`（即 `gen-sediment-load` 的 `mineral_richness` 映射到 `Tile.soil_minerals`，见 §10 搬运）、`jan/jul` 降水温度、`sun.yearly_irradiance(lat_deg)`（`:107`）。
2. 冰盖：`ice > 0` 四类 kill 全 0（`:89-94`）；`permafrost_threshold = -20`；`annual_avg_temp = (janT+julT)/2`；`adjusted_annual_temperature = annual_avg_temp - permafrost_threshold`；`seasonal_rain_extreme_factor = (low_rain/high_rain)^1.75`（`:86`）。
3. 持水与通气：`tilePerm` 同 `wgu.permiation_calc`（`:119-129`：2.5 起步，砂>0.15 线性扣到 2、粉砂>0.85 扣 0.25、黏土>0.2 扣 1.25，`/2.5`）；`available_water = annual_rainfall * tilePerm`（`:131`）。通气损失：`sand_max=0.50, silt_max=0.50, clay_max=0.30`；`sand_aeration_loss` 与 `silt_aeration_loss` 正常，**`clay_aeration_loss` 的判断写成 `if sand >= sand_max`（`:155`，应为 `clay`）**——当砂超阈而黏土未超阈时 `clay_aeration_loss` 为负，导致通气因子 `2 - loss` 偏大 `[验证，代码事实]`。`soil_organic_aeration_factor = 2 - 三项损失`（`:159`）；`soil_organic_sunlight_factor = max(0, sunlight-2)/0.75`（`:163-168`）；`soil_organic_depth_factor = (soil_depth/3)^0.75`（`:171`）；`temperature_soil_factor = clamp(annual_avg, -20, 30) + 20` 再 `/50`（`:109-118`）；`soil_organics = 0.015 * aeration * sunlight * (available_water/60) * temp_soil * depth^0.75`（`:174-175`）；`real_nutrient_factor = minerals * temperature_soil_factor + soil_organics`（`:177`）。
4. 四个功能型的乘子模型（`:189-446`）：每类 `base_growth` 与参数表：

| 功能型 | base | water floor/ceil | nutrient floor/ceil | light floor/ceil | soildepth floor/ceil | 温度偏好 |
|---|---|---|---|---|---|---|
| 灌木 shrub | 30000 | 30 / 60 | 0.15 / 0.30 | 3.5 / 4.0 | 1 / 3 | 无温度项（`shrub_light_multiplier = sunlight/3.5`，`:224`） |
| 草 grass | 40000 | 40 / 80 | 0.15 / 0.30 | 3.0 / 4.0 | 2 / 3 | `2^((10 - |T-10|)/10)`（`:258`） |
| 针叶 conifer | 30000 | 50 / 100 | 0.05 / 0.10 | 2.0 / 3.5 | 1 / 3 | 偏好 0–15℃，>30℃ 为 0，<-20℃ 按平方衰减（`:349-363`） |
| 阔叶 broadleaf | 50000 | 70 / 140 | 0.10 / 0.20 | 3.5 / 4.0 | 2 / 4 | 偏好 5–30℃，低于 -20℃ 为 0，高于 30℃ 按 √ 衰减（`:423-440`） |

   水/养分乘子均为“低于 floor 用幂（草 1.5、阔叶 2/3 次方），中间线性，高于 ceil 用反向衰减”；光照乘子 `sunlight/floor`（草/灌木/阔叶），针叶在 `>ceil` 时按 `(ceil/sunlight)^2` 衰减（`:335-339`）；土层深度乘子：草在 `>=3` 时 `soil_depth/3`、`<=2` 时 `(soil_depth/2)^(1.5+0.5)`，灌木/针叶在 `<=1` 时 `(soil_depth/1)^2`，阔叶 `<=2` 时 `(soil_depth/2)^2.5`。**疑似缺陷**：灌木与针叶把乘子直接赋给了同名的 `*_soildepth_floor` 局部变量（`:201, 229` 与 `:307, 343`），而阔叶用独立的 `broadleaf_soildepth_multiplier`（`:392, 420`）；因为只在 `soil_depth <= floor` 时赋值、初值 1，数值上等价于“浅土惩罚、深土 1”，行为与设计一致，但命名混淆 `[验证，代码事实]`。针叶与阔叶乘 `seasonal_rain_extreme_factor`（`:365, 446`），灌木/草不乘。
5. 竞争与归一（`:447-534`）：`total_biomass = 四者之和`；若 `total_biomass > 60000`，对每个 ≥60000 的类型做软增长 `x += excess ^ (((excess/60000)*0.025 + 1)^0.5)`（`:464-486`，excess 为超出 60000 的部分）；若 `total_biomass < 60000` 则各占比 = `值/60000`，否则 `值/总量`；若占比和 >1 再归一（`:523-534`）；`tile.grass/shrub/conifer/broadleaf` 与 `ideal_*` 同时写入（`:536-539`）。

### 7.2 群系判定（`recalculate-biomes.lua:3-118`）

对每个 tile：`slopeiness = (Σ 4 邻 |Δelevation|)/4`（`:12-16`，运行期立方球每格只有 4 邻，`Tile:iter_neighbors` 返回 4 个，`tile.lua:342-356`）；然后按 `RAWS_MANAGER.biomes_load_order`（`biomes-loader.lua:429-472`，共 42 个群系）**顺序遍历并让最后一个匹配者胜出**（纠偏 1）。匹配字段（`recalculate-biomes.lua:19-104`）：`slopeiness` 对 `minimum/maximum_slope`；`aquatic ~= not is_land`；`marsh ~= has_marsh`；`icy ~= (ice > 0.001)`；`elevation`；`rain = (janR+julR)/2`；`available_water = rain*2*soil_permeability()`；`temperature = (janT+julT)/2`；`summer = max(janT,julT)`、`winter = min`；`soil_depth`；`soil_minerals`（`tile.soil_minerals`，运行期是 0–1 的矿物比例，见 §10）；`sand/clay/silt`（运行期是 0–1 的占比，见 §10）；`trees = broadleaf + conifer`；`dead_land = 1 - 四者之和`；`conifer_frac = conifer/trees`（`trees == 0` 时默认 0.5，`:86-89`）。

`biomes.lua:50-109` 的 `Biome:new` 为所有阈值设默认 `MIN = -99999999, MAX = +99999999`，未指定的维度不约束。`biomes-loader.lua` 中的阈值常量：`arctic_threshold=16.5`（最大夏季月均温）、`forest_threshold=0.65`、`woodland_threshold=0.4`、`savanna_threshold=0.2`、`shrubland=0.65`（未用）、`scrubland_threshold=0.4`、`tropical_threshold=18.0`（最低冬季温度）、`warm_forest_threshold=9.0`、`desert_threshold=0.35`（`maximum_dead_land`）、后段重新定义为 `moderate_desert_threshold=0.15, sparse_desert_threshold=0.50, severe_desert_threshold=0.90`（`:278-280`，遮蔽了 `:65-68` 的同名/近名常量）。42 个群系分 7 组：水体 3（`abyssal-plains ≤ -300`、`continental-shelf ≥ -300`、`trench ≤ -6000`，`aquatic=true`）+ 冰 2（`glacier`、`glaciated-sea`，`icy=true`）；森林 8（`mixed-forest/coniferous-forest/taiga/broadleaf-forest/warm-dry-broadleaf-forest/wet-jungle/jungle/dry-jungle`，`minimum_trees ≥ 0.65`）；林地 6（`*-woodland`，`0.4 ≤ trees < 0.65`，`maximum_dead_land=0.6`）；稀树草原 1（`savanna`，`0.2 ≤ trees < 0.4`，`grass ≥ 0.3`，`shrubs ≤ 0.4`）；灌丛 4（`shrubland/woody-scrubland/grassy-scrubland/mixed-scrubland`）；草地 1（`grassland`）；荒漠/山坡/沼泽/兜底 17（`barren-mountainside*`、`rugged-mountainside*`、`mountainside-scrub*` 以 `minimum_slope=40` 与 `dead_land` 区分，`barren-desert/sand-dunes/badlands/xeric-desert/xeric-shrubland` 按 `dead_land` 与 `soil_depth` 分，`bog/marsh/swamp` 需 `marsh=true` 实际不可达，`rocky-wasteland` 无检查兜底，`tundra` 仅 `maximum_summer_temperature ≤ 16.5`）。

**顺序含义**：因为后匹配覆盖前匹配，列表顺序实际上定义了“更具体的群系写在后面”。例如 `tundra` 排第 2（`biomes-loader.lua:431`），而森林/林地/草原等排在其后——一个 `summer ≤ 16.5℃` 且 `trees ≥ 0.65` 的寒带森林会先命中 `tundra` 再被 `coniferous-forest`/`taiga`（`taiga` 也带 `maximum_summer_temperature=16.5`，排第 15）覆盖，最终为 `taiga`；而 `rocky-wasteland` 若排末尾就会把所有格覆盖成荒原，因此它必须排第一。迁移时务必把“顺序即优先级（后者胜）”写进配置说明，或者改为显式 `priority` 数值。

### 7.3 承载力与觅食（`carrying-capacity.lua` + `diet-breadth-model.lua`）

- `car.calculate()`（`carrying-capacity.lua:14-23`）：对每个省份，若 `center.is_land` 则 `dbm.total_foraging_amounts(province)` 汇总全 tiles 的 `net_foraging_production`，再 `dbm.set_foraging_targets(province, amounts)` 设 `province.foragers_limit = amounts.net_pp`（`diet-breadth-model.lua:236`）并生成 8 类觅食目标（水/果/谷/木/猎物/真菌/贝类/鱼，`:184-238`）；否则 `foragers_limit = 0`。
- `dbm.total_production(tile)`（`:79-113`）：`effective_temperature = (18*warmest - 10*coldest)/(warmest - coldest + 8)`（类 Holdridge 生物温度）；`temperature_weighting = 1/(1+exp(-0.2*(Te-10)))`；`primary_production = weighting * (0.5*grass + 0.4*shrub + 0.3*broadleaf + 0.2*conifer)`；`wood = weighting * (0.3*conifer + 0.2*broadleaf + 0.1*shrub)`；`marine = 0.5*(has_marsh) + 0.5*(has_river) + 0.25*(每个海洋邻居)`（`:99-111`）。注意 `has_river`/`has_marsh` 在运行期 `Tile` 上是否被赋值：`world-loader.lua` 的 `load_maps_from` 未设 `has_river`（注释掉的 `tile.has_river = true`，`:220-222`），`load_default` 里 `waterflow > 2500` 时设 `tile.has_river = true`（`:198-200`），`has_marsh` 从未赋值（§0）→ 走 B 线时 `marine_production` 只剩“海洋邻居”项 `[验证]`。
- `dbm.net_foraging_production(tile)`（`:116-153`）：`game = 0.125*(pp+wood)`，`pp*=0.875, wood*=0.875`；`fruit_plants = shrub+broadleaf, seed_plants = conifer+grass`；`fruit_percentage = 0.5/(1+exp(-10*(fruit_plants/flora_total - 0.5)))`；`fruit = pp*(0.25+fp)`、`seeds = pp*(0.75-fp)`；海洋：`temperature_weight = 0.75/(1+exp(-0.125*(Te-16)))`，`shell = marine*(0.25+0.25*tw)`、`fish = marine*(0.75-0.25*tw)`；`net = fruit+seeds+shell+fish+game`；`fungi = net*0.125`。
- `dbm.foraging_efficiency(CC, foragers)`（`:65-73`）：`foragers > CC` → `CC/foragers`；否则 `2 - exp(-0.7*(CC-foragers)/CC)`（低于承载力时效率最高接近 2 倍）。
- 产出映射（`:184-238`）：水 2、浆果 1.6、谷物 2、树皮 1.25+木材 0.25、肉 1+皮 0.25、蘑菇 1.25、贝类 1+海藻 2、鱼 1.25；`cultural_foragable_targets`（`:261-392`）用饮食广度模型按 `search_time = amount/province_size`、`handle_time = amount/mean_race_job_efficiency*search_time`、`output = energy*amount*search_time` 计算回报率并滑动更新文化传统目标（每次 5% 新值 + 95% 旧值）。

**承载力迁移要点**：`foragers_limit` 不是“人口上限”，而是“可采集热量总量”；人口由 `spawn-tribes` 的 `pop_to_spawn = max(5, foragers_limit / race.carrying_capacity_weight * race.fecundity * 0.5)`（`spawn-tribes.lua:52`）推导，部落出生条件 `ProvinceCheck`（`:134-148`）要求 `foragers_limit ≥ 5 * race.carrying_capacity_weight`、非已有领土、满足种族河流/森林/温度/高程偏好；`civs = 500 / #order`（`:181`，约 45 个文明/每族）按“河流专精→森林专精→其余”顺序随机选省。

---

## 8. 性能、数据布局与迭代预算

### 8.1 复杂度清单（按 1,004,672 格、`world_size=183` 计）

| 阶段 | 文件:行 | 主循环结构 | 量级 | 备注 |
|---|---|---|---|---|
| 网格分配 `allocate` | `world-allocator.lua:477-523` | 合法 `(q,r)` × 20 面 | O(1.01M) + 邻接表构建 O(1.01M×6) | 一次性 |
| DLL 取数 `generate_world` | `libsote.lua:355-395` | 20 面 × 每格 7 次 FFI `GetVar` | ~7.05M 次 FFI 调用 + 1.01M 个 Lua 表 | `tile_data = {}` 每格新建，GC 压力 |
| `post-tectonic` | `post-tectonic.lua:5-32` | 迭代直到无等高对 | 通常 1–2 遍 × N×6 | 最坏不可预估 |
| `gen-climate` 预处理 | `buffer-tile-data.lua:17-21` | 7 个子阶段均在 256²=65,536 格上 | ~65k ×（BFS 8 邻 + 双向扫描 + 6×5 点平滑 ×4 字段） | 相对 1M 格极便宜 |
| `cache_climate_data` | `world.lua:384-397` | N 格 × 4 格双线性 | 1M × 常数 | 写回 SoA |
| `gen-rocks` | `gen-rocks.lua:14-31` | N | O(N) | `pcg_hash` 确定性 |
| `calculate-waterflow`（每次 run） | `calculate-waterflow.lua:370-374` | 按高程排序 N 格 × 6 邻 | O(N log N)（堆排序 `create_elevation_list`）+ O(6N) | 整个 phase_02 调用 4 次（world_gen + current/jan/july）+ `gen-dynamic-lakes` 内部多轮不调用它 |
| `gen-parent-material` | `gen-parent-material.lua:110-120` | N × 6 邻 | O(6N) | |
| `glacial-formation` | `glacial-formation.lua:600-618` | 两期 × 14 步；前沿扩散 O(冰川格×6×轮) + 融冰省 BFS 50 环 + 随机扩张 ≤ ~80 轮 | 最坏 O(N×6×50×2) | `use_original=true`；RNG 顺序影响结果 |
| `gen-dynamic-lakes` | `gen-dynamic-lakes.lua:297-315` | 前沿逐轮推进直到空；每轮对前沿+`resize_lakes` | 典型 O(N×轮数)，轮数≈到最近洼地/水体的路径长度 | `while #water_flow_now > 0` 无硬上限；`resize_lakes` 内 `while water_to_disburse > 0` 也无上限（依赖 `add_lowest_shore_tile` 必使湖体增大/`lake_open` 终止） |
| `gen-rivers` | `gen-rivers.lua:517-549` | 10 阶段，各 O(N×6) 或堆排序 | O(N log N) | |
| `gen-bedrock-buffer` | `gen-bedrock-buffer.lua:34-91` | 100 轮 × 陆地格 × 6 邻 × 4 字段 | **O(100×6×N_land)** ≈ 1.8 亿次读写 | 最重单步 `[推断]` |
| `gen-sediment-load` | `gen-sediment-load.lua:150-227` | 前沿逐轮推进 | O(N×轮) | |
| `gen-alluvial-soils` | `gen-alluvial-soils.lua:136-155` | 每水体格/岸格 BFS ≤20 环 | O(Σ水体格×20×6) | 河道格越多越贵 |
| `plant-simulation`（运行期路径） | `plant-simulation.lua:38-575` | 1M 个 Lua `Tile` 对象 × 纯 Lua 算术 | O(N)，但 Lua 表访问远慢于 FFI | 仅在 `load_default`/`load_maps` 后跑一次 |
| `recalculate-biomes` | `recalculate-biomes.lua:11-112` | N × 42 群系顺序检查（每个命中前会检查最多 20 个字段） | 最坏 O(42×N×字段) ≈ 数亿次比较 | 每格循环内反复 `t:get_climate_data()`（双线性插值 4 格）——同一 tile 被 42 个群系重复调 42 次 `[推断，性能陷阱]` |
| `province-gen` | `province-gen.lua:71-583` | 5000 省：河型 625 + 沿海 1000 + 其余 + 海省 5000，`fill_out` BFS | 依赖 `random_tile` 重试，最坏 `tile_count/2` 次重试（`:283,301,326`） | 随机性重 |
| `WORLD:tick()` | `game/entities/world.lua:368-689` | 每 tick：事件队列 + 当 `current_tick_in_month` 命中的省份月度更新 | 每月 120×24×30 = 86,400 tick 分摊到各省 | 见 §8.3 |

### 8.2 时间尺度与迭代预算

- **tick 层级**（`sote/game/entities/world.lua:772-773`）：`ticks_per_hour = 120`，`ticks_per_month = 30*24*120 = 86,400`。`tick()` 每调一次：`sub_hourly_tick += 1`、`current_tick_in_month += 1`（`:396-397`）；`sub_hourly_tick == 120` → 小时（`:583-585`）；`hour == 24` → 日（`:588-591`）；`day == 31` → 月（`:658-663`）；`month == 12` → 年（`:664-676`，触发 `pop_aging.age` 与税收清零）。
- **省份错峰**（`world.lua:137-147` 的 `set_settled_province`）：按省份中心的经度 `lon∈[-π,π]` 映射到 `timz = ceil(clamp(lon+π, 0, 2π)/(2π) × ticks_per_month)`，把省放进 `settled_provinces_by_identifier[timz]`；每月 `current_tick_in_month` 命中某槽时只更新该槽省份（`:399-425` 植被弛豫 + 采集累加；`:429-540` 经济/建筑/人口/领域月度更新）。这样把“每月一次的全局结算”摊到 86,400 个 tick 上，每 tick 只处理 1/86400 的省份，实现近似恒定的帧开销——这是主报告已记录的亮点（`notes/implemented/architecture/2026-12-17-longitude-staggered-tick-scheduling.md`）。
- **游戏速度**（`sote/game/scenes/game.lua:462-488`）：`gam.update(dt)` 以 30 Hz 累加 `time_since_last_tick`；未暂停时 `turbo` 模式在 0.1 s 预算内不断 `WORLD:tick()`；普通模式 `for _ = 1, 4^gam.speed do WORLD:tick(); if 用时 > timer_threshold(1/120 s) then break end end`（`:479-486`，`timer_threshold = 1/120`，`:421`）。所以一帧最多 `4^speed` 个 tick，但超过 8.3 ms 就提前退出——**时间推进由实时预算限流**。
- **植被弛豫**（`main.lua:96` `VEGETATION_GROWTH = 0.005`）：`tile.x = tile.x*(1-0.005) + tile.ideal_x*0.005`（`world.lua:412-415`），每省每月一次，e 折时间约 200 个月 ≈ 16.7 年 `[验证：1/0.005=200 月]`。只有定居省份（`settled_provinces`）的 tile 会被更新——未定居省份的植被永远停在生成时的理想值。
- **文化目标刷新**：`weight = current_tick_in_month % 10`，当 `weight == WORLD.month and weight == (WORLD.year % 12)` 时调 `cultural_foragable_targets`（`world.lua:421-424`），即每 10 个月且恰好与月份/年份余数重合的特定 tick 才刷新一次，频率低且依赖 tick 对齐 `[推断，条件相当苛刻]`。
- **气候/水文/侵蚀的时间尺度**：世界生成期一次性完成（B 线 `gen_phase_02` 的 17 步）；运行期没有任何重算入口。`gen-dynamic-lakes.lua:336-347` 的注释给出了作者对运行期水文的设想（“每个 tick 只需算 waterflow，比原算法便宜得多；支流涨到阈值触发洪水事件”），但代码里没有实现 `WORLD:tick()` 内的水文调用。`world.lua:408-422` 的月内插值暗示运行期把气候视为静态场。因此“气候变化/侵蚀演化”在 v0.3 Lua 版中缺席，是 B 线只作“世界生成器”使用的原因之一 `[归纳]`。

### 8.3 随机性与确定性

- 生成期主 RNG：`world.rng = rand:new(seed)`（`world.lua:45`，`love.math.newRandomGenerator(seed)`，`randomness.lua:8-13`）；`rand.pcg_hash(input)`（`:65-69`）为无状态确定性哈希（`rock_layer` 选层用）。
- `glaciation`/`soils` 的 `align_rng` 调试开关（`debug-control-panel.lua:18-23`）把 RNG 切到 `seed + 19832` 以与原 C++ 版逐格一致（`glacial-formation.lua:753-756`、`gen-sand-dunes.lua:296-298`、`gen-volcanic-silt.lua:89-91`、`gen-alluvial-soils.lua:228-230`）。
- **运行期随机性不统一**：`world.rng` 只在生成期用；`spawn-tribes.lua`、`province-gen.lua`、`resource-gen.lua` 等直接调用全局 `love.math.random()`（如 `province-gen.lua:136,150,278,321,345`，`resource-gen.lua:44`，`spawn-tribes.lua:31-33,54,59,102`），而 `world-gen.lua:91-95` 用 `math.randomseed(os.time())` + `math.random(1,100000)` 抽种子。这意味着同一 seed 不保证可复现运行期生成结果 `[验证，代码事实]`——与存档/多人 checksum 目标相悖（README 提到 multiplayer checksum，但 v0.3 已无多人）。
- `WORLD:tick()` 的事件/决策系统用 `love.math.random` 或 `decide` 模块（主报告 §4.2），同样不经过 `world.rng`。

---

## 9. 端到端调用链（B 线：New planet WIP）与 A 线（默认 New game）

### 9.1 B 线（DLL + Lua phase_02）

```
主菜单 main.lua:53 "New planet (WIP)" → main-menu.lua:50-54 DEFINES=defines.init(); transition("world-gen")
→ scene-manager.transition → wg.init() (scenes/world-gen.lua:57-86)
   └ world_generator.init() → libsote.init() → init_mem_reserve() + ffi.load(libSOTE.dll) + LIBSOTE_Init
   └ 建 dim=3*world_size 的 ImageData/Texture、planet_mesh、planet_shader
   └ wg.coroutine = coroutine.create(wg.generate_coro)
→ 每帧 wg.update(dt) (world-gen.lua:141-149) resume 一次 generate_coro：
   ├ math.randomseed(os.time()); seed = math.random(1,100000) 或 debug.fixed_seed (:91-95)
   ├ worldgen_coro = coroutine.create(world_generator.get_gen_coro) (:98)
   ├ 循环 resume 直到 dead：
   │   ├ states.phase_01: libsote.worldgen_phase01_coro(seed) → set_sote_params(50 项) → StartTask(init_world) → 轮询 IsRunning
   │   ├ generate_world(seed): world-allocator.allocate(183, seed) → 1.01M 次 get_tile_data(7 字段) → set_tile_data
   │   ├ states.cleanup: clean_up_coro → StartTask(clean_up)
   │   ├ states.post_tectonic: post-tectonic.run(wg.world)  ← 无等高微扰
   │   └ states.phase_02: gen_phase_02() 17 步 (world-generator.lua:171-225)
   │         (进入 phase_02 时 world-gen.lua:107-118 先 raws(false)、world.empty()、cache_cube_world_tiles()→map_tiles_to_hex())
   │         └ 完成后 wg.state=load_maps → wl.load_maps_from(wg.world) (libsote/world-loader.lua:169-230) → wg.state=completed
   └ 此后 world-gen 场景只提供球面预览（WASD/鼠标旋转，e/r/t/k/shift+w 切高程/降雨/温度/柯本/水流），
     代码中没有任何按钮或 transition 返回游戏/保存（rg scene-manager|transition 在 world-gen.lua 无命中）[验证]
```
**重要发现（纠偏 3）**：`world-gen` 场景在 `STATES.completed` 后没有出口——`draw()` 的 `completed` 分支只画球体与响应相机/键盘（`scenes/world-gen.lua:304-345`），没有“进入游戏/保存”按钮；`world-saver` 只在游戏内 `confirm-exit` 触发（`game/scenes/game/confirm-exit.lua:28-40`），且保存的是运行期 `WORLD`（立方球），不是 `wg.world`（hex SoF）。也就是说 v0.3 FOSS 的“New planet (WIP)”是一条**只能预览不能游玩**的展示路径；真正的可玩路径是 A 线。主报告已指出 README 与仓库不一致（“不包含原世界生成器”但仓库带 DLL），这里补上“即便带 DLL，其产出也没有接回游戏主循环”的现状 `[验证，基于全仓 rg]`。

### 9.2 A 线（默认 New game：PNG 世界 + 运行期重算）

```
main-menu/main.lua:24-29 "New game" → main-menu.lua:43-49 DEFINES.default=true → transition("world-loader")
→ world-loader.draw (scenes/world-loader.lua:28-67) 建协程 wl.load_default (:103-413)：
   1. world.empty() → WORLD = World:new()：6*410²=1,008,600 个 Tile 对象 + 65,536 个 ClimateCell + tile→climate_cell 映射 (game/entities/world.lua:65-129)
   2. raws()：RAWS_MANAGER 建表 → bedrocks(28) → biomes(42) → 其他
   3. 读 PNG 并逐 tile 写入：
      default/tectonics.png   → plate 对象与 tile→plate (world-loader.lua:128-148)
      waterflow-january/july.png → 颜色→(is_land, is_fresh, waterflow 查表) → january/july_waterflow、has_river (>2500) (:149-207；has_river 在 :201)
      heightmap.png → 灰度-94 线性映射到 ±8000 m → elevation (:208-227)
      soil-depth/organics/minerals/texture.png → sand/silt/clay = 占比 × depth(0–10)，soil_organics/minerals = 0–1 (:242-281)
      ice.png / ice-age-ice.png → ice/ice_age_ice（10/25/40 三档）(:282-303；注意 :297 重复读 ice.png，ice_age_ice 实际用的是 ice.png 而非 ice-age-ice.png [验证])
      rocks.png → 颜色→RAWS_MANAGER.bedrocks_by_color[id] → tile.bedrock (:304-320)
   4. 运行期重算（均基于 Lua Tile 对象）：
      climate-simulation.run() → buffer-tile-data.run() → reset-cell-data.run() (用 WORLD.tiles/tile_to_climate_cell)
        → calculate-grid-elevation.run() → run_common() → simulate_climate() (:321-328)
      plant-simulation.run() → tile.grass/shrub/conifer/broadleaf + ideal_* (:329-336)
      recalculate-biomes.run() → tile.biome (:337-345)
      province-gen.run() → 约 5000 省 (含河型/沿海/普通/海省 + 合并/中心重算/邻居) (:346-353)
      resource-gen.run() → tile.resource + province.local_resources (:354-362)
      province-movement-cost.run() → province.movement_cost (:363-370)
      province-hydration.run() → province.hydration (:371-378)
      determine-pathfinding-index.determine() → tile.pathfinding_index (陆/海连通域) (:379-386)
      carrying-capacity.calculate() → foragers_limit + foragers_targets (:387-394)
      spawn-tribes.run() → 约 45 个文明/种族/部落/POP (:395-402)
      initialize_education.run() (:403-411)
   → 协程 dead → transition("game") (:65-66)
→ game 场景 gam.init() (scenes/game.lua:280-300)，gam.update(dt) 每帧 30Hz 调 WORLD:tick() (:442-488)
```

**A 线里气候与 B 线的差异**：(1) `reset-cell-data.run()` 读 `WORLD.tiles` 与 `tile_to_climate_cell`（由 `World:new` 建好，`world.lua:124-126`），而 B 线 `run_hex(world)` 读 hex SoA 并改写 `world.climate_cells`；(2) `calculate-grid-elevation.run()` 同样有 `cell.elevation = tile.elevation` 覆盖赋值缺陷（`calculate-grid-elevation.lua:19, 29`）；(3) A 线 `Tile:get_climate_data()` 每次现算双线性（`tile.lua:164-168`），不缓存到 tile 字段，因此 `recalculate-biomes`/`plant-simulation`/`tick()` 里对同一 tile 的反复调用会重复做 4 格插值；(4) A 线的 `sand/silt/clay` 是“占比×深度（0–10）”，而 `biomes-loader.lua` 的 `minimum_sand` 等阈值按 0–1 占比写，`recalculate-biomes.lua:73-81` 直接用 `t.sand` 比较——深度 >1 时 `sand > 1` 永远超出 `maximum_sand` 默认 `+∞` 不触发、但 `minimum_sand` 型条件会被放大 `[推断]`；`Tile:soil_permeability`（`tile.lua:437-453`）假设 sand/silt/clay 是 0–1 占比，直接与 0.15/0.85/0.2 比较，若深度 ≠1 则实际占比未归一——**A 线的土壤-群系-植被阈值存在量纲不一致** `[推断，基于 PNG 解码公式 world-loader.lua:243-280 与 biome 阈值]`。

---

## 10. 关键参数与常量总表（迁移速查）

| 模块 | 常量（值） | 锚点 |
|---|---|---|
| 网格 | `tile_count = 30*size² + 2`；`world_size=183`(B) / `410`(运行期)；`climate_grid_size=256` | `libsote/world.lua:46`、`libsote/libsote.lua:18`、`game/defines.lua:18`、`game/entities/world.lua:95` |
| 邻接/哈希 | `hash = (q+s)<<16 \| (r+s)<<5 \| face`；五边形第 6 邻 `-1` | `libsote/world.lua:140-146, 205-207` |
| 取数 | `sote_vals = {lat=40, lon=41, elev=1, rug=43, rock=35, volc=5, plate=15}`；坐标位编码 `face<<26 \| r<<13 \| q` | `libsote/libsote.lua:76-86, 202-213` |
| DLL 参数 | `MajorPlates=4, MinorPlates=11, MajorHotspots=4/Moderate=6/Minor=15, PercentCrust=40, PlateSpeed=1.0, hadleyMinLat=20° MaxLat=35°, hadleyTargetTemperature=306.15K, diffusionStrength=1/80, advectionStrength=0.4, evaporationConstant=5000, vapourAbsorptionFactor=0.00175, backgroundGreenhouseEffectFactor=0.21` | `libsote/libsote.lua:16-67` |
| 后构造 | 等高微扰幅度 `rng:random()*0.001` | `libsote/post-tectonic.lua:16` |
| 气候预处理 | `CONTINENTALITY_INCREASE=0.5, MAX_INC_ELE=10000, RAIN_SHADOW_DECREASE_RATE=30, RAIN_SHADOW_BASE_DECAY=6`；平滑 6 次；saldo clamp ±0.22；Hadley `(24°,10°,6,mirror)`、ITCZ 1 月 `(-8°,15°,3)`、7 月 `(8°,15°,-3)`、地中海 `(32°,8°,4,mirror)`；ITCZ 距海衰减 `/0.1`、地中海 `/0.05` | `game/climate/calculate-continentality.lua:7-10`、`post-process-tile-data.lua:27,56`、`calculate-saldo-based-zones.lua:14-16,43-65` |
| 气候合成 | 基础降水 70；ITCZ 增量 200；大陆度季节 `temp_diff ≤40`、冬季 /1、夏季 /30；雨 /40 与 /10；内陆干 `sqrt(cont)` 上限 0.9；距海干 `(d-10)/75` 上限 0.9；地中海减 0.05；Hadley +6℃ 与 `rain *= 1-hadley^0.25`；降水 clamp [0,350]；湿度 0.25/0.75；风速系数 1/3/8/1/1/5/2 | `game/climate/climate-simulation.lua:4-33, 82-114, 117-128, 150-167, 175-182, 189-206, 211-217, 234-248, 254-272` |
| 气温垂直递减 | `TEMP_DELTA_PER_KM = 4.3` | `game/climate/utils.lua:168-171` |
| 柯本 | `P_year = 12*(janR+julR)/2`；`threshold_b = avgT*20 + (seasons≥0.7?280: seasons≥0.3?140:0)`；`Af: driest≥60`；`Am: driest≥100-P/25` | `game/climate/koppen.lua:60, 82-87, 104-106` |
| 水文 | 流量阈值 100/500/2000/6000/15000/1e5/1e6；河口/源头 6000；支流/湿地 2000；`lake_divisor=20`；蒸发仅 `<6000`；`MONTH_OF_FIRST_MELT=3`；`SOIL_MOISTURE_MULTIPLIER=4`；土壤容量 `(sand%*.25+silt%*.75+clay%*1)*min(depth,1000)/1000*5000`；湖面土壤水 `wb.tmp^0.6`(淡)/`^0.55`(咸)，容量 3000；`winter_depression_factor` 系数 ×2；土壤水上坡衰减 `0.75^(Δh/50)`；`ocean > 5000 格` | `libsote/hydrology/calculate-waterflow.lua:31-32, 215-221, 292, 393-414, 467-468`；`gen-dynamic-lakes.lua:145`；`gen-rivers.lua:46,80,150`；`def-prelim-waterbodies.lua:6`；`world-gen-utils.lua:6-16` |
| 冰川 | `ice_age_factor=-10/5`、`seed_threshold=0/-15`；`waterbody_size≥20000` 阻挡；扩散 `elevation_factor=500, base_expansion=100, expansion_threshold=300`；轮数 25/10；`ice_to_give` 上限 `ice_flow/3`、`diff/2`；`boost +ice_flow/40`；`ice_age_ice = clamp(ice_flow/100,1,250)`；化学风化 `(janR+julR)/40`、火山修正 0.3/0.5/0.65；`silt_rank 50/200/1000/5000`、`silt_limit=10000`、指数 0.8；融冰省 50 环、扩张概率 20%/50%、`sample_expansion=floor(M^0.25)+5` 封顶 `75+√`；保留 `wind=0.35+0.65*(1-w/25)`、`water/60`、温度 10 档 | `libsote/glaciation/glacial-formation.lua:57-75, 114-116, 271, 299-300, 309-325, 408, 537-540, 621-633, 647, 656-663, 668-692`；`glaciation/open-issues.lua:8-15, 149-164` |
| 土壤 | 风化 `base=1, ice_wedging=3, ice_intensity=15, bio=200, tuner=10`；火山灰 35 轮、`VOLCANO_SPLOOGE_TUNER=50`、1% 源；沙丘 `DEATH=8, SUPER=100`、半径 `floor(√min(n,100))*12+15`、起点 `true_water≤40`、`composite≤9`、坡度<25；`thinning-silts` 阈值 60/30/15；基岩缓冲 100 轮；沉积 `MATERIAL_SLOPE=100, BASE_ORGANIC=100`、存留 5%、收敛阈值 20000；`BASE_SILTATION_TUNER=700`；冲积 `SCALING_THRESHOLD=30000`、20 环、`water_height = river?√(water_level/100):√(M/200)`、`base_dispersed = M^0.5` | `libsote/soils/gen-parent-material.lua:14-18`；`gen-volcanic-silt.lua:14-15, 109-116`；`gen-sand-dunes.lua:21-23, 258-260, 333-354`；`thinning-silts.lua:13-21`；`gen-bedrock-buffer.lua:34`；`gen-sediment-load.lua:32-33, 204-209, 238-246`；`weather_alluvial_texture.lua:62`；`gen-alluvial-soils.lua:94, 141, 157` |
| 岩石 | 12 种岩石特征表（§6.1）；`pcg_hash` | `libsote/rock-qualities.lua:28-134`；`libsote/gen-rocks.lua:16` |
| 生态 | 持水 `perm 2.5`、砂 0.15、粉砂 0.85、黏土 0.2；通气 `sand_max .5, silt_max .5, clay_max .3`，损失 2/0.5/2；`soil_organics` 系数 0.015；`permafrost_threshold=-20`；四类 base 30000/40000/30000/50000 与各自 floor/ceil 表（§7.1）；软增长阈值 60000；`seasonal_rain_extreme_factor` 指数 1.75 | `game/ecology/plant-simulation.lua:51-52, 86, 119-177, 189-446, 464-486` |
| 群系 | `arctic=16.5, forest=.65, woodland=.4, savanna=.2, scrub=.4, tropical=18, warm_forest=9, desert=.35, moderate=.15, sparse=.50, severe=.90`；`minimum_slope=40`；`abyssal ≤-300, trench ≤-6000` | `game/raws/biomes-loader.lua:5, 22, 39, 57-68, 278-280` |
| 承载/觅食 | `Te=(18W-10C)/(W-C+8)`；权重 `1/(1+e^(-0.2(Te-10)))`；pp 权重 0.5/0.4/0.3/0.2；wood 0.3/0.2/0.1；game 0.125；fruit `0.5/(1+e^(-10(x-0.5)))`；marine 温权 `0.75/(1+e^(-0.125(Te-16)))`；fungi 0.125；效率 `2-e^(-0.7(CC-f)/CC)`；部落门槛 `CC ≥ 5*weight` | `game/economy/diet-breadth-model.lua:65-153`；`game/world-gen/spawn-tribes.lua:137, 181` |
| 时间 | `ticks_per_hour=120`、`ticks_per_month=86400`、`VEGETATION_GROWTH=0.005`、帧率 30 Hz、`timer_threshold=1/120`、速度倍率 `4^speed` | `game/entities/world.lua:772-773`；`main.lua:96`；`game/scenes/game.lua:464, 479-482, 421` |
| 省份 | `prov_count=5000`；`expected_land = tile_count*0.3/5000`；`expected_water = tile_count*2/5000`；河型 1/8、沿海 1/5；`water_thre=2000`；坡度差阈值 350(陆)/700(海)；沿海递归 60；河型递归深度 20；移动成本 `elev/1000 + 0.01g+0.1s+1c+2b + 冰10/50`；hydration `5 + Σ (janR+julR)*0.5/2/30` | `game/world-gen/province-gen.lua:73-77, 98, 139, 153, 272, 289, 312`；`province-movement-cost.lua:7-21`；`province-hydration.lua:7-15` |

---

## 11. 核心公式伪代码（可直接照搬的骨架）

### 11.1 单趟按高程降序的多流向汇流（地表水）

```
sort tiles by true_elevation DESC          # heap_sort_indices，O(N log N)
processed[ti] = true                       # 初始全 true（未处理）
for ti in sorted_tiles:
    processed[ti] = false                  # 标记已处理
    W = rainfall_to_movable(ti)            # 见 §4.3 分支树
    if land and ice == 0:
        W = infiltrate_and_evaporate(ti, W)   # 入渗进 soil_moisture，>=6000 不蒸发
    if water and lake_open:  # 湖把水送到 lowest_shore_tile
        W_shore += W; continue
    if land:
        total = Σ_{nti ∈ neighbors(ti), processed[nti]} (elev[ti] - elev[nti])
        assert total > 0
        for nti where processed[nti]:
            W_out[nti] += (elev[ti] - elev[nti]) / total * W
```
关键不变量：`post-tectonic` 保证无相邻等高 → `total > 0`；降序遍历保证 `processed[nti]` 的邻居全是更低格且尚未接收其他上游水 → 单趟即可完成全部汇流，无需按拓扑序反复迭代。**迁移时若地形来自 Perlin 噪声，先做“微扰去平”或对等高邻居做确定性 tie-break（按 tile id 排序），否则会遇到总高差为 0。**

### 11.2 动态湖泊的“蓄水—溢流—合并”状态机

```
frontier = local_maxima(tiles)            # 无更高邻居的陆地格
while frontier not empty:
    for ti in frontier:
        w = movable_water[ti] - evaporation(ti)
        if has_lower_neighbor(ti):        # 水体邻格用 water_level 比较
            distribute w to lower neighbors by Δh share; 邻格进 next_frontier（每轮一次）
        elif no waterbody(ti):
            create saltwater_lake at ti; water_level = elev[ti]; lake_volume += w
    for each lake wb with volume > 0:
        disburse = volume / lake_divisor(20); volume = 0
        while disburse > 0:
            fill = (lowest_shore_elev - wb.water_level) * size(wb)
            if disburse < fill: wb.water_level += disburse / size; break
            disburse -= fill; wb.water_level = lowest_shore_elev
            if neighbor lake has equal water_level: merge; absorb shore tile; continue
            if lowest_shore has lower non-self neighbor:
                wb.lake_open = true; wb.type = freshwater_lake
                spill = disburse * lake_divisor → 岸格；岸格进 next_frontier；break
            else: absorb lowest_shore into lake; continue
    frontier = next_frontier
```
`volume = Δh × size` 是“高程×格数”的抽象体积；`lake_divisor=20` 是溢流阻尼，防止一次把全部水倒出。

### 11.3 气候标量场管线

```
# 256×256 grid
for tile: assign cell = floor((lon/π+1)/2*N, (lat/π+0.5)*N); accumulate land/water counts; cell.elev = mean(tile elev)  # 修正版
distance_to_sea = multi-source BFS from water_fraction > 0 (8-neigh, x wrap, y clamp)
saldo_north/south[x] = Σ_y (1 - water_fraction) * |sin(lat)| / N   # 每列陆地半球盈余
zones = Hadley(24°±10°, shift 6), ITCZ_Jan(-8°±15°, shift 3), ITCZ_Jul(+8°±15°, shift -3), Med(32°±8°, shift 4)
  center' = N/2 + center*N/180 + clamp(saldo_north-saldo_south, ±0.22)/0.22 * N/180 * shift
  influence = 1 - |y - center'| / thickness (in band); ITCZ *= (1 - min(N, d_sea/0.1)/N); Med *= (1 - min(N, d_sea/0.05)/N)
for each row y:
  L→R and R→L scan from first water cell:
    land: emit cont, rs; cont = min(1, cont + 0.5/N); rs = clamp(rs + max(0,Δelev)/10000, 0, 1); rs = max(0, rs - 6/N)
    water: cont = max(0, cont - 2/N); rs = max(0, rs - wf*30/N); emit 0
  w_LR = sigmoid(6·lat/90)^6 + sigmoid(-6·lat/90)^6
  true_rs = LR_rs*w_LR + RL_rs*(1-w_LR); true_cont = (LR_cont*w_LR + RL_cont*(1-w_LR)) * 2/3
smooth(true_cont, true_rs, med) × 6 (5-point Jacobi); hadley = sqrt(hadley * (1 - clamp(LR_cont/0.025))); smooth(hadley) × 6
for each cell:
  T_jan, T_jul = lat_band_base(lat)  # 7 段表；南半球交换
  rain = 70 + itcz * 200
  f = 16*cont² * tropic/polar latitude mask; temp_diff = min(40, f*400*is_temperate) * (1-hadley); rain_diff = f*200*is_temperate
  winter: T -= temp_diff; rain -= rain_diff/40;  summer: T -= temp_diff/30; rain -= rain_diff/10   # 半球对调
  rain *= 1 - min(0.9, sqrt(cont)); rain *= 1 - min(0.9, max(0,(d_sea-10)/75))
  med: rain *= 1 ± (we - ew)  (winter +, summer -)
  hadley *= land_in_cell * (1 - max(0, itcz_jan+itcz_jul)) * min(1, cont/0.05)
  T += hadley*6; rain *= 1 - hadley^0.25
  rain *= (1 - true_rs)^2
  rain = clamp(rain, 0, 350)
  humidity = 0.25*(1 - min(d_sea/25,1)) + 0.75*max(rain/350, min(1, 1 - T/50))
  wind = (dist*1 + (1-rs_mult)*3 + elev^2*8 + lat*1 + cont*1 + hadley*5 + dist*lat*2) * (1 - 0.45*(itcz_jan+itcz_jul))^2
tile sample: bilinear(jan/jul T, rain, humidity, wind) ; T -= 4.3 * elev/1000
monthly: value(month) = lerp(jan, jul, 1 - |month - 6|/6)
```

### 11.4 群系判定（顺序覆盖式）

```
for tile:
  slope = mean(|Δelev| over 4 neighbors)
  biome = nil
  for b in biomes_load_order:          # 注意：后者覆盖前者（无 break）
     if all(b.min_* ≤ feature(tile) ≤ b.max_*): biome = b
  tile.biome = biome
```
对应 `feature`：`slope, aquatic, marsh, icy, elevation, rain, available_water=rain*2*perm, T, summer, winter, soil_depth, soil_minerals, sand, clay, silt, shrub, grass, trees, dead_land, conifer_frac`。迁移建议改为显式 `priority` 字段并按优先级降序取首个命中，避免顺序语义反转。

---

## 12. 可迁移到自研 WorldBox-like 的设计清单

### 12.1 该抄什么（Must）

1. **“粗格气候场 + 双线性上采样 + 高程递减”两层气候架构**：256² 格（或 128×64）上跑解析规则 + 几次平滑，tile 采样 O(1)。比逐 tile 求解便宜 15 倍，且天然支持小地图快速重算。代价是细节被平滑（§3.2 的 6 次 5 点平滑），对 WorldBox 尺度可接受。
2. **“按高程降序单趟 MFD 汇流 + 动态湖泊状态机 + 河网 source/drain 有向图”**：一套代码同时得到 `water_movement`、湖泊/河流/湿地水体、流域归属、下游链长（供泥沙/冲积用）。关键是前置 `post-tectonic` 去平，保证无等高、无环。
3. **岩性→质地→养分的物理锚点**：`rock_type` 14 类 × `rock-qualities` 6 参数（sand/silt/clay%、mass_conversion、weathering_rate、mineral_nutrients）驱动母质风化、冰川粉砂、沙丘、火山灰、冲积土，整条链共享同一张表——任何土壤质地都能追溯到基岩。
4. **可调参数集中 + 调试对拍通道**：`sote_params` 50 项写进 DLL；`debug-control-panel` 的 CSV 覆盖 + `align_rng` 让“移植版逐格对拍原版”成为可能；`open-issues.lua` 把与原版不一致处集中成函数。这套“黄金值对拍 + 差异登记”流程对任何自研世界生成器的回归测试都适用。
5. **植被功能型“乘子模型”+ 归一竞争**：4 类植被各 5 个维度的 floor/ceil 分段幂函数，全部乘起来再按 60000 软上限归一——参数直观（每个 floor/ceil 就是一个生态位阈值），易于数据驱动（可以做成 JSON/RAWS）。
6. **承载力/觅食产出模型**：Holdridge 生物温度 + 加权植被生物量 → `net_foraging_production` 分 8 类资源 → 省份 `foragers_limit`，把“地理/气候”直接映射到“经济/人口”，是 WorldBox-like 从环境到文明的关键接口；计算量小（每省每 tile 一次）。

### 12.2 不该照抄什么（代价分析）

1. **不要照抄 `recalculate-biomes` 的顺序覆盖语义与每格 42 次重复插值**：语义反转（纠偏 1）会让配置者困惑；每格循环内重复调 `get_climate_data()` 42 次是 O(42N) 的浪费。改为“先缓存 tile 气候/坡度/植被特征，再按优先级降序匹配，命中即 break”。
2. **不要照抄 `cell.elevation` 覆盖赋值、`distance-to-sea` 重复邻居、`clay_aeration_loss` 判 `sand`、`load_default` 读两次 `ice.png` 这类移植笔误**：它们分别导致雨影/风速偏弱、距海偏斜、通气因子错、冰期冰盖永远等于当前冰盖（§9.2）。若做对拍移植，先修正再对拍，或至少用 open-issues 记录。
3. **不要照抄 `gen-bedrock-buffer` 的 100 轮全图扩散**：O(100×6×N) 在 1M 格是数亿次操作；自研可用“热扩散的解析/多尺度近似（例如只对质地差异大的边界做 10–20 轮，或分层粗化）”，或把轮数做成随世界大小自适应（`rounds = clamp(2000/sqrt(N_land), 10, 100)`）`[推断，建议]`。
4. **不要照抄运行期随机性混用 `love.math.random` 与 `world.rng`**：会导致同种子不可复现。自研应全局一个 seeded PRNG，按阶段/子系统派生独立子流（`rng_for("glaciation")`），存档保存各子流状态。
5. **不要照抄“运行期不重算气候/水文”的取舍而不自知**：SotE v0.3 因此无法做气候变化、地形改造后的环境反馈、玩家上帝之手改地形后的再平衡；WorldBox-like 至少需要“脏区域重算”（修改某 tile 后标记其影响半径内的气候格/流域并异步重算）`[推断，建议]`。
6. **不要把 DLL 式固定地址内存预留（`VirtualAlloc(0x8000000000, 0x5000002000)`）当通用方案**：它依赖 64 位 Windows 的固定基址可用性，失败即无法生成；自研应使用普通堆分配 + 整型索引，避免任何固定地址依赖。

### 12.3 可选（Nice）

- **冰期/当前两套冰盖**（`ice_age_ice` + `ice`）与冰川粉砂：若自研要“冰期遗迹/黄土带”，可简化为“种子→扩散→按坡度/水热保留率衰减”三步。
- **saldo 驱动的 ITCZ/Hadley 纬向带偏移**：让陆地分布偏重半球的气候带整体南/北移，廉价且直观，可直接搬到任何粗格气候场。
- **大陆度双向扫描 + 纬度权重融合**：无需风向矢量场即可近似信风/西风带的东西岸差异，代码仅 30 行。
- **省份经度错峰调度**：把每月全局结算摊到 `ticks_per_month` 个 tick 上，每 tick 只处理一个经度槽的省份；与 SotE 的 86,400 tick/月搭配。自研若用“月 tick”而非“小时 tick”，可按 `province_id % K` 分 K 槽。
- **`waterbody` 的 id 回收 + `source/drain` 拓扑 + `basin` 引用**：水体对象数可达数万，用 `killed_waterbodies` 回收避免 Lua 表增长；拓扑字段让下游泥沙/冲积与流域着色都变成 O(1) 查询。

### 12.4 建议的自研分层管线（融合版）

```
Stage 0 种子与参数 schema（JSON：板块数/热点/气候系数/土壤系数/网格尺寸）
Stage 1 球面网格（icosphere 或立方球 + 六边形/方形 tile；整数索引 + SoA 或扁平数组）
Stage 2 板块与地形：Perlin 初始高程 → 板块势能扩散归属（plate-gen 思路）→ 边界造山/海沟/热点火山 → 高程
Stage 3 地形去平（微扰 + 确定性 tie-break）
Stage 4 粗格气候场（256×64 或 128×64）：距海 BFS → saldo 带偏移 → 双向大陆度/雨影 → 平滑 → 合成 T/R/H/W → 柯本
Stage 5 水文：初始水体 → 单趟 MFD 汇流 → 动态湖泊 → 河网/流域/湿地（阈值化）
Stage 6 冰川（可选，两期）→ 母质风化 → 火山灰/沙丘/粉砂减薄 → 质地扩散（限制轮数）→ 泥沙搬运 → 冲积土
Stage 7 运行期重算（按需）：气候缓存写 tile → 植被功能型 → 群系（优先级）→ 省份 → 资源 → 承载力 → 部落
Stage 8 运行期：静态环境查询 O(1)；仅在脏区域/事件时重算气候-水文子集
```

---

## 13. 避坑清单（带证据与触发条件）

| # | 坑 | 证据 | 触发条件/后果 | 迁移建议 |
|---|---|---|---|---|
| 1 | 群系列表“后者覆盖前者”，与“第一个匹配”直觉相反 | `recalculate-biomes.lua:18-109`（`t.biome=b` 无 break）；`biomes-loader.lua:429-472` | 修改群系顺序即改变结果；`rocky-wasteland` 必须排第一，`bog/marsh/swamp` 永不可达（`has_marsh` 恒 false，`tile.lua:70`） | 改显式 priority + 命中即 break |
| 2 | `calculate-grid-elevation` 覆盖赋值后再除以格数 | `calculate-grid-elevation.lua:7, 19, 35` | `cell.elevation` 被缩小约 15 倍（`size=183`），风速高程项≈0、雨影 `Δele/10000` 偏弱 | 改为累加 `+=` |
| 3 | `distance-to-sea` 的 `top_cell/bottom_cell` 取成右邻 | `calculate-distance-to-sea.lua:84, 92` | 南北向距海距离偏斜，影响距海干燥/ITCZ/地中海/风速/湿度 | 改为 `ut.get_id(x, up)` / `(x, down)` |
| 4 | `clay_aeration_loss` 判断条件写成 `sand >= sand_max` | `plant-simulation.lua:155-156` | 砂超阈而黏土未超阈时损失为负→通气因子偏大→`soil_organics`/`real_nutrient_factor` 偏高 | 改 `if clay >= clay_max` |
| 5 | `load_default` 读两次 `ice.png`，`ice_age_ice` 未用 `ice-age-ice.png` | `world-loader.lua:283-298`（`:297` `read_pixel(tile, ice)`） | A 线冰期冰盖 = 当前冰盖；冰期专属资源/群系判定失效 | 改 `read_pixel(tile, ice_age_ice)` |
| 6 | `july_flow` 地图模式画的是 1 月流量 | `game/map-modes/climate.lua:42`（`tt.january_waterflow`） | 预览/调试 7 月水流看到的是 1 月 | 改 `july_waterflow` |
| 7 | `calculate-waterflow` 湖分支 `or` 优先级导致 `body==nil` 崩溃 | `calculate-waterflow.lua:196`：`elseif body and body.type == saltwater_lake or body.type == freshwater_lake` | 无水体引用的水面格进入该分支时 nil 索引 | 加括号 `body and (… or …)` |
| 8 | `calculate-waterflow` 遇总高差为 0 直接 `error` | `calculate-waterflow.lua:320` | 地形存在相邻等高（`post-tectonic` 被跳过或地形被外部改写，如 A 线 `load_default` 的 PNG 高程）时 | 加 tie-break 或跳过 |
| 9 | `gen-rivers` 找不到入水口直接 `error` | `gen-rivers.lua:394` | 河流末格邻域无有效水体（如所有邻格被冰下河删除/水体被 kill） | 兜底为汇入最近海洋或标记内陆河 |
| 10 | `gen-dynamic-lakes` 的 `while water_to_disburse > 0` 与 `while #water_flow_now > 0` 无硬上限 | `gen-dynamic-lakes.lua:269, 302` | 极端地形/浮点精度导致湖水位不收敛时可能长循环（`add_lowest_shore_tile` 每次至少吸收一格，正常会终止） | 加最大迭代计数与断言 |
| 11 | `weather_alluvial_texture` 下游链最多 1000 步，超限后仍继续/报错 | `weather_alluvial_texture.lua:42-57` | 理论上 >1000 级支流的超长河链会 `error("Drainage error")` | 加 visited 检测防环 |
| 12 | `weather_alluvial_texture` 把 `wb.water_level` 复用作“年平均流量” | `weather_alluvial_texture.lua:27`；`gen-alluvial-soils.lua:141` 用 `wb.water_level` 当流量算 `water_height` | 语义混淆；若之前阶段（湖泊）的 `water_level` 含义不同会算错 | 新增 `wb.mean_flow` 字段 |
| 13 | `gen-sediment-load` 每轮 `fill(already_added, false)` 重置全图数组 | `gen-sediment-load.lua:219` | 轮数多时每次 O(N) 清零，比只清 `water_flow_later` 慢 | 只清用过的格 |
| 14 | `province-gen` 随机重试无上限（`while not ...`）与 `love.event.quit()` 硬退出 | `province-gen.lua:280-284, 296-302, 322-327, 346`；`:53, 63, 468, 489, 543` | 小图/全海图/极端种子可能死循环或直接退出程序 | 加 failsafe 与优雅降级 |
| 15 | `plate-gen` 无上限 `repeat ... until acceptable`（`disable_plate_gen=true` 掩盖） | `plate-gen.lua:127-145` | 若启用 Lua 板块生成，距离阈值可能无法满足而卡死 | 用软约束退火（每失败降阈值） |
| 16 | 运行期随机性混用 `love.math.random()` 与 `world.rng` | `province-gen.lua:136, 150, 278…`；`spawn-tribes.lua:31-33`；`resource-gen.lua:44`；`world-gen.lua:91-92` | 同 seed 不可复现 | 统一 seeded PRNG + 子流 |
| 17 | `sote_params` 的 `randomSeed` 被 `seed` 覆盖但 `world-gen.lua:92` 的种子来自 `math.random(1,100000)`（受 `os.time` 影响） | `world-gen.lua:91-95`；`libsote.lua:239-241` | 非 `debug.fixed_seed` 时每次不同，无法复现 `[推断]` | 用显式 seed 输入框 |
| 18 | `bias-matrix` 占位使 `sand_clay_bias` 恒 1（永远偏砂） | `gen-bias-matrix.lua:46-53`；`soils/open-issues.lua:8-13` | 母质质地全部偏砂；`apply_bias` 中 `potential_increase = min(100-pct, 20)` 最多 +20% 砂 | 迁移时直接去掉偏置或实现真矩阵 |
| 19 | `soil_organics`/`sand/silt/clay` 为 u16，多次累加会截断 | `world.lua:86-91`；`hydrology/open-issues.lua:33-36` | 高肥力格在 `gen-sediment-load`/`gen-alluvial-soils` 累加后被截断到 65535 或饱和 `[推断]` | 用 float 或 int32 |
| 20 | A 线 `Tile` 的 `sand/silt/clay` 是“占比×深度”，而群系/植被阈值按 0–1 占比设计 | `world-loader.lua:243-280`；`recalculate-biomes.lua:73-81`；`tile.lua:437-453` | 深度 >1 时 `sand > 0.15` 等比较失真 `[推断]` | 存占比与深度分开字段 |
| 21 | `world-gen` 场景无出口（只能预览） | `scenes/world-gen.lua:304-345`（无 transition）；`world-gen.lua:125-138` | 玩家点 New planet 后永远停在预览球 | 自研需显式“生成完成→进入游戏/保存”流程 |
| 22 | `square_to_hex` 用 `table.insert` 依赖 `WORLD.tiles` 遍历顺序 | `libsote/world.lua:272-282`；`scenes/world-gen.lua:21-28`；`entities/world.lua:115-117` | 一旦 tile 数组非连续/乱序即静默错位 | 用 `square_to_hex[tile.tile_id] = ti` |
| 23 | `hex_coords_to_latlon` 与正向映射往返不一致（16°–138°） | `hex-utils.lua:269-313` vs `:55-107`；本文 §1.4 只读脚本复核 | 目前无调用者，但若迁移时顺手复用会得到错误坐标 | 不迁移，只用正向映射+查表 |
| 24 | `hydrology/open-issues.lua:20-23` 提示 rank 7 水流（≥1e6）在地图模式颜色未处理 | `hydrology/open-issues.lua:20-24`；`libsote/world-loader.lua:36-39` 返回 7 但 `load_default` 的 `process_pixel` 未列 7 级颜色 | A 线 `load_default` 读入原版 PNG 时若遇到 rank 7 颜色会报 `Unknown waterflow color` 并 error（`:184-188`） | 补 rank 7 颜色映射 |

---

## 14. 未验证项与待核验清单

1. **DLL 内部算法**：`libSOTE.dll` 无源码，§2.1 对 `sote_params` 气候参数（蒸发/平流/扩散/Hadley）的解读为基于参数名的推断，未反编译；板块/热点/造山带的具体数学不可见。
2. **`[验证]` 均为只读数学/代码枚举**（Python 复刻 `hex-utils` 映射、网格格数/内存算术、rg 调用点统计），未实际启动 LÖVE 运行项目；因此“`recalculate-biomes` 后者覆盖”虽由代码控制流确定，但实际 42 个群系的命中分布未实机打印验证。
3. `gen-dynamic-lakes` 与 `gen-rivers` 在极端种子（如全陆/全海、`seed=20836` 等 `debug-control-panel.lua:37-44` 注释列出的问题种子）下的收敛性与 `error` 触发频率未实测。
4. `world-size=183` 时各阶段耗时占比未实测（源码有 `profiling-helper` 打印，但仓库未附运行日志；`sote/logs/libSOTE/` 为空目录）。§8.1 的“最重单步”为复杂度推断。
5. A 线 PNG 资产的实际像素分布（`default/*.png` 的 12 张图）未解码检查，`world_size=410` 与 PNG 分辨率/投影的对应关系仅由 `read_pixel` 的经纬度采样公式推断。
6. `Tile.has_river`/`has_marsh`/`Tile.is_fresh` 在 A/B 两线的实际赋值路径已核对代码，但 `diet-breadth-model` 的 `marine_production` 实际数值影响未量化。
7. `world-gen` 场景是否在其他分支/未合并代码里有出口——仅对当前仓库快照做 rg 确认（`transition` 无命中）。
8. `hex_coords_to_latlon` 的往返偏差是否源于我复刻时对 0 基/1 基 `f` 编号的处理差异（`world-allocator.lua:506` 注释显示调用时传 `face - 1`，我的测试也传了 `f-1`）——结论“该函数无调用者、不建议复用”不受影响，但偏差的具体根因未定位。
9. 主报告 §3 的若干表述（如 `recalculate-biomes` 的“第一个匹配者胜出”）已在本文 §0 纠偏；主报告本身未改动，请以本文为准。




