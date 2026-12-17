# 18-cataclysm-dda 二次深挖摘要：地图数据层级 / 环境传播 / 数据驱动 / 存档迁移 / 性能手法

> 独立专项文档，不改动主报告；正文见 `DEEP_DIVE_map_perf_data.md`（约 15,400 中文字 / 95K 字符，约 780 行）。锚点基于 `repos/18-cataclysm-dda` 2026-12-17 快照（HEAD `45f787bc`）。

## 一、核心发现 10 条

1. **尺度是硬编码的 12×12×11×21 体系**：`submap=12×12 tile`，现实气泡 `11×11 submap × 21 Z 层 = 132×132×21 tile`，视野上限 `MAX_VIEW_DISTANCE=60`；overmap `180×180 OMT`（OMT=2×2 submap），存档段 `SEG_SIZE=32 OMT`，地图记忆区 `8×8 submap`（`src/map_scale_constants.h:11-51`）。`map::grid` 索引为 `(x + y*MAPSIZE)*OVERMAP_LAYERS + (z+10)`，Z 最快变化（`src/map.cpp:1603-1619`）。
2. **submap 是“uniform 懒分配 + 7 张 SoA 平面”**：`ter/frn/lum/itm/fld/trp/rad` 为列主序 `mdarray`，`itm` 是 `cata::colony<item>`；`m==nullptr` 表示整块同质，不落盘、读时用 `generate_uniform_omt` 再生（`src/submap.h:62-92, 291-295`；`src/mapbuffer.cpp:282-297, 417-418`）。注意 `submap::load` 开头无条件 `ensure_nonuniform()`（`savegame_json.cpp:5340`），读回过的空块会失去 uniform 身份。
3. **`shift` 是“先 on_unload、再搬指针、加载边缘、actualize”**：每步 ±1 submap，搬 `(10×10×21)=2100` 个 grid 指针，对离开边缘 21×21 个 submap 做 `on_unload`（按需把玩家改过的通行位图以 COW 方式回写 overmap `map_data_summary` 24×24 位图），`loadn` 以 2×2×21 整柱检查/生成 OMT，`actualize` 逐格补算离线植物/水果/树液/辐射/温度相变（`src/map.cpp:915-1042, 1133-1317`；`src/game.cpp:10293-10383`）。
4. **`level_cache` 每层约 1.5 MiB、21 层约 32 MiB**：集中 `lm/sun_lm/sm/light_color_cache/light_source_buffer/outside/floor/transparency/sight/vision_transparency/seen/camera/visibility`、地图记忆位图与字段位图；可平凡拷贝以便一次 `memset` 清空（注释点名 MSVC），带 `sight_revision/geometry_revision/field_revision/lightmap_generation/sun_revision/visibility_generation` 等全局单调 generation（`src/level_cache.h:30-197`；`src/level_cache.cpp:10-27`；`src/map_cache.cpp:55-68` 空闲池）。
5. **光/视野是“五张网格 + 三套投射器 + 输入快照判脏”**：`build_transparency_cache` 只重算脏 submap（`bitset<121>` 位图），`memcmp` 比对 outside/vehicle_opaque 输入快照；`build_map_cache` 每回合比对动态光源列表（玩家/NPC/怪物/车灯）只对变化层标光图脏，清空重投 FOV 仅当玩家/镜子输入变；`update_visibility_cache` 用 `visibility_inputs` 代数比对（`src/lightmap.cpp:166-302`；`src/map_cache.cpp:82-377`）。
6. **亮度衰减 `I0/(e^{t·d}·d)`、`t` 取路径平均透明度**，空气透明度 `2.3/MAX_VIEW_DISTANCE` 保证 60 格衰减到约 10%；12×12 块光源缓冲 + 邻格更亮则跳过对应象限 + 8 象限模板递归 `castLight`，火场射线注释量化 92,160→7,680；`fastexp` 近似 + 距离 LUT；3D 视野 `cast_zlight` 用 span 列表 + 8 位整数斜率（半径上限 ~60–100），另有镜面“第二个玩家”近似、摄像头、ledge 边缘遮挡（`src/lightmap.cpp:1227-1359, 1391-1570, 1573-1695`；`src/shadowcasting.h:38-117`；`src/shadowcasting.cpp:14-162, 536-666`）。
7. **气味是玩家中心 81×81 的 2D 场**：3×邻域预求和 + 差分公式，阻挡/减速标志缓存，玩家不动 1000 回合停更，雨季额外 `decay`；overmap 层另存 3×3 OMT 气味痕迹；存档用 RLE 字符串（`src/scent_map.cpp:169-267`；`src/overmap_types.h:7-17`；`src/savegame.cpp:170-197`）。温度则是**位置+时间+种子的纯函数**（天气生成器基线 + 季节/昼夜/4D 噪声，`weather_gen.cpp:125-155`），点查询加单回合缓存（每回合 `clear()`），再加半径 6 火辐射、对流、submap `temperature_mod`；体温以 `1−exp(−0.002)` 收敛且保留旧版单位 bug（`src/weather.cpp:1205-1232`；`src/game.cpp:1647-1746`；`src/character_body.cpp:418-730`）。
8. **数据驱动 = `"type"` 注册表 + `generic_factory<T>` + BFS 目录序 + `copy-from` 延迟解析**：`list`(vector) + `map`(unordered_map) + `abstracts`；`string_id` 内联 `_cid/_version` 缓存使热路径查表退化为两次比较；`copy-from` 找不到来源进 `deferred`，`finalize` 重试到无进展即判循环依赖；`mandatory/optional` 带 `was_loaded` 语义与 `relative/proportional/extend/delete`；未读 JSON 字段审计 `report_unvisited` 强制逐字段覆盖（`src/generic_factory.h:139-584, 664-1019`；`src/init.cpp:151-215, 523-643, 806-1059`；`src/filesystem.cpp:313-368`；`src/flexbuffer_json.cpp:249-285`）。6,783 个 JSON（`data/json` 3,380 + `data/mods` 3,355），JSON→FlexBuffer `.fb` 按 mtime 缓存。
9. **模组 = 建世界时排好的 `active_mod_order` 顺序覆盖**：后加载者同 id 覆盖、`extend/delete` 修改前者、同源重复定义抛 `mod_error`；先加载全部主数据再第二轮加载 `mod_interactions/<已激活mod>/`；`mod_migrations` 把旧 mod id 映射新 id；`check_mod_data` 逐 mod 临时加载校验（`src/game_io.cpp:127-211, 507-568`；`src/mod_tracker.h:34-84`；`src/init.cpp:553-623`）。
10. **存档 = 版本头 `# version N` + 全局 `savegame_loading_version`（当前 40）+ 四条迁移路径**：数据驱动 `MIGRATION` JSON（884 条）、`<= N` 版本分支（16 处）、`savegame_legacy.cpp` 旧枚举/活动映射、按 id 的 `*_migration` 表；submap/overmap/气味用 RLE/紧凑序列，压缩时 zzip + 词典；`item_location` 正从 idx 迁移到 uid 并保留旧存档回退；注释自认“检查 quad 文件是否存在曾占保存 Mapbuffer 成本近 70%”（`src/savegame.cpp:84-214, 1271-1380`；`src/savegame_json.cpp:5106-5600+`；`src/item_location.cpp:164-181, 1064-1150`；`src/mapbuffer.cpp:253-255`）。

## 二、性能手法速览（详见正文 §8）

- 已证实 18 条：uniform 跳过、SoA+mdarray、colony 稳定地址、字段/记忆懒分配、submap 脏位图、输入快照 memcmp、全局 generation、12×12 缓冲光源、`fastexp`+LUT、span 列表阴影投射、`vision_levels_list` 裁剪、活动物品分桶轮转、`field_cache`/`traplocs`/`submaps_with_active_items` 索引集合、`level_cache` 池化 + `memset`、FlexBuffer mmap 缓存、存档 RLE + zzip、`cata_timer` 层级计时（`do_turn` 33 处）、LRU `sees` 缓存（上限 100,000）。
- 源码自认瓶颈：文件存在性检查 70% 保存成本；`submap_exists` 未命中触发整 quad 反序列化；`shift` 重建车辆缓存“ insane”；`on_unload` 复制 bitset；`move_hordes` 无节流；`horde_map` 键过大。

## 三、最值得抄（Must）与不要照抄（Avoid）

**Must**：① chunk 两态（uniform / materialized）；② 固定大小活跃窗口只搬边缘 + `on_unload→loadn→actualize` 三段闸门；③ 把光/视野/透明度/温度/气味做成独立网格层并按“显式脏位 + 输入快照 + 全局 revision”判脏；④ 批量光源缓冲 + 邻格去重 + 象限投射；⑤ 温度/天气用“位置+时间+种子的纯函数 + 单回合缓存”；⑥ `generic_factory` 契约与 `copy-from` + `relative/proportional/extend/delete` 模组语法；⑦ 版本头 + 稀疏 `<=N` 分支 + 数据驱动 `MIGRATION` 表；⑧ `cata_timer` 层级计时与 `safe_reference` 失效安全。

**Avoid**：① 裸指针 submap 所有权交接；② 读档把 uniform 块展开后不再还原；③ 逐格存温度；④ 8 位斜率假设下把视野半径调到 120；⑤ 每回合重建全部 21 层 FOV/车缓存；⑥ 期望模组加载顺序自动拓扑排序；⑦ 依赖 `item_location` 的 idx 线性查找长期存在；⑧ 把“未读字段审计”全局关掉。

## 四、关键锚点

`src/map_scale_constants.h:11-51`、`src/submap.h:62-92`、`src/map.cpp:915-1042, 1133-1317`、`src/mapbuffer.cpp:178-361`、`src/level_cache.h:30-197`、`src/map_cache.cpp:82-377`、`src/lightmap.cpp:188-302, 413-913, 1227-1359, 1391-1695`、`src/shadowcasting.h:38-117`、`src/shadowcasting.cpp:536-666`、`src/scent_map.cpp:169-267`、`src/weather.cpp:1205-1232`、`src/game.cpp:1647-1746`、`src/generic_factory.h:139-584, 664-1019`、`src/init.cpp:151-215, 523-643, 806-1059`、`src/game_io.cpp:507-568`、`src/savegame.cpp:84-214, 1271-1380`、`src/savegame_json.cpp:5106-5600`、`src/item_location.cpp:1064-1150`、`src/perf.h:18-122`。
