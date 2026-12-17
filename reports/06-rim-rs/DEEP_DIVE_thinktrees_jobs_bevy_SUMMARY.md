# 06-rim-rs 专项深挖摘要：Think Trees、Jobs 与 Bevy ECS

> 配套正文：`reports/06-rim-rs/DEEP_DIVE_thinktrees_jobs_bevy.md`（约 17,800 中文字；锚点 550+ 处已校验）。本摘要 ≤1500 字。

**总览**：rim-rs 的 AI/调度是引擎无关的“大 `Sim` 状态机”：每 Pawn 在哈希错开的 interval tick 上跑 XML 数据驱动行为树（ThinkTree），产出纯数据 `Job`（34 变体 `JobKind` + 阶段枚举）；`Sim::tick` 每 tick 顺序调用 19+ 个 `sim/*.rs` driver（`Option<JobEvent>` 短路）并在大 `match` 中落状态；多 Pawn 竞争靠声明式预留互斥，**无中央工作队列**。Bevy 0.19 仅在 `rimworld_app`：`SimState(pub Sim)` 一个 Resource + `FixedUpdate` 驱动 `tick()` + `SystemSet` 链路由输入 + 自绘 `UiFrame` 对象池 UI，零 Event/States。

## 十条核心发现

1. **ThinkTree 是只读"选择树"解释器**（`think.rs:222-575`）：Priority/Tagger/Subtree/SubtreesByTag/PrioritySorter/Conditional/ChancePerHour/JobGiver，无 running/success、无跨 tick 节点状态；每决策从根重求值；未实现类静默返回 None 落到兄弟（`_ => unsupported.insert; None`）；唯一持久化是 `mind.think_data`（`ChancePerHour` 每 2500 tick 冷却）与 `next_idle_is_wait`。
2. **`PrioritySorter` 是唯一权重选择器**（`think.rs:288-314, 645-662`）：子节点随机插入洗牌（消耗 n−1 次 RNG）后按权重取最大者求值、失败移出；权重：Food 9.5（`food.rs:20`）、Work 9.0/5.5/3.0/2.0 按时间表（`work.rs:177-187`）、Rest 8.0（`rest.rs:16`）、Joy 6.0–7.0（`recreation.rs:52-65`）；包装节点（Conditional 等）权重 0，在 sorter 下永不选中。
3. **`ChancePerHour_Constant` 的独立种子流**（`think.rs:358-392`）：`seed = hash(hash(hash(id_number, 169495093), abs_tick/2500), hash(save_key, 26504059))`，`push_state_seeded` 抽 MTB 后恢复主流，冷却只存 last-try tick——低频随机事件的可迁移范本。
4. **`giver_lists` + `try_issue_job` 调度公式**（`work.rs:129-173, 534-656`）：score = `naturalPriority + (4−priority)×100000`（稳定降序），emergency giver 仅当 `prio ≤ threshold` 进紧急表；调度按名单逐个 giver → `pawn_can_use` → 两阶段 `has_job_on_*`/`job_on_*` → 记住失败目标但 `priorityInType` 变化即停；`closest_thing_global` 中 `can_reach` 对每候选一次 A*（`work.rs:211-233`），region 请求先 BFS `MAX_REGIONS_BEFORE_GLOBAL=30`（`work.rs:486-526`）。
5. **`WorkSettings` 初始化**（`work.rs:57-115`）：全 0 → 按相关技能均值取前 6 个非 always_active 类型 + 所有 always_active 设 `DEFAULT_PRIORITY=3`；`effective()` 在非手动模式把所有启用 humanlike 类型压成 3（只余 `naturalPriority` 排序）。
6. **声明式预留三件套**（`reservation.rs:48-348`）：`ReservationManager`（Item/Cell/Ceiling/Floor/Pawn，`max_pawns`+`stack_count` 共享数值，`STACK_ALL=-1`，按 `(pawn, job_id)` 释放）、`DestinationManager`（站位行比 job 活得久）、`EnrouteManager`（在途材料）。抢占只来自玩家强制（`release_others_on` + `end_job(other)`）或躺醒时每 211 tick 的 `check_for_job_override`；无全局优先级队列。
7. **Job 与 driver 契约**：`Job{def, kind, forced, urgency, start_tick}` 纯数据可序列化；`start_job`（`sim.rs:1576-2000`）清理旧预留→按 `JobKind` 预留→仅六类 job 首段寻路→站定即跑瞬时 toil，失败等下一 interval 重想；`end_job` 成功后先撑 `Wait_MaintainPosture{1}`；driver 4 模式 A 到点工作 / B 取放运 / C 到达即做 / D 队列循环；`JobEvent` 51 变体。
8. **Bevy 0.19 拓扑**（`main.rs`、`ui/mod.rs:662-712`）：`FixedUpdate` 按 `SimSpeed.ticks_per_step`(1/3/6/15) 调 `tick()`；`Update` 顺序 `CameraInputSet → UiSet::{Begin,Widgets(11 个 chain),End} → DesignatePlugin → DesignatorSet → SelectSet → InteractSet`；`UiSet::End` 的 `end_frame` 抹掉落在 UI 的点击；`CameraIntent`/`PointerClicks` 设备无关；`--play` 脚本与合成点击走同一输入入口；`UiFrame`+`PoolBox/PoolText` 对象池 + `set_if_neq`。
9. **可测试性四层**：149 headless 单测（RNG 位级、hash 118/269/419/569 对齐、.NET 排序与 4 叉堆复刻）+ 83 `real_*`（真实 Defs，无安装 skip）+ 95 `differential_*`（重放原游戏 trace，trace 不入库则 skip）+ `--play` 脚本截图；但 CI 无本地 trace 时大量静默跳过。
10. **存档与随机数**：`serde_json` 的 `SaveGame`（`SAVE_VERSION=1`、16 表 defName 的 FNV-1a 指纹、`DefId` 存表下标、`#[serde(default)]` 无迁移函数）；派生（path_grid/regions/light）load 重建，`forget_unsaved_state` 保证存后=读后；RNG 为 counter-based MurmurHash3 `(seed, iterations)`，抽签次数即语义，但未建模系统使真实运行与原游戏随机流错位（`docs/status.md:72`）。

## 避坑要点（详见正文 §6.4）

- `DefId<T>` 是表下标，跨 Def 数据/Mod/版本即失效；指纹不含字段值。
- 相机 LOD 每帧写 `Pawn.update_rate`（`view.rs:154-182`），使带渲染运行结果依赖窗口/缩放；对拍测试默认 rate 15。
- 线性扫描/每候选 A*/每次地形变更全量重建 PathGrid（`sim.rs:3202-3214`）；`think_for` 每次重建十余个候选 Vec。
- 源码注释与代码会漂移（`construction.rs:542-543` 称 XP 未学，`:566-569` 已学），不能只信 `COMPATIBILITY TODO`（全仓 308 处）。
- `HashMap` 默认随机 hasher + 共享 `Rand` 顺序敏感；查询与提交 RNG 流应隔离。

## 关键源码路径

- `crates/rimworld_sim/src/think.rs:222-575` — ThinkTree 解释器；`think.rs:832-1020` — `work_giver_for` 类名分发
- `crates/rimworld_sim/src/work.rs:37-173, 257-656` — 优先级/列表/WorkGiver 契约/调度器
- `crates/rimworld_sim/src/reservation.rs:27-348` — 预留与站位
- `crates/rimworld_sim/src/sim.rs:729-882`（`tick`）、`:1356-1460`（interval）、`:1488-2000`（job 生命周期）、`:3475-3723`（`think_for`）、`:3860-4258`（driver 与移动）
- `crates/rimworld_sim/src/job.rs:53-282, 521-618` — `JobKind` 与 `JobDefs`
- `crates/rimworld_sim/src/sim/orders.rs:94-200` — 浮菜单 Prioritize 查询/夺取
- `crates/rimworld_app/src/main.rs:106-242`、`ui/mod.rs:662-712, 896-960`、`camera.rs:37-266` — Bevy 装配与输入意图
- `crates/rimworld_sim/src/sim/save.rs:40-255`、`rand.rs:29-229` — 存档与 RNG
