# 《矮人要塞》对象模型速查手册 — 摘要与核心发现

**主文档**：`reports/36-df-structures/DEEP_DIVE_df_object_model_handbook.md`（约 1.5 万中文字，838 条 `df.xxx.xml:行号` 锚点（连同生成器/脚本引用共 843 条），全部经脚本核验）。
**证据基线**：`repos/36-df-structures/`（commit `0e507d949bb85b7a207b6f30d0933d5386d35d2e`，129 个 XML）+ `repos/35-dfhack/scripts/` 相关脚本（只读，未运行/反编译游戏）。推断标 `[推断]`，由计数/公式归纳的标 `[归纳]`。

## 摘要

本手册按“自研世界模拟数据模型直接对照”的方式，把 df-structures 的对象模型拆成 8 个域并逐类速查：world/world_data/world_raws/world_history（历史事件 134 类、事件集合 19 类、artifact、era）；unit（身份/姓名、body/body_part/wound、属性/技能、profession、needs、thoughts/memory、stress、关系、inventory、labors、schedule）；item/itemimprovement/artifact；map_block/map_tile（位域、材质、液体、温度、占用、指定）与 region/world_site/abstract_building/world_site_realization；historical_entity/historical_figure/宗教/文化身份/艺术形式；job/work_order/activity/building/stockpile；随后横向总结位压缩与内存布局、ID 分配（`*_next_id`/instance-vector/`cached_index`/局部 ID/分块）、事件日志与历史存储、日程与时间桶、容器选型，以及这些机制如何支撑“世界历史模拟”；最后给出 WorldBox-like 数据模型的 Must/Should/Nice 设计清单、15 条避坑和最小对象映射表。每个对象均给出字段表、语义、容器与引用方式、真实 `路径:行号` 锚点，以及对自研引擎的取舍建议；可直接当查表手册用，也可按 §8.5 的映射表裁剪出 MVP。

## 10 条核心发现

1. **全局 ID 单一自增，但存档头三处不一致**：41 个 `*_next_id`（`df.game_v.xml:284-324`）、41 个 `savegame_headerst.max_*`（`df.datafile.xml:25-80`），而 `region_headerst.last_id` 仅 37 个字段（`df.region.xml:489-527`，缺 job/schedule/proj/flow_guide）；读档按 last_id+1 还原，自研应由同一 schema 生成。
2. **规范向量即索引**：`instance-vector` 94 处/61 文件，生成器据 `key-field` 产出 `binsearch_index/get_vector/find`（`StructType.pm:43-102`）；`id` 与向量下标/排序键同构，`cached_index`（约 30 处）用于 O(1) 反查并在删除时失效。
3. **历史事件是“小基类 + 多态子类 + 虚方法查询”**：`history_event` 仅 4 个数据字段 + 39 个虚方法（`df.history_event.xml:155-291`），下挂 134 个子类（枚举 `df.history_event.xml:2-144`）；主表 `events`、死亡二级索引 `events_death`、1024 条一块的 `relationship_events`、可嵌套的 `history_event_collection`（19 类，`df.history_collection.xml:2-66`）与 `eras` 构成四层历史存储。
4. **角色倒排索引驱动历史模拟**：`world_history` 约 20 条 `hf_*` 向量（`df.history.xml:280-303`：`hf_plotters`、`hf_civ_actors`、`hf_teachers[goal_type]`、`hf_artists` 等）选择行动者，避免扫描全部 `figures`；`deleted_hfid` 留墓碑（`df.history.xml:304`）。
5. **unit 是最大对象（548 行）**：`df.unit.xml:2606-3153` 内含身份、身体、伤口、属性、技能、需求、情绪、关系、物品、劳动、日程；`relationship_ids[9]`（2731）、局部 `wound_next_id`（2815）、`-- below here unsaved --` 缓存分区（3095）最值得借鉴。
6. **需求/情绪/压力是“计时器 + 标量”模型**：`need.focus_level` 上限 400、`has_unmet_needs` 阈值 -999（`df.personality.xml:1408-1485`）；情绪 `personality_moodst` 带过期计时器；记忆为短/长期各 8 槽 + 核心记忆向量（`df.personality.xml:1462-1466`）。
7. **地图是 16×16 block 的 SoA + 脏标志 + 稀疏事件层**：`tiletype` 697 项、`tile_designation` 20 bit、`tile_occupancy` 24 bit（`df.block.xml:256-321`；`df.d_basics.xml:10998-11077`）；`block_flags` 16 bit（`df.block.xml:2-24`）；8 类 `block_square_event`（矿脉/冻结液体/喷溅/草/足迹/施工/指定优先级）；估算每 tile 约 23 B `[归纳]`。
8. **item 118 类、itemimprovement 15 子类、artifact 独立登记**：`item`→`item_actual`→`item_crafted`→`item_constructed`（`df.item.xml:459,1015,1434,1463`）；`artifact_record` 带位置历史与远端/实体/家族三类 claims（`df.item.xml:2462-2500`）。
9. **容器极度保守，位域密集**：`stl-vector` 3,427 次，`df-flagarray` 65、`stl-bit-vector` 40、哈希容器合计 23、`df-linked-list` 8；551 个 bitfield/2,671 bit；166 处 “not a compound”、47 处 `is-union`（含假 union）、42 处 `has-bad-pointers`。
10. **世界历史靠“两套人口 + 时间桶 + 阶段机”**：离屏 `entity_population` 4 条等长平行向量（`df.region.xml:456-459`）与在场 unit 分离；`world_yearly_schedulest` 6×336 桶预排 nemesis 生死婚育（`df.world.xml:455-474`）；`worldgen_status` 阶段机与 `civ_history_complete` 控制历史生成（`df.region.xml:863-990`、`df.world.xml:742-743`）；`806400 = 336×2400` `[归纳]`。
