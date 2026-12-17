# Agent Note: 以频率分桶的轮转时间片与“索引集合”代替全图扫描

Status: implemented

## Problem

气泡内有 121×21 个 submap，其中物品、字段、陷阱、活动物品在绝大多数格子为空，但在 `data/json` 有 10,476 个物品类型的规模下，玩家营地或城镇附近可能堆叠数千件会腐烂的食物、尸体、带充能或发光的物品。每回合遍历所有物品检查腐烂、遍历所有格子处理火焰/烟雾字段、遍历所有子图找车辆，代价与气泡大小而非内容量成正比；而不同物品需要的时间精度相差 3 个数量级（激活物品每回合、食物每 600 回合）。

## Decision

- **活动物品按 `processing_speed` 分桶并轮转**：`active_item_cache` 用 `unordered_map<int, list<item_reference>> active_items` 按 `item::processing_speed()` 分桶（`src/active_item_cache.h:56-58`）；`item::processing_speed()` 对尸体与可食用物返回 `10_minutes` 对应回合数（600），对激活/虚幻/潮湿/有链接/放射激活/遗物充能/枪管积碳/EMP 故障返回 1，其余 `NO_PROCESSING=10000`（`src/item.cpp:4225-4241`、`src/item.h:1750`）。`get_for_processing()` 对每桶取 `size()/speed` 条（`num_to_process` 从商递减到 0 即停，至少一条），并把本轮取过的元素 `splice` 到队尾（`src/active_item_cache.cpp:115-142`）。`add()` 递归进入所有标准口袋，记录 `pocket_chain` 供 `spoil_multiplier/insulation/has_watertight_container` 使用，并以 `active_items_index`（`item*` → `safe_reference<item>`）去重（`:45-89`）。
- **处理入口先按索引集合裁剪**：`map::process_items` 先只对 `level_cache::vehicle_list` 所在 submap 调 `process_items_in_vehicles`，再只遍历 `submaps_with_active_items` 中仍在气泡内的 submap（`src/map_items.cpp:1102-1140`）；处理时对每个 submap 取 `get_for_processing()` 的**副本**，副作用新增的物品本轮忽略、已销毁的引用跳过（`:1148-1166`）。
- **字段用 submap 级位 + 计数**：`submap::field_count` 记录字段条目总数，`level_cache::field_cache` 是 `bitset<121>` 标记哪些 submap 有字段，`process_fields` 只对置位 submap 调 `process_fields_in_submap`，处理完 `field_count==0` 就把位清零（`src/map_field.cpp:164-184`、`src/submap.h:310`、`src/level_cache.h:104`）。submap 内仍先跳过 `displayed_field_type()` 为空的格，避免构造 `field` 迭代器（`src/map_field.cpp:470-476`）。
- **陷阱与发射源在加载/actualize 时建好位置向量**：`map::traplocs`（按陷阱类型分桶的 `vector<vector<tripoint_bub_ms>>`）、`field_furn_locs`、`field_ter_locs` 在 `actualize` 扫 12×12 格时收集（`src/map.h:2379-2387`、`src/map.cpp:1277-1297`）。

## Alternatives considered

1. **事件优先队列（按下次到期时间 `priority_queue`）**：最强论据是精度完全准确、不会出现“最多晚 600 回合才腐烂”；对“每件物品有明确下次到期时刻”的场景是最优结构。否定原因是物品速度会随状态改变（拿起、放入冰箱、点燃、装上电池），且处理可能销毁自身或所在容器、产生新物品，需要可靠的可变句柄与重复入队去重；`safe_reference` 失效后堆顶清理与重排的簿记成本让作者选择了固定频率轮转（`src/active_item_cache.h:62` 注释明确依赖 `processing_speed` 为常量）。
2. **每回合遍历所有已加载 submap 的物品与字段**：实现最短，没有索引同步问题。否定原因：121×21×144 ≈ 36.6 万格每回合至少取一次 `get_field/get_items`，在空图上也付整格成本；`field_cache` 与 `submaps_with_active_items` 正是为消除这部分空转。
3. **把活动物品列表挂在 `map` 上维护全局单表**：论据是省去“按 submap 收集”的步骤。否定原因是活动物品天然随 submap 移动/卸载/保存，挂在 submap 上可直接随 `shift`/`saven`/`submap::rotate` 一起迁移（`src/submap.cpp:252, 346`、`src/map.cpp:1195-1197`）。

## Consequences

收益：每回合物品处理量与“需要处理的物品数 ÷ 其频率”成正比；空图上的字段与物品成本近似为遍历两个 `bitset<121>` 加一个 `std::set`；随 submap 移动的 `item_reference` 只需 `subtract_locations/rotate_locations/mirror` 批量更新坐标（`src/active_item_cache.cpp:154-180`）。

代价与边界：食物腐败按 10 分钟粒度、激活物品按回合粒度，中间状态不可见；过期引用要到下次轮到它时才被清理；`safe_reference` 在物品被销毁后的失效检测使得 `get_for_processing` 必须逐条判空；`submaps_with_active_items` 是 `std::set<tripoint_abs_sm>`，大范围地图每回合按绝对坐标查表并 `erase` 已清空的子图（`src/map_items.cpp:1125-1140`）。`field_count` 的增减由每个字段增删点手动维护，注释中可见“later by the field processing, which will also adjust field_count accordingly”（`src/map_field.cpp:1473`）。

重访信号：若需要秒级精度的冷却/烹饪计时，或大量物品同时改变速度，改为带版本号的到期时间最小堆；若 `submaps_with_active_items` 的 `std::set` 迭代在数千子图时成为热点，换 `flat_set` 或 hash 集合。
