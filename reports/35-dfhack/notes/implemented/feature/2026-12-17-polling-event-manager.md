# Agent Note: 对闭源模拟器用“高水位 + 快照差分”的轮询事件管理器推导事件

Status: implemented

## Problem

Dwarf Fortress 不向 DFHack 推送“单位死亡”“工作完成”“物品被创造”等事件；插件与 Lua 脚本却需要这些事件来实现自动管理、Mod 触发与统计。DF 又在同一 tick 内直接删除已完成的任务对象（如 HarvestPlants 的工作），且工作有“计时器归零完成”和“对象消失”两种结束方式。若每个工具自行扫描世界，既重复又容易在同一帧集中开销。

## Decision

`DFHack::EventManager` 在一个统一的每帧入口 `EventManager::manageEvents`（由 `Core::onUpdate` 第一顺位调用，`library/Core.cpp:1680`）中，按 `EventType` 分派到各自的 `manage*Event` 轮询函数（`library/modules/EventManager.cpp:146-217`、`427-460`）。事件类型定义在 `library/include/modules/EventManager.h:27-47`，共 15 类（TICK、JOB_INITIATED/STARTED/COMPLETED、UNIT_NEW_ACTIVE、UNIT_DEATH、ITEM_CREATED、BUILDING、CONSTRUCTION、SYNDROME、INVASION、INVENTORY_CHANGE、REPORT、UNIT_ATTACK、UNLOAD、INTERACTION）。

各事件共享几项机制：`SC_MAP_LOADED` 时记录高水位与基线集合（`*item_next_id`、`*building_next_id`、`*job_next_id`、`invasions.next_id`、活跃单位、病症最大起始时间、末条 report id），`SC_MAP_UNLOADED` 时清空（`EventManager.cpp:316-426`）；非 TICK 事件按监听者 `freq` 的最小值节流（`440-456`）；TICK 事件用 `multimap<int32_t, EventHandler> tickQueue` 按绝对帧号触发（`66`、`82-100`、`463-490`）。具体推导：

- 新任务/开始：`job_next_id` 高水位 + `posting_index == -1` 判定有工人（`492-554`）。
- 任务完成：保存 `seenJobs` 克隆快照与 `prevJobs/nowJobs` 有序向量，按 id 归并；`completion_timer == 0` 或“动作驱动任务”的 `unit_action_type::Job` 计时器在间隔内可能归零即判完成；`repeat` 任务用计时器 0→-1 识别（`557-780`）。
- 单位死亡/新活跃、物品创建、病症、入侵、报告、攻击、交互：分别通过集合差、高水位 + `binsearch_index` 或报告列表增量与文本解析实现（`795-1560`）。

对外的 Lua 桥由 `plugins/eventful.cpp:80-120` 把事件签名注册为 Lua 事件（`DEFINE_LUA_EVENT_NH_*`、`DFHACK_PLUGIN_LUA_EVENTS`），`plugins/lua/eventful.lua:152-170` 维护 `TICK..INTERACTION` 的 `eventType` 映射。

## Alternatives considered

- **在 DF 的具体完成/创建代码处逐一插入虚方法或二进制钩子** — 最强论据是事件精确、无扫描开销；但这类“瞬时事件”分散在大量闭源函数中且常被内联，版本迁移成本高，还需处理 DF 在同一 tick 删除对象导致钩子拿不到对象的问题；项目选择轮询以换取单一实现点与版本韧性 [归纳]。
- **要求每个 Mod/插件自己定时扫描世界** — 无需维护中心事件表；但每个工具重复遍历相同列表，且各工具周期叠加造成卡顿（项目在 `plugins/examples/persistent_per_save_example.cpp:68-78` 专门建议用互不相同的质数 `CYCLE_TICKS` 错峰，正说明重复扫描的代价）。
- **只挂钩 `job_handler::cancel_job` 虚方法** — 实现简单（`library/xml/df.job.xml:1806` 有该虚方法）；但只能捕获取消路径，无法覆盖正常完成与重复任务。

## Consequences

- **收益**：所有插件共享一份轮询结果与节流；未注册监听者的事件类型直接跳过（`EventManager.cpp:443-446`）；增量高水位与二分定位避免全量扫描；Lua 侧用统一事件表即可订阅。
- **代价与已知上限**：事件有至多一个 `freq` 间隔的延迟；快照集合（`seenJobs`、`equipmentLog`、`activeUnits` 等）占内存并需清理策略（`774-787`）；“完成”判定带启发式，重复任务恰在特定时刻被取消可能误报（`760`），文本解析交互可能歧义（`1431-1449`），存在 `TODO: consider checking item creation / experience gain just in case`（`555`）；枚举顺序与 Lua 数组强耦合（`EventManager.h:27-30`）。重访信号：若自研引擎内核可直接发出结构化事件，不应移植这一层。
