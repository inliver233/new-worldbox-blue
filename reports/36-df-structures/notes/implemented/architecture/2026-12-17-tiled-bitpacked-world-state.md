# Agent Note: 用 16×16 分块 + 32 位位域承载瓦片状态

Status: implemented

## Problem

《矮人要塞》的局部地图需要同时记录每格的瓦片类型、液体数量与类型、挖掘/平滑指派、生物群系、温度、光照、寻路代价、占用（建筑/单位/物品/轨道）等大量字段。若每格用一个常规结构体保存所有状态，数百格立方体（含多层与大量地块）会导致内存与缓存压力迅速膨胀，且每 tick 大量字段其实很少变化。DF 需要一种既紧凑又能按块批量处理、且便于延迟重算的地图状态布局。

## Decision

仓库描述的地图状态采用“固定 16×16 水平分块 + 多张平行二维数组 + 位域压缩 + 块级脏位”的组合：

- **分块尺寸固定**：每个 `map_block` 的所有平面字段都是 16×16 嵌套 `static-array`（`df.block.xml:256-325`）；列级信息在 `map_block_column`，其中 `cave_columns` 也算 16×16 链表头、`elevation[16][16]` 初值 100（`df.block.xml:387-418`）。`map_block` 以 `stl-vector<map_block*>` 全体保存，并由三维 `block_index` 指针数组索引，配 `x_count_block/y_count_block/z_count_block` 与 `x_count/y_count/z_count`（`df.world.xml:572-602`）。
- **单格状态分为多张定长平面表**：`tiletype(u16)`、`designation(u32)`、`occupancy(u32)`、`fog_of_war(u8)`、`path_cost(i32)`、`path_tag(u16)`、`walkable(i32)`、`map_edge_distance(i16)`、`temperature_1/2(u16)`、`lighting(u16)`、`liquid_flow(u16)`（`df.block.xml:256-321`）。
- **位域压缩**：`tile_designation` 在 32 位内编码 `flow_size:3, pile:1, dig:3, smooth:2, hidden:1, geolayer_index:4, light:1, subterranean:1, outside:1, biome:4, liquid_type:1, water_table:1, rained:1, traffic:2, flow_forbid:1, liquid_static:1, feature_local:1, feature_global:1, water_stagnant:1, water_salt:1`（`df.d_basics.xml:10998-11024`）；`tile_occupancy` 编码 `building:3, unit:1, unit_grounded:1, item:1, edge_flow_in:1, moss:1, arrow_color:4, ...`（`df.d_basics.xml:11048-11077`）；`tile_liquid_flow` 为 16 位（`temp_flow_timer:3, temp_dir:3, perm_flow_dir:4, sink_dist:6`，`df.d_basics.xml:11090-11095`）。部分位段按模式复用（冒险模式下 `dig`/`smooth` 表示视线与记忆，`df.d_basics.xml:11001-11002`）。
- **块级脏位**：`block_flags` 记录 `designated/update_temperature/update_liquid/update_liquid_twice/repath_on_freeze/repath_on_melt/has_aquifer/...`（`df.block.xml:2-24`）；温度跨 10000 时置 `reindex_pathfinding`（`df.block.xml:8-11`、`df.world.xml:717`）。
- **块内事件层独立于块字段**：矿物/冻结液体/溅射/草/足迹/世界建筑/挖掘优先级是 `block_square_event` 子类，存在 `block_events` 指针向量中，多个子类用 16×16 平面表（`df.block.xml:38-211`）；区域覆盖用 16×16 `tile_bitmask`（16 个 `uint16_t`，`df.dfhack.xml:14-21`）与侵入式链表 `block_burrow`（`df.block.xml:213-226`）。
- **寻路辅助直接在块上**：`path_cost` 注释“256*cost for straight, 362*cost for diagonal”，`path_tag` 为递增代次，`walkable` 同非零值表示可行走连通，`map_edge_distance` 边缘为 1、每 10 格 +1（`df.block.xml:276-299`）。

## Alternatives considered

- **每格一个完整 AoS 结构体（含所有状态）** — 最强论据是访问单格时缓存局部性好、字段聚合直观。但designation/occupancy/温度等 16×16 平面表本身已是对单格结构的拆列；AoS 会把大量很少同时访问的字段挤在一起、增大单块体积并让“只更新温度”这类操作触碰无关缓存行，故未采用。
- **动态稀疏格子表（只存非默认格）** — 最强论据是空旷地图内存极省。但模拟大部分时间是密集访问与洪泛（寻路、温度、液体），稀疏结构带来哈希/层级开销与遍历成本，故采用固定 16×16 稠密数组 + 位压缩。
- **把事件层直接并入 `map_block` 字段** — 最强论据是读取简单无需虚表解引用。但事件种类多且每块可能没有，固定字段会浪费大量空间；因此拆为 `stl-vector<block_square_event*>` 多态向量（`df.block.xml:231`）。

## Consequences

- **收益**：每格核心可变态压到 `tiletype(2)+designation(4)+occupancy(4)=10 B`，加上温度/光照/液体流动仍远小于通用结构体；16×16 块让寻路洪泛与温度更新天然按块批处理；8 个以上的定长堆/上下文容器（如 `open_list 80000`、`unit_context_block 200`）与之配合，热路径减少动态分配（`df.world.xml:183-194`、`df.unit.xml:3155-3158`）。
- **代价与已知上限**：位段复用（冒险模式语义）使可读性下降；位布局变化影响所有读写方，需要 codegen 与 CI 尺寸 diff 兜底（`check-type-sizes.yml`）；`block_flags` 与大量 `calculated_*`/`cleanup_*` 标志存在于各对象上，漏清位会产生隐蔽 bug。当单格需要超过 32 位的新状态或块尺寸改变时需重审此决定。

## Verification

可核对源码：`df.block.xml:228-326` 给出 `map_block` 全部 16×16 数组；`df.d_basics.xml:10998-11095` 给出三个位域；`df.block.xml:2-24` 给出块级脏位；`df.world.xml:183-194` 给出 80,000 堆。本次未运行游戏验证实际大小与性能。
