# 《矮人要塞》对象模型速查手册（df-structures 二次深挖专项）

> 专项文档，独立于主报告 `reports/36-df-structures/REPORT.md`，不重复其章节结构，按“自研世界模拟数据模型直接对照”的方式整理《矮人要塞》（Dwarf Fortress，下称 DF）的核心对象模型。
> 证据基线：`repos/36-df-structures/`（commit `0e507d949bb85b7a207b6f30d0933d5386d35d2e`，129 个 `df.*.xml`）与 `repos/35-dfhack/` 中用到的脚本（只读）。未运行/反编译游戏；凡 XML 未直接给出、由字段/注释/结构推导的运行时语义均标 `[推断]`，由计数/公式推导的标 `[归纳]`。
> **锚点口径**：正文中 `df.xxx.xml:行号` 一律相对 `repos/36-df-structures/`（如 `df.unit.xml:2606`）；引用 DFHack 脚本时写全 `repos/35-dfhack/scripts/xxx.lua:行号`；引用生成器写 `StructType.pm:行号`（位于该仓库根）。所有行号均经脚本核验在文件真实行范围内。

---

## 0. 阅读地图与全局口径

### 0.1 仓库里有哪些“对象模型零件”（实测计数）

| 构件 | 数量（实测） | 口径/位置 | 说明 |
|---|---:|---|---|
| `struct-type` | 1,139 | 全部 `df.*.xml`，`<struct-type ` 计数 | 纯值类型/聚合体（AoS 内存布局） |
| `class-type` | 960 | 同上 | 带虚表的多态类；`inherits-from` 表达继承 |
| `enum-type` | 672 | 同上 | 枚举；支持 `enum-attr` 给每个枚举项挂属性表 |
| `bitfield-type` | 551 | 同上 | 位域；`flag-bit` 总 2,671 bit |
| `global-object` | 182 | 同上（`df.game_v.xml` 为主） | 全局单例与 `*_next_id` 计数器 |
| `<enum-item`（含注释内样本） | 15,041 | 正则统计 | 主报告按有效定义计 14,435；本手册引用具体枚举时逐个数过 |
| `<stl-vector` | 3,427 | 全部 XML | 绝对主流容器 |
| `<df-flagarray>` | 65 | 同上 | 以 `enum-type` 的位序当索引的标志数组（等价 `bool[]`） |
| `<stl-bit-vector>` | 40 | 同上 | 紧凑位图（身体部位缺失表、存档标记等） |
| `<stl-shared-ptr>` | 26 | 同上 | 仅摔跤等少数共享对象 |
| `<stl-unordered-map>` / `<stl-map>` / `<stl-unordered-set>` | 14 / 5 / 4 | 同上 | 很少；哈希容器仅热点查表 |
| `<df-linked-list>` / `df-linked-list-type` | 8 | 同上 | 侵入式链表（job 全局队列、burrow、cave_column） |
| `is-union='true'` | 47 | 同上 | 真伪混合联合（很多“假 union”见 §7.1、§8.3） |
| 注释 “not a compound” | 166 | 同上 | 说明字段并非 C++ 子结构，只是逻辑分组（对齐陷阱） |
| `has-bad-pointers='true'` | 42（分布于 35 个 XML） | 同上 | 该向量含不能解引用的失效指针，只供加载/保存流程 |
| `union-tag-attr` | 4 | 同上 | 真正带 tag 的联合（如 `specific_ref`） |
| `instance-vector=` 声明 | 94 个不同表达式（61 个文件） | 同上 | 声明“规范向量”，生成器据此生成 `find(id)` |
| `df-other-vectors-type` | 3 | `df.unit.xml:3165`、`df.item.xml:2335`、`df.building.xml:2552` | 按子类型分桶的二级向量，随类重建 |
| `cached_index` / `*_vector_idx` 字段 | 约 30 处（下文列举） | 见 §7.2 | 引用对象的 O(1) 缓存下标，失效才回退二分 |

### 0.2 速查表的使用方式

- 每节结构固定：**对象定位**（是 `struct-type` 还是 `class-type`、是否 `instance-vector`、放在哪个 handler）→ **字段表**（字段 / 类型 / 语义 / 容器与布局 / 锚点）→ **自研对照**（能抄什么、要改什么、别抄什么）。
- 行号用于快速跳回 XML 查原文；凡是注释里的“坑”，本手册一律保留原意并在 §8 汇总。
- 对象名后带 `*` 表示原始指针、带 _id 表示整数 ID（见 §7.2 引用约定表）。

### 0.3 一张图看懂全局对象图

```
world (df.world.xml:517)
├─ entities: entity_handlerst  -> all: vector<historical_entity*>  (key id)   -- 国家/宗教/公会/表演团...
├─ units: unit_handlerst       -> all: vector<unit*> (key id), active, other -- 在场单位
├─ unit_chunks: vector<unit_chunk*>   (每 chunk 100 个 unit_chunk_memberst, df.unit_chunk.xml:7-11)
├─ items: item_handlerst       -> all: vector<item*> (key id), other[item_type]
├─ artifacts: artifact_handlerst -> all: vector<artifact_record*> (key id)
├─ buildings: building_handler -> all: vector<building*> (key id), other[building_type]
├─ jobs: job_handler           -> 侵入式 linked-list<job>, postings, application_heap[2000]
├─ activities: activity_handlerst -> vector<activity_entry*>, 每个含 events: vector<activity_event*>
├─ schedules: schedule_handlerst   -> vector<schedule_info*>（时段表）
├─ stockpile: storage_handlerst     -> 各类搬运工/容器计数
├─ manager_orders: workquota_handlerst -> vector<manager_order*>（工单/配额）
├─ map: map_blocks: vector<map_block*>, block_index[z][y][x] 三维指针, map_block_columns
├─ world_data: world_data* (regionst)   -- 世界宏观图：sites/regions/landmasses/entity_influence/territory...
├─ raws: 静态定义（creatures/materials/items/buildings/entity defs/...）
├─ history: world_history   -- events, events_death, figures, event_collections, eras, hf_* 角色索引, intrigues
├─ entity_populations: vector<entity_population*>  -- 不在场的宏观人口账本（4 条等长向量）
├─ daily_events: world_yearly_schedulest  -- 6×336 桶的“年度日程”
├─ history_rng: hash_rngst (splitmix64 + 2×u64)
├─ pathfinder / open_list heap[80000]
└─ save_version / original_save_version / worldgen_status / cur_savegame...
```

---

## 1. World 层：world / world_data / world_raws / world_history

### 1.1 `world`（`df.world.xml:517-789`，`original-name='worldst'`）

`world` 不是 ECS 世界，而是**一个巨型根对象**：46 个“子系统 handler”按固定声明顺序排在最前面（`df.world.xml:518-563`），后接地图、raws、历史、日程、寻路、存档等字段。字段顺序即内存偏移（生成器按声明顺序换算 `offsetof`）。

#### 1.1.1 子系统 handler 一览（`df.world.xml:518-563`）

| handler 字段（类型） | 核心内容 | 锚点 |
|---|---|---|
| `event`（event_handlerst） | 火、vermin 群、construction、embark_feature 等“世界事件对象” | `df.world.xml:518`；`df.event.xml:215-239` |
| `effects` / `coin_batches` / `populations` | 效果、硬币批次、野外生物群 | `df.world.xml:519-521` |
| `manager_orders`（workquota_handlerst） | 工单（work order）列表 + `manager_order_next_id` | `df.world.xml:522`；`df.workquota.xml:103-106` |
| `mandates` | 贵族强制令 | `df.world.xml:523`；`df.mandate.xml:34-36` |
| `entities`（entity_handlerst） | 全部历史实体（文明/宗教/公会/表演团…） | `df.world.xml:524`；`df.entity.xml:1817-1825` |
| `units`（unit_handlerst） | 全部单位 `all` + 在场 `active` + 分桶 `other` | `df.world.xml:525`；`df.unit.xml:3168-3180` |
| `unit_chunks` / `art_image_chunks` | 单位与艺术图像的“每页 N 个”分块存储 | `df.world.xml:526-527`；`df.unit_chunk.xml:7-11`、`df.art_image.xml:143-148` |
| `nemesis` | 重要人物记录（连接 unit、histfig） | `df.world.xml:528`；`df.nemesis.xml:22-74` |
| `items` / `artifacts` | 物品与神器登记册 | `df.world.xml:529-530` |
| `jobs` / `projectiles` / `buildings` / `machines` | 任务、抛射物、建筑、机械 | `df.world.xml:531-534` |
| `flow_guides` / `stockpile` / `plants` / `enemy_status_cache` | 流体导向、仓储全局计数、植物、敌对缓存 | `df.world.xml:535-538` |
| `schedules` / `squads` / `formations` / `activities` | 时段表、小队、阵形、活动 | `df.world.xml:539-542` |
| `status`（announcement_handlerst） | 公告 | `df.world.xml:543` |
| `interaction_instances` / `written_contents` / `identities` | 交互实例、书籍内容、伪装身份 | `df.world.xml:544-546` |
| `incidents` / `crimes` / `vehicles` | 事件记录、罪行、载具 | `df.world.xml:547-549` |
| `armies` / `army_controllers` / `army_tracking_info` | 军队与控制器（宏观行军） | `df.world.xml:550-552` |
| `cultural_identities` / `agreements` | 文化身份、协议 | `df.world.xml:553-554` |
| `poetic_forms` / `musical_forms` / `dance_forms` / `scales` / `rhythms` | 艺术形式登记册 | `df.world.xml:555-559` |
| `occupations` / `belief_systems` / `image_sets` / `divination_sets` | 职业、信仰体系、图像集、占卜集 | `df.world.xml:560-563` |

#### 1.1.2 `world` 其余关键字段

| 字段 | 类型/容器 | 语义 | 锚点 |
|---|---|---|---|
| `map` | “not a compound”的一串字段 | `map_blocks`（vector<map_block*>）、`block_index`（三层指针 `[z][y][x]`）、`map_block_columns`、`column_index`、`x/y/z_count_block`、`x/y/z_count`、`region_x/y/z`、`distance_lookup[53][53]` | `df.world.xml:572-602` |
| `distance_lookup` | `static-array[53][53] int16_t` | 预计算的取整距离表（注释：precomputed rounded integer distances） | `df.world.xml:598-601` |
| `profession_skills` | “not a compound”的 `static-array[profession]` | 按 `profession` 枚举索引的 `primary` / `secondary` 向量（`vector<job_skill>`） | `df.world.xml:604-611` |
| `math` | `approx[40]`, `cos[181]`, `hypot[11][11]` | 视锥用预计算三角/平方根 LUT（10×cos、100×cos） | `df.world.xml:613-622` |
| `map_extras` | rotation、`z_level_flags*`、`inactive_spoor_bse*` | 地图旋转、Z 层更新标志、已失活足迹事件 | `df.world.xml:624-634` |
| `world_data` | `pointer<world_data>` | 指向宏观世界图（§1.2） | `df.world.xml:636` |
| `worldgen_status` | `worldgenst` | 世界生成阶段机状态 | `df.world.xml:638`；`df.region.xml:863-990` |
| `raws` | “not a compound”的 20 个 handler | 静态定义根（§1.3） | `df.world.xml:642-663` |
| `flags` | `df-flagarray`（`world_flags`） | 世界级“待处理事项”标志 | `df.world.xml:685`；`df.world.xml:506-515` |
| `original_save_version` | int32 | 建世界时的 DF 版本号（迁移基准） | `df.world.xml:686` |
| `worldgen` | “not a compound” | `next_unit_chunk_id`、`next_art_image_chunk_id`、`worldgen_parms` | `df.world.xml:688-697` |
| `history_rng` | `hash_rngst`（`splitmix64_state` + `uint64_t s[2]`） | 历史模拟专用 RNG，与地形/名称 RNG 解耦 | `df.world.xml:699`；`df.d_basics.xml:2-6` |
| `history` | `world_history` | 历史总账（§1.4） | `df.world.xml:701` |
| `entity_populations` | `vector<entity_population*>` | 不在场人口账本（§1.2.4） | `df.world.xml:703` |
| `daily_events` | `world_yearly_schedulest` | 6 类 × 336 桶的年度日程（§7.4） | `df.world.xml:705`；`df.world.xml:455-474` |
| `viewport` / `arena` / `dungeon` / `attack_chance_info` | 界面/测试/竞技场状态 | 非模拟核心 | `df.world.xml:713,781-784` |
| `reindex_pathfinding` | bool | 强制重算 `map_block.passable`（pathfinding 脏位） | `df.world.xml:717` |
| `frame_counter` | int32 | 注释：每按一次 `.` 自增 1（帧计数器） | `df.world.xml:719` |
| `pathfinder` | “not a compound” | `heap`（`open_list_binary_heapst`，`boundary_heap[80000]`）+ start/clear 状态 | `df.world.xml:723-733`；`df.world.xml:174-194` |
| `save_version` | int32 | 读档时的版本（与 `original_save_version` 成对） | `df.world.xml:735` |
| `cur_savegame` | “not a compound” | `world_header`、`civ_history_complete`、`must_end_civ_history` | `df.world.xml:737-744` |
| `features` | 平行向量组 | `map_features`、`feature_x/y/local_idx/global_idx`、`newpop_*` 平行向量、`newpop_from_saved_pop`（`stl-bit-vector`） | `df.world.xml:751-775` |

**对自研的启示**：
1. 把“世界”做成**扁平根对象 + 子系统 handler**（`all` + 索引分桶 `other`）而不是把所有对象塞进一个数组；handler 自带 `temp_save` 与 `order_load`（读档顺序表）可分开热路径与序列化路径（`df.unit.xml:3177`、`df.entity.xml:1820`）。
2. 三个“全局缓存”模式立刻可抄：`distance_lookup[53][53]` 把距离查表化（`df.world.xml:598-601`）；`math` LUT（`df.world.xml:613-622`）；`profession_skills[profession]` 把“职业→技能权重”从运行期计算下沉成静态表（`df.world.xml:604-611`）。
3. `original_save_version` / `save_version` 两个版本字段 + `write_file/read_file(loadversion)` 虚方法（见 §7.1）是版本迁移的挂点，自研存档必须一开始就留。

### 1.2 `world_data`（`df.region.xml:758-861`，`original-name='regionst'`）

`world_data` 是“**世界宏观网格**”的全部状态：约 100 行，但聚合了世界地图、区域、地理群系、地点、势力范围与施工数据。它由 `world.world_data` 指针引用（`df.world.xml:636`），是存档里“世界图”的真实本体 `[推断]`。

#### 1.2.1 `world_data` 字段表（选摘）

| 字段 | 类型/容器 | 语义 | 锚点 |
|---|---|---|---|
| `name` | `language_name` | 世界名 | `df.region.xml:759` |
| `permission` | `static-array[region_permission_type]` | 地区权限（历险/要塞入口等） | `df.region.xml:761`；`df.region.xml:175` |
| `next_site_id` / `next_resource_pile_id` / `next_resource_allotment_id` / `next_breed_id` / `next_battlefield_id` / `next_region_weather_id` | int32 | 宏观对象的独立 ID 通道（注意：不在 `game_v` 的 41 个 `*_next_id` 里） | `df.region.xml:763-768` |
| `world_width` / `world_height`（`dimx/dimy`） | int32 | 世界网格（tile）尺寸 | `df.region.xml:770-771` |
| `moon_angle` / `moon_phase` / `flip_latitude` / `flip_longitude` | int32/enum | 月相与南北极/日出类型（历法气象） | `df.region.xml:773-776` |
| `incoming_temp[3]` / `front_count[3]` | `static-array int16` | 大气/冷锋 3 层输入温度 | `df.region.xml:777-778` |
| `edge_data` | `region_edge_datast` | 区域边缘种子数组 `(dimx+1)*(dimy+1)`、方块种子 `dimx*dimy` | `df.region.xml:780`；`df.region.xml:539-547` |
| `midmap_data` | `region_midmap_datast` | 16×16 中尺度详图块（`world_region_details`） | `df.region.xml:781`；`df.region_midmap.xml:260-272` |
| `constructions` | `world_construction_datast` | 世界级道路/隧道/桥/墙（方块层与对象层） | `df.region.xml:782`；`df.world_construction.xml:95-105` |
| `entity_influence` / `entity_territory` | `entity_influencest` / `entity_territoryst` | 势力影响与领土位图（每块 `uint8[16][16]` = 1 bit/entity 的 `sheet`） | `df.region.xml:784-785`；`df.region.xml:549-587` |
| `sites` | `vector<world_site*>` | 全部地点/定居点（`world_site`，§4.6） | `df.region.xml:787`；`df.site.xml:306` |
| `resource_pile` / `resource_allotments` / `breeds` / `battlefields` / `region_weather` / `object_data` | vector<...*> | 资源堆、生产配额数据、品种、战场、区域天气、建造区（world_object_data） | `df.region.xml:788-793` |
| `landmasses` / `regions` / `underground_regions` / `geo_biomes` / `mountain_peaks` / `rivers` | vector<...*> | 大陆、地表区域、地下层域、地质群系、山峰、河流 | `df.region.xml:795-800` |
| `region_map` | 二维指针数组 `region_map_entry[][]` | 世界网格每格一个 `region_map_entry`（气候/生态/归属） | `df.region.xml:802-804` |
| `variant_flag` / `corner_variant_flag` / `feature_map_seed` | 指针数组 | 每格变体标记、角点变体、16×16 块特征种子 | `df.region.xml:805-807` |
| `embark_notes` | `vector<embark_note*>` | 玩家标注 | `df.region.xml:811`；`df.region.xml:684-694` |
| `region_block[6]` | 二维指针数组 | 6 层区域块（地表 + 洞穴层等） | `df.region.xml:813-817` |
| `active_site` | `vector<world_site*>` | 当前游玩地点（`current_play_site`） | `df.region.xml:821` |
| `feature_map` | 二维指针数组，注释 16×16 `feature shells` | 特征“壳”按 16×16 世界 tile 划分，动态加载/卸载；访问非当前焦点壳会崩溃；未加载时 features 向量 size 为 0 | `df.region.xml:823-842` |
| `old_sites` + `old_site_x/y` | `int32` 平行向量 | 可收回旧地点 | `df.region.xml:844-846` |
| `world_gen_wandering_group` | `vector<world_gen_wandering_groupst*>` | 世界生成期流浪群体（仅 worldgen 存在） | `df.region.xml:858`；`df.region.xml:669-679` |
| `open_list` | `open_list_binary_heap_2Dst`（80000 个 2D 节点） | 世界尺度寻路开放堆 | `df.region.xml:860`；`df.region.xml:705-714` |

#### 1.2.2 `region_map_entry`（`df.region.xml:278-313`，`region_squarest`）

| 字段 | 语义（注释原文要点） | 锚点 |
|---|---|---|
| `elevation` | 0-99 海洋、150+ 山地、100-149 其它群系 | `df.region.xml:285` |
| `rainfall` / `vegetation` | 0-100 | `df.region.xml:286-287` |
| `temperature` | Urists，10000 Urists = 0°C；步长与华氏同 | `df.region.xml:288` |
| `evilness` | 0-32 Good、33-65 Neutral、66-100 Evil | `df.region.xml:289` |
| `drainage` / `volcanism` / `savagery` | 0-100；savagery 0-32 平静、66-100 野蛮 | `df.region.xml:290-292` |
| `air_temp` / `air_x` / `air_y` | 气流质量与“速度分量” | `df.region.xml:293-295` |
| `clouds` / `wind` | `region_weather_bits` / `region_daily_winds` 位域（风向按早晨） | `df.region.xml:296-297` |
| `snowfall`（0-5000）/ `salinity`（0-100） | 降雪/盐度 | `df.region.xml:298-299` |
| `region_id` / `landmass_id` / `geo_index` | 指向 `world_region` / `world_landmass` / `world_geo_biome` | `df.region.xml:310-312` |

#### 1.2.3 区域与地理实体

- `world_region`（`df.region.xml:328-386`）：`index`、`type`（`world_region_type` 10 类：Swamp/Desert/Forest/Mountains/Ocean/Lake/Glacier/Tundra/Grassland/Hills，`df.d_basics.xml:4702-4713`）、`region_coords`、`size`、`population`（`vector<world_population*>`）、`biome_tile_counts[biome_type]`（51 类群系）、多组 `tree_tiles_*`、`dead_percentage`、`evil`/`good`、`forces`（关联力量神 histfig id 向量）、`mid/min/max x/y`。
- `world_geo_layer`（`df.region.xml:388-406`）：`type`、`mat_index`（基础岩）、`vein_mat`/`vein_nested_in`/`vein_type`/`vein_freq`（矿脉）、`top_height`/`bottom_height`。
- `world_geo_biome`（`df.region.xml:408-415`）：`type`、`index`、`layers`（`vector<world_geo_layer*>`）。
- `world_underground_region`（`df.region.xml:417-443`）：`layer_depth` 注释 0-2 洞穴、3 岩浆海、4 地狱（`df.region.xml:427`）；`water`/`trees`/`openness_*`/`passage_density_*`；`region_coords` + `region_min_z`/`region_max_z` 平行向量；`associated_histfig`；`feature_init`。
- `world_landmass`（`df.region.xml:468-483`）：`name`、`index`、`area`、`min/max x/y`、`temp_x/temp_y`。
- `entity_influence` / `entity_territory`（`df.region.xml:549-587`）：`entity_influence_blockst` 用 `entities: vector<int32>` + `region_masks: vector<entity_influence_sheetst*>`；每张 sheet 是 `uint8_t[16][16]`，注释“1 bit per entity”（`df.region.xml:549-554`）。同一模式用于 territory（`df.region.xml:569-587`）。这是用 2D 位图表达“某势力在某 16×16 世界 tile 块上的存在”的极简方案 `[推断]`。
- `region_snapshotst`（`df.region.xml:606-611`）：某年的 `territory` + `site_id`/`site_population` 平行向量——历史地图回放快照 `[推断]`。

#### 1.2.4 `entity_population`（不在场人口账本，`df.region.xml:449-466`）

| 字段 | 类型 | 语义 | 锚点 |
|---|---|---|---|
| `name` | `language_name` | 人口名 | `df.region.xml:450` |
| `races` / `counts` / `population_cap` / `gene_pool` | 4 条 `stl-vector`，注释“始终等长、耦合” | 种族→数量→上限→基因池；`population_cap` 仅洞穴文明设置，初值 -1 | `df.region.xml:456-459` |
| `subregion_id` / `layer_id` | int32（ref-target） | 所在地表区域 / 地下层 | `df.region.xml:460-461` |
| `id` | int32（`local_id`，`key-field='id'`） | 人口 ID | `df.region.xml:462` |
| `flags` | `entity_population_flag`（uint32） | `all_local_links` | `df.region.xml:463`；`df.region.xml:445-447` |
| `civ_id` | int32（ref `historical_entity`） | 所属文明快速索引 | `df.region.xml:465` |

**对自研的启示**：
1. **世界网格 = 每格一个 `region_map_entry` 值结构**，气候/生态全是 int16 小字段（`df.region.xml:278-313`），比“每格一个对象”省内存且易查表；这是数据驱动世界生成的直接模板。
2. `entity_influence` / `entity_territory` 的“块级 sheet + 1 bit/entity”证明势力范围不必用每格归属数组；把“哪些 entity 可能在此”用 `entities` 向量 + 稀疏 sheet 表示（`df.region.xml:549-587`）。
3. **宏观人口账本**（4 条等长向量 `races/counts/population_cap/gene_pool`，`df.region.xml:456-459`）是“离屏模拟”的典型：不在场的人不建 unit，只维护人口/基因计数；自研做世界历史/人口增长时可直接采用。
4. `world_data` 的动态壳警告（`df.region.xml:823-842`）提醒自研：大世界数据必须有明确“加载窗口/驻留集”设计，否则跨区访问就会读到空向量。

### 1.3 `world.raws`（`df.world.xml:642-663`，`original-name='raws'`）

“not a compound”的 20 个 handler 指针块：

| 字段 | 对应的定义域 | 关键锚点 |
|---|---|---|
| `material_templates` / `inorganics` / `plants` / `tissue_templates` / `body_detail_plans` | 材料与组织/植物/身体细节 | `df.world.xml:643-647` |
| `creaturebody` / `creature_variations` / `creatures` | 身体模板、生物变体、生物定义（`creature_raw`、`caste_raw`） | `df.world.xml:648-650` |
| `itemdefs` / `entities`（entity_def） | 物品与实体定义 | `df.world.xml:651-652` |
| `language` / `descriptors` / `reactions` / `buildings` / `interactions` / `text_set` / `music` / `sound` / `random_object` | 语言、描述符、反应、建筑定义等 | `df.world.xml:653-661` |
| `mat_table` | `special_mat_table`（内建材料、有机材料索引表、综合征/效果索引） | `df.world.xml:662`；`df.material.xml:880-913` |

补：`creature_raw` 是 `instance-vector='$global.world.raws.creatures.all'`（`df.creature.xml:1487`），结构含 `creature_id`、`name[3]`、`caste`（`vector<caste_raw*>`）、`profession_name.singular/plural[profession]`（`df.creature.xml:1532-1535`）、`adultsize`、`flags` 等；`caste_raw` 是每 caste 的身体/技能/属性表（`df.creature.xml:1008-1121`），`creature_handler` 维护 `all`/`alphabetic` 与全局唯一 `combined_id` 映射（`df.creature.xml:1572-1601`）。
`material`（`df.material.xml:765-878`）把温度点（`spec_heat`、`ignite_point`、`heatdam_point`、`colddam_point`、`melting_point`、`boiling_point`、`mat_fixed_temp`，`df.material.xml:772-780`）、密度（`782-784`）、强度（`790-798`）、`material_value`（`800`）、`flags`（`material_flags` 83 项，`802`）等静态化，供 `item` 预制缓存（见 §3.1）。

### 1.4 `world_history`（`df.history.xml:233-312`）

| 字段 | 类型/容器 | 语义 | 锚点 |
|---|---|---|---|
| `events` | `vector<history_event*>` | **全部历史事件主表**（每个事件 `key-field='id'`，`instance-vector='$global.world.history.events'`） | `df.history.xml:236`；`df.history_event.xml:153-154` |
| `events_death` | `vector<history_event*>` | 会“蕴含某人死亡”的事件二级索引；由 `categorize/uncategorize` 维护 | `df.history.xml:237`；`df.history_event.xml:277-278` |
| `relationship_events` / `relationship_event_supplements` | `vector<relationship_event*>` / `vector<relationship_event_supplement*>` | 关系事件按 1024 条一块的紧凑块存储（`event/relationship/source_hf/target_hf/year` 五条 1024 数组 + `next_element`/`start_year`）与补充信息 | `df.history.xml:239-240`；`df.history.xml:158-174` |
| `figures` | `vector<historical_figure*>` | **所有历史人物**（`instance-vector='$global.world.history.figures'`） | `df.history.xml:242`；`df.history_figure.xml:1021` |
| `event_collections` | `all` + `other[18]`（按 `history_event_collection_type` 索引） | 事件集合：战争/战斗/决斗/围城/绑架/偷窃/袭击/朝圣/演出…的叙事容器 | `df.history.xml:244-249`；`df.history_collection.xml:28-66` |
| `eras` | `vector<history_era*>` | 纪元列表（`era_infost` + `era_determinerst`） | `df.history.xml:251`；`df.history.xml:227-231` |
| `discovered_art_image_id` / `_subid` | 两条平行向量 | 已发现的艺术图像（chunk id + member subid） | `df.history.xml:253-254` |
| `total_art` / `total_powers` / `total_megabeasts` / `total_semimegabeasts` | int32 | 历史统计基线（艺术总数、大型/半大型巨兽初始数） | `df.history.xml:256-259` |
| `secret_heid` | `vector<int32>` | 秘密关联事件 | `df.history.xml:261` |
| 14 个 `first_*_flag` | `knowledge_scholar_flags_0..13` 位域 | 各学科“世界首次发现”标志 | `df.history.xml:263-276` |
| `intrigues` | `vector<intrigue*>` | 阴谋支持事件（`key-field='event_id'`） | `df.history.xml:278`；`df.history.xml:176-189` |
| `live_megabeasts` / `live_semimegabeasts` / `hf_allbeasts` / `hf_beast_actors` / `hf_civ_actors` / `hf_plotters` | `vector<historical_figure*>` | **角色倒排索引**：猛兽、文明行动者、阴谋家 | `df.history.xml:280-285` |
| `hf_teachers[goal_type]` | `static-array<goal_type>` 的 `vector<historical_figure*>` | 按目标类型分桶的导师；注释“11 - necromancers” | `df.history.xml:288-290` |
| `hf_artists` / `hf_poets` / `hf_bards` / `hf_dancers` / `hf_scholars` / `hf_heros` / `hf_underbelly` / `hf_religious` / `hf_merchant` / `new_hf_merchant` / `hf_custodial_prisoner` / `hf_personal_prisoner` | `vector<historical_figure*>` | 更多角色倒排（艺术家、诗人、宗教人物、商人、囚犯等） | `df.history.xml:292-303` |
| `deleted_hfid` | `vector<int32>` | 已删除 histfig 的“墓碑” ID 表 | `df.history.xml:304` |
| `active_event_collections` | `vector<history_event_collection*>` | 进行中的事件集合（战争、围攻等） | `df.history.xml:307` |
| `hf_temp_var_start` / `_clear` / `_last_advance` | int32/bool | 历史人物临时变量水位（配合 `historical_figure.temp_var`） | `df.history.xml:308-310` |
| `active_mission` | `pointer<mission_report>` | 当前任务报告（冒险模式） | `df.history.xml:311` |

#### 1.4.1 历史事件种类（`history_event_type`：134 项含 `NONE`，`df.history_event.xml:2-144`）

按语义分为 9 组（全部来自 `df.history_event.xml:2-144` 的枚举项）：

| 组 | 枚举项（节选） | 对应子类（锚点） |
|---|---|---|
| 战争/攻防 | `WAR_ATTACKED_SITE`、`WAR_DESTROYED_SITE`、`WAR_FIELD_BATTLE`、`WAR_PLUNDERED_SITE`、`WAR_SITE_TAKEN_OVER`、`WAR_SITE_NEW_LEADER`、`WAR_SITE_TRIBUTE_FORCED`、`WAR_PEACE_ACCEPTED/REJECTED`、`SQUAD_VS_SQUAD`、`TACTICAL_SITUATION`、`SITE_SURRENDERED`、`SITE_DISPUTE` | `history_event_war_field_battlest`（`df.history_event.xml:327-339`）、`_war_attacked_sitest`（`346-357`）、`_war_destroyed_sitest`（`363-369`）、`_war_plundered_sitest`（`379-385`）、`_tactical_situationst`（`1582`）、`_squad_vs_squadst`（`1599`） |
| 地点/建筑 | `CREATED_SITE`、`RECLAIM_SITE`、`SITE_DIED`、`SITE_RETIRED`、`HF_DESTROYED_SITE`、`CREATED_BUILDING`、`REPLACED_BUILDING`、`MODIFIED_BUILDING`、`ENTITY_RAZED_BUILDING`、`HF_RAZED_BUILDING`、`CREATED_WORLD_CONSTRUCTION`、`HF_ACT_ON_BUILDING` | `_created_sitest`（`482-487`）、`_created_buildingst`（`494-501`）、`_created_world_constructionst`（`551`）、`_hf_act_on_buildingst`（`530`） |
| 历史人物生死/状态 | `HIST_FIGURE_DIED`、`HIST_FIGURE_WOUNDED`、`HIST_FIGURE_ABDUCTED`、`HIST_FIGURE_REVIVED`、`HIST_FIGURE_REUNION`、`HIST_FIGURE_TRAVEL`、`HIST_FIGURE_REACH_SUMMIT`、`HIST_FIGURE_SIMPLE_BATTLE_EVENT`、`HIST_FIGURE_SIMPLE_ACTION`、`CHANGE_HF_STATE`、`CHANGE_HF_JOB`、`CHANGE_HF_BODY_STATE`、`CHANGE_HF_MOOD`、`CHANGE_CREATURE_TYPE`、`ASSUME_IDENTITY`、`HF_LEARNS_SECRET`、`HF_GAINS_SECRET_GOAL`、`HF_RECRUITED_UNIT_TYPE_FOR_ENTITY`、`HF_FREED`、`HF_RANSOMED`、`HF_ENSLAVED`、`HF_CONVICTED`、`HF_INTERROGATED` | `_hist_figure_diedst`（`742-770`）、`_hist_figure_woundedst`（`597-609`）、`_hist_figure_simple_battle_eventst`（`627-636`）、`_hist_figure_travelst`（`650-657`）、`_hist_figure_revivedst`（`707-717`）、`_change_hf_moodst`（`1520`）、`_assume_identityst`（`1385`） |
| 实体/外交/协议 | `FIRST_CONTACT`、`FIRST_CONTACT_FAILED`、`TOPICAGREEMENT_CONCLUDED/REJECTED/MADE`、`AGREEMENT_FORMED`、`AGREEMENT_CONCLUDED`、`AGREEMENTS_VOIDED`、`ADD/REMOVE_HF_ENTITY_LINK`、`ADD/REMOVE_HF_SITE_LINK`、`ADD/REMOVE_HF_HF_LINK`、`ENTITY_CREATED`、`ENTITY_ACTION`、`ENTITY_INCORPORATED`、`ENTITY_DISSOLVED`、`ENTITY_LAW`、`ENTITY_EXPELS_HF`、`ENTITY_ALLIANCE_FORMED`、`ENTITY_OVERTHROWN`、`ENTITY_PERSECUTED`、`INSURRECTION_STARTED/ENDED`、`DIPLOMAT_LOST`、`REGIONPOP_INCORPORATED_INTO_ENTITY`、`CREATE_ENTITY_POSITION` | `_first_contactst`（`937`）、`_agreement_formedst`（`993`）、`_entity_createdst`（`1261`）、`_entity_actionst`（`1274`）、`_entity_dissolvedst`（`1632`）、`_entity_overthrownst`（`1731`）、`_insurrection_startedst`（`560`） |
| 神器/物品 | `ARTIFACT_HIDDEN/POSSESSED/CREATED/LOST/FOUND/RECOVERED/DROPPED/STORED/TRANSFORMED/DESTROYED/COPIED/GIVEN/CLAIM_FORMED`、`MASTERPIECE_CREATED_ARCH_CONSTRUCT/ITEM/DYE_ITEM/ITEM_IMPROVEMENT/FOOD/ENGRAVING`、`MASTERPIECE_LOST`、`ITEM_STOLEN`、`HF_ACT_ON_ARTIFACT` | `_artifact_createdst`（`1139-1154`）、`_artifact_possessedst`（`1118-1133`）、`_artifact_transformedst`（`1156-1162`）、`_artifact_destroyedst`（`1179-1184`）、`_item_stolenst`（`1204-1230`）、`_artifact_claim_formedst`（`1530`）、`_masterpiece_createdst`（`1302-1311`） |
| 知识/文艺/表演 | `KNOWLEDGE_DISCOVERED`、`POETIC_FORM_CREATED`、`MUSICAL_FORM_CREATED`、`DANCE_FORM_CREATED`、`WRITTEN_CONTENT_COMPOSED`、`PERFORMANCE`、`COMPETITION`、`PROCESSION`、`CEREMONY`、`HF_PREACH`、`HF_DOES_INTERACTION` | `_knowledge_discoveredst`（`736-740`）、`_poetic_form_createdst`（`1456`）、`_musical_form_createdst`（`1472`）、`_dance_form_createdst`（`1488`）、`_written_content_composedst`（`1504`）、`_performancest`（`1418`）、`_ceremonyst`（`1447`） |
| 犯罪/阴谋 | `BODY_ABUSED`、`CREATURE_DEVOURED`、`HF_CONFRONTED`、`HF_RELATIONSHIP_DENIED`、`HFS_FORMED_REPUTATION_RELATIONSHIP`、`HFS_FORMED_INTRIGUE_RELATIONSHIP`、`FAILED_INTRIGUE_CORRUPTION`、`FAILED_FRAME_ATTEMPT`、`SABOTAGE`、`SNEAK_INTO_SITE`、`SPOTTED_LEAVING_SITE`、`ENTITY_SEARCHED_SITE`、`ENTITY_RAMPAGED_IN_SITE`、`ENTITY_FLED_SITE`、`GAMBLE`、`TRADE`、`MERCHANT` | `_body_abusedst`（`1027`）、`_hfs_formed_intrigue_relationshipst`（`791-801`）、`_failed_intrigue_corruptionst`（`781-789`）、`_sabotagest`（`1724`）、`_merchantst`（`1075-1082`）、`_tradest`（`1084-1093`） |
| 历史人物关系/其它 | `ADD_HF_ENTITY_HONOR`、`BUILDING_PROFILE_ACQUIRED`、`ENTITY_EQUIPMENT_PURCHASE`、`ADD_ENTITY_SITE_PROFILE_FLAG`、`BODY_ABUSED`、`HF_ACTS_ON_ARTIFACT` | 多数无独立字段，或子类在 `df.history_event.xml:400-470, 1626-1665` |

#### 1.4.2 `history_event` 基类（`df.history_event.xml:153-292`）

| 成员 | 类型/位宽 | 语义 | 锚点 |
|---|---|---|---|
| `year` | int32 | 年 | `df.history_event.xml:155` |
| `seconds`（`season_count`） | int32 | 年内时间（季节内计数）——**时间一律 `(year, seconds)` 二元组** | `df.history_event.xml:156` |
| `flags` | `df-flagarray`（`history_event_flags`：`hidden`、`realized`、`has_support_structure`） | `hidden`：传说模式隐藏；`realized`：已实例化；`has_support_structure`：与阴谋相关 | `df.history_event.xml:157`；`df.history_event.xml:146-151` |
| `id` | int32（`global_id`，`key-field='id'`） | 全局事件 ID，主表 `world.history.events` 按此排序 | `df.history_event.xml:158` |
| 39 个虚方法 | vtable | `getType`（`161`）、`getWarStatus`/`getAngerModifier`/`getHappinessModifier`（`162-173`，供外交 AI 打分）、`madeFirstContact`（`174`）、`getKilledHistfigID`/`wasHistfigKilled`/`wasHistfigRevived`（`180-189`）、`getRelated*IDs`（`histfig/site/site_structure/artifact/region/layer/entity`，`199-221`）、`isRelatedTo*`（`222-253`）、`getSentence`/`getPhrase`（`254-265`，生成传说文本）、`populateArtImage`（`266`）、`getImportance`/`getEraImportance`（`269,273`）、`isChangedHistfigID`（`274`）、`categorize`/`uncategorize`（`277-278`，维护 `events_death`）、`generate_xml`（`279`）、`write_file`/`read_file(loadversion)`（`284-288`）、`add_to_classes`（`289`，写入双方外交关系） | `df.history_event.xml:160-291` |

> **关键设计**：事件不是“记一条字符串”，而是**带语义查询虚方法的记录**：外交 AI 通过 `getWarStatus(civ_id, target_id)` 直接向事件索要对两国关系的影响；传说 UI 通过 `getRelated*IDs` 反查涉及的对象；`categorize` 在加入主表时同步把死亡类事件挂进 `events_death`。自研若做可回放历史，这一层“事件→对象索引”接口比字段本身更重要。

**对自研的启示**：
1. **历史 = 多层账本**：`events`（原子事实）→ `event_collections`（叙事/战役/事件链）→ `eras`（纪元划分）→ `hf_*` 角色倒排（谁可以做什么）。层次清晰，自研不必复刻 134 个子类，但应保留这四层。
2. **时间二元组 + 地点三元组**：几乎所有事件用 `year` + `seconds`（`df.history_event.xml:155-156`），并带 `site`/`region`/`layer` 三件套（如 `_hist_figure_woundedst`，`df.history_event.xml:600-602`）——统一时空坐标，不要给每个事件发明自己的时间/位置表示。
3. **反向索引靠显式向量**：`world_history.hf_plotters`、`hf_civ_actors`、`live_megabeasts` 等（`df.history.xml:280-303`）是事件系统之上的“候选者池”，避免每 tick 全量扫 figures。自研可以保留“按角色分桶的 id 列表”，并在事件发生时 O(1) 增删。
4. **艺术/神器/关系/阴谋都是事件流上的子模型**（§3、§5）：神器有独立 `artifact_record` 但它的“一生”全在 `ARTIFACT_*` 事件里；关系事件用 1024 条紧凑块（`df.history.xml:166-174`）而不是每条一个堆对象。自研做“世界编年史”时可借鉴：**对象表 + 事件流 + 少量索引**。

### 1.5 历史事件集合 `history_event_collection`（`df.history_collection.xml:28-286`）

- `history_event_collection_type`（19 项含 `NONE`，`df.history_collection.xml:2-22`）：`WAR`、`BATTLE`、`DUEL`、`SITE_CONQUERED`、`ABDUCTION`、`THEFT`、`BEAST_ATTACK`、`JOURNEY`、`INSURRECTION`、`OCCASION`、`PERFORMANCE`、`COMPETITION`、`PROCESSION`、`CEREMONY`、`PURGE`、`RAID`、`PERSECUTION`、`ENTITY_OVERTHROWN`。
- 基类 `history_event_collection`（`df.history_collection.xml:28-66`，`instance-vector='$global.world.history.event_collections.all'`，`key-field='id'`）：
  - `events: vector<int32>`（该集合内的事件 id）、`collections: vector<int32>`（子集合 id，**可嵌套**）；
  - `start_year`/`end_year`/`start_seconds`/`end_seconds`（`32-35`）；
  - `flags`、`id`（`37-39`）；
  - 虚方法：`getType`、`generate_xml`、`write_file`/`read_file`、`categorize`/`uncategorize`、`getName`、`getRegionCoords`、`getParent`、`getEraImportance`、`getDiplomacyValue`、`updateEndTime`（`41-65`）。
- 子类（18 个）：`_warst`（`68-74`：名称、attacker/defender/involved civ 向量、`diplomatic_evaluationst`）、`_battlest`（`90-128`：parent_collection→war；双方 civ/hf 向量 + 角色 flag；双方 `squad_*` 五条平行向量（epid/count/deaths/race/site）+ flag、`outcome`）、`_duelst`（`130-140`）、`_site_conqueredst`（`142-150`）、`_insurrectionst`（`152-156`）、`_entity_overthrownst`（`158-162`）、`_persecutionst`（`164-168`）、`_purgest`（`170-174`）、`_abductionst`（`176-190`，snatcher/victim/attempted 向量）、`_theftst`（`192-219`，被盗物类型/子类型/材质/物品 id 平行向量）、`_raidst`（`221-231`）、`_beast_attackst`（`233-243`）、`_journeyst`（`245-248`）、`_occasionst`（`250-254`）、`_performancest`/`_competitionst`/`_processionst`/`_ceremonyst`（`256-286`：civ、occasion、schedule、ordinal）。

**对自研的启示**：把“战争”这类长叙事建成**集合**：父集合（war）→ 子集合（battle/site_conquered）→ 事件（war_attacked_site 等），每个集合有起止时间（`start/end_year` + `start/end_seconds`）与参与方向量（`df.history_collection.xml:30-35`）。优点是“编年史/传说模式”可以只读集合层，而模拟器只写事件层；自研做“王国战争史”时可直接复制“集合 + parent_collection + ordinal”模式。

### 1.6 Artifact 与 Era（速查）

- **artifact（神器登记册）**：`artifact_record`（`df.item.xml:2462-2500`）——见 §3.3，独立于 `item` 的“世界级唯一物品记录”，通过 `item*` 指向承载物品。
- **era（纪元）**：`era_type` 14 项（`NONE`、`ThreePowers`、`TwoPowers`、`OnePower`、`Myth`、`Legends`、`Twilight`、`FairyTales`、`Race`、`Heroes`、`Golden`、`Death`、`Civilization`、`Emptiness`，`df.history.xml:191-206`）；`era_infost`（`type`、`histfig_1`/`histfig_2`（或种族）、`ordinal`、`name`、`percent`，`df.history.xml:208-215`）；`era_determinerst`（`living_powers`、`living_megabeasts`、`living_semimegabeasts`、`power_hf[3]`、`civilized_races`、`civilized_total`、`civilized_mundane`，`df.history.xml:217-225`）；`history_era` = `year` + `title` + `details`（`df.history.xml:227-231`）。
- **对自研的启示**：纪元不是手写枚举，而是**根据可量化状态（存活强权/巨兽/文明人口）推导的“历史阶段”**（`era_determinerst`）——自研可以照此做“时代自动命名”（如“三强并立时代”），只记录 determiner 与 type、每年检查一次是否换代。

---

## 2. Unit 层：身份、身体、心智与关系

`unit` 是 DF 中字段最多的对象之一：`class-type` 定义自 `df.unit.xml:2606` 到 `3153`，共 548 行，内部用大量 `not a compound` 的逻辑分组（`job`、`body`、`counters`、`counters2`、`status`、`status2`、`enemy`、`appearance` 等）。`unit` 以 `key-field='id'`、`instance-vector='$global.world.units.all'` 注册（`df.unit.xml:2606`），所有 `unit_id` 引用都通过 `units.all.find(id)` 解析。

### 2.1 身份与基础字段

| 字段 | 类型/容器 | 语义 | 锚点 |
|---|---|---|---|
| `name` | `language_name` | 复合语言名（词根 + 词序 + 音变） | `df.unit.xml:2607`；`df.language.xml:202-218` |
| `custom_profession` | `stl-string` | 玩家/系统自定义职业称号（优先于 `profession` 显示） | `df.unit.xml:2616` |
| `profession` / `profession2` | `profession` 枚举（int16） | 当前职业 / 原始职业（`origintype`） | `df.unit.xml:2618-2619` |
| `race` | int32（ref `creature_raw`） | 种族定义索引 | `df.unit.xml:2621` |
| `caste` | int16（ref `caste_raw`，`aux-value='$$.race'`） | 种姓：**复合外键（race, caste）** | `df.unit.xml:2652` |
| `sex` | `pronoun_type` | 性别（也决定代词） | `df.unit.xml:2653` |
| `id` | int32（`global_id`） | 单位全局 ID | `df.unit.xml:2655` |
| `pos` / `idle_area` | `coord` | 当前位置 / 闲置区域（注释：矿工死前“常待的地方”） | `df.unit.xml:2623-2627` |
| `schedule_id` | int32（ref `schedule_info`） | 当前日程表 | `df.unit.xml:2661` |
| `civ_id` | int32（ref `historical_entity`） | 所属文明（快速索引） | `df.unit.xml:2663` |
| `population_id` | int32（ref `entity_population`） | 所属离屏人口账本 | `df.unit.xml:2664` |
| `breed_id` | int32（ref `breed`） | 家畜品种 | `df.unit.xml:2665` |
| `cultural_identity` | int32（ref `cultural_identity`） | 文化身份 | `df.unit.xml:2666` |
| `specific_refs` / `general_refs` | `vector<specific_ref*>` / `vector<general_ref*>` | 多态反向引用（谁持有/谁牵引/谁骑乘…） | `df.unit.xml:2679-2680` |
| `military` / `uniform` | `squad_infost` / `unit_clothing_infost` | 小队与制服 | `df.unit.xml:2682-2683` |
| `activities` 等 5 条 id 向量 | `vector<int32>` ref `activity_entry` | 个人/社交/对话/冲突/忽略中的活动 id | `df.unit.xml:2685-2689` |
| `mood` / `moodstage` / `mood_copy` | `mood_type` 等 | 当前心情、阶段、进入怪 mood 前保存的 mood | `df.unit.xml:2706-2714` |
| `birth_year` / `birth_time` | int32（init -1） | 出生年 + 年内时间 | `df.unit.xml:2719-2720` |
| `curse_year` / `curse_time` | int32（init -1） | 被冻结年龄的年份（不老诅咒） | `df.unit.xml:2721-2722` |
| `old_year` / `old_time` | int32（init -1） | 寿终年龄基准 | `df.unit.xml:2725-2726` |
| `relationship_ids[9]` | `static-array<int32_t, 9>`，`index-enum` | 固定 9 类关系（family/social）→ histfig id | `df.unit.xml:2731`；`df.unit.xml:1571-1627` |
| `following` / `owner_type` | `unit*` / 枚举 | 被牵引的坐骑/宠物归属 | `df.unit.xml:2728-2729` |
| `hist_figure_id` / `hist_figure_id2` | int32（ref `historical_figure`） | 对应历史人物；`id2` 用于“被死者攻击”思想里的幽灵 | `df.unit.xml:3001-3002` |
| `histfig_vector_idx` | int32（init -1） | **histfig 向量的缓存下标**（`cached_index`），用于 O(1) 反查 | `df.unit.xml:3096` |

> 注意 `df.unit.xml:3095` 的注释 `-- below here unsaved --`：其下字段（缓存下标、`caste_flags`、`body_part_relsize/useable/insulation`、`invorder` 等，`df.unit.xml:3096-3110`）**不写入存档**，读档后重建。这类“运行期缓存区”在自研里应显式与持久化字段分区。

### 2.2 名字、语言与身份伪装

- `language_name`（`df.language.xml:202-218`）：`first_name`、`nickname`、`words`（`vector<language_word>`）、`parts_of_speech`、`language`（ref `language`）、`unknown1`、`hash`（`uint32`，用于比较两个名字是否相同）。DF 的名字不是字符串，而是“词素 + 语法”的惰性组合，渲染时才生成文本 `[推断]`。
- 伪装/化名：`identity`（`df.identity.xml:34-64`）提供 `name`、`caste`、`race`、`birth_year` 等一套“假身份”，`unit` 侧通过 `hist_figure_id`/`general_refs` 关联；`ASSEMBLE_IDENTITY` 等历史事件记录身份形成。
- **自研启示**：名字若要支持“历史人物同名/改名/化名”，应把名字存成结构化组件（词根 + 显示缓存），并保留 `identity_id` 一层；不要让 `unit.name` 直接当主键。

### 2.3 身体：`body` / `body_part` / `wound`

`body` 是 `not a compound` 的逻辑区（`df.unit.xml:2789-2841`），但实际是“每单位身体状态”的最大块。

| 字段 | 类型/容器 | 语义 | 锚点 |
|---|---|---|---|
| `body.components.body_part_status` | `vector<body_part_status>`，`index-refers-to` 种姓的 `body_info.body_parts` | 每个身体部位 22 个状态位（存在/缺失/截断/包扎/感染…） | `df.unit.xml:2791`；`df.unit.xml:1853-1882` |
| `numbered_masks` | `vector<uint32>` | 编号部位（如多颗牙/多根手指）每实例 1 bit | `df.unit.xml:2794` |
| `nonsolid_remaining` | `vector<int32>`，按 `nonsolid_layers` 索引 | 非固态层剩余量 | `df.unit.xml:2796` |
| `layer_status` / `layer_wound_area` / `layer_cut_fraction` / `layer_dent_fraction` / `layer_effect_fraction` | 并行向量（按 `layer_idx`） | 每组织层的受伤状态与面积比例（0-100 左右） | `df.unit.xml:2799-2811` |
| `wounds` | `vector<unit_wound*>` | 每个伤口一个对象 | `df.unit.xml:2814` |
| `wound_next_id` | int32（init 1） | **单位局部伤口 ID** 自增 | `df.unit.xml:2815` |
| `systemic_wound_id` | `static-array<int32, wound_effect_type>` | 全身性伤害（疼痛/昏迷/感染…）指向的伤口 id | `df.unit.xml:2817`；`df.d_basics.xml:11986` |
| `body_plan` | `caste_body_info*` | 指向种姓身体蓝图（`caste_raw` 里的 body_info） | `df.unit.xml:2819` |
| `weapon_bp` | int16（`refers-to` body_plan.body_parts） | 惯用手部位 | `df.unit.xml:2821` |
| `physical_attrs` | `static-array<unit_attribute, 6>` | 力量/敏捷/坚韧/耐力/恢复/抗病（`physical_attribute_type`） | `df.unit.xml:2823`；`df.d_basics.xml:11138-11145`；`df.creaturebody.xml:2-15` |
| `size_info` | `size_cur`/`size_base`/`size_bmi` 等 | 当前体型、基础体型、BMI、血容量 | `df.unit.xml:2825-2832` |
| `blood_max` / `blood_count` | int32 | 最大血量/当前血量 | `df.unit.xml:2834-2835` |
| `infection_level` | int32 | 感染程度 | `df.unit.xml:2837` |
| `spatters` | `vector<...>` | 身体上的血/泥/泪等喷溅（外观） | `df.unit.xml:2840` |
| `health` | `unit_health_info*` | 伤病档案（治疗/手术/石膏/固定） | `df.unit.xml:3047`；`df.unit.xml:2242-2258` |

**`unit_attribute`**（`df.creaturebody.xml:2-15`）：`value`（init 1000，千分制）、`max_value`（init 2000）、`improve_counter`、`unused_counter`、`soft_demotion`（0-100）、`rust_counter`、`demotion_counter`。属性有“软上限”和“生疏/退化”计数器，与技能完全同构（见 2.4）——即**能力值随使用升降**是模型内建，而不是外部规则 `[推断]`。

**`unit_wound`**（`df.unit.xml:2089-2112`）：`id`（`key-field`）、`layer`（`vector<unit_wound_layerst*>`）、`damage_flags1`（`wound_damage_flags1`，32 bit：撕裂/刺穿/钝击/咬/烧/冻/酸…，`df.unit.xml:1924-1964`）、`flags`（`unit_wound_flag`）、`age`、`severed_part`（`refers-to` body part）、`syndrome_id`、`infection_level` 等；`unit_wound_layerst`（`df.unit.xml:1972-2027`）记录每层受伤深度/缝线/敷药。

**自研启示**：
1. **数据驱动身体蓝图 + 稀疏状态**：身体部位由种姓模板定义（`caste_body_info`），单位只存“与模板不同的状态向量”和伤口列表；自研做多物种/多形态时不要硬编码部位表。
2. **伤口对象独立成 ID**（`wound_next_id` 是单位局部 ID）：药物、手术、历史事件（`HIST_FIGURE_WOUNDED`）都引用 `wound_id`，比“改部位血条”更可追溯。
3. 位域按“每部位 22 位 + 编号部位 bitmask”拆成两层（`df.unit.xml:2791-2794`），这是典型“固定数组 + 位图”混合压缩。

### 2.4 属性与技能

**`unit_skill`**（`df.unit.xml:1557-1569`）：

| 字段 | 语义 | 锚点 |
|---|---|---|
| `id` | `job_skill` 枚举（150 项，`df.skill_enum.xml:2`） | `df.unit.xml:1558` |
| `rating` | 技能等级（`skill_rating`：Dabbling→Legendary） | `df.unit.xml:1560` |
| `experience` | 经验值（向下一级推进） | `df.unit.xml:1561` |
| `unused_counter` | 未用计数（生疏计时） | `df.unit.xml:1562` |
| `rusty` / `rust_counter` / `demotion_counter` | 生疏标志、生疏计数、降级计数 | `df.unit.xml:1563-1565` |
| `natural_skill_lvl` | 天生技能等级（种族/生物模板） | `df.unit.xml:1566` |

- 技能容器在 `unit` 侧并非显式字段，而经 `historical_figure.info.skills` 的 `skill_profilest`（`df.history_figure.xml:150-160`）与单位同步；`skill_profilest` 另有 `account_balance`（`df.history_figure.xml:158`，经济/工资账户 `[推断]`）。
- 职业→技能映射：`world.profession_skills[profession]`（`df.world.xml:604-611`）给出每个职业的主/副技能向量，避免运行时 switch。
- **自研启示**：技能表用“枚举 id + 等级 + 经验 + 退化计数”的扁平数组；`profession_skills` 这类静态映射表在加载时一次构建；属性与技能共用 `improve/rust/demotion` 三计数器语义，可抽象成同一个 `Progression` 结构。

### 2.5 职业与 labors

- `profession` 枚举 136 项（`df.d_basics.xml:5031+`），每个枚举项挂 `enum-attr`：`caption`（显示名）、`military`（是否军人职业）、`parent`（父职业）、`can_assign_labor`、`color`、`moodable`（`df.d_basics.xml:5032-5038`）。即**职业的元数据直接写在枚举项上**，生成器/DFHack 直接读属性，不需要额外表。
- `unit_labor` 枚举 95 项（`df.d_basics.xml:11147+`），对应 `unit.status.labors`：`static-array<bool, unit_labor>`（`df.unit.xml:2976`）。劳动开关是**每单位 95 位的位图数组**（C++ `bool[95]`，不是 bitfield，XML 用 `static-array` 表达）`[推断]`。
- `profession` 与 `labors` 分离：职业决定技能/外观/军籍元数据，labors 决定可接工作；`custom_profession` 只是显示覆盖（`df.unit.xml:2616`）。
- **自研启示**：枚举 + 属性表（caption/military/parent）是比“配置表 + 外键”更紧凑的定义方式；若引擎支持，把“职业定义”做成编译期枚举元数据，把“每人劳动开关”做成 bitset。

### 2.6 需求 needs

`unit_personality`（`df.personality.xml:1487-1526`）是单位“心智状态”的总入口（挂在 `unit_soul.personality`，`df.soul.xml:69`）：

| 字段 | 类型/容器 | 语义 | 锚点 |
|---|---|---|---|
| `values` / `ethics` | `vector<personality_valuest*>` / `vector<personality_ethicst*>` | 个人价值观、伦理（与文明/文化默认值对齐） | `df.personality.xml:1488-1489` |
| `emotions` | `vector<personality_moodst*>` | 当前活跃情绪（每条带 thought、severity、计时器） | `df.personality.xml:1490`；`1326-1337` |
| `dreams` | `vector<personality_goalst*>` | 人生目标/梦想 | `df.personality.xml:1491`；`1343-1349` |
| `next_dream_id` | int32 | 局部目标 ID 自增 | `df.personality.xml:1492` |
| `preferences` | `vector<personality_preferencest*>` | 喜好（物品/材质/生物/艺术…）+ 随机种子 | `df.personality.xml:1493`；`1365-1372` |
| `traits` | `static-array<int16, personality_facet_type>` | 51 个人格维度（勇敢/暴躁/好奇…） | `df.personality.xml:1495`；`df.d_basics.xml:1296` |
| `civ_id` / `cultural_identity` | int32（ref） | 伦理默认值的来源实体/文化 | `df.personality.xml:1497-1498` |
| `mannerism` / `habit` | vector | 口头禅/习惯（二元习惯） | `df.personality.xml:1500-1501` |
| `stress` | int32 | **当前压力值**（可正可负，负为愉悦） | `df.personality.xml:1503` |
| `time_without_distress` / `time_without_eustress` | int32 | 注释：0-806400；越大压力下降越快 / 上升越快 | `df.personality.xml:1504-1505` |
| `likes_outdoors` / `combat_hardened` | int32 | 户外偏好 / 战斗麻木（从 misc_traits 迁移来） | `df.personality.xml:1506-1507` |
| `needs` | `vector<personality_needst*>` | 需求列表 | `df.personality.xml:1510`；`1408-1413` |
| `flags` | `personality_flag` | 含 `has_unmet_needs`（任一 need 的 `focus_level < -999`） | `df.personality.xml:1511`；`1482-1485` |
| `memories` | `personality_memory_handlerst*` | 短期 8 + 长期 8 + 核心记忆向量 | `df.personality.xml:1515`；`1462-1466` |
| `temptation_greed/lust/power/anger` | int32（0-100） | 诱惑值（腐败/阴谋系统） | `df.personality.xml:1516-1519` |
| `longterm_stress` | int32 | 长期压力（v0.50.01+） | `df.personality.xml:1520` |
| `current_focus` / `undistracted_focus` | int32 | 注释：当前焦点 = 各 need 的 focus_level 加权和；分母通常 = need 数 × 4 | `df.personality.xml:1522-1523` |

**`personality_needst`**（`df.personality.xml:1408-1413`）：`id`（`need_type`，31 项，`df.personality.xml:1374-1406`：社交、饮酒、祈祷/冥想、保持忙碌、创作、独处…）、`deity_id`（祈祷对象，`-1`）、`focus_level`（注释：“满足需求时升到 400”）、`need_level`（注释：“focus_level 低于 0 时下降速度”）。
**`need_type`** 枚举 31 项，另有 DFHack 脚本给出数值语义：`allneeds.lua:22-28` 用 `focus_level` 阈值 `300/200/100/-999/-9999/-99999` 分级显示；`fillneeds.lua:6-14` 把 `focus_level` 设为 `400`、`stress` 设为 `-1000000`；`add-thought.lua:25-39` 在 `emotions:insert` 一个 `personality_moodst` 后按 `stress += ceil(severity / divider)` 调整压力；`remove-stress.lua:9-19` 直接重置 stress。可见 **`focus_level` 上限 400、`has_unmet_needs` 阈值 -999、情绪→压力的换算都写在脚本里而非结构注释**，是运行时规则 `[推断]`。

**自研启示**：需求系统最小实现 = `{id, target/deity, focus_level, decay_rate}`，上限 400、负值阈值 -999；压力是独立标量，情绪只作为“短期修正项”存在 `emotions` 中并可过期（`next_overcome_timer`）；`time_without_distress/eustress` 是**随时间自动回归的缓冲计时器**，比直接给 stress 加减更平滑。

### 2.7 思想、记忆与情绪

- **思想枚举**：`unit_thought_type` 共 **282 项**（`df.personality.xml:119-1312`），每个 `<enum-item>` 带 `caption`/`xml_caption` 属性，即“被某物感动/被谁侮辱/亲人死亡/吃到好饭…”全部类型化。`circumstance_id` 是真正的带 tag 联合（`union-tag-attr`，`df.personality.xml:109-117`），用 `circumstance` 字段区分“物品/生物/历史人物/地点”等参数类型。
- **情绪记录**：`personality_moodst`（`df.personality.xml:1326-1337`）= `type`（`emotion_type`，170 项，`df.d_basics.xml:685-729`）、`strength`、`relative_strength`、`thought`（思想类型）、`subthought`、`severity`、`flags`（`personality_mood_flag` 9 bit，`df.personality.xml:1314-1324`）、`next_overcome_timer`、`year`/`year_tick`。
- **记忆**：`unit_emotion_memory`（`df.personality.xml:1438-1450`）与 `personality_moodst` 同构，但多了 `created_year`/`created_tick`（v0.50.01+）；`personality_memory_handlerst` 存 `shortterm[8]`、`longterm[8]`（定长数组）与 `core_memories` 向量（`personality_core_memoryst`，额外记录该记忆导致的人格/价值变化前后值，`df.personality.xml:1452-1460`）。
- **`mood_type`** 11 项（`df.d_basics.xml:469-481`：None、Happy、Content、...、Insane 等）与 `soldier_mood_type`（`df.unit.xml:1305-1312`）分开：平民情绪与军人战斗士气是两套枚举。
- **压力相关计数器**：`counters`（`df.unit.xml:2876-2900`）中 `soldier_mood_countdown`（init 300，`df.unit.xml:2894`）、`soldier_mood`（`2895`）、`pain`/`nausea`/`dizziness`（`2897-2899`）；`counters2`（`df.unit.xml:2939-2954`）中 `hunger_timer`（`2945`）、`thirst_timer`、`sleepiness_timer`、`stomach`、`stored_fat`（`2953`，注释：饥饿会消耗能量储存）。
- **自研启示**：
  1. **情绪/思想分离**：`thought`（282 种类型 + 参数）是“发生了什么”的归类，`emotion`（170 种）是“产生什么感受”，`mood` 记录把二者绑定并带强度/严重度/过期计时器。自研可简化数量，但保留三层。
  2. **记忆定长槽 + 溢出向量**：短/长期记忆各 8 槽（可直接 memcpy 的 AoS），核心记忆用向量；自研做“AI 记忆”时可避免每条记忆一次堆分配。
  3. **人格影响价值变化**：核心记忆记录 `facet_old/new`、`value_old/new`，说明“重大事件永久改变人格”是数据层一等公民。

### 2.8 关系：family / social / 社交档案

- **单位侧**：`relationship_ids[9]`（`df.unit.xml:2731`）以 `unit_relationship_type`（55 项，`df.unit.xml:1571-1627`；`NUM` 在 `1582`）为索引，存 9 个“最相关对象”的 histfig id（配偶、父母、子女、朋友、仇敌…）`[推断]`。DFHack 的 `unit_relationship_type` 只有 55 项，而数组固定 9 个槽，说明运行时只维护一个子集 `[归纳]`。
- **历史侧**：`historical_figure` 的 `links`（`df.history_figure.xml:1068-1070`）包含 `hf_links`、`site_links`、`entity_links` 三类；`histfig_hf_link`（`df.history_figure.xml:943-961`）有 `type`、`target`（`hf_vector_idx` 缓存下标，`946`）、`strength` 等。关系不是双向强制：`vague_relationships`（`df.history_figure.xml:1073`）注释明确“不要求互相存在”。
- **关系档案**：`relationship_profile_hf_visualst`（`df.history_figure.xml:494-518`）= `attitude`/`counter`、`rank`、`core`（`core_hf_relationshipst`：`loyalty` 0-100；`respect`/`fear`/`love`/`trust` -100..100，`df.history_figure.xml:482-488`，`486` 有 love 阈值注释）、`meet_count`、`last_meet`、`transient_*`（`510-517`）；`relationship_profile_hf_historicalst`（`520-526`）记录历史互动次数等；`vague_relationship_type` 27 项（`df.history_figure.xml:2-30`）。
- **社交/外交**：`intrigue_plotst`（`df.history_figure.xml:640-666`）、`intrigue_actorst`（`674-692`）、`intrigue_perspectivest`（`741-765`）；`plot_role_type`（`543+`）、`intrigue_plot_type`（`616-634`）。`world_history.intrigues`（`df.history.xml:278`）按 `event_id` 索引。
- **自研启示**：
  1. 关系分两套：**对象侧“关系类型 → 目标 id”**（unit 的 9 槽，快速查询）与**关系档案**（带 loyalty/respect/fear/love/trust 五维 + 见面计数）。自研做“社会模拟”时五维模型可直接用，但应显式决定是否双向（DF 的答案是“不必”）。
  2. 关系/情绪/事件都用“类型枚举 + 目标 id + 数值”的稀疏记录，而不是对象间指针；序列化与跨区加载都更简单。

### 2.9 物品栏与持有

- `unit.inventory`：`vector<unit_inventory_item*>`（`df.unit.xml:2752`）；每条 `unit_inventory_item`（`df.unit.xml:1291-1303`）= `item*`、`mode`（`inv_item_role_type`，`df.unit.xml:1275-1289`：Worn、Weapon、Shield、Head、Body、Feet、Hands、Pet、Nocked、StuckIn、Carried…）、`body_part_id`（`refers-to` 身体部位）、`pet_seed`（宠物模式 RNG 种子）、`wound_id`（init -1，也用于箭矢钉入）。
- 其他持有/关联向量：`owned_items`（物品所有者反向）、`traded_items`（贸易携带）、`corpse_parts`、`owned_buildings`（`df.unit.xml:2754-2757`）、`used_items`（`unit_item_use`，注释熟悉度，`df.unit.xml:3049`）。
- **自研启示**：背包槽位不要用“部位→物品”硬绑定；DF 用“物品引用 + 角色枚举 + 可选部位/伤口 id”，同一结构同时表达装备、宠物、被箭钉入、搬运中，自研可照搬这个“槽位 = 关系记录”模型。

### 2.10 日程 schedule

- `unit.schedule_id`（`df.unit.xml:2661`）指向 `schedule_info`（`df.schedule.xml:10-14`，`instance-vector='$global.world.schedules.all'`、`key-field='id'`）。
- `schedule_info` 由 `schedule_slot`（`df.schedule.xml:2-8`）数组组成：`slot[7]`（`schedule_type` 7 项，`df.d_basics.xml:5021-5029`：Sleep、Eat、Drink、Work、Leisure、Pray、Socialize `[推断]`）+ 每槽的 `activity`/`work`/`place` 等目标；`world.schedules` 是 `schedule_handlerst`（`df.schedule.xml:16-20`）。
- 年度级日程：`world.daily_events` = `world_yearly_schedulest`（`df.world.xml:455-474`），6 条 `static-array[336]` 的“槽位”指针（年度第 0-335 个时段），每槽挂 `daily_event` 链表/对象；用于节庆、仪式、聚会等**按年重复的全局事件**。336 与 806400（`df.personality.xml:1504`）恰好为 `336 × 2400`，推测 806400 是“若干年的 tick 预算”`[归纳]`。
- **自研启示**：日程 = “固定槽位数组 + 活动模板 id”，不存函数指针；年度周期事件用 336 槽预排表（约每 1.07 天/槽，若一年 12 月×28 天=336 天）`[推断]`，避免每 tick 遍历所有实体。

### 2.11 单位容器、分块与生命周期

| 结构 | 字段/要点 | 锚点 |
|---|---|---|
| `unit_handlerst` | `all`（`vector<unit*>`，`key-field='id'` 的规范向量）、`active`（在场，**不排序**，entry 0 是冒险者）、`other`（`units_other`，按 `unit_type` 分桶）、`adv_unit`、`temp_save`、`unit_context_block` | `df.unit.xml:3168-3180` |
| `units_other` | `df-other-vectors-type`：按类型（普通/亡灵/...）的二级向量 | `df.unit.xml:3160-3166` |
| `unit_context_block` | `context_unit[200]` 固定上下文槽 | `df.unit.xml:3155-3158` |
| `unit_chunk` | 每页 100 个 `unit_chunk_memberst`，成员带 `unit_id`/`chunk_idx` 等；`world.unit_chunks` 向量，`world.worldgen.next_unit_chunk_id` 分配 | `df.unit_chunk.xml:7-11`；`df.world.xml:526,691` |
| `unit` 位域 | `unit_flags1..4`：32/32/32/20 bit（`df.unit.xml:1319-1481`），`unit_flags1` 含 `inactive`（DEAD）/`has_mood` 等 | `df.unit.xml:1319-1362`、`1364-1407`、`1409-1454`、`1456-1481` |
| `unit_health_flags` | 注释警告：因字段初始化 bug，高位含垃圾 | `df.unit.xml:2211-2226` |

- **生命周期**：`unit.old_year`/`old_time`（`df.unit.xml:2725-2726`）+ `unit_flags1.inactive`（original-name `DEAD`，`df.unit.xml:1321`）+ `hist_figure_id` 关联；死亡时间记在 `historical_figure.died_year`/`died_seconds`（`df.history_figure.xml:1042-1043`）。死亡后单位可能转为尸体（`corpse_parts`）与 `historical_figure` 档案，不立即删除；`world.units.all` 只保存活/在场单位，离屏人口由 `entity_population` 账本承担（§1.2.4）。
- **自研启示**：
  1. **规范向量 `all` + 在场向量 `active` + 类型分桶 `other`** 的三层设计：`all` 保证 `find(id)` 二分可用，`active` 是每 tick 的迭代集（且不排序，意味着增删 O(1) 靠 swap-remove），`other` 让按类型批处理不扫描全体。
  2. **分块存储（chunk）** 用于海量小对象：每页固定 100，页 id + 页内下标组成 `(chunk_id, subid)` 二级 ID（`art_image_chunk` 每页 500，见 §3.4）。自研存档/加载可参考“页表 + 页内定长”。
  3. 运行期缓存字段集中放在“unsaved”区（`df.unit.xml:3095-3110`），读档后重建；自研也应把“索引/缓存”与“持久化状态”分区，避免缓存污染存档。

### 2.12 Unit 层速查小结

| 子域 | 主容器 | ID/引用方式 | 关键锚点 |
|---|---|---|---|
| 身份 | `unit` 字段 + `identity` | 全局 `id`；`civ_id`/`cultural_identity` 外键 | `df.unit.xml:2606-2666` |
| 身体 | `body` 多向量 + `wounds` | 局部 `wound_next_id`；`body_plan` 模板指针 | `df.unit.xml:2789-2841` |
| 属性/技能 | `physical_attrs[6]`；`unit_soul.skills` | `job_skill` 枚举；`skill_profilest` 同步 | `df.unit.xml:2823`；`df.soul.xml:66` |
| 职业/劳动 | `profession` 枚举 + `labors[unit_labor]` | 枚举即元数据 | `df.unit.xml:2618,2976` |
| 需求/情绪/压力 | `unit_personality` | need 枚举 + focus_level；emotion 向量 | `df.personality.xml:1487-1526` |
| 关系 | `relationship_ids[9]`；`histfig_hf_link` | 9 槽数组 + 关系档案五维 | `df.unit.xml:2731`；`df.history_figure.xml:482-526` |
| 物品 | `inventory`（角色+部位+伤口） | `item*` + `wound_id` | `df.unit.xml:1291-1303` |
| 日程 | `schedule_id` → `schedule_info.slot[7]` | 全局 schedule id | `df.schedule.xml:2-14` |
| 容器 | `all`/`active`/`other` + `unit_chunk` | `id` 二分 + chunk 页 | `df.unit.xml:3168-3180`；`df.unit_chunk.xml:7-11` |

---

## 3. Item 层：item / itemimprovement / artifact

### 3.1 `item` 基类（`df.item.xml:459-488`，`original-name='itemst'`）

`item` 是 `class-type`，注册为 `instance-vector='$global.world.items.all'`、`key-field='id'`（`df.item.xml:459`）。`item_type` 枚举 94 项（`df.d_basics.xml:11538`）。

| 字段 | 类型/容器 | 语义 | 锚点 |
|---|---|---|---|
| `pos` | `coord` | 地图格坐标（xyz） | `df.item.xml:461` |
| `flags` | `item_flags`（32 bit） | 在容器/在建筑/在地上/已融化/已禁止/已隐藏/已垃圾/已熔毁… | `df.item.xml:463`；`385-425` |
| `flags2` | `item_flags2`（6 bit） | 次要标志 | `df.item.xml:464`；`427-435` |
| `age` | uint32 | 物品存在计时（用于腐烂/干燥等） | `df.item.xml:466` |
| `id` | int32 | 全局物品 ID | `df.item.xml:467` |
| `specific_refs` / `general_refs` | `vector<specific_ref*>` / `vector<general_ref*>` | 多态反向引用：谁持有、在哪个建筑、哪个 job、哪支部队 | `df.item.xml:469-470` |
| `world_data_id` / `world_data_subid` | int32 | 创建区（`world_object_data`）及其内序号 | `df.item.xml:472-473` |
| `stockpile_countdown` / `stockpile_delay` | int8 | 注释：每 50 帧 -1，到 0 检查是否需要移动；delay 为随机重置值 | `df.item.xml:475-476` |
| `base_uniform_score` / `walkable_id` | int32 | 临时评分 / 来自 `map_block.walkable` 的通行性快照 | `df.item.xml:478-479` |
| `spec_heat` / `ignite_point` / `heatdam_point` / `colddam_point` / `boiling_point` / `melting_point` / `fixed_temp` | uint16 | **材质温度点预计算缓存**（避免每次查材料表） | `df.item.xml:480-486` |
| `weight` | `massst` | 计算后的质量（若 `flags.weight_computed`） | `df.item.xml:488` |

**继承层次**（`df.item.xml` 共 118 个 `class-type`）：
- `item`（`459`）→ `item_actual`（`1015`）→ `item_crafted`（`1434`）→ `item_constructed`（`1463`，下挂 64 个子类）；
- `item_actual` → `item_body_component`（`1113`，尸体/断肢）、`item_liquipowder`（`1229`）→ `item_liquid`（`1235`）/`item_powder`（`1237`）、`item_critter`（`1347`，活体小动物物品）。
- 子类覆盖 `getType/getSubtype/getMaterial/getSize/getWeight/getValue/getDescription/...` 虚方法（`df.item.xml:489-1014` 附近），因此同一 `item*` 可安全向下转型。

**容器**：`item_handlerst`（`df.item.xml:2441-2454`）：
- `all`：`vector<item*>`（规范向量，`find(id)` 二分）；
- `other`：`items_other`（`df.item.xml:2335-2439`，`df-other-vectors-type`，按 `items_other_id` 分桶：WEAPON/ARMOR/HELM/SHOES/SHIELD/GLOVES/PANTS/QUIVER/SPLINT/...，每个桶按具体子类指针存储）；
- `temp_save`（`has-bad-pointers='true'`，只用于加载/保存）；
- `temp_save_compat`（int32 向量，兼容旧版）；
- `deleters`：`stl-unordered-set<item*>`，延迟删除集合（先移出索引，帧末统一销毁）。

**自研启示**：
1. **物品数据分“静态材质表 + 实例缓存”**：`spec_heat` 等 7 个 uint16 是从 `material` 预计算来的（`df.item.xml:480-486`），避免热路径查表；自研做“物品属性由材质决定”时同样应在实例上缓存派生值。
2. **`all` + 按类型分桶 `other` + 延迟删除 `deleters`**：分桶让“找最近的武器/盔甲”等查询不扫全表；延迟删除避免迭代中失效指针。自研可用 `id` 作为句柄，删除先标记再批量清理。
3. `stockpile_countdown` 是**每 50 帧检查一次**的低频调度（`df.item.xml:475`），说明 DF 把“是否需要搬运”从每 tick 逻辑中剥离出来——自研的“定期重算”机制可照搬（计数器 + 随机 delay 打散）。

### 3.2 `itemimprovement`（`df.item.xml:218-256`）

物品的“附加装饰/内容物”多态类，挂在物品的 `improvements` 向量（`item_crafted` 等）上。

| 字段 | 类型 | 语义 | 锚点 |
|---|---|---|---|
| `mat_type` / `mat_index` | int16 / int32（ref `material`，`aux-value`） | 材质复合键 | `df.item.xml:219-220` |
| `maker` | int32（ref `historical_figure`） | 制作者 | `df.item.xml:221` |
| `masterpiece_event` | int32（ref `history_event`） | 对应“杰作诞生”事件 | `df.item.xml:222` |
| `quality` | `item_quality` | 品质等级 | `df.item.xml:223`；`df.dfhack.xml:120` |
| `skill_rating` | `skill_rating` | 制作时的技能等级 | `df.item.xml:224-226` |
| `age_counter` | int32 | 存在计时 | `df.item.xml:227` |
| 虚方法 | — | `getImage`（art_image）、`getColorAndShape`、`clone`、`write_file/read_file`、`getType`、`isDecoration`、`getDyeValue`、`setShape` | `df.item.xml:229-255` |

**15 个子类**（`df.item.xml:258-367`）：`art_imagest`（258）、`coveredst`（271）、`rings_hangingst`（276）、`bandsst`（278）、`spikesst`（282）、`itemspecificst`（284）、`threadst`（288）、`clothst`（301）、`sewn_imagest`（303）、`pagesst`（331）、`illustrationst`（336）、`instrument_piecest`（346）、`writingst`（350）、`image_setst`（354）、`colorationst`（358）。XML 在 `df.item.xml:304` 特别警告 “none of these are actual compounds”（部分子类并非真实 C++ 子结构，别当 AoS 布局读）。

**自研启示**：物品的“装饰/刻字/镶嵌/染色”应是**物品上的附加记录向量**，每条带 maker、masterpiece_event、quality、材质；这样“某大师的杰作”可被历史事件与神器系统直接检索，而不必为每种装饰改物品基类。

### 3.3 `artifact_record`（`df.item.xml:2462-2500`）

神器是**独立于 item 的登记册**：`artifact_record`（`key-field='id'`，`instance-vector='$global.world.artifacts.all'`）由 `artifact_handlerst.all` 持有（`df.item.xml:2502-2506`）。

| 字段 | 类型/容器 | 语义 | 锚点 |
|---|---|---|---|
| `id` | int32 | 神器 ID | `df.item.xml:2464` |
| `name` | `language_name` | 神器名（独立于物品名） | `df.item.xml:2470` |
| `flags` | `df-flagarray`（`artifact_flags` 3 项：`ART_REVEALED`、`LAST_SITE_PLACEMENT_WAS_BEING_LOST`、`LAST_GLOBALLY_KNOWN_LOCATION_WAS_BEING_LOST`） | 可见性与“最后位置正在丢失”标记 | `df.item.xml:2472`；`2456-2460` |
| `item` | `item*` | 指向承载物品 | `df.item.xml:2474` |
| `abs_tile_x/y/z` | int32 | 绝对格坐标（冗余定位） | `df.item.xml:2476-2478` |
| `last_local_bld_id` | int32（ref `building`） | 最后所在本地建筑 | `df.item.xml:2479` |
| `site` / `structure_local` / `site_building_profile` | int32（ref `world_site`/`abstract_building`） | 所在地点、建筑、建筑配置 | `df.item.xml:2480-2482` |
| `subregion` / `feature_layer` | int32（ref `world_region`/`world_underground_region`） | 所在区域/地下层 | `df.item.xml:2483-2484` |
| `owner_hf` | int32（ref `historical_figure`） | 持有者/命名者/制造者（注释：不一定是制造者） | `df.item.xml:2485` |
| `remote_claims` / `entity_claims` / `family_claims` | 3 条 `vector<int32>` | 远端个人/实体/家族的主张者 | `df.item.xml:2487-2489` |
| `storage_site` / `storage_structure_local` / `loss_region` / `last_layer` / `holder_hf` / `year` / `season_tick` | int32 | “最后已知位置”快照（v0.44.01+） | `df.item.xml:2491-2497` |
| `temp_sort` | int32 | 临时排序键 | `df.item.xml:2499` |

- 主张（claim）类型：`artifact_claim_type` 4 项（`df.d_basics.xml:461-467`）；实体侧的 `artifact_claim`（`df.entity.xml:1258-1269`）与家族侧的 `family_artifact_claimst`（`df.world.xml:476-482`）、`familyst`（`df.world.xml:484-491`）互相引用。
- **自研启示**：传奇物品不要只在物品表加 `is_artifact`；应建独立 `ArtifactRecord`（名字、位置历史、主张者列表、与历史事件绑定），物品只是它的“物理载体”。`remote_claims`/`entity_claims`/`family_claims` 三条平行向量表明“谁声称拥有”是多对多关系，适合单独表。

### 3.4 分块存储：`art_image_chunk`

`world.art_image_chunks`（`df.world.xml:527`）按 `art_image_chunk`（`df.art_image.xml:143-148`）每页 500 个存储；`art_image` 本体（`df.art_image.xml:114-137`）含 `id`、`subid`、`flags`、`art_type`、`artist`、`quality` 等；`world.worldgen.next_art_image_chunk_id` 分配页 id（`df.world.xml:693`）。`world_history.discovered_art_image_id/_subid`（`df.history.xml:253-254`）用 `(chunk_id, subid)` 二元组引用已发现图像。
- **自研启示**：大对象（艺术图像、地图块）用“页 id + 页内序号”而非单调整数 ID，既支持分块加载，也能让“未生成”的页按需创建；引用处保存二元组，避免全局 ID 表膨胀。

---

## 4. 地图与地点层：map_block / map_tile / region / world_site / structure

### 4.1 `map_block`（`df.block.xml:228-326`，`original-name='blockst'`）

DF 的地图按 **16×16 tile 的 block** 组织；`world.map.map_blocks` 是 `vector<map_block*>`，另有 `block_index` 三维指针 `[z][y][x]` 与 `map_block_columns`（`df.world.xml:573-583`）。每个 block 内所有“每格数组”都是 `static-array[16]` 的二级数组（即 `[16][16]`）。

#### 4.1.1 `map_block` 非数组字段

| 字段 | 类型/容器 | 语义 | 锚点 |
|---|---|---|---|
| `flags` | `block_flags`（16 bit） | 脏标志/环境标志（见 4.1.2） | `df.block.xml:229`；`2-24` |
| `block_events` | `vector<block_square_event*>` | 方块级事件（矿脉、草、血迹、泥、水冻、施工、指定优先级…） | `df.block.xml:231`；`38-211` |
| `block_burrows` | `df-linked-list<block_burrow_link>` | 覆盖该 block 的 burrow 链表 | `df.block.xml:233`；`215-226` |
| `local_feature` / `global_feature` | int32（ref） | 局部特征下标（`region_midmap`）与地下层特征 id | `df.block.xml:235-236` |
| `layer_depth` | int16（注释：未初始化） | 层深度 | `df.block.xml:241` |
| `dsgn_check_cooldown` | int32 | 指定/挖掘重算冷却 | `df.block.xml:243` |
| `default_liquid` | `tile_designation` 位域 | 边缘液体类型（用于流动边界） | `df.block.xml:244` |
| `items` | `vector<int32>`（ref `item`） | 落在该 block 地面上的物品 id | `df.block.xml:246` |
| `flows` / `flow_pool` | `vector<flow_info*>` / `flow_reuse_pool` | 流体模拟队列与对象池 | `df.block.xml:247-249` |
| `map_pos` / `region_pos` | `coord` / `coord2d` | block 左上角地图坐标 / 世界区域坐标 | `df.block.xml:251-252` |

#### 4.1.2 每格数组（`static-array[16][16]`）

| 数组 | 元素类型/字节 | 语义 | 锚点 |
|---|---|---|---|
| `tiletype` | `tiletype` 枚举（uint16，697 项） | 地形/材质/形状/变体/方向/特殊属性；枚举项带 `caption/shape/material/variant/special/direction` 属性 | `df.block.xml:256-260`；`df.d_basics.xml:6146-6155` |
| `designation` | `tile_designation` 位域（uint32，20 个标志位） | 挖掘/平滑/隐藏/光照/地下/生物群系/液体类型/交通/特征存在等 | `df.block.xml:261-265`；`df.d_basics.xml:10998-11024` |
| `occupancy` | `tile_occupancy` 位域（uint32，24 个标志位/29 bit） | 建筑占用、单位、物品、边缘流入、苔藓、轨道方向、水层、载具… | `df.block.xml:266-271`；`df.d_basics.xml:11048-11077` |
| `fog_of_war` | uint8[16][16] | 冒险模式战争迷雾 | `df.block.xml:272-275` |
| `path_cost` | uint16[16][16] | 寻路代价（注释：直线 256×cost、对角 362×cost） | `df.block.xml:276-281` |
| `path_tag` | uint8[16][16] | 方向/寻路标签 | `df.block.xml:282-287` |
| `walkable` | uint8[16][16] | 注释：0=不可通行；A 与 B 非零且相同=可从 A 走到 B | `df.block.xml:288-293` |
| `map_edge_distance` | uint8[16][16] | 到地图边缘距离（用于天气/光照） | `df.block.xml:294-300` |
| `temperature_1`（`current_temperature`） | uint16[16][16] | 当前温度 | `df.block.xml:301-305` |
| `temperature_2`（`normal_temperature`） | uint16[16][16] | 常态温度（基准） | `df.block.xml:306-311` |
| `lighting` | uint8[16][16] | 光照值 | `df.block.xml:312-316` |
| `liquid_flow` | `tile_liquid_flow` 位域（uint16，4 bit） | 液体流向/流动标志 | `df.block.xml:317-322`；`df.d_basics.xml:11090-11095` |
| `region_offset` | int16[3][3]（`world_shift`） | block 相对区域坐标的偏移（世界偏移用） | `df.block.xml:323-325` |

**每 tile 的存储估算**：`tiletype` 2 B + `designation` 4 B + `occupancy` 4 B + `fog_of_war` 1 B + `path_cost` 2 B + `path_tag` 1 B + `walkable` 1 B + `map_edge_distance` 1 B + `temperature_1/2` 4 B + `lighting` 1 B + `liquid_flow` 2 B ≈ **23 B/tile**；加 256 格的 `region_offset` 与对齐，一个 16×16 block 的数组区约 6–8 KB `[归纳]`（按 `static-array` 逐项求和）。`designation`/`occupancy` 位域各占 4 B 而只用 20/24 位，是典型的“用 uint32 换位操作便利”。

**`block_flags` 16 位**（`df.block.xml:2-24`）：`designated`、`update_temperature`、`update_liquid`、`update_liquid_twice`、`repath_on_freeze`、`repath_on_melt`、`has_aquifer`、`check_aquifer`、`may_have_item_spatter`、`may_have_material_spatter`、`has_magma_close`、`has_magma_far`、`mas_magma_low`、`has_river_high`、`has_river_medium`、`has_river_low`。注释里的 `update_temperature`/`update_liquid`/`repath_on_freeze/melt` 表明这是**按 block 的脏标记系统**：只有被标记的 block 才参与温度/液体/寻路重算。

**自研启示**：
1. **“格数据 SoA + 块级脏标记”**：每格属性拆成独立 16×16 数组（而不是每格一个结构体），寻路/温度/液体各读所需列，缓存友好；自研做大地图时优先按“通道（channel）数组 + block 脏位”组织，而不是 `Tile` 大结构体。
2. **位域用宽整数**：`tile_designation`/`tile_occupancy` 用一个 uint32 承载 20/24 个标志，自研可用位运算批量操作（如“整块标记为 hidden”）；但要注意 `df.unit.xml:2226` 式的初始化 bug——位域必须零初始化。
3. `walkable` 的“A、B 非零且相同才可通行”是一种**压缩连通性编码**（同值=同一连通分量），比每格存 4 方向位更省内存但重算代价高；自研若要动态寻路，建议保留显式方向位或 block 级连通图。

### 4.2 `map_block_column`（`df.block.xml:387-418`）

一列 block（同一 (x,y) 的竖直柱）共享的信息：

| 字段 | 语义 | 锚点 |
|---|---|---|
| `sink_level` / `beach_level` | 水高于/低于某高度时的下渗/消失规则（注释） | `df.block.xml:388-389` |
| `ground_level` | 用于给未分配 block 上色 | `df.block.xml:391` |
| `unmined_glyphs` / `z_base` | 未开采图块符号表与起始 z | `df.block.xml:393-394` |
| `cave_columns[16][16]` | 每格的洞穴列侵入式链表（`df-linked-list<cave_column_link>`） | `df.block.xml:396-402` |
| `column_rectangles` | 洞穴矩形 | `df.block.xml:404` |
| `z_shift` | 地图平移后的基准 z（注释：初始 0，地图平移时更新） | `df.block.xml:406` |
| `flags` | `map_block_column_flags` 位数组 | `df.block.xml:408` |
| `elevation[16][16]` | int16，init 100，绝对高程 | `df.block.xml:408-410` |
| `minimum_river_z` | 河流最低 z | `df.block.xml:412` |
| `plants` | 植物向量（注释：只有最左列会填充） | `df.block.xml:417` |

**自研启示**：把“列级”共享属性（高程、洞穴、河流）与“块级”属性分开存储，避免每个 block 重复；`plants` 只在最左列填充是典型的“稀疏归属”约定——自研若照搬需写清归属规则，否则易出现重复或遗漏 `[推断]`。

### 4.3 `block_square_event`（方块级事件，`df.block.xml:38-211`）

`block_square_event_type` 9 项（`df.block.xml:26`）；基类（`38-55`）有 `event_type`、`flags`、虚方法 `getType`、`write_file/read_file`、`isRelatedTo` 等；8 个子类：

| 子类 | 作用 | 关键字段 | 锚点 |
|---|---|---|---|
| `mineralst` | 矿脉/宝石 | `inorganic_mat`、`tile_bitmask`（16×16 位图，`df.dfhack.xml:14-21`）、`flags` | `df.block.xml:65-73` |
| `frozen_liquidst` | 冻结的液体 | `tile_bitmask`、液体类型/量、温度 | `df.block.xml:75-86` |
| `material_spatterst` | 材质喷溅（血/泥/水） | 材质、状态、`amount[16][16]`（uint8）、min/max 温度 | `df.block.xml:88-97` |
| `item_spatterst` | 物品碎屑喷溅 | 物品类型/子类型/材质、数量/温度 | `df.block.xml:103-119` |
| `grassst` | 草 | 草类型/数量 | `df.block.xml:121-126` |
| `spoorst` | 足迹/痕迹 | 生物类型、时间、方向等 | `df.block.xml:198-200`（类定义起于 `198`，字段见 `163-197` 注释块） |
| `world_constructionst` | 世界级施工（路/桥/墙） | `tile_bitmask`、施工 id | `df.block.xml:202-205` |
| `designation_priorityst` | 指定挖掘优先级 | 优先级数值 | `df.block.xml:207-211` |

- `block_burrow`（`df.block.xml:215-226`）：`burrow_id`、`tile_bitmask`、侵入式链表节点（`df-list-link-type='block_burrow_link'`），挂在 `map_block.block_burrows` 上——**burrow 与 block 的关系是链表而非位图数组**。
- **自研启示**：block 级“稀疏覆盖层”（矿脉、血污、草、足迹、施工）用**子类事件 + 16×16 位图/小数组**表示，而不是扩宽每格结构；子类多态 + 位图掩码让“某格是否有该事件”可 O(1) 判断。

### 4.4 tile 级位域/枚举速查

| 类型 | 形态 | 项数/位宽 | 说明 | 锚点 |
|---|---|---|---|---|
| `tiletype` | enum（uint16，带属性） | 697 项 | 每项带 `caption/shape/material/variant/special/direction` | `df.d_basics.xml:6146-6155` |
| `tile_designation` | bitfield uint32 | 20 flags / 32 bit | 挖掘、平滑、隐藏、光照、地下、群系、液体类型、交通、特征… | `df.d_basics.xml:10998-11024` |
| `tile_occupancy` | bitfield uint32 | 24 flags / 29 bit | 建筑、单位、物品、边缘流入、苔藓、轨道、水层、载具… | `df.d_basics.xml:11048-11077` |
| `tile_liquid_flow` | bitfield uint16 | 4 flags / 16 bit | 流向（上/下/左/右等） | `df.d_basics.xml:11090-11095` |
| `tile_dig_designation` | enum uint32 | 7 项 | 无/挖/上行/下行/砍树/取消… | `df.d_basics.xml:11026-11034` |
| `tile_liquid` | enum uint32 | 2 项 | 水/岩浆 | `df.d_basics.xml:11036-11039` |
| `tile_traffic` | enum uint32 | 4 项 | 低/正常/高/限制 | `df.d_basics.xml:11041-11046` |
| `tile_building_occ` | enum uint32 | 8 项 | 无/墙/地板/… | `df.d_basics.xml:11079-11088` |

**自研启示**：`tiletype` 用 697 个枚举项 + 每项属性来表达“地形外观/材质/形状/方向”，而不是运行时组合多个字段——这样地图生成与渲染可用查表；自研若地形种类多，可借鉴“枚举项 + 属性表”，但要把“逻辑地形”（是否可通行、材质）与“外观变体”分开，避免枚举爆炸。

### 4.5 region / world_data 的关联

- 世界网格的每格是 `region_map_entry`（§1.2.2，`df.region.xml:278-313`），通过 `region_id`/`landmass_id`/`geo_index` 指向 `world_region`/`world_landmass`/`world_geo_biome`（`df.region.xml:310-312`）。
- `world_region`（`df.region.xml:328-386`）有 `population`（`vector<world_population*>`，`df.regionpop.xml:14-33`）与 `biome_tile_counts[biome_type]`（51 类）；`world_population` 记录 `type`、`race/plant`、`count_min/count_max`（init 10000001）、`owner`、`breed`、`interaction`。
- `world_region_details`（`df.region_midmap.xml:107+`）是 16×16 中尺度详图；`world_region_feature`（`df.region_midmap.xml:30`）与 `region_midmap_datast`（`df.region_midmap.xml:260-272`）。
- **自研启示**：世界地图做“两层网格”——宏观 `region_map_entry`（每格气候/归属，小 int 字段）+ 中尺度 16×16 详图（按需生成/加载）；不要在宏观层存建筑/单位。

### 4.6 `world_site`（`df.site.xml:306-410`）

| 字段 | 类型/容器 | 语义 | 锚点 |
|---|---|---|---|
| `name` | `language_name` | 地点名 | `df.site.xml:307` |
| `civ_id` / `cur_owner_id` | int32（ref `historical_entity`） | 创建文明 / 当前拥有者 | `df.site.xml:313-314` |
| `type` | `world_site_type` 12 项 | 城市/要塞/村落/洞穴/神殿… | `df.site.xml:315`；`df.d_basics.xml:3138-3151` |
| `pos` | `coord2d`/`coord` | 世界坐标 | `df.site.xml:316-319` |
| `id` | int32 | 地点 ID | `df.site.xml:320` |
| `populace` | `populacest` | 人口构成（按种族/职业的计数与上限） | `df.site.xml:322`；`df.site.xml:67-85` |
| `resource_pile_id` | int32（ref） | 资源堆 | `df.site.xml:323` |
| `rgn_min_x/y/max_x/y` / `global_min_x/y/max_x/y` | int16 | 区域范围与全局范围（世界地图包围盒） | `df.site.xml:326-336` |
| `seed` / `first_seed` | int32 | 地点生成种子（局部确定性生成） | `df.site.xml:338-339` |
| `resident_count` / `brood` | int32 | 居民数 / 幼体数 | `df.site.xml:341-343` |
| `size` / `infrastructure` | int32 / `infrastructure_type` 9 项 | 规模 / 基础设施等级 | `df.site.xml:346-350`；`df.site.xml:109-119` |
| `small_crop` / `orchard` | 类型字段 | 作物/果园 | `df.site.xml:352-353` |
| `culture_infrastructure` | 类型字段 | 文化设施 | `df.site.xml:354` |
| `flag` | `site_flag_type` 11 项 | 废弃/被毁/地下等 | `df.site.xml:355`；`df.site.xml:291-304` |
| `buildings` | `vector<abstract_building*>` | 地点内建筑 | `df.site.xml:359` |
| `next_building_id` | int32 | **地点局部建筑 ID** 自增 | `df.site.xml:360` |
| `property_ownership` | `vector<property_ownership*>` | 财产所有权（8-17） | `df.site.xml:362-363` |
| `created_tick` / `created_year` | int32 | 创建时间 | `df.site.xml:365-366` |
| `realization` | `world_site_realization*` | 仅当前活跃地点实例化的“真实地图” | `df.site.xml:372` |
| `subtype_info` | `pointer` | 子类型扩展 | `df.site.xml:374` |
| `location_death` | `location_deathst` | 死亡/灾难地点信息（73-76） | `df.site.xml:376` |
| `min_depth` / `max_depth` | int16 | 地下深度范围 | `df.site.xml:378-379` |
| `active_site_conquest` / `active_site_insurrection` | bool | 正在被征服/起义中 | `df.site.xml:384-385` |
| `generalized_death` | int32 | 泛化死亡数 | `df.site.xml:387` |
| `construction_blueprint` | pointer | 施工蓝图 | `df.site.xml:390` |
| `message_board` | vector | 留言板 | `df.site.xml:394` |
| `looted_perc` | int32 | 被劫掠百分比 | `df.site.xml:396` |
| `entity_links` / `cultural_identities` | vector | 关联实体/文化身份 | `df.site.xml:400-401` |
| `wg_*` | 世界生成临时字段 | 生成期人口/需求等 | `df.site.xml:403-409` |

- **`abstract_building`**（`df.abstract_building.xml:121-171`）：`id`、`inhabitants`、`flags`、`archinfo`、`item_id`、`parent_building_id`/`child_building_ids`、`site_owner_id`、`scribeinfo`、`review_info`、`reputation_info`、`site_id`、`pos`、`occupations`；虚方法 `getType/getDisplayTile/getName/getContents/getReligionID/razeable/getDefensePerc/getEntombed`。14 个子类：`mead_hall`（`173`）、`counting_house`（`191`）、`guildhall`（`195`）、`hospital`（`200`）、`tower`（`212`）、`keep`（`217`）、`dark_tower`（`221`）、`underworld_spire`（`229`）、`temple`（`241`）、`library`（`248`）、`inn_tavern`（`267`）、`market`（`274`）、`tomb`（`278`）、`dungeon`（`284`）。`abstract_building_contents`（`df.abstract_building.xml:16-47`）记录各类“期望数量”（`desired_*`）、`update_timer`（init 100）、`building_ids`，并注明“not saved”计数器。
- **`world_site_realization`**（`df.site_realization.xml:734-837`）：只在玩家进入某地点时生成——`mini` 17×17 网格、`road_map`/`river_map[51][51]`、`underground_info[17][17]`、`building_map` 的 `face[17][17]`、`flags_map[51][51]`、`square_id`、`zoom_tiles/colors/movemask`、`area_map[52]`、`areas`、`walker[500]`、`special_shrine[300]`、`building_well/temple/tavern/library/counting_house/guildhall/tower/default_artifact[20]`、`building_shrine[100]`、`site_underground_layer`。相关：`site_realization_building`（`255-290`）、`site_realization_crossroads`（`307-345`）、`river_infost`（`347-365`）。
- **`world_construction`**（`df.world_construction.xml:60-79`）与 `world_construction_datast`（`95-105`）：世界级道路/隧道/桥/墙，`type`、`x1/y1/x2/y2`、`mat_type/mat_index`、`id`，以及 `world_data.constructions` 的快速索引。
- **自研启示**：
  1. **地点 = 抽象记录 + 可选 realization**：`world_site` 永远存在（宏观），`world_site_realization` 仅玩家在场时生成（局部地图）。自研可照此分层：世界层只存地点摘要（人口、归属、类型、包围盒、种子），进入/加载时才用种子生成具体地图，退出即丢弃。
  2. **地点内局部 ID**（`next_building_id`，`df.site.xml:360`）与建筑 `parent/child` 树：建筑用“地点内 ID”而非全局 ID，跨地点引用需带 `site_id`；自研可保留“全局唯一 + 作用域前缀”的 ID 结构。
  3. **种子化生成**：`seed`/`first_seed`（`df.site.xml:338-339`）让地点可重现，自研要存“生成参数 + 种子”而不是只存结果。

---

## 5. 社会实体层：entity / historical_figure / 宗教 / 文化 / 艺术形式

### 5.1 `historical_entity`（`df.entity.xml:1406-1815`）

`historical_entity` 是“国家/宗教/公会/表演团/军团/商队…”的统一表示；`key-field='id'`、`instance-vector='$global.world.entities.all'`（`df.entity.xml:1406-1408`），`id` 注释直接写 “index in the array”（`df.entity.xml:1411`）。`historical_entity_type` 12 项（`df.entity.xml:1391-1404`）：Civilization、SiteGovernment、VesselCrew、MigratingGroup、NomadicGroup、Religion、MilitaryUnit、Outcast、PerformanceTroupe、MerchantCompany、Guild。

| 字段 | 类型/容器 | 语义 | 锚点 |
|---|---|---|---|
| `type` | `historical_entity_type` | 实体类型 | `df.entity.xml:1409` |
| `id` | int32 | 全局实体 ID（数组下标） | `df.entity.xml:1411` |
| `entity_raw` | `entity_raw*` | 指向 raw 定义（种族/文明模板） | `df.entity.xml:1413` |
| `source_hfid` | int32（ref `historical_figure`） | 创建者/奠基人 | `df.entity.xml:1414` |
| `name` | `language_name` | 实体名 | `df.entity.xml:1419` |
| `race` | int16（ref `creature_raw`） | 主体种族 | `df.entity.xml:1427` |
| `flags` | `entity_flag`（28 bit） | 文明/宗教/军队等能力标志（`df.entity.xml:1353-1390`） | `df.entity.xml:1429` |
| `guild_professions` | `vector<entity_focusst*>` | 公会专注职业 | `df.entity.xml:1431` |
| `entity_links` | `vector<entity_entity_link*>` | 与其他实体的关系（附庸/联盟/战争…，`759-763`） | `df.entity.xml:1433` |
| `site_links` | `vector<entity_site_link*>` | 对地点的控制/声称（`818-859`，类型枚举 `776-797`，标志 `798-816`） | `df.entity.xml:1434` |
| `histfig_ids` / `populations` / `nemesis_ids` | 3 条 `vector<int32>`（ref） | 成员 histfig、离屏人口、nemesis 记录 | `df.entity.xml:1436-1439` |
| `resources` | “not a compound, nor are any of the compounds inside”（`1441-1587`） | 资源账本：食物/酒/金属/工具/种子/牲畜/军备等（大量 `vector`/计数） | `df.entity.xml:1441-1587` |
| `uniforms` / `next_uniform_id` | `vector<entity_uniform*>` + 局部 ID 自增 | 制服定义（`880-909`） | `df.entity.xml:1589-1590` |
| `relations` | “not a compound”（`1592-1610`） | `known_sites`、`deities`、`belief_systems`、`constructions`、`diplomacy` 等向量 | `df.entity.xml:1592-1610` |
| `positions` | “not a compound”（`1612-1625`） | 官职：`own_positions`/`site_positions`/`conquered_positions`、`next_position_id`（1616）、`assignments`（1618）、`next_assignment_id`（1619） | `df.entity.xml:1612-1625` |
| `tissue_styles` | `entity_tissue_style` 向量 | 组织外观风格（身体改造/纹身等） | `df.entity.xml:1627-1630` |
| `squads` | `vector<int32>`（ref `squad`） | 小队 | `df.entity.xml:1632` |
| `local_known_events` | `vector<int32>`（ref `history_event`） | 该实体已知事件（注释：单数 `known_heid`） | `df.entity.xml:1635` |
| `production_zone_id` / `law` / `training_knowledge` | 指针/结构 | 生产区、法律、动物训练知识 | `df.entity.xml:1637-1643` |
| `rumor_info` / `pwg_ai_throttle_*` | 结构 | 谣言、世界生成 AI 节流 | `df.entity.xml:1645-1651` |
| `performed_poetic/musical/dance_forms` | 向量 | 该实体掌握的文艺形式 | `df.entity.xml:1653-1655` |
| `well_known_wcid` | vector | 广为人知的作品内容 id | `df.entity.xml:1658` |
| `occasion_info` | `entity_occasion_info*` | 历法/节日（`1250-1256`） | `df.entity.xml:1660` |
| `artifact_claims` | `vector<artifact_claim*>` | 神器主张（`1258-1269`） | `df.entity.xml:1662` |
| `honors` | `vector<honors_type*>`（`1290-1310`） | 荣誉/头衔 | `df.entity.xml:1664` |
| `evidence_repository` / `divination_sets` / `plot_invasion_map` / `meeting_events` / `activity_stats` | 指针/向量 | 证据库、占卜集、入侵计划、会议事件、活动统计 | `df.entity.xml:1672-1682` |
| `offerings_history[10]` | 定长数组 | 供奉历史（10 槽） | `df.entity.xml:1689` |
| `hostility_level` / `siege_tier` | int32 | 敌意/围城等级 | `df.entity.xml:1691-1692` |
| `armies` / `army_controllers` | 向量 | 军队与控制器（`df.army.xml:54-96`） | `df.entity.xml:1698-1699` |
| `hist_figures` / `nemesis` | 向量指针 | 成员对象（与 `histfig_ids` 并行，加载后重建） | `df.entity.xml:1700-1701` |
| `derived_resources` | “not a compound”（`1703-1737`） | 派生资源（食物/酒/衣物/武器…） | `df.entity.xml:1703-1737` |
| `assignments_by_type` | 向量 | 按职位类型分组的任命 | `df.entity.xml:1738-1740` |
| `claims` | “not a compound”（`1742-1746`） | `areas`/`territory`/`territory_frontier` 主张 | `df.entity.xml:1742-1746` |
| `children` | `vector<int32>`（ref `historical_entity`） | 附庸/子实体 | `df.entity.xml:1748` |
| `metal_proficiency` / `weapon_proficiencies` | 向量 | 冶金/武器熟练度 | `df.entity.xml:1751-1753` |
| `resource_allotment` | 指针 | 资源配额 | `df.entity.xml:1755` |
| `local_poetic/musical/dance_form` | 向量 | 本地文艺形式 | `df.entity.xml:1757-1759` |
| `total_pop` / `eating_pop_*` / `working_pop` / `layabout_pool` / `peasant_pool` | int32 | 人口统计（总人口、进食人口、工作人口、闲散/农民池） | `df.entity.xml:1788-1797` |
| `total_outcast_strength` | int32 | 流亡者总实力 | `df.entity.xml:1810` |
| `pool_id` | size_t（init -1） | 对象池槽位 | `df.entity.xml:1814` |

- **容器**：`entity_handlerst`（`df.entity.xml:1817-1825`）只有 `all`（规范向量）与 `order_load`（`has-bad-pointers`）；另有 `slots[20000]`（`coord2d` 临时缓冲）与 `next_slot`（`1823-1824`）——这是世界生成期用于快速占位的临时槽，不是实体本体。
- **职位/任命/制服**：`entity_position`（`938-1002`，`key-field='id'`）、`entity_position_assignment`（`1016-1042`，`key-field='id'`）、`entity_uniform`（`880-909`）。`positions.next_position_id`/`next_assignment_id` 是**实体局部 ID**（`df.entity.xml:1616,1619`），说明职位/任命不占全局 ID 空间。
- **仪式/节日**：`entity_occasion`（`1228-1248`）、`entity_occasion_info`（`1250-1256`）、`entity_occasion_schedule`（`1206-1216`）、`occasion_schedule_type` 15 项（`1183-1200`）。
- **自研启示**：
  1. **“一个类型枚举 + 大量可选向量”**：国家、宗教、公会、军团共用 `historical_entity`，靠 `type` 与 `flags` 区分能力，靠可空向量表达差异。自研做“多类型组织”时，这比每类一张表更容易做跨类外交/战争查询，但要接受“很多字段对某类型为空”的稀疏性。
  2. **关系单独建 link 对象**：`entity_entity_link`、`entity_site_link` 带类型、标志、数值，而不是实体上 `map<id, relation>`；自研可照此把“附庸/联盟/战争/控制”统一为 link 列表，方便遍历与序列化。
  3. **局部 ID 分区**：`next_position_id`、`next_assignment_id`、`next_uniform_id` 都是实体内自增（`df.entity.xml:1590,1616,1619`），引用时带实体上下文；自研可用 `(entity_id, local_id)` 复合键避免全局 ID 膨胀。

### 5.2 `historical_figure`（`df.history_figure.xml:1021-1087`）

`historical_figure` 是“历史上存在过的人/兽”的长期记录，`instance-vector='$global.world.history.figures'`、`key-field='id'`（`df.history_figure.xml:1021`）。

| 字段 | 类型/容器 | 语义 | 锚点 |
|---|---|---|---|
| `profession` | `profession` | 职业（历史记录值） | `df.history_figure.xml:1023` |
| `race` / `caste` | int16（ref `creature_raw`/`caste_raw`，`aux-value`） | 种族/种姓 | `df.history_figure.xml:1025-1026` |
| `sex` | `pronoun_type` | 性别 | `df.history_figure.xml:1028` |
| `orientation_flags` | 位域 | 性取向标志 | `df.history_figure.xml:1030` |
| `appeared_year` | int32 | 登场年 | `df.history_figure.xml:1031` |
| `born_year` / `born_seconds` | int32 | 出生时间 | `df.history_figure.xml:1032-1033` |
| `curse_year` / `curse_time` | int32 | 不老/诅咒时间 | `df.history_figure.xml:1034-1035` |
| `birth_year_bias` / `birth_time_bias` | int32 | 年龄修正 | `df.history_figure.xml:1037-1038` |
| `old_year` / `old_time` | int32 | 寿终时间 | `df.history_figure.xml:1040-1041` |
| `died_year` / `died_seconds` | int32 | 死亡时间 | `df.history_figure.xml:1042-1043` |
| `name` | `language_name` | 名字 | `df.history_figure.xml:1045` |
| `civ_id` / `population_id` / `breed_id` / `cultural_identity` | int32（ref） | 所属文明/人口/品种/文化 | `df.history_figure.xml:1053-1057` |
| `family_head_id` | int32（ref `historical_figure`） | 家族首领 | `df.history_figure.xml:1058` |
| `flags` | `df-flagarray`（`histfig_flags` 15 项，`998-1015`） | 历史人物标志 | `df.history_figure.xml:1060` |
| `unit_id` | int32（ref `unit`） | 当前在场单位（若有） | `df.history_figure.xml:1062` |
| `nemesis_id` | int32（ref `nemesis_record`；注释：有时是垃圾值） | 冒险者/特殊角色记录 | `df.history_figure.xml:1063` |
| `id` | int32 | 全局 histfig ID | `df.history_figure.xml:1064` |
| `art_count` | int32 | 关联艺术图像数 | `df.history_figure.xml:1066` |
| `links` | 3 类 link 向量 | `histfig_entity_link`（`813-837`）、`histfig_site_link`（`902-919`）、`histfig_hf_link`（`943-961`） | `df.history_figure.xml:1068-1070` |
| `info` | `historical_figure_info*` | 13 个可选档案指针（见下） | `df.history_figure.xml:1072`；`797-811` |
| `vague_relationships` | `relationship_quick_infost*` | 模糊关系（不保证互指） | `df.history_figure.xml:1073`；`767-771` |
| `pool_id` | size_t（init -1） | 对象池槽 | `df.history_figure.xml:1086` |

**`historical_figure_info` 的 13 个档案**（`df.history_figure.xml:797-811`）：`metaphysical`、`skills`、`pets`、`personality`、`masterpieces`、`whereabouts`、`kills`、`wounds`、`known_info`、`curse`、`books`、`reputation`、`relationships`。代表结构：
- `historical_kills`（`41-57`）；`histfig_body_state`（`59-68`）；`state_profilest`（`75-91`）；`artistic_profilest`（`93-103`）；`body_profilest`（`109-122`，含 `stl-bit-vector` 状态）；`personality_profilest`（`124-127`）；`skill_profilest`（`150-160`，含 `account_balance`）；`metaphysical_profilest`（`166-180`）；`personal_reputationst`（`182-188`）；`journey_profilest`（`236-258`）；`reputation_profilest`（`261+`）；`knowledge_profilest`（`351-383`）；`divination_profilest`（`385+`）；`interaction_profilest`（`399-433`）；`inventory_profilest`（`468-480`）；`core_hf_relationshipst`（`482-488`）；`relationship_profile_hf_visualst`（`494-518`）；`relationship_profile_hf_historicalst`（`520-526`）；`hf_identityst`（`528-533`）；`artifactst`（`535-541`）。
- **自研启示**：把“长期历史人物档案”做成**按需分配的 profile 指针**（`info` 下 13 个可空指针），没死/没经历就不建；自研做“名人堂”时可把技能、击杀、关系、名声等拆成可选子表，避免每个 histfig 背一大坨字段。

### 5.3 宗教、文化、语言与身份

- **`belief_system`**（`df.belief_system.xml:19-25`）：`id`、`story`（`vector<storyst*>`，神话/教义文本）、`deities`（`vector<int32>`，崇拜对象 histfig id）、`worship_levels`（与 `deities` 平行的崇拜等级向量）、`value`（`int32[64]`，按 `value_type` 索引的价值观）。`story_framest`（`df.belief_system.xml:9-13`）。**自研启示**：神祇列表与崇拜等级用两条等长平行向量（同 `entity_population` 的 4 条平行向量），避免每条崇拜关系一个对象。
- **`cultural_identity`**（`df.cultural_identity.xml:36-55`）：`id`、`site_id`、`civ_id`、`group_log`（`vector<cultural_identity_entityst*>`，记载文化所属实体的变迁）、`ethic[ethic_type]`、`values[64]`（`value_type`）、`rumor_info`、`known_heid`（已知历史事件）、`origin_ci_id`（源文化）、`origin_split_ci_heid`（分裂事件）、`cave_adapt_counter`（注释：0 或 800000）、`religious_practice`、`interaction`、`mushy_minimum_population`。相关：`cultural_identity_entityst`（`7-20`）、`cultural_identity_religious_practicest`（`22-26`）、`cultural_identity_interactionst`（`28-34`）。
- **`identity`**（`df.identity.xml:34-64`）：伪装身份（名字、种族、性别、出生年等），与 `unit`/`historical_figure` 的 `hf_identityst` 配合。
- **`occupation`**（`df.occupation.xml:47-62`）：`instance-vector='$global.world.occupations.all'`、`key-field='id'`；字段 `type`（`occupation_type`）、`histfig_id`、`unit_id`、`location_id`（`abstract_building`，`aux-value='$$.site_id'`）、`site_id`、`group_id`、`service_order`（本地 id 向量）+ `next_service_order_id`。`service_orderst`（`df.occupation.xml:13-34`）。**自研启示**：职业/任职是“人物—地点—组织”的三元关系记录，而不是挂在人物上的字符串；用局部 `next_service_order_id` 管理服务单。
- **`agreement`**（`df.agreement.xml:225`）、**`incident`**（`df.incident.xml:99+`）、**`crime`**（`df.crime.xml:36-73`）：协议、事件记录、罪行的独立对象；`agreement` 用 `key-field='id'` 的向量，`crime` 关联 `criminal`/`victim`/`site` 等。

### 5.4 艺术形式：`dance_form` / `musical_form` / `poetic_form` / `written_content`

- **`dance_form`**（`df.dance_form.xml:223-260`，`instance-vector='$global.world.dance_forms.all'`、`key-field='id'`）：`id`、`name`、`musical_form_id`、`music_written_content_id`、`context`（`dance_form_context` 6 种用途，`209-217`）、`originating_entity`、`original_author`、`flags`、`group_size`、`group_numbers`、`configuration`、`movement_path`、`basic_movement_index`、`partner_distance/intent/cue_frequency`、`partner_changes`、`dance_flags`、`event`/`hfid`/`race`、`move_type`/`move_modifier`/`move_parameter`/`move_location` 四条平行向量、`sections`、`moves`。子结构：`dance_form_move`（`174-183`）、`dance_form_section`（`185-207`）；`dance_form_move_type` 35 项（`6-45`）。
- **`musical_form`**（`df.musical_form.xml:250`）、**`poetic_form`**（`df.poetic_form.xml:218`）、**`written_content`**（`df.written_content.xml:19+`）、**`art_image`**（`df.art_image.xml:114-137`）：与 `dance_form` 同构的“形式定义 + 实例/作者 + 平行参数向量”模式；`written_content` 存文本内容、作者、题材，`art_image` 存图像描述。
- **自研启示**：DF 的“文化创作”不是自由文本，而是**参数化模板**：舞步 = 类型枚举 + 修饰符 + 参数 + 位置四条平行向量，`dance_form_section` 再分段组合。自研若做“文化/艺术自动生成”，可借鉴“枚举动作 + 平行参数向量 + 种子化组合”，避免给每个作品存任意脚本。

### 5.5 `nemesis_record` 与军队（`df.nemesis.xml`、`df.army.xml`）

- **`nemesis_record`**（`df.nemesis.xml:22-51`）：`id`、`unit_id`、`save_file_id`（= `unit_chunk_id`，注释 `unit-*.dat`）、`member_idx`（块内下标）、`figure`（`historical_figure*`）、`unit`、`group_leader_id`、`companions`（`vector<int32>`）、`activeplotindex`、`travel_link_nemid`、`ideal_item_container_id`、`next_plot_year/season_count`、`flags`（`nemesis_flags`）、`pool_id`。`nemesis_handlerst`（`df.nemesis.xml:53-74`）另维护若干按角色分类的 actor 向量（`56-70`）。**自研启示**：冒险者/特殊 NPC 需要“跨存档页的定位信息”（`unit_chunk_id + member_idx`），这正是分块存储带来的引用方式。
- **`army`**（`df.army.xml:54-96`）：`id`、`entity_id`、`controller_id`、`members`（`vector<army_nemesisst*>`，`df.army.xml:30-52`）、位置/目标、`flags`、`patrol` 等；军队是“宏观行军单位”，其成员引用 `nemesis_record` 而非 `unit`（在场单位在 `army` 抵达时才实例化）`[推断]`。

---

## 6. 任务与设施层：job / work_order / activity / building / stockpile

### 6.1 `job`（`df.job.xml:1726-1773`，`original-name='jobst'`）

`job` 是“一次具体工作”，由单位持有、建筑/工单生成；它是侵入式链表节点（`df-list-link-type='job_list_link'`、`df-list-link-field='list_link'`，`df.job.xml:1726`）。

| 字段 | 类型/容器 | 语义 | 锚点 |
|---|---|---|---|
| `id` | int32（init -1） | 任务全局 ID | `df.job.xml:1727` |
| `list_link` | `job_list_link*` | 侵入式链表指针 | `df.job.xml:1729` |
| `posting_index` | int32（init -1） | 在 `world.job_postings` 中的下标 | `df.job.xml:1731` |
| `job_type` | `job_type` 枚举（259 项，`df.job.xml:71` 起） | 工作类型 | `df.job.xml:1733` |
| `job_subtype` | `job_subtype_surgery` | 子类型（手术阶段等） | `df.job.xml:1734` |
| `pos` | `coord` | 工作地点 | `df.job.xml:1736` |
| `completion_timer` / `maxdur` | int32 | 剩余工时 / 最大时长（注释：`maxdur` 未初始化） | `df.job.xml:1737-1738` |
| `flags` | `job_flags`（16 项/19 bit，`df.job.xml:1461-1482`） | 任务标志（可重复/不暂停等） | `df.job.xml:1739` |
| `mat_type` / `mat_index` | int16 / int32（ref `material`） | 材料复合键 | `df.job.xml:1740-1741` |
| `specflag` / `specdata` | 联合（`1690-1708` / `1710-1715`） | 任务特定参数（按 `job_type` 解释） | `df.job.xml:1745-1746` |
| `material_category` | `job_material_category` 位域 | 所需材料大类（如“任意石/木/金属”） | `df.job.xml:1747` |
| `reaction_name` | `stl-string` | 反应名（自定义反应任务） | `df.job.xml:1748` |
| `expire_timer` | int32 | 注释：仓储类任务无工人时每 50 tick +1，到 20 删除 | `df.job.xml:1749` |
| `recheck_cntdn` | int16 | `process_jobs` 用重检计数 | `df.job.xml:1751` |
| `items` | `vector<job_item_ref*>` | 已绑定物品引用（`61-66`） | `df.job.xml:1755` |
| `specific_refs` / `general_refs` | 向量 | 任务的多态引用 | `df.job.xml:1757-1758` |
| `job_items` | `job_reqst`（`41-43`，内含 `vector<job_item*>`，`9-39`） | 所需物品/条件列表 | `df.job.xml:1760` |
| `guide_path` / `cur_path_index` | `coord_path` / int32 | 引导路径与当前进度 | `df.job.xml:1762-1763` |
| `spec_loc` | `coord` | 特殊位置 | `df.job.xml:1765` |
| `art_spec` | “not a compound” | 艺术规格（类型 + id + subid） | `df.job.xml:1767-1771` |
| `order_id` | int32（ref `manager_order`，init -1） | 来源工单 | `df.job.xml:1772` |

- **容器/调度**：`job_handler`（`df.job.xml:1797-1806`）：
  - `list`：`df-linked-list<job_list_link>` 全局任务链表（`1798`）；
  - `postings`：`vector<job_postingst*>`（`1779-1784`），注释 **“entries never removed”**（`1799`）——岗位条目只增不删，靠标志失效 `[推断]`；
  - `job_application_heap`：`job_application_binary_heapst`（`1792-1795`，`heap` 容量 2000）——按优先级/距离取“应聘者”；
  - 虚方法 `cancel_job`（`1802-1804`）。
- **自研启示**：
  1. **任务 = 数据记录 + 所需物品条件 + 已绑物品**：`job_items`（需求）与 `items`（绑定）分离，允许“先发布后满足”；自研做“建造/制作队列”时应保留“需求模板”与“已分配资源”两层。
  2. **过期清理用低频计数器**（`expire_timer` 每 50 tick +1，`df.job.xml:1749`）而不是每 tick 检查时间戳，适合大批量任务。
  3. **岗位与应聘堆**：`postings` 只增不删 + 申请堆（容量 2000）是“集中式任务市场”；自研若要做多 worker 抢任务，可用同样的“发布条目 + 候选堆”。

### 6.2 `manager_order`（工单/配额，`df.workquota.xml:64-101`）

| 字段 | 类型/容器 | 语义 | 锚点 |
|---|---|---|---|
| `id` | int32 | 工单 ID | `df.workquota.xml:65` |
| `job_type` / `item_type` / `item_subtype` | 枚举 | 要生产的工作/物品 | `df.workquota.xml:67-69` |
| `reaction_name` | `stl-string` | 自定义反应名 | `df.workquota.xml:71` |
| `mat_type` / `mat_index` | int16/int32（ref `material`） | 指定材质 | `df.workquota.xml:73-74` |
| `specflag` / `specdata` / `material_category` | 同 job | 规格与材料类别 | `df.workquota.xml:76-78` |
| `art_spec` | 结构 | 艺术规格 | `df.workquota.xml:80-84` |
| `amount_left` / `amount_total` | int16 | 剩余数量 / 总数量 | `df.workquota.xml:86-87` |
| `status` | `manager_order_status`（`59-62`） | 工单状态 | `df.workquota.xml:88` |
| `frequency` | `workquota_frequency_type`（`50-57`） | 重复频率（一次/每日/每月/每季/每年…） | `df.workquota.xml:90` |
| `finished_year` / `finished_year_tick` | int32 | 下次检查时间 | `df.workquota.xml:91-92` |
| `workshop_id` / `max_workshops` | int32 | 指定工坊 / 最多同时工坊数（0=无限） | `df.workquota.xml:94-95` |
| `item_conditions` | `vector<manager_order_condition_item*>`（`12-32`） | 物品库存条件 | `df.workquota.xml:97` |
| `order_conditions` | `vector<manager_order_condition_order*>`（`44-48`） | 工单依赖条件 | `df.workquota.xml:98` |
| `items` | `job_reqst*` | 物品需求模板 | `df.workquota.xml:100` |

- **容器**：`workquota_handlerst`（`df.workquota.xml:103-106`）持有 `orders` 向量与 `next_id`。DFHack 的 `workorder.lua:40-47` 展示了如何用 `manager_orders` 创建工单（`manager_order` 填 `job_type`/`item_type`/`amount_total` 后 `orders:insert`）。
- **相关强制令**：`mandate`（`df.mandate.xml:12-32`，贵族要求生产的物品）与 `unit_demand`（`df.unit.xml:1543-1555`，`timeout_counter` 注释：每 10 帧 +1；`timeout_limit` 到期后强制令结束）。
- **自研启示**：工单是**带条件、频率、数量、工坊约束的生产模板**，不是“一次性任务”；自研做殖民地自动化时，把“生产规则”与“生成的任务”分开，规则层可用条件向量 + 频率枚举表达，任务层用 `job.order_id` 回指。

### 6.3 `activity`（活动/事件链，`df.activity.xml`）

- `activity_entry`（`df.activity.xml:944-950`，`instance-vector='$global.world.activities.all'`、`key-field='id'`）：`id`、`type`（`activity_entry_type` 16 项，`925-942`）、`events`（`vector<activity_event*>`）、`next_event_id`（**活动局部事件 ID**）、`army_controller`（来源军队控制器）。
- `activity_event`（`df.activity.xml:101-183`）基类 + 子类，`activity_event_type` 29 项（`65-99`）；`activity_event_participants`（`7-19`）记录参与者；`activity_handlerst`（`952-955`）持有 `all` 与 `order_load`；`dungeon_contextst`（`966-981`）。
- **自研启示**：活动（宴会、演出、会议、围攻）是“事件链”，每条 `activity_entry` 内含局部 ID 的事件序列（`next_event_id`），比把每一步都放进全局历史事件表更轻；需要进史书时再把关键节点写成 `history_event`。自研可照此分层：**瞬时活动日志** vs **永久历史事件**。

### 6.4 `building`（`df.building.xml:323-546`）

`building` 是 `class-type`，`instance-vector='$global.world.buildings.all'`、`key-field='id'`（`df.building.xml:323-324`）。

| 字段 | 类型/容器 | 语义 | 锚点 |
|---|---|---|---|
| `x1/y1/centerx/x2/y2/centery/z` | int32 | 包围盒与工作中心坐标 | `df.building.xml:326-332` |
| `flags` | `building_flags`（8 bit，`286-293`） | 建筑标志 | `df.building.xml:334` |
| `mat_type` / `mat_index` | 材料复合键 | 建筑材料 | `df.building.xml:336-337` |
| `room` | “not a compound” | `extents`（占用图，`is-array='true'`）、`x/y/width/height` | `df.building.xml:339-347` |
| `age` / `race` / `id` | int32/int16/int32 | 存在时间、建造者种族、全局 ID | `df.building.xml:349-351` |
| `jobs` | `vector<job*>` | 该建筑当前任务 | `df.building.xml:353` |
| `specific_refs` / `general_refs` | 向量 | 多态引用 | `df.building.xml:354-355` |
| `relations` | `vector<building_civzonest*>` | 所属区域（master） | `df.building.xml:357` |
| `job_claim_suppress` | `vector<job_restrictionst*>` | 任务限制 | `df.building.xml:359` |
| `name` | `stl-string` | 建筑昵称 | `df.building.xml:360` |
| `activities` | `vector<building_activity_infost*>` | 建筑内活动 | `df.building.xml:362` |
| `world_data_id` / `world_data_subid` / `creation_bld_num` | int32 | 创建区与建造序号 | `df.building.xml:364-366` |
| `site_id` / `location_id` | int32（ref `world_site`/`abstract_building`，`aux-value`） | 所属地点/建筑配置 | `df.building.xml:367-368` |
| 约 95 个虚方法 | vtable（`370-545`） | `getType`、`getCustomType`、`getName`、`isCivzones`、`getStockpileSettings`、`updateTemperature`、`updateAction` 等 | `df.building.xml:370-545` |

- **容器**：`building_handler`（`df.building.xml:2743-2766`）：`all`（规范向量）、`other`（`buildings_other`，`2552-2741`，`df-other-vectors-type` 按 `building_type` 分桶）、`temp_save`、`bridge_collapse`/`machine_collapse` 标志；另有 `job_item_filter`（`2768-2830`）、`ui_build_item_req`（`2832-2848`）、`building_def`（`df.building_def.xml:28+`）。`building_type` 枚举 56 项。
- **仓库（stockpile）**：`building_stockpilest`（`df.building.xml:990-999`）：`settings`（`stockpile_settings`，`950-971`，按类别 `animals/food/furniture/corpses/refuse/stone/ore/ammo/coins/bars_blocks/gems/finished_goods/leather/cloth/wood/weapons/armor/sheet/misc` 各一子结构）、`storage`（`stockpile_storage_infost`，`973-984`）、`links`、`stockpile_flag`、`stockpile_number`、`linked_stops`（`hauling_stop` 向量）。`stockpile_category` 20 项（`548-570`）；`stockpile_group_set`（`572+`）。
- **区域（civzone）**：`building_civzonest`（`df.building.xml:1059-1085`）：`zone_settings` 联合（`1067-1077`）、`assigned_unit_id`、`owner_unit_cached_index`（`1081-1082`）。
- **全局仓储/搬运**：`storage_handlerst`（`df.storage.xml:16-65`）、`hauling_stop`/`hauling_route`（`df.hauling.xml:37-49/51+`）。
- **自研启示**：
  1. **建筑 = 几何（包围盒 + 占用图）+ 虚方法行为**：DF 用 `room.extents` 记录不规则占地，用虚方法分派“这是什么建筑、怎么更新”；自研可把“建筑类型定义”做成数据（尺寸、材料、功能），实例只存位置/材质/状态。
  2. **仓库设置按类别子结构**：`stockpile_settings` 每类一个结构体（而不是通用 `map<category, bool>`），编译期确定、序列化简单；自研做“仓库过滤规则”时可照此。
  3. **`stockpile_countdown`/`expire_timer`/`dsgn_check_cooldown`** 等“每 N tick 递减/递增”的节流字段贯穿 job/item/block——这是 DF 在单线程下控制模拟开销的通用手法，自研应内建“低频检查计数器”组件。

### 6.5 任务/设施层速查小结

| 对象 | 角色 | 容器/ID | 关键锚点 |
|---|---|---|---|
| `job` | 具体任务 | `job_handler.list` 链表；全局 `id` | `df.job.xml:1726-1773,1797-1806` |
| `manager_order` | 生产工单模板 | `workquota_handlerst.orders`；`id` | `df.workquota.xml:64-106` |
| `mandate` / `unit_demand` | 强制令/需求 | 全局向量；超时计数器 | `df.mandate.xml:12-32`；`df.unit.xml:1543-1555` |
| `activity_entry` | 活动事件链 | `activity_handlerst.all`；局部 `next_event_id` | `df.activity.xml:944-955` |
| `building` | 建筑/工坊/仓库/区域 | `building_handler.all` + `other[building_type]` | `df.building.xml:323-546,2743-2766` |
| `stockpile_settings` | 仓库过滤 | `building_stockpilest.settings` | `df.building.xml:950-999` |
| `schedule_info` | 时段表 | `schedule_handlerst.all`；`unit.schedule_id` | `df.schedule.xml:2-20` |

---

## 7. 横向总结：布局、ID、历史存储、日程、容器与历史模拟

### 7.1 位压缩与内存布局

- **字段声明顺序 = 内存偏移顺序**：`SYNTAX.rst:36-53` 明确“XML 只是按正确顺序列出所有字段，几乎一一对应翻译成 C++ 头文件”；`Common.pm:531-569` 的 `generate_field_table` 为每个结构生成字段表（供 Lua/元数据访问），因此**不能在 XML 中间随意插字段**（会改布局），新字段只能按版本追加并配合 `since=` 标注。
- **位域类型**：551 个 `bitfield-type`、2,671 个 `flag-bit`；典型宽度：`unit_flags1..3` 各 32 bit、`unit_flags4` 20 bit（`df.unit.xml:1319-1481`）、`tile_designation` 20 bit/32、`tile_occupancy` 24 bit/29、`block_flags` 16 bit、`item_flags` 32 bit、`item_flags2` 6 bit、`unit_wound_special_stats_flag` 32 bit、`artifact_flags` 用 `df-flagarray`（`df.item.xml:2456-2460`）。
- **`df-flagarray`（65 处）**：以枚举项顺序作下标的一组 bool（如 `unit.status.labors` 用 `static-array<bool, unit_labor>`，`df.unit.xml:2976`；`artifact.flags`、`history_event.flags`、`unit.enemy.caste_flags`、`belief_system.value[64]`、`cultural_identity.values[64]`）。比位域更易读、可动态按枚举扩展，但每个元素至少 1 字节（或 bool 打包由生成器决定）`[推断]`。
- **`static-array` 与 `df-other-vectors-type`**：定长数组用于“每枚举一项一个值”（`physical_attrs[6]`、`relationship_ids[9]`、`offerings_history[10]`、`traits[personality_facet_type]`、`shortterm[8]/longterm[8]`）；`df-other-vectors-type` 3 处（unit/item/building）是“按类型分桶”的辅助类型，注释明确 “Helper type for item_handlerst, not actually from bay12”（`df.item.xml:2334`）。
- **“not a compound” 的真相**：166 处注释提醒这些“compound”只是逻辑分组，C++ 里字段是平铺的（`df.world.xml:572`、`df.unit.xml:1508`、`df.item.xml:304`、`df.entity.xml:1441`）。**教训**：不要按 XML 的 `compound` 边界假设子结构有独立地址/可整体 memcpy。
- **假 union 与真 union**：`is-union='true'` 47 处，但有些只是“共享同一段字节的整数”而非带 tag 的 union（`df.unit.xml:1508` 注释 “not actually a union, just an int32”；`df.job.xml` 的 `specflag`/`specdata` 由 `job_type` 决定解释；真正带 tag 的是 `specific_ref`，`union-tag-attr='union_field'`，共 4 处）。
- **失效指针**：`has-bad-pointers='true'` 42 处/35 个文件（如 `item_handlerst.temp_save`、`entity_handlerst.order_load`、`activity_handlerst.order_load`）——这些向量在加载/保存期间可能含旧地址，只能当 id 序列使用。
- **未初始化/垃圾位**：`unit_health_flags`（`df.unit.xml:2226`）因字段初始化 bug 高位含垃圾；`historical_figure.nemesis_id`（`df.history_figure.xml:1063`）注释 “sometimes garbage”；`job.maxdur` 注释 “uninitialized”（`df.job.xml:1738`）；`map_block.layer_depth` 注释 “uninitialized”（`df.block.xml:241`）。自研若做“紧凑序列化”，必须区分“逻辑有效位”与“存储字节”。
- **自研布局建议**：热数据 SoA（每格数组、每单位数组）→ 位域/位图压缩；冷数据 AoS；对“每枚举一项”的值用定长数组而非哈希表；任何位域字段在构造时零初始化（DF 的 bug 就是反例）。

### 7.2 ID 分配与引用体系

| 机制 | 位置/数量 | 说明 | 锚点 |
|---|---|---|---|
| 全局 `*_next_id` | 41 个 `global-object` | 每个大类一个 int32 自增：item/unit/soul/entity/nemesis/artifact/job/schedule/proj/building/machine/flow_guide/hist_figure/hist_event/hist_event_collection/unit_chunk/art_image_chunk/task/squad/formation/activity/interaction_instance/written_content/identity/incident/crime/vehicle/army/army_controller/army_tracking_info/cultural_identity/agreement/poetic_form/musical_form/dance_form/scale/rhythm/occupation/belief_system/image_set/divination_set | `df.game_v.xml:284-324` |
| 存档头 `last_id` | 37 字段 | 注释：**读档时 DF 把 `*_next_id` 设为这些字段 + 1**；注意缺少 job/schedule/proj/flow_guide 等（它们在 `savegame_headerst` 有 `max_*`） | `df.region.xml:489-527` |
| 存档头 `savegame_headerst` | 41 个 `max_*` | `max_unit_id`…`max_divination_set_id`，与 41 个 `*_next_id` 基本一一对应（多一个 `max_task_id` 对应 `task_next_id`） | `df.datafile.xml:25-80` |
| `instance-vector` | 94 个不同表达式/61 文件 | 声明“规范向量”；生成器据此生成 `binsearch_index`、`get_vector`、`find`、`binsearch_in_vector`（`StructType.pm:43-102`），所以对象 ID 必须与向量排序一致 | `StructType.pm:43-102` |
| 局部 ID | 多处 | `unit.body.wound_next_id`（`df.unit.xml:2815`）、`unit.next_action_id`（`2874`）、`unit_personality.next_dream_id`（`df.personality.xml:1492`）、`entity.positions.next_position_id`（`df.entity.xml:1616`）、`next_assignment_id`（`1619`）、`entity.next_uniform_id`（`1590`）、`site.next_building_id`（`df.site.xml:360`）、`next_property_ownership_id`（`363`）、`occupation.next_service_order_id`（`df.occupation.xml:60`）、`activity_entry.next_event_id`（`df.activity.xml:949`）、`world_data.next_site_id` 等（`df.region.xml:763-768`） | 作用域内自增，引用需带父对象 |
| 分块/二级 ID | `unit_chunk` 100/页（`df.unit_chunk.xml:7-11`）、`art_image_chunk` 500/页（`df.art_image.xml:143-148`） | `(chunk_id, member_idx)`；`nemesis_record.save_file_id` = `unit_chunk_id`、`member_idx` = 块内下标（`df.nemesis.xml:26-27`）；`world.worldgen.next_unit_chunk_id`/`next_art_image_chunk_id`（`df.world.xml:691-693`） | 见左 |
| `cached_index` | 约 30 处 | `general_ref_unit`（`df.reference.xml:368-372`）、`general_ref_item`（`df.reference.xml:422-426`）、`histfig_entity_link.entity_vector_idx`（`df.history_figure.xml:815`）、`histfig_hf_link.hf_vector_idx`（`946`）、`unit.enemy.histfig_vector_idx`（`df.unit.xml:3096`）、`building_civzonest.owner_unit_cached_index`（`df.building.xml:1082`） | 存“对象在其规范向量中的下标”，查找 O(1)；失效时回退 `find(id)` `[推断]` |
| 对象池/槽 | `pool_id`（`df.history_figure.xml:1086`、`df.entity.xml:1814`、`df.nemesis.xml:50`）、`entity_handlerst.slots[20000]`（`df.entity.xml:1823-1824`） | 世界生成/临时对象的池化槽位 | 见左 |
| “id 即下标” | `entity.id` 注释 “index in the array”（`df.entity.xml:1411`）、`nemesis_record.id` 注释 “sequential index in the array”（`df.nemesis.xml:23`） | 规范向量按 id 排序，`id` 与下标同构（删除会破坏，故用 `deleted_hfid` 墓碑/延迟删除） | 见左 |

- **不对称性（重要坑）**：`region_headerst.last_id` 只有 37 个字段（`df.region.xml:489-527`），而 `game_v` 有 41 个 `*_next_id`、`savegame_headerst` 有 41 个 `max_*`；`job`/`schedule`/`proj`/`flow_guide` 等未出现在 `last_id`。`df.world.xml:435` 还有 “Toady forgot to set this to -1” 的枚举项。**自研启示**：ID 计数器与存档头字段必须由同一份 schema 生成，避免“新增对象类型忘加存档头”的手工漂移；同时要区分“最大已用 ID”与“下一个 ID”（DF 用 last_id+1 还原）。
- **删除与墓碑**：`world_history.deleted_hfid`（`df.history.xml:304`）记录已删 histfig；`item_handlerst.deleters`（`df.item.xml:2450`）是延迟删除集合；`job_handler.postings` 注释 “entries never removed”（`df.job.xml:1799`）。**教训**：ID 永不复用、删除留墓碑或延迟清理，否则旧引用会指到新对象。

### 7.3 事件日志与历史存储

- **事件本体**：`history_event` 只有 4 个数据字段（`year`、`seconds`、`flags`、`id`，`df.history_event.xml:155-158`）+ 39 个虚方法（`160-291`）；134 个具体子类（`history_event_type` 134 项，`df.history_event.xml:2-144`）各自携带少量字段（见 §1.4.1）。这种“**基类极小 + 子类多态 + 虚方法查询**”让事件既能紧凑存储，又能被外交 AI/传说 UI 统一查询（`getWarStatus`、`getRelated*IDs`、`getImportance` 等）。
- **主表与索引**：`world_history.events`（`df.history.xml:236`）是全部事件主表；`events_death`（`237`）是死亡类事件的二级索引（由 `categorize/uncategorize` 维护，`df.history_event.xml:277-278`）；`relationship_events` 用 **1024 条一块**的定长块存关系事件（`df.history.xml:166-174`）；`intrigues` 以 `event_id` 为键（`df.history.xml:176-189`）。
- **集合/纪元**：`event_collections.all` + `other[18]`（`df.history.xml:245-249`）把事件组织成战争/战役/朝圣等叙事；`history_event_collection` 有 `events`、`collections`（可嵌套）、`start/end_year/seconds`（`df.history_collection.xml:28-66`）；`eras`（`df.history.xml:251`）按 `era_determinerst` 的量化状态划分（§1.6）。
- **角色倒排索引**：`world_history` 里约 20 条 `hf_*` 向量（`df.history.xml:280-303`）：`live_megabeasts`、`hf_allbeasts`、`hf_beast_actors`、`hf_civ_actors`、`hf_plotters`、`hf_teachers[goal_type]`、`hf_artists`、`hf_poets`、`hf_bards`、`hf_dancers`、`hf_scholars`、`hf_heros`、`hf_underbelly`、`hf_religious`、`hf_merchant`、`new_hf_merchant`、`hf_custodial_prisoner`、`hf_personal_prisoner` 等。它们是“下一步谁可以行动”的候选池，避免扫描全部 `figures`。
- **可见性**：`history_event_flags`（`hidden`、`realized`、`has_support_structure`，`df.history_event.xml:146-151`）控制传说模式中是否显示、是否已实例化；`artifact_flags.ART_REVEALED`（`df.item.xml:2456-2460`）同理。**自研启示**：历史事件要区分“模拟事实”与“世人已知/已实现”，并给 UI 留过滤位。
- **RNG 独立**：`world.history_rng`（`hash_rngst`，`df.world.xml:699`；`df.d_basics.xml:2-6`）与地形/名字 RNG 分开，保证历史模拟可重放/不扰动世界生成 `[推断]`。
- **自研启示**：历史存储推荐“**事件主表 + 多级索引 + 叙事集合 + 纪元**”四件套；事件用整数枚举类型 + 少量参数（年份、双方 id、地点 id），不要存长文本；文本由模板/虚方法在显示时生成。需要“传说模式”时再导出。

### 7.4 日程与“桶”（bucket）

- **年度桶**：`world.daily_events`（`df.world.xml:705`）类型为 `world_yearly_schedulest`（`df.world.xml:455-474`）：6 条 `static-array[336]`，每条是 `vector<int32>`（ref `nemesis_record`）——`deaths`、`pregnancies`、`births`、`grown_up`、`marriage_1`、`marriage_2`。即：**把未来一年按 336 个时间桶预排“某 nemesis 将在何时死亡/受孕/出生/成年/结婚”**，到点从桶里取出执行。`marriage_2` 注释说明与 `marriage_1` 等长对应。
- **单位时段**：`schedule_info`（`df.schedule.xml:10-14`）的 `slot[7]`（`schedule_slot`，`df.schedule.xml:2-8`），由 `unit.schedule_id` 引用（`df.unit.xml:2661`）；`schedule_type` 7 项（`df.d_basics.xml:5021-5029`）。单位按当前时段切换活动，而不是每 tick 重算计划 `[推断]`。
- **活动/节庆**：`entity_occasion_schedule`（`df.entity.xml:1206-1216`）、`occasion_schedule_type` 15 项（`1183-1200`）定义节庆日程；`entity_occasion_info` 挂在实体上（`1660`）。
- **时间常量**：`time_without_distress/eustress` 注释范围 0-806400（`df.personality.xml:1504-1505`），与 336 桶×2400 tick = 806400 吻合 `[归纳]`；`unit.job.mood_timeout` 从 50000 倒数（`df.unit.xml:2784`）；`soldier_mood_countdown` init 300（`df.unit.xml:2894`）；`demand_timeout`/`mandate_timeout` init 1000（`df.unit.xml:2961-2962`）；`stockpile_countdown` 每 50 帧 -1（`df.item.xml:475`）；`expire_timer` 每 50 tick +1、到 20 删除（`df.job.xml:1749`）；`unit_demand.timeout_counter` 每 10 帧 +1（`df.unit.xml:1553`）。
- **自研启示**：
  1. **把“未来事件”放进环形时间桶**（如 336 槽），每 tick 只处理当前槽，避免全局定时器堆/全表扫描；DF 用固定 336 槽 + `vector<int32>`，自研可用 `bucket[tick % N]` 动态桶。
  2. 时间单位统一用整数 tick/season_count，**不要混用浮点秒**；所有超时用计数器而非绝对时间戳（存档友好、可暂停）。
  3. 桶中存 `nemesis_id`/`unit_id` 等整数 ID，不存指针（读档可重建）。

### 7.5 容器选型统计与规律

| 容器 | 次数 | 典型用途 | 为何不用 `vector` |
|---|---:|---|---|
| `stl-vector` | 3,427 | 一切“可变长列表”（对象列表、平行数组、ID 列表） | — |
| `df-flagarray` | 65 | 按枚举索引的布尔/值数组（labors、values、flags） | 语义是“每枚举一项一个值”，定长更安全 |
| `stl-bit-vector` | 40 | 紧凑位图（身体部位缺失、世界生成标记、newpop 标记） | 节省内存、可按位批量操作 |
| `stl-shared-ptr` | 26 | 摔跤/共享对象等少数需要共享所有权处 | 避免悬空指针 |
| `stl-unordered-map` / `stl-map` / `stl-unordered-set` | 14 / 5 / 4 | 稀疏查找（如 `item_handlerst.deleters` 延迟删除集合） | 绝大多数关系用 `vector` + `id` 二分/缓存下标即可 |
| `df-linked-list` | 8 | 侵入式链表：`job_handler.list`、`block_burrows`、`cave_columns` | O(1) 摘除/插入，对象自带链接节点 |
| `df-other-vectors-type` | 3 | 按类型分桶（unit/item/building） | 让类型批处理不扫全表 |
| `static-array` | 大量 | 定长（每格 16×16、每枚举一项、固定 9 槽关系） | 编译期大小、无堆分配 |

- **自研启示**：DF 的容器选择极其保守——**90% 以上是 `vector`，其余是定长数组、位图、侵入式链表**。哈希表只在“延迟删除集合”等少数场景出现。自研若要“可存档/可重放/可跨平台”，应优先 `vector` + 整数 ID + 排序约定（`id` 升序使二分可用），避免指针容器和哈希遍历顺序依赖。

### 7.6 这套对象模型如何支撑“世界历史模拟”

1. **两套人口**：在场 `unit`（有身体/位置/任务）与离屏 `entity_population`（只有种族/数量/上限/基因池四条平行向量，`df.region.xml:456-459`）。世界历史在离屏账本上跑，玩家附近才实例化 unit。
2. **实体账本**：`historical_entity` 用 `resources`/`derived_resources`/`total_pop` 等做宏观资源与人口结算（`df.entity.xml:1441-1587,1788-1797`）；`world_site` 的 `populace`（`df.site.xml:322`）与 `resource_pile` 支撑地点级经济。
3. **事件驱动**：每年/每季生成 `history_event` 子类实例（战争、死亡、神器、知识、艺术…），由 `history_event_collection` 串成战争/战役/朝圣，由 `eras` 按“存活强权/巨兽/文明人口”划分时代（§1.6）。
4. **角色池**：`world_history.hf_*` 向量决定“谁可以当导师/艺术家/阴谋家/商人/囚犯”（`df.history.xml:280-303`），避免全量扫描。
5. **宏观移动与战争**：`army`/`army_controller`（`df.army.xml:54-96`）、`entity_site_link`（控制关系）、`entity_influence`/`entity_territory`（位图范围，`df.region.xml:549-587`）让文明在地图上扩张/失地；`region_snapshotst`（`df.region.xml:606-611`）保存历史地图快照 `[推断]`。
6. **时间推进**：`world_yearly_schedulest` 的 6×336 桶预排 nemesis 生死婚育（`df.world.xml:455-474`）；`worldgen_status`（`df.region.xml:863-990`）与 `cur_savegame.civ_history_complete`/`must_end_civ_history`（`df.world.xml:742-743`）控制“世界生成/文明历史是否完成”的阶段机。
7. **产物**：`artifact_record`（§3.3）、`written_content`/`art_image`/`dance_form`（§5.4）、`historical_figure.info` 的 13 个档案（§5.2）共同构成“传说模式”可导出的世界记忆；`deleted_hfid`（`df.history.xml:304`）保留已删人物墓碑。

**一句话总结**：DF 的世界历史不是“事件文本日志”，而是**少量持久对象（figures/entities/sites/artifacts/collections）+ 类型化事件流 + 角色倒排索引 + 时间桶**的组合；对象 ID 稳定、事件只增不改、删除留墓碑，所以整套历史可以被压缩存档、被传奇模式检索、被外交 AI 打分。

---

## 8. 对自研 WorldBox-like 数据模型的设计清单与避坑

> 说明：以下按“Must（不做会痛）/Should（强烈建议）/Nice（有余力再做）”分级；每条给出 DF 证据锚点与自研简化建议。

### 8.1 Must（骨架级，先做对）

| # | 清单项 | DF 证据 | 自研落地建议 |
|---|---|---|---|
| M1 | **稳定整数 ID + 独立 ID 计数器 + 存档头** | 41 个 `*_next_id`（`df.game_v.xml:284-324`）、`savegame_headerst.max_*`（`df.datafile.xml:25-80`）、`last_id` 读档 +1（`df.region.xml:489`） | 用统一 schema 生成“类型→next_id / max_id”；读档用 max_id+1 还原；ID 永不复用 |
| M2 | **对象表 + 规范向量按 ID 排序** | `instance-vector` 94 处；`StructType.pm:43-102` 生成 `binsearch_index/find` | 每个大类一张 `vector<T>` 按 id 升序；`find(id)` 二分；需要 O(1) 时加 `cached_index` 并在删除时失效 |
| M3 | **类型化事件日志（枚举 + 参数），不存长文本** | `history_event` 4 个基字段 + 134 子类（`df.history_event.xml:153-291,2-144`） | `Event{type, year, tick, a, b, c, flags}` 扁平结构 + 按类型解释的参数；文本显示时模板生成 |
| M4 | **整数 tick 时间体系** | `year` + `seconds/season_count`（`df.history_event.xml:155-156`）；各处计数器 | 全局 `tick`/`day` 整数；所有超时用计数器而非浮点时间；存档可暂停重放 |
| M5 | **持久化与缓存分区** | `df.unit.xml:3095` “-- below here unsaved --”；`cached_index` 字段 | 结构体分 `state`（存档）与 `cache`（读档重建）两段；缓存字段不参与序列化 |
| M6 | **删除留墓碑 / 延迟删除** | `deleted_hfid`（`df.history.xml:304`）、`item_handlerst.deleters`（`df.item.xml:2450`）、`postings` 只增不删（`df.job.xml:1799`） | 删除先标记 `dead`/移入待删集，帧末统一清理；对外引用保留“墓碑 id→无效” |
| M7 | **确定性 RNG 分域** | `world.history_rng`（`df.world.xml:699`；`df.d_basics.xml:2-6`） | 每个子系统（地形/历史/名字/AI）独立 RNG 流并随存档保存种子；避免共享全局随机数导致不可重放 |
| M8 | **版本迁移字段与 `loadversion` 分支** | `original_save_version`/`save_version`（`df.world.xml:686,735`）；`read_file(loadversion)`（`df.history_event.xml:284-288`） | 存档头写 schema 版本；每个对象/事件的 `read` 接受旧版本号做迁移 |
| M9 | **离屏人口账本** | `entity_population` 4 条等长平行向量（`df.region.xml:456-459`） | 不在场人口只存 `{race, count, cap, gene_pool}` 账本；进入视野/事件触发时再实例化单位 |
| M10 | **时间桶预排未来事件** | `world_yearly_schedulest` 6×336（`df.world.xml:455-474`） | 环形桶 `bucket[tick % N]` 存未来事件 id；每 tick 只处理当前桶 |
| M11 | **脏标记 + 低频检查计数器** | `block_flags` 的 `update_temperature/update_liquid/repath_on_freeze/melt`（`df.block.xml:2-24`）；`stockpile_countdown`（`df.item.xml:475`）；`dsgn_check_cooldown`（`df.block.xml:243`） | 大对象只在脏位为真时重算；周期检查用“每 N tick ±1”的计数器，随机初值打散 |
| M12 | **枚举即元数据** | `profession` 枚举项带 `caption/military/parent/...`（`df.d_basics.xml:5032-5038`）；`tiletype` 带 `shape/material/variant/...`（`df.d_basics.xml:6146-6155`） | 把“职业/地形/建筑类型”的显示名、分类、父类写在枚举定义旁，生成查表；避免多处 switch |

### 8.2 Should（强烈建议，决定扩展性）

| # | 清单项 | DF 证据 | 自研落地建议 |
|---|---|---|---|
| S1 | **位域/标志数组 + 定长数组** | `tile_designation`（20 bit）、`tile_occupancy`（24 bit）、`unit_flags1..4`、`labors[unit_labor]`、`traits[personality_facet_type]` | 热字段用 uint32 位域或 `bool[]`；按枚举索引的值用定长数组 |
| S2 | **事件集合（叙事层）与纪元** | `history_event_collection` 可嵌套（`df.history_collection.xml:28-66`）、`eras`/`era_determinerst`（`df.history.xml:191-231`） | 战争/战役/灾难用 `Collection{parent, events[], start/end}` 串事件；按量化状态自动分时代 |
| S3 | **角色倒排索引** | `hf_plotters`/`hf_teachers[goal_type]`/`hf_artists` 等（`df.history.xml:280-303`） | 每类“可行动角色”维护 id 向量；事件发生时 O(1) 增删，避免全量扫人物 |
| S4 | **关系记录与多态引用** | `unit_inventory_item`（物品+角色+部位+伤口，`df.unit.xml:1291-1303`）；`entity_site_link`/`histfig_hf_link`；`specific_ref`/`general_ref` | 关系用 `{type, target_id, value...}` 记录；多对多用 link 表，不塞进对象数组 |
| S5 | **平行向量表达耦合数据** | `entity_population` 4 条等长向量（`df.region.xml:456-459`）；`dance_form` 4 条移动参数向量（`df.dance_form.xml:223-260`）；`belief_system.deities/worship_levels`（`df.belief_system.xml:19-25`） | 必须写“等长断言/维护函数”；比每条一个对象省内存，但改一处要同步全部 |
| S6 | **分块/对象池** | `unit_chunk` 100/页（`df.unit_chunk.xml:7-11`）、`art_image_chunk` 500/页（`df.art_image.xml:143-148`）、`pool_id` | 海量小对象按页分配；引用用 `(page_id, sub_idx)`；大对象按需加载 |
| S7 | **数据驱动定义 + 实例缓存** | `creature_raw`/`caste_raw`/`material`/`building_def`（`df.creature.xml:1487`、`df.material.xml:765-878`）；`item` 预计算温度点（`df.item.xml:480-486`） | 静态定义表（种族/材料/建筑）；实例上缓存由定义派生的热值，定义改时按版本失效 |
| S8 | **可见性/认知状态** | `history_event_flags.hidden/realized`（`df.history_event.xml:146-151`）；`artifact_flags.ART_REVEALED`（`df.item.xml:2456-2460`）；`entity_population` 仅洞穴文明设 cap（`df.region.xml:459`） | 事件/对象带 `known_by` 或 `revealed` 标志；UI/外交只读“已知”部分 |
| S9 | **容器保守选型** | `stl-vector` 3427 次 vs 哈希容器合计 23 次；`df-linked-list` 8 次 | 优先 `vector` + id；需要 O(1) 删除用侵入式链表或 swap-remove；避免依赖哈希遍历顺序 |
| S10 | **种子化生成** | `world_site.seed/first_seed`（`df.site.xml:338-339`）；`worldgen_parms` 多组 seed（`df.region.xml:45-50`） | 存“生成参数 + 种子”，结果可重现；地点/地图/名字都走确定性生成 |

### 8.3 Nice（有余力再做，提升“世界感”）

| # | 清单项 | DF 证据 | 自研落地建议 |
|---|---|---|---|
| N1 | 结构化姓名与语言 | `language_name`（`df.language.xml:202-218`）、`creature_raw.profession_name`（`df.creature.xml:1532-1535`） | 词根表 + 语法组合；缓存显示字符串；保留 `hash` 用于同名判定 |
| N2 | 身体蓝图与伤口 | `caste_body_info`、`body_part_status` 22 位、`unit_wound` + 局部 `wound_next_id`（`df.unit.xml:2789-2841,1853-1882,2089-2112`） | 种族定义部位表；单位只存差异与伤口；伤口独立 ID 供医疗/历史事件引用 |
| N3 | 需求/情绪/记忆 | `personality_needst`（focus 上限 400）、`unit_emotion_memory` 短/长期 8 槽、`core_memories`（`df.personality.xml:1408-1466`） | 需求 `{id, target, level, decay}`；情绪带过期计时器；记忆定长槽 + 溢出向量 |
| N4 | 五维关系 | `core_hf_relationshipst`（loyalty 0-100；respect/fear/love/trust -100..100，`df.history_figure.xml:482-488`） | 关系档案 `{loyalty, respect, fear, love, trust, meet_count, last_meet}`；单向存储即可 |
| N5 | 神器登记与主张 | `artifact_record` + 三类 claims（`df.item.xml:2462-2500`） | 神器独立记录：名字、位置历史、主张者、事件绑定；物品只是载体 |
| N6 | 参数化艺术形式 | `dance_form`（`df.dance_form.xml:223-260`）等 | 作品 = 类型枚举 + 参数向量 + 种子；避免任意脚本/自由文本 |
| N7 | 势力范围位图 | `entity_influence_sheetst`（`uint8[16][16]`，1 bit/entity，`df.region.xml:549-554`） | 16×16 块级位图 + 实体列表；比每格归属数组省内存 |
| N8 | 历史地图快照 | `region_snapshotst`（`df.region.xml:606-611`） | 每隔 N 年存 `{territory, site_id, site_population}` 平行向量，用于回放 |
| N9 | 传说导出 | `world_history` 的 figures/events/collections/eras + `artifact_record` | 提供只读导出接口（JSON/文本），与模拟内核解耦 |
| N10 | 宏微观双层地图 | `region_map_entry`（宏观）+ `world_site_realization`（局部 17×17/51×51，`df.site_realization.xml:734-837`） | 世界层只存摘要与种子；进入时生成局部地图，退出丢弃 |

### 8.4 避坑清单（每条都对应 XML 里的真实注释/现象）

1. **ID 计数器三处不一致**：`game_v` 41 个 `*_next_id`（`df.game_v.xml:284-324`）、`savegame_headerst` 41 个 `max_*`（`df.datafile.xml:25-80`）、`region_headerst.last_id` 只有 37 个（`df.region.xml:489-527`，缺 job/schedule/proj/flow_guide）。自研必须单一数据源生成，别手写三份。
2. **把 `compound` 当子结构**：166 处 “not a compound”（如 `df.world.xml:572`、`df.entity.xml:1441`、`df.unit.xml:1508`、`df.item.xml:304`）——字段是平铺的，不能整体 memcpy/取地址。
3. **把“union”当带 tag 联合**：`unit_preference` 注释 “not actually a union, just an int32”（`df.unit.xml:1508`）；真正带 tag 的只有 `specific_ref`（`union-tag-attr`，4 处）。
4. **位域未零初始化**：`unit_health_flags` 高位垃圾（`df.unit.xml:2226`）是字段初始化 bug 的直接记录；自研位域/位图必须构造时清零，读档时掩码。
5. **读未初始化字段**：`job.maxdur`（`df.job.xml:1738`）、`map_block.layer_depth`（`df.block.xml:241`）注释 “uninitialized”；`nemesis_id` 有时是垃圾（`df.history_figure.xml:1063`）。
6. **`has-bad-pointers` 向量**：42 处（`df.item.xml:2444`、`df.entity.xml:1820`、`df.activity.xml:954` 等）加载/保存期不可解引用，只可当 id 列表。
7. **枚举 `NONE` 不是 -1**：`mod_install_error_type` 的 `NONE` 注释 “Toady forgot to set this to -1”（`df.world.xml:435`）；自研枚举哨兵值要显式赋值。
8. **动态加载壳的越界访问**：`feature_map` 注释：非当前 16×16 焦点壳的访问会崩溃；未加载时 features 向量 size 为 0（`df.region.xml:827-840`）。自研大世界必须有“驻留集/加载窗口”检查。
9. **平行向量必须等长**：`entity_population` 注释 “always same length, coupled”（`df.region.xml:456-459`）；`belief_system.deities/worship_levels` 同理（`df.belief_system.xml:21-22`）；自研加断言或封装插入函数。
10. **“只增不删”的容器**：`job_handler.postings` 注释 “entries never removed”（`df.job.xml:1799`）；自研若照搬，必须用标志位表示失效，并定期压缩。
11. **关系不必双向**：`vague_relationships` 注释不要求互相存在（`df.history_figure.xml:1073`）；自研查询“谁恨我”时要么维护反向索引，要么接受扫描。
12. **缓存下标会失效**：`cached_index`/`*_vector_idx`（`df.unit.xml:3096`、`df.history_figure.xml:815,946`、`df.building.xml:1082`）在对象删除/重排后失效；自研要在删除时清空所有引用者的缓存，或改用版本号校验。
13. **文本/名字不要当主键**：`language_name` 是复合结构（`df.language.xml:202-218`），且有 `hash` 字段；自研用 id 引用，显示名可重复/可改。
14. **时间/范围常量有隐藏耦合**：`time_without_distress` 0-806400（`df.personality.xml:1504-1505`）与 336×2400 吻合；自研应把常量由同一配置推导，别写魔法数。
15. **存档字段与“运行期字段”混放**：`unit.enemy` 下 `-- below here unsaved --`（`df.unit.xml:3095`）；自研序列化应按显式字段清单/版本 schema，而不是整块 memcpy。

### 8.5 WorldBox-like 最小对象模型映射

| DF 对象 | 自研可简化成 | 保留的关键能力 | 可暂缓 |
|---|---|---|---|
| `world` + handlers | `World` 单例 + 各 `Registry<T>` | 注册表、按 id 查找、脏位/时间桶 | 46 个 handler 全抄 |
| `unit` | `Person/Agent`（id、name、race、pos、attrs、skills、needs、stress、inventory、job、relationships） | 身份/属性/需求/背包/任务/关系 | 548 行全字段、身体逐层伤口、人格 51 维 |
| `body`/`wound` | `Health`（部位状态位图 + 伤口列表） | 受伤/治疗/死亡原因 | 每组织层比例、手术阶段 |
| `unit_personality` | `Mind`（needs[]、emotions[]、stress、memories[8+8]） | 需求→情绪→压力循环 | 282 种思想、170 种情绪全量 |
| `item` + `itemimprovement` | `Item`（type、mat、quality、pos、owner、mods[]） | 材质派生缓存、装饰/品质 | 118 个物品子类 |
| `artifact_record` | `Artifact`（item_id、name、location_history、claims[]） | 传奇物品追踪 | 三类 claims 全做 |
| `historical_entity` | `Faction`（type、race、leader、members、sites、relations、resources） | 外交/领土/人口 | 仪式/历法/占卜等全部子系统 |
| `historical_figure` | `ChroniclePerson`（id、生卒、职业、家族、kills、relations） | 名人堂、关系、历史事件参与 | 13 个 profile 全做 |
| `history_event` | `Event{type, tick, actors[], site, data}` | 类型化事件、可查询、可导出 | 134 个子类字段 |
| `history_event_collection` | `StoryArc{parent, events[], start, end}` | 战争/灾难叙事 | 18 种集合类型 |
| `world_site` | `Settlement`（pos、owner、type、pop、buildings、seed） | 归属/人口/建筑/局部 ID | `realization` 全细节 |
| `abstract_building` | `Building`（type、pos、parent、contents） | 建筑树、功能 | 14 个子类 |
| `map_block` | `Chunk`（tile 数组 SoA + flags + events） | 位域、脏标记、稀疏覆盖层 | 每格 23 B 全通道 |
| `region_map_entry` | `WorldCell`（elevation、temp、rain、biome、owner） | 宏观气候/生态/归属 | 气流/风/盐度全字段 |
| `job` / `manager_order` | `Task` / `WorkOrder`（需求模板 + 已绑资源 + 频率条件） | 任务市场、生产自动化 | 259 种 job_type |
| `building_stockpilest` | `Stockpile`（filter 子结构 + links） | 仓库过滤 | 20 类全参数 |
| `entity_population` | `PopLedger`（race[]、count[]、cap[]、genes[]） | 离屏人口模拟 | 4 条平行向量全语义 |

---

## 9. 附：证据核验与统计口径

- **锚点核验**：本手册所有 `df.xxx.xml:行号` 均通过脚本逐条检查“文件存在且行号 ≤ 文件总行数、该行/邻域包含所述字段或类型名”后写入；`repos/35-dfhack/scripts/*.lua` 行号同样核验。统计计数由 Python 对 `repos/36-df-structures/*.xml` 正则扫描得出（`struct-type`/`class-type`/`enum-type`/`bitfield-type`/`global-object`、容器标签、`flag-bit`、`enum-item`、`instance-vector`、`has-bad-pointers` 等）。
- **口径差异**：`<enum-item` 正则计数 15,041，其中包含注释/被注释掉的样本；主报告按有效定义计 14,435。本手册引用具体枚举（如 `history_event_type` 134、`unit_thought_type` 282、`need_type` 31、`emotion_type` 170、`profession` 136、`tiletype` 697、`unit_labor` 95、`job_type` 259）时均逐个数过枚举项。
- **`[推断]` 与 `[归纳]`**：`[推断]` 表示 XML 未直接写明、由字段/注释/DFHack 脚本推得的运行时语义；`[归纳]` 表示由计数/公式/多处定义归纳出的结论（如每 tile 约 23 B、806400=336×2400、37/41/41 字段差）。未标记者为 XML 注释/字段名直接可见。
- **未展开项**：`df.written_content.xml`、`df.incident.xml`、`df.crime.xml`、`df.agreement.xml`、`df.art_image.xml` 等仅给入口行号；`worldgen` 的 100+ 字段、`region_midmap`/`feature` 的细粒度地形生成、`building` 的约 95 个虚方法未逐条列出，需要时按锚点回查。
