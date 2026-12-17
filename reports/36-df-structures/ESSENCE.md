# 36-df-structures 精华提炼卡（ESSENCE）

> 每条：机制（带锚点）→ 为什么有效/设计洞察 → 可迁移模式（数据结构/接口/伪代码）→ 适用边界与代价 → 对自研 WorldBox-like 的落点。所有锚点均已对照仓库源码核对（`路径:行号` 相对 `repos/36-df-structures`）。

---

### 精华 1：字段顺序即布局的“单一 XML→C++ + 元数据”生成（最值得抄的架构决策）

- **机制**：用 `df.*.xml` 按 C++ 声明顺序罗列字段（`SYNTAX.rst:36-45`），`codegen.pl:43-54` 解析并经两遍 XSLT 规范化；`StructFields.pm:272-385,667-793` 按 `ld:meta` 派发生成 C++ 字段、构造函数和 `type_identity_for<T> _identity`；`Common.pm:531-569` 生成 `struct_field_info[]` 字段表；普通字段禁止手写 `offset/size/alignment`（`Common.pm:70-77`）。
- **设计洞察**：布局由“字段顺序 + 类型”推导，比手写偏移更稳定、可读，并在 DF 版本升级时形成“已知字段越多越容易定位变化”的正反馈（`SYNTAX.rst:47-53`）。同一份定义同时产出运行时结构、反射元数据，避免多源漂移。
- **可迁移模式**：
  ```
  schema(StructDef{ fields:[Field{name,type,container?,ref?}] })
    → C++ struct + offset/size/align 表 + serialize/deserialize + editor 元数据
  ```
- **边界与代价**：任何字段增删/改类型都会改变后续偏移；DF 用 `loadversion` 读写函数与 `save_version`（`df.history_event.xml:284-288`、`df.world.xml:735`）以及 CI 尺寸 diff（`.github/workflows/check-type-sizes.yml`）兜底。不适合无生成器的小项目。
- **对自研落点**：无论选 C++/Rust/C#，先把“结构定义 → 内存布局 + 序列化 + 反射”做成单一定义源；二进制定点模拟尤其需要字段顺序与偏移稳定。

---

### 精华 2：两遍 XSLT lowering 把“人写 XML”降为“机器 IR”

- **机制**：`lower-1.xslt:37-139` 把 `struct-type/class-type/enum-type/bitfield-type/df-linked-list-type/df-other-vectors-type` 统一为 `<ld:global-type ld:meta=...>`，给字段打 `ld:level`，展开 DF 专用容器；`lower-2.xslt:20-79` 检测层级错误、把容器内子标签折叠为 `ld:item` 并把多子标签聚合为匿名 compound。之后 Perl（`StructFields.pm:272-385`）只需处理规范化树。
- **设计洞察**：把“语法糖/兼容写法”集中在声明式转换层，代码生成器逻辑显著简化；XSLT 的 `terminate='yes'` 让错误在 lowering 阶段暴露（`lower-1.xslt:21-23`、`lower-2.xslt:20-28`）。
- **可迁移模式**：`raw DSL → normalize(IR) → validate → emit` 三阶段；IR 用统一节点并携带来源行号/层级，报错能定位到源文件。
- **边界与代价**：XSLT 本身难调试、性能与工具链老旧（`codegen.pl:15-16` 依赖 `XML::LibXSLT`）；`[归纳]` 现代项目可用普通函数/宏替代，但“先规范化再生成”的分层值得保留。
- **对自研落点**：用 JSON/YAML/自研 DSL 定义数据后，先转成统一 IR（带 `kind/type/container/ref/version`），再统一生成各语言代码；不要让每个后端直接解析原始语法。

---

### 精华 3：弱/强引用 + 前向声明解决千级类型依赖图

- **机制**：`Common.pm:225-270` 的 `register_ref($ref,$is_strong)` 把引用分为强引用（生成 `#include "T.h"`）与弱引用（只在命名空间顶部 `struct T;`/`enum T;`/`union T;`，`Common.pm:329-343`）；`decode_type_name_ref` 默认强引用，指针/容器元素类型传 `-weak=>1`（`StructFields.pm:318,342`）；未知名直接报错。
- **设计洞察**：1600+ 顶层类型（1,139 struct + 960 class + 672 enum + 551 bitfield）几乎必然成环；单靠头文件包含无法编译。把“需要完整类型”与“只需名字”区分开，是 C++ 大规模生成代码的关键工程解。
- **可迁移模式**：生成器为每个类型记录 `strong_deps/weak_deps`，拓扑排序或直接前向声明；容器/指针 8 字节布局不依赖元素完整定义。
- **边界与代价**：弱引用要求布局只用指针/引用；值成员仍须强包含，可能导致编译单元巨大——DFHack 再把元数据拆进 26 个 `static.fields-*.inc` 分片（`StructFields.pm:691,792-800`、`codegen.pl:224-232`）。
- **对自研落点**：若自研用 C++ 且自动生成结构，拷贝“强/弱依赖 + 分片编译”策略；Rust/C# 可用模块/程序集替代。

---

### 精华 4：反射元数据表 + `type_identity_for<T>`

- **机制**：`StructFields.pm:512-629` 为每个字段生成 `FLD(PRIMITIVE/SUBSTRUCT/POINTER/STATIC_ARRAY/CONTAINER/STL_VECTOR_PTR, name), type_identity*, count_or_flags, &EXTRA(...)`；`Common.pm:531-569` 输出 `static const struct_field_info T_fields[] = {... FLD_END};` 与 `struct_field_info_extra{index_enum,ref_target,union_tag_field,union_tag_attr,original_name}`；`StructFields.pm:774-792` 把 `sizeof/allocator/parent/field table` 注册进 `_identity`。指针的 `is-array`/`has-bad-pointers` 编码进 `count` 的 bit0/bit1（`StructFields.pm:601-607`）。
- **设计洞察**：C++ 结构体本身无法被安全遍历/序列化；附带一张紧凑静态表后，Lua 绑定、调试器 GUI、内存扫描都能按字段种类与类型递归；`&EXTRA` 仅在需要时携带枚举/引用目标。
- **可迁移模式**：生成 `FieldInfo{kind, name, type_id, count, extra}` 与 `TypeInfo{size, align, parent, fields}`；用宏或 constexpr 表实现零运行时分配。
- **边界与代价**：二进制体积增大（每类型字段表）；`EXTRA` 只在有 `index-enum/ref-target/union-tag-*` 时生成，减少冗余；元数据只描述布局不描述行为。
- **对自研落点**：自研的存档/编辑器/Mod/调试面板都依赖反射；若语言原生反射不足，就学它生成一张静态 `FieldInfo` 表。

---

### 精华 5：16×16 `map_block` + 32 位 `tile_designation`/`tile_occupancy` 位压缩

- **机制**：`map_block`（`df.block.xml:228-326`）以 16×16 嵌套 `static-array` 存 `tiletype(u16)`、`designation(u32 位域)`、`occupancy(u32 位域)`、`fog_of_war(u8)`、`path_cost(i32)`、`path_tag(u16)`、`walkable(i32)`、`map_edge_distance(i16)`、`temperature_1/2(u16)`、`lighting(u16)`、`liquid_flow(u16 位域)`；`tile_designation`（`df.d_basics.xml:10998-11024`）在 32 位里放 `flow_size(3)/pile(1)/dig(3)/smooth(2)/hidden(1)/geolayer_index(4)/light/subterranean/outside/biome(4)/liquid_type(1)/water_table/rained/traffic(2)/flow_forbid/liquid_static/feature_local/feature_global/water_stagnant/water_salt`；`tile_occupancy`（`df.d_basics.xml:11048-11077`）放建筑占用(3)/单位/物品/边缘水源/苔藓/轨道方向等。
- **设计洞察**：每格状态从几十字节压到 8 字节（designation+occupancy），16×16 块让同一操作集中访问相邻格、缓存友好；同一位段按模式复用（`df.d_basics.xml:11001-11002` 冒险模式语义）体现极端内存意识。
- **可迁移模式**：`struct Block { u16 tile[256]; u32 desig[256]; u32 occ[256]; i16 temp[256]; ... }`，位域访问器 `get_flow_size(t)`/`set_dig(t,v)`；块级 dirty flags。
- **边界与代价**：位段复用与重载可读性差；变更位布局牵一发动全身；DF 用 `tiletype` 枚举(697 项)及属性表把“类型语义”从位域里分离。
- **对自研落点**：WorldBox 类世界地图强烈建议采用 16×16 或 32×32 分块 + `designation/occupancy` 两组 32 位位域；位段定义集中成 schema，自动生成 getter/setter。

---

### 精华 6：多态块事件层 + 16×16 `tile_bitmask`

- **机制**：`block_square_event` 是 `class-type`，虚方法 `getType/write_file/read_file/isEmpty/checkTemperature`（`df.block.xml:38-55`）；子类 `_mineralst`（`inorganic_mat` + 16×16 `tile_bitmask`）、`_frozen_liquidst`（16×16 `tiletype` + `tile_liquid`）、`_material_spatterst`（`mat_type/mat_index/mat_state/amount[16][16]/danger temp`）、`_item_spatterst`、`_grassst`（`plant_index + amount[16][16]`）、`_designation_priorityst`（16×16 int32）等（`df.block.xml:65-211`）；`tile_bitmask` 只含 `uint16_t bits[16]`（每行 16 位），并带 `clear/set_all/has_assignments` 自定义方法（`df.dfhack.xml:14-21`）。
- **设计洞察**：同一 block 上可叠加多种“稀疏/局部覆盖层”（矿物、溅射、草、脚印、建筑），而不必把 block 结构体撑爆；16×16 位掩码让区域查询/挖掘指派 O(1) 级判定。
- **可迁移模式**：`Block.events: Vec<BlockEvent>`（枚举/多态），`Bitmask256 { u64[4] }` 或 `[u16;16]`；按事件类型只存受影响的格子。
- **边界与代价**：虚表 + 堆分配、事件多时遍历成本；`[归纳]` 自研可用“枚举 tag + 紧凑数据”替代虚类以减少指针追逐。
- **对自研落点**：用于“图层覆盖”（污染、魔法、脚印、建筑蓝图、矿脉）；region/burrow/蓝图的 16×16 掩码可复用同一 `Bitmask` 类型。

---

### 精华 7：预计算查找表与派生缓存

- **机制**：`world.map.distance_lookup[53][53]`（预计算四舍五入整数距离，`df.world.xml:598-601`）；`world.math.approx[40]`（1/40 圆的 cos/sin×10）、`cos[181]`（100×cos 角度）、`hypot[11][11]`（平方和开方×100，`df.world.xml:613-622`）；`item` 缓存 `spec_heat/ignite_point/heatdam_point/colddam_point/boiling_point/melting_point/fixed_temp`（`df.item.xml:480-486`）与 `weight(massst)`（`df.item.xml:488`）；`unit.body.size_info` 缓存 3D/2D/1D（`df.unit.xml:2825-2832`）；`tiletype` 的 `shape/material/variant/special/direction` 属性表（`df.d_basics.xml:6146-6155`）；`creature_raw.profession_name`（`df.creature.xml:1532-1535`）。
- **设计洞察**：模拟热路径上的开方/三角函数/材料查表/尺寸计算被移到“定义时或变更时”，每 tick 只做查表；`[归纳]` 这是无 SIMD/GPU 时代以空间换时间的典型。
- **可迁移模式**：初始化时生成 `LUT[状态→值]`；派生字段带 `computed/valid` 标志位（如 `item.flags.weight_computed`、`unit_flags3.size_modifier_computed`）。
- **边界与代价**：缓存一致性成本（必须配合精华 8 的脏位）；表尺寸硬编码、修改参数需重生成。
- **对自研落点**：光照/温度/寻路/尺寸/材料属性先做预计算表；每个派生字段配一个 `dirty/valid` 位，避免缓存失效 bug。

---

### 精华 8：惰性重算与分块/对象级脏标记

- **机制**：`block_flags`（`df.block.xml:2-24`）含 `designated/update_temperature/update_liquid/update_liquid_twice/repath_on_freeze/repath_on_melt/has_aquifer/may_have_item_spatter/...`，注释“temperature below 10000 时置 reindex_pathfinding”（`df.block.xml:8-11`）；`unit_flags2` 的 `calculated_nerves/bodyparts/insulation/inventory`、`unit_flags3` 的 `body_part_relsize_computed/size_modifier_computed/stuck_weapon_computed/compute_health/weight_computed/body_temp_in_range`（`df.unit.xml:1370,1394,1398,1410-1420`）；`world.reindex_pathfinding`（`df.world.xml:717`）；`process_dig/process_jobs` 下一帧标志（`df.game_v.xml:58-61`）；`job.completion_timer`/`recheck_cntdn`（`df.job.xml:1737,1751`）。
- **设计洞察**：DF 主循环大体是“到处置脏位，下一帧/下次访问时处理”；把高频全局扫描变为稀疏事件处理。
- **可迁移模式**：`DirtyFlags` 位集 + 每 tick 只处理 `dirty_blocks`/`dirty_units` 队列；重算函数幂等，可安全延迟。
- **边界与代价**：标志位爆炸（`unit` 四个 32 位 flags 里大量 `calculated_*`/`cleanup_*`）；忘记清位或清错位导致顽固 bug；外部工具（DFHack）必须尊重这些语义。
- **对自研落点**：温度/液体/寻路/需求/派生数值全部走脏位；调试面板可显示“为什么这个对象被重算”。

---

### 精华 9：ID 体系——全局 `*_next_id` + `instance-vector`/`key-field` 二分 + `cached_index` + `region_headerst.last_id`

- **机制**：`df.game_v.xml:284-324` 列出 40+ 全局 `item_next_id/unit_next_id/.../divination_set_next_id`；`region_headerst.last_id`（`df.region.xml:485-533`）集中保存各 `max_*_id`，注释“when loading, DF sets *_next_id to these fields plus 1”（`df.region.xml:489`）；类型用 `instance-vector`+`key-field='id'` 声明规范向量（`df.unit.xml:2606`、`df.item.xml:459-460`、`df.entity.xml:1406-1407`、`df.history_figure.xml:1021`、`df.history_event.xml:153-154`），生成 `find(id)`/`binsearch_index(vec,&T::id,key)`（`StructType.pm:43-102`）；引用对象缓存 `cached_index`（`df.reference.xml:368-372,422-426`、`df.history_figure.xml:815`、`df.unit.xml:3096`）；复合键用 `aux-value`（`df.unit.xml:2652`）。
- **设计洞察**：ID 永不复用 + 类型内独立递增 + 按 id 有序向量二分，使跨对象引用可序列化为 32 位整数；`cached_index` 把重复查找降为 O(1)，失效则回退二分。
- **可迁移模式**：`id: u32`（每类独立 `next_id`，初始 `max+1`）；`Vec<T>` 按 id 升序或 `DenseMap`；引用存 `(id, cached_idx: i32)`，`cached_idx=-1` 表示未缓存。
- **边界与代价**：删除不回收 ID → 稀疏但稳定；ID 空间按类型独立，解析引用必须知道类型；二分查找依赖向量保持有序（插入删除需维护）。
- **对自研落点**：直接采用“每类 monotonic u32 + 缓存下标”；把 `max_id` 写进存档头，读档恢复 `next_id`。

---

### 精华 10：通用引用层——`specific_ref`（标记联合指针）与 `general_ref`（虚基类）

- **机制**：`unit/item/building/job/activity_event` 等对象都持有 `specific_refs: stl-vector<specific_ref*>` 与 `general_refs: stl-vector<general_ref*>`（`df.unit.xml:2679-2680`、`df.item.xml:469-470`、`df.building.xml:354-355`、`df.job.xml:1757-1758`）；`specific_ref` = `{type: specific_ref_type, data: union tagged by enum-attr union_field}`，联合成员为 `unit*/activity*/job*/histfig*/entity*/...` 原始指针（`df.reference.xml:2-81`）；`general_ref` 是抽象 `class-type`，子类按目标类型细分（`general_ref_unit{unit_id,cached_index}`、`general_ref_item`、`general_ref_artifact`、`general_ref_site`、`general_ref_entity` 等几十个），基类虚方法提供 `getItem/getUnit/getEntity/getArtifact/getID/getLocation/setLocation/...`（`df.reference.xml:161-229`）。
- **设计洞察**：把“任意东西引用任意东西”抽成统一关系层，源对象不必为每种关系加字段；`general_ref` 子类用 id+缓存保证可序列化，`specific_ref` 用裸指针服务强绑定/临时关系；`union_field` 枚举属性让工具能按 tag 解析联合成员（`SYNTAX.rst:311-327`）。
- **可迁移模式**：`Ref { kind: u8, target_id: u32, cached_idx: u32 }` 存入源对象向量 + 目标侧反向索引；或 ECS 的 relation 表 `(src, kind, dst)`。
- **边界与代价**：每关系一个堆对象 + 虚表、遍历成本高；强/弱拆两套增加复杂度；引用的生命周期与双向一致性由游戏代码手工维护。
- **对自研落点**：用一张 `(src_id, src_kind)` 倒排索引 + `Ref` 结构存通用关系；只在必须双向反查/多目标时才用，避免所有关系都走通用层。

---

### 精华 11：瘦对象 + 可选 profile 指针（冷热分离）

- **机制**：`historical_figure`（`df.history_figure.xml:1021-1087`）本体只含基础身份/时间/链接/`info*`；重内容在 `historical_figure_info` 的 13 个可选指针：`metaphysical/skills/pets/personality/masterpieces/whereabouts/kills/wounds/known_info/curse/books/reputation/relationships`（`df.history_figure.xml:797-811`）。profile 各自只存增量：`body_profilest` 用 `stl-bit-vector status` 按 caste 身体部位索引表示缺失（`df.history_figure.xml:109-122`）；`kills` 用 `events` id 向量 + 种族/种姓/地点平行向量（`df.history_figure.xml:41-57`）；`skill_profilest` 存技能/点数/职业年限/账户余额（`df.history_figure.xml:150-160`）。`unit.health`、`unit.ghost_info`、`unit.enemy.army_info/opinion_info/travel_log` 亦为可选指针（`df.unit.xml:2716,3047,3089-3091`）。
- **设计洞察**：历史上有数万人物，多数从未与玩家交互；按需分配重 profile 可显著减少常驻内存与存档体积 `[归纳]`。
- **可迁移模式**：`struct Person { core fields; profile: Option<Box<Profile>> }`；序列化时省略 None；LOD 等级决定分配哪些 profile。
- **边界与代价**：空指针检查/懒创建逻辑；profile 与本体生命周期绑定；外部工具需按需解引用。
- **对自研落点**：对“历史人物/离场单位/尸体/远方文明”采用瘦对象 + 按需 profile；核心循环只碰常驻字段。

---

### 精华 12：多态历史事件 + 分类索引向量 + 事件集合

- **机制**：`history_event` 基类仅 `year/seconds/flags/id`，配 30+ 虚方法：`getType/getWarStatus/getAngerModifier/getHappinessModifier/madeFirstContact/getKilledHistfigID/getRelatedHistfigIDs/getRelatedSiteIDs/getRelatedArtifactIDs/getRelatedEntityIDs/isRelatedTo*/getSentence/getPhrase/populateArtImage/getImportance/getEraImportance/categorize/uncategorize/generate_xml/write_file/read_file/add_to_classes`（`df.history_event.xml:153-292`）；`history_event_type` 134 项（`df.history_event.xml:2`），100+ 子类按类型加字段；`world_history` 维护 `events/events_death` 向量与 `hf_teachers[goal_type]/hf_artists/hf_poets/hf_bards/hf_dancers/hf_scholars/...` 角色索引（`df.history.xml:233-312`）；`history_event_collection` 把事件聚合为战争/战斗/决斗/绑架/盗窃/劫掠/演出/旅程等集合（`df.history_collection.xml:28-286`），子类用 `parent_collection` 与 `events/collections` 引用构成树。
- **设计洞察**：事件多态让“每类事件只存自己的字段”；基类虚方法统一回答“与谁相关/战争数值/怎样描述/如何归档”；分类向量让传奇模式按人物/势力快速检索而无需全表扫描。
- **可迁移模式**：事件表用 `tag + common header + per-type payload`（或 SQLite/列式表）；维护倒排索引 `(hf_id → event_ids)`；集合（战争/远征/时代）作为叙事 DAG。
- **边界与代价**：事件基数随模拟增长无限膨胀，需按重要性裁剪/压缩（`getImportance/getEraImportance` 存在但未见裁剪代码）；手工维护分类索引易漏（`df.history_event.xml:277-289`）。
- **对自研落点**：宏观历史层直接采用“事件 + 集合 + 角色倒排”；给事件加 importance 字段用于传奇模式过滤与存储压缩。

---

### 精华 13：需求/情绪/记忆/思想的分层模型（慢变量 + 快变量 + 触发器）

- **机制**：需求 `need_type` 30 项（`df.personality.xml:1374-1406`），`personality_needst{id, deity_id, focus_level(0..400), need_level(衰减速度)}`（`df.personality.xml:1408-1413`）；汇总 `current_focus/undistracted_focus` 与 `personality_flag.has_unmet_needs`（阈值 -999，`df.personality.xml:1482-1485,1522-1523`）。情绪 `personality_moodst{type:emotion_type(170 项), strength, relative_strength, thought:unit_thought_type(282 项), subthought, severity, flags, next_overcome_timer, year, year_tick}`（`df.personality.xml:1326-1337`、`df.d_basics.xml:685-729`、`df.personality.xml:119`），`emotion_type` 每项带 `color/divider` 参数。记忆 `personality_memory_handlerst{shortterm[8], longterm[8], core_memories: vector}`（`df.personality.xml:1462-1466`），`personality_core_memoryst` 记录导致人格/价值观旧值→新值的变化（`df.personality.xml:1452-1460`）。人格 `traits[personality_facet_type]`、`values`、`ethics`、`dreams(personality_goalst)`、`preferences`、`stress/time_without_distress/time_without_eustress`（`df.personality.xml:1487-1526`）；`unit_flags3.injury_thought` 防重复触发（`df.unit.xml:1452`）。
- **设计洞察**：慢变量（特质/价值观/需求基线）决定长期行为；情绪是带 TTL 的快变量，由“思想事件（thought+severity）”驱动；记忆是有界环 + 少量核心记忆，让“近期经历”影响当前情绪而不无限累积。
- **可迁移模式**：
  ```
  Need { id: u16, focus: i16, decay: i16 }
  Mood { emotion: u16, strength: i16, thought: u16, thought_arg: i32, severity: i16, ttl: i32 }
  MemoryRing[8] recent, [8] longterm; CoreMemory: {before, after, cause}
  ```
- **边界与代价**：参数（divider/color/阈值 400/-999）藏在数据表中难调；多需求/多情绪叠加的加权公式不在仓库内 `[推断]`。
- **对自研落点**：AI 不需要一开始上行为树；可用“需求 focus + 情绪冲击 + 有界记忆 + 思想类型表”驱动决策与对话文本，成本低、可解释、易存档。

---

### 精华 14：年度日程槽位 `world_yearly_schedulest[336]` 与多档时钟

- **机制**：`world_yearly_schedulest` 有 `deaths[336]/pregnancies[336]/births[336]/grown_up[336]/marriage_1[336]/marriage_2[336]`，每槽是 `stl-vector<int32_t>`（`nemesis_record` id，`df.world.xml:455-474`），注释“same length as corresponding previous vector element. Not true for other pairs”（`df.world.xml:472`）。全局时钟 `cur_year/cur_year_tick(season_count)/cur_year_tick_advmode(precise_phase)/cur_season/cur_season_tick(season_timer)/pause_state`（`df.game_v.xml:36-64,175`）；`frame_counter`（`df.world.xml:719`）；天气每 10 ticks（`df.region_weather.xml:29-31`）；`flow/temperature/repath` 在 10000 阈值（`df.block.xml:8-11`）；`unit_demand.timeout_counter` 每 10 帧（`df.unit.xml:1553`）；`item.stockpile_countdown` 每 50 帧（`df.item.xml:475`）；`job.expire_timer` 每 50 ticks（`df.job.xml:1749`）；`glowing_barrier.age` 以 100800 为除数的公式（`df.event.xml:32`）；`time_without_distress` 上限 806400 = 8×100800（`df.personality.xml:1504`）。
- **设计洞察**：`[推断]` 336 槽对应 DF 一年 336 天（12 月×28 天）；把稀疏的“未来日程”（生育、成长、婚姻、自然死亡）按天分桶，每次推进只处理当天桶，O(当日事件数) 而非 O(全部人物)。
- **可迁移模式**：`CalendarBuckets { buckets: Vec<Vec<EntityId>> }`，按 `day_of_year` 存取；插入 `(year, slot, id)`，跨年自动滚动；或统一事件日历 `BTreeMap<(year,slot), Vec<id>>`。
- **边界与代价**：槽位数固定难扩展；同一槽内事件顺序不等于精确时刻；删除对象需从桶里清理/跳过失效 id。
- **对自研落点**：世界模拟的“年度节律”（税收、节庆、出生、选举、迁徙）用日历桶，避免每 tick 扫描全部实体；多档计时器（每 tick/每 10/每 50/每日）写成显式周期常量表。

---

### 精华 15：岗位发布/申请优先队列 + 周期订单条件链

- **机制**：`job_handler`（`df.job.xml:1797-1806`）持 `list`（`df-linked-list job_list_link`）、`postings: stl-vector<job_postingst*>`（“entries never removed”）、`job_application_heap: job_application_binary_heapst{node[2000], size}`（“priority queue of some sort”）；`job_postingst{idx,job*,flags(dead),rough_number_of_applications}`（`df.job.xml:1779-1784`）；`job_applicationst{applicant: unit*, posting_index, value}`（`df.job.xml:1786-1790`）。`job` 携带 `job_type(259 项)/job_subtype/pos/completion_timer/maxdur/flags/mat_type,mat_index/item_type,item_subtype/specflag(job_spec_flags 重载联合)/specdata(job_spec_data 联合)/material_category/reaction_name/expire_timer/recheck_cntdn/aux_id/items/job_items/guide_path/cur_path_index/spec_loc/art_spec/order_id`（`df.job.xml:1726-1773`）。`manager_order` 支持 `frequency(OneTime/Daily/Monthly/Seasonally/Yearly)`、`amount_left/amount_total`、`status(validated/active)`、`item_conditions/order_conditions`（`df.workquota.xml:50-101`）；条件类型 `logic_condition_type(AtLeast/AtMost/GreaterThan/LessThan/Exactly/Not)` 与 `manager_order_condition_item{compare_type,compare_val,item_type,item_subtype,mat_type,mat_index,flags1..5,reaction_class,has_material_reaction_product,metal_ore,min_dimension,contains,reaction_id,has_tool_use,dye_color}`（`df.workquota.xml:2-32`）；订单间条件 `manager_order_condition_order{order_id,condition(Activated/Completed),flags(satisfied)}`（`df.workquota.xml:34-48`）。
- **设计洞察**：把“工作”与“谁来做”拆开：job 是需求说明，posting 是布告，application heap 是竞争匹配；条件订单构成小型生产 DAG/触发器网络。固定 2000 堆避免运行时分配。
- **可迁移模式**：`JobBoard { postings: Vec<Posting>, applicants: BinaryHeap<(value, unit_id, posting_idx)> }`；条件订单用 `(item_filter, comparator, threshold)` 列表 + `(order_id, activated/completed)` 依赖。
- **边界与代价**：`postings` 永不删除 → 需 `dead` 标志与定期压缩；`specflag/specdata` 按 `job_type` 重载可读性差；`job_applicationst.value` 的评分公式不在仓库。
- **对自研落点**：WorldBox 类“居民找活干”可复用“发布—申请—优先堆”；生产链/自动制造用周期订单 + 条件表，避免硬编码配方调度。

---

### 精华 16：平行向量（SoA 局部化）与定长堆/上下文

- **机制**：平行向量示例：`entity.resources.fish_races/fish_castes`（`aux-value='$$._parent.fish_races[$._key]'`，`df.entity.xml:1514-1527`）、`egg_races/egg_castes`、`tree_fruit_plants/growths`、`art_image_ids/subids/char/colors`（`df.entity.xml:1574-1586`）、`history_event_collection_battlest` 攻守双方各 6 个 squad 平行向量（`df.history_collection.xml:113-125`）、`_theftst` 6 个被盗物品平行向量（`df.history_collection.xml:204-209`）、`relationship_event` 5 个 `[1024]` 平行数组（`df.history.xml:166-174`）、`world.features.newpop_*` 14 个平行向量（`df.world.xml:760-774`）、`site_construction_blueprintst` 16×16 蓝图矩阵（`df.site.xml:208-229`）。定长容量：`open_list_binary_heapst.boundary_heap[80000]`（`df.world.xml:183-194`）、`job_application_heap[2000]`（`df.job.xml:1792-1795`）、`unit_context_block.context_unit[200]`（`df.unit.xml:3155-3158`）、`unit_chunk.units[100]`（`df.unit_chunk.xml:9-12`）、`personality_memory[8+8]`（`df.personality.xml:1462-1466`）、`historical_entity.values[64]`（`df.entity.xml:1570`）、`entity_influence_sheetst.influence[16][16]`（1 bit per entity，`df.region.xml:549-554`）。
- **设计洞察**：平行向量省去每元素结构体填充，单列可按需省略/压缩；固定容量容器消除热路径分配与碎片；`entity_influence_sheetst` 用 16×16 字节“每实体 1 bit”做区域影响力位图，是极致的空间压缩 `[归纳]`。
- **可迁移模式**：批量属性用 `Vec<Col>` 平行数组 + `debug_assert_eq!(len)`；热路径容器预分配上限并做溢出回退；小位矩阵用 `[u8; N]` 位集。
- **边界与代价**：下标一致性全靠约定与 `aux-value/index-refers-to` 辅助工具；增删列要同步所有向量；固定上限可能被突破（需监控）。
- **对自研落点**：战报/事件/统计类批量数据用平行数组或列式表；寻路/任务/单位上下文用预分配堆与对象池，并在调试构建中断言长度不变量。

---

### 精华 17：枚举属性查找表（`enum-attr`/`item-attr`）与版本化符号、CI 尺寸防线

- **机制**：`enum-attr name='caption|shape|material|variant|special|direction'` 挂在 `tiletype`（697 项，`df.d_basics.xml:6146-6155`）；`emotion_type` 的 `color/divider`（`df.d_basics.xml:685-693`）；`unit_labor` 的 `caption/category`（`df.d_basics.xml:11147` 起）；`lever_target_type` 用 `use-key-name='true'` 把枚举键名默认映射到 `building_type`（`df.game_v.xml:94-96`）；`Enum.pm:101-152,225-317` 生成 `key_table`、`attr_table[count+1]`（越界返回默认行）与 `attrs(value)`。符号与版本：`symbols.xml` 10 个 `symbol-table`，按 `os-type`(windows/linux/darwin) 与 `binary-timestamp`/`md5-hash` 匹配（`symbols.xml:122-126,3495,6893`）；CI：`xmllint --schema data-definition.xsd`、`perl codegen.pl` 零错、`list.pl` 与生成目录 diff（`.github/workflows/build.yml:12-34`）；PR 用 `tools/compare-sizes.py` 比对新旧 `sizeof` 并生成评论（`check-type-sizes.yml`、`tools/generate-type-size-comment.py`）；`changelog.txt:24-60` 记录每次结构调整。
- **设计洞察**：枚举属性表把“显示名/物理参数/分类”耦合到枚举定义，新增成员只改数据不改 switch；版本化符号把“随二进制变化的地址”与“相对稳定的结构定义”分离；CI 尺寸 diff 把布局回归变成可见的 PR 评论。
- **可迁移模式**：`enum` 声明属性 schema，生成 `[Entry; N+1]` 表与默认回退；符号/地址用版本化配置；结构变更跑 `size_report` 对比并把差异贴到 PR。
- **边界与代价**：属性表增加二进制体积；`tools/generate-type-size-comment.py:20-24` 会忽略“全为新增类型”的情况，且尺寸检查仅 PR 触发；`since` 属性缺省时难以追踪字段引入版本。
- **对自研落点**：用枚举属性表消灭 UI/模拟里的 switch；建立“结构体尺寸快照”测试，任何偏移/sizeof 变化都必须显式更新版本号与迁移函数。

---

### 精华 18：宏观↔微观的人口/实体代理（LOD）

- **机制**：`entity_population` 用 4 个等长向量（`races/counts/population_cap/gene_pool`，`df.region.xml:449-466`）表示抽象人口；`world_population`/`local_population` 表示动物/害虫/树木/草等生态数量（`df.regionpop.xml:14-34`、`df.wilderpop.xml:9-30`）；`army_nemesisst` 是军队行进中的简化成员（需求计时、感知、坐标、`mount_nemid`，`df.army.xml:30-52`）；`unit_handlerst` 只把活跃单位放 `active`，其余进 `unit_chunk`(100/块)/`temp_save`（`df.unit.xml:3168-3180`、`df.unit_chunk.xml:3-13`）；`historical_figure` 与 `unit` 互指 `unit_id`/`hist_figure_id`（`df.history_figure.xml:1062`、`df.unit.xml:3001`）；`site.populace` 存未模拟人口（`df.site.xml:322`）；`unit.animal.population` 用 `world_population_ref` 指回生态种群（`df.unit.xml:2691-2697`）。
- **设计洞察**：模拟按“离屏/远距离抽象（数量+种族+基因池/需要）→ 接近/活跃时实例化完整对象”分级；`entity_influence_sheetst` 用位图表示实体区域影响力（`df.region.xml:549-558`）也是宏观代理。
- **可迁移模式**：`Population { race_counts: Vec<(RaceId,u32)>, gene_pool: ... }` + `spawn_unit(pop, site)`；`ArmyMember` 轻量结构；活跃集合/休眠集合分离、分块换出。
- **边界与代价**：抽象↔实例化的同步与“未模拟期间的变化”需手工规则；`[归纳]` 容易出现人口守恒/装备丢失类漏洞。
- **对自研落点**：WorldBox 式“村庄几千人”必须做人口直方图 + 按需实例化；为军队/商队/远征队做轻量代理对象，进入活跃区再生成完整单位。

---

### 精华 19：符号/地址与结构分离 + 多平台版本表

- **机制**：`symbols.xml`（6906 行）按 `symbol-table name='v0.53.17 win64 STEAM' os-type='windows'` 等分表，匹配键为 `<binary-timestamp value='0x6AEA05A1'/>` 或 `<md5-hash>`（`SYNTAX.rst:646-685`、`symbols.xml:126-128,3495,6893`）；表内有 1149 `global-address`、5605 `vtable-address`（`symbols.xml:145,311-313`）；`symbols_gen_windows.sh:35-60` 用 `pefile` 取时间戳、`df_misc/dump_df_globals.rb` 与 `scan_vtable.rb` 抽取；`match-vtables.pl:9-60,110-128` 校验 vtable 大小与参数大小；`new-release.pl:17-80` 计算 hash/时间戳并补丁。`codegen.pl:109-163` 生成的 `df::global::xxx` 与 `InitGlobals()` 在运行时绑定这些地址。
- **设计洞察**：结构定义描述“相对布局”，符号表描述“绝对地址”，两者变化频率不同（每次更新地址变、布局不一定变；或反之），分离后各自可独立更新与验证。
- **可迁移模式**：`SymbolTable { match_key, globals: Map<name, addr>, vtables: Map<name, addr> }`；启动时按二进制指纹选表；缺失符号显式报错。
- **边界与代价**：依赖外部逆向工具链（df_misc/metasm/Ruby/pefile）；表是快照，需随每次游戏更新维护。
- **对自研落点**：若自研有热更新/Mod 二进制或脚本 VM，可把“符号/入口表”和“数据结构定义”分文件、按版本指纹加载；普通游戏可简化为“配置表 + 数据 Schema 版本”。

---

### 精华 20：`tiletype` 697 项枚举 + 六属性表（渲染/物理元数据的数据化）

- **机制**：`tiletype` 为 `uint16_t` 枚举，697 个成员（`df.d_basics.xml:6146` 起，至 10997 附近）；顶部声明六个 `enum-attr`：`caption`（字符串）、`shape(tiletype_shape)`、`material(tiletype_material)`、`variant(tiletype_variant)`、`special(tiletype_special)`、`direction`（默认 `'--------'`）（`df.d_basics.xml:6146-6155`）；每个成员用 `<item-attr>` 赋值，如 `RampTop` 设 `caption='ramp top', shape='RAMP_TOP', material='AIR'`（`df.d_basics.xml:6160-6168`）。同类还有 `block_square_event_type`、`spoor_type/spoor_flag` 的嵌套枚举、`lever_target_type`（`df.game_v.xml:94-126`）。
- **设计洞察**：瓦片“是什么、长什么样、什么材质、朝哪”全部由 697 行数据表驱动；模拟侧读取 shape/material 属性做碰撞/渲染，无需知道具体 tiletype 编号；新增瓦片只改 XML 与查表。
- **可迁移模式**：`TileKind → { display_name, shape, material_class, variant, special, direction }` 属性表；位域只存 `u16 kind`；渲染器/物理/寻路共用属性查询。
- **边界与代价**：枚举项极多，手工维护易重复/冲突；字符串属性（caption）与枚举属性混合需要生成器支持多类型表（`Enum.pm:116-152`）；`direction` 用固定 8 字符串表示，非枚举。
- **对自研落点**：WorldBox 类地形也建议“瓦片类型 ID → 属性表”，把视觉/碰撞/可通行/声音/粒子参数数据化，便于 Mod 与平衡调整。

---

**精华汇总**：以上 20 条覆盖了 df-structures 的全部核心独特性：元语言与生成管线（1–4）、瓦片/位压缩与地图事件（5–6）、性能技巧（7–8）、ID 与引用（9–10）、冷热分离与宏观历史（11–12）、单位 AI 数据模型（13）、时间调度与任务/人口（14–16、18）、属性表与版本化工具链（17、19–20）。对自研 WorldBox-like，优先级最高的 6 条为：精华 1（单一定义源）、精华 5（分块位压缩）、精华 8（脏位惰性）、精华 9（ID 体系）、精华 13（需求/情绪/记忆分层）、精华 18（人口 LOD）。
