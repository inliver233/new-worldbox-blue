# Agent Note: overmap 常驻完整 monster 对象（被否路线）

Status: rejected — 全图 OMT 数量下完整怪物对象的内存与全局键占用不可控，且离屏怪物无需逐 tick 精细状态，最终改为 horde_entity 代理与进入气泡时物化。

## Problem

overmap 需要表示“离屏但仍在活动的怪物/尸潮”，包括位置、移动目标、速度与能否生成回现实气泡。最直接的想法是：在 overmap 或全局表里放完整的 `monster` 对象，让它们与气泡内怪物共用同一套数据与逻辑。

## Proposal

在每个 overmap 的 `zg`/hordes 结构或全局容器中直接存储 `std::map<tripoint_abs_ms, monster>`，离屏怪物每个 tick 参与统一调度；进入现实气泡时无需复制状态，直接改挂到 `creature_tracker`。移动、追踪、速度都复用 `monster` 字段与算法。若一个 OMT 内有大量怪物，则每个怪物一个条目。

## Alternatives considered

1. **现状方案：轻量代理 `horde_entity` + 可选 `unique_ptr<monster> monster_data`**：仅在已物化时保存完整怪物，平时只存目的地、追踪强度、上次处理时间、移动力、类型 ID；在 overmap 间移动时只改节点，进入现实气泡时用 `g->place_critter_around` 重建并擦除代理（`src/horde_entity.h:18-45`、`src/overmap.cpp:1559-1658`）。代价是物化/反物化需补齐状态且会丢细节，但内存可控，符合“离屏只做宏观演化”的分层原则。最终采用此方案。
2. **完全不支持离屏怪物，离开气泡即删除**：实现最简单、无同步问题；但尸潮追踪、城市怪物群与玩家引怪都无法跨气泡存在，破坏沙盒的持续世界感。故否定。
3. **只在 OMT 粒度存怪物群计数与类型权重（早期 mongroup 方案）**：内存最省，`mongroup` 确实保存 `population`、`target`、`interest` 并按组刷新（`src/mongroup.h`）；但单个尸潮要有明确位置移动与追踪强度，且玩家接近时需要知道具体怪物构成。项目保留 `mongroup` 做群体刷怪，同时引入 horde 代理做定位追踪，故“纯计数”不足以替代代理。

## Risks

- `horde_map` 的嵌套 `unordered_map<tripoint_om_sm, unordered_map<tripoint_abs_ms, horde_entity>>` 以绝对坐标做第二层键，键体积偏大；`src/horde_map.h:29-33` 留有优化键体积的 TODO。
- 源码注释承认当前实现有内存压力与待优化项（`src/horde_entity.h:16-17,29-30,43`）；`overmap::move_hordes` 也留有未做节流、停顿与精细移动成本的 TODO（`src/overmap.cpp:1560-1601`）。
- 若未来要求离屏怪物逐 tick 完整状态（例如精确携带物品与伤势），`monster_data` 的存在会让内存压力回升，需要重新审视 LOD 边界。
