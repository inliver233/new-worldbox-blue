# Agent Note: 全局递增 ID + 规范向量二分 + cached_index 的对象定位体系

Status: implemented

## Problem

《矮人要塞》中单位、物品、建筑、任务、历史人物、历史事件、地点、神器等对象会互相引用，且对象数量巨大、创建销毁频繁、需要长期存档。若全部用裸指针互指，存档序列化/指针修复与悬挂指针处理代价高；若用哈希表按 ID 查找，每个对象都要维护哈希开销与迭代不稳定问题；若删除后复用 ID，旧引用会静默指向新对象。游戏需要一种“可序列化、稳定、查找快、删除安全”的统一对象标识与定位机制。

## Decision

仓库显示 DF 采用“每类独立单调递增 32 位 ID + 规范向量（`instance-vector`）+ 主键二分 + 查找缓存 + 全局 ID 水位 + 读档重设水位”的组合：

- **全局 ID 水位**：`df.game_v.xml:284-324` 列出 41 个全局 `*_next_id`（`item_next_id/unit_next_id/soul_next_id/entity_next_id/nemesis_next_id/artifact_next_id/job_next_id/.../divination_set_next_id`）；`world_data` 另有 `next_site_id/next_resource_pile_id/next_resource_allotment_id/next_breed_id/next_battlefield_id/next_region_weather_id`（`df.region.xml:763-768`），`worldgen` 有 `next_unit_chunk_id/next_unit_chunk_offset/next_art_image_chunk_id/...`（`df.world.xml:691-694`）。
- **规范实例向量与主键**：类型用 `instance-vector` 与 `key-field` 声明同一类实例的唯一规范向量和主键字段，例如 `unit`→`$global.world.units.all`+`id`（`df.unit.xml:2606`）、`item`→`$global.world.items.all`（`df.item.xml:459-460`）、`historical_entity`→`$global.world.entities.all`（`df.entity.xml:1406-1407`）、`historical_figure`→`$global.world.history.figures`（`df.history_figure.xml:1021`）、`history_event`→`$global.world.history.events`（`df.history_event.xml:153-154`）、`world_site`→`$global.world.world_data.sites`（`df.site.xml:306-307`）。统计共 94 处 `instance-vector`、77 处 `key-field`。
- **生成查找代码**：`StructType.pm:43-102` 生成 `get_vector()/get_vector_ptr()`、`binsearch_index(vec, key, exact)` 与 `find(id)`；有 `key-field` 时 `find` 调用 `binsearch_in_vector(*vec_, id_)`，无 `key-field` 时退化为下标访问；`binsearch_index` 在静态段实现为 `::binsearch_index(vec, &T::keyfield, key, exact)`。
- **缓存下标**：引用对象内缓存目标在向量中的下标，注释原文“lookup optimization, tries before binary search”（`df.reference.xml:368-372,422-426`）；历史人物链接 `entity_vector_idx`（`df.history_figure.xml:815`）、单位侧 `histfig_vector_idx`（`df.unit.xml:3096`）同理。
- **复合键**：`(race,caste)` 等用 `ref-target` + `aux-value` 表达（`df.unit.xml:2652`、`df.history_figure.xml:1026`）。
- **删除与稳定**：`world_history.deleted_hfid` 与 `do_not_remove_from_vector`（`df.history.xml:304,306`）；单位清理标志 `cleanup_1/2/3/4`（`df.unit.xml:1377-1379,1392-1393`）；`job_posting_flag.dead` 与“bad if dead flag is set”（`df.job.xml:1775-1781`）；`wilderpop_flag.already_removed`（`df.wilderpop.xml:5`）。
- **存档水位恢复**：`region_headerst.last_id` 保存 40+ 类对象的 `max_*_id`，注释“when loading, DF sets *_next_id to these fields plus 1”（`df.region.xml:485-527`）。

## Alternatives considered

- **裸指针互指 + 序列化时重建** — 最强论据是运行时解引用零开销、可表达任意多态目标（`specific_ref` 的某些联合成员仍用裸指针，`df.reference.xml:66-79`）。但大量长期引用需要持续双向维护、存档要重定位全部指针、悬挂指针难查；因此“持久引用”主要用 ID，指针仅用于强绑定/临时关系。
- **全局统一 ID 空间 + 哈希表索引** — 最强论据是查找 O(1)、不必维持向量有序。但 DF 采用每类独立 ID 空间与有序向量二分：省去哈希表内存与迭代不确定性，且 `cached_index` 已把热点查找降到 O(1)；故未采用统一哈希。
- **删除后回收 ID（空闲列表复用）** — 最强论据是减少 ID 空洞、节省位宽。但旧存档/旧事件中残留的引用会指向新对象，破坏历史一致性，因此采用单调不复用，并在 `world_history` 保留已删除槽位/记录 `deleted_hfid`。

## Consequences

- **收益**：跨对象引用可用紧凑整数持久化；`find(id)` 对数级查找 + `cached_index` 常数级热点；读档仅靠 `max+1` 恢复水位即可保证 ID 跨存档不复用。
- **代价与已知上限**：向量必须保持按主键有序（插入/删除需维护或延迟压缩）；ID 空间随历史单调膨胀且删除留空洞；ID 只在类型内唯一，解析引用必须带类型信息。若对象数量达到需要分片索引或 ID 溢出 32 位时，应重访此方案。

## Verification

可核对：`StructType.pm:59-69,87-97` 的生成代码；`df.unit.xml:2606`、`df.item.xml:459-460` 等的 `instance-vector`/`key-field` 声明；`df.region.xml:489-527` 的 `last_id` 注释；`df.game_v.xml:284-324` 的全局 `*_next_id`。本次仅静态核对，未运行游戏验证二分查找实现。
