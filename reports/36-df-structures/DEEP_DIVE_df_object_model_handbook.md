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
