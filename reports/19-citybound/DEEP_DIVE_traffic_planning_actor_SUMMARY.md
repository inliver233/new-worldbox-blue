# DEEP_DIVE_traffic_planning_actor 摘要（Citybound 交通 / 声明式规划 / kay Actor）

本专项基于对 `repos/19-citybound/` 50+ 核心源文件的全文精读与 44 个 `kay_auto.rs`（6,378 行）统计，覆盖：①交通微观模拟；②声明式规划；③kay Actor 运行时；④landmark 路由与 Trip；⑤客户端程序化建筑、KnownState 同步与 WASM UI；⑥mmap 持久化与热重载；⑦字段表、迁移设计、避坑清单、对主报告的校正（详见主文件 `DEEP_DIVE_traffic_planning_actor.md`，约 1.7 万中文字）。核心结论：车是车道 Actor 内的值数组（`CVec<LaneCar>`）；IDM 参数 `s0=4/a=b=0.4/δ=4/v0=8 m/s`；跟驰、寻路、障碍物推送按 `instance_id % 10` 与 `(ticks+1) % 10` 相位错峰；信号绿灯时长 = 相位内连接车道数 × 10 模拟秒且无黄灯。规划是 Rust 三阶段纯函数管线，「YAML 规则树」只驱动 `FamilyHouse` 建筑外观；原型 ID 为内容哈希，差分靠 100m 空间格。kay 是编译期代码生成 + 单线程消息队列，全部时序由 `Temporal` 广播与 `Sleeper` 唤醒驱动。另确认 30+ 处可验证缺陷/漂移，并给出面向自研 WorldBox-like 的 Must/Should/Nice 设计与 34 条避坑项。

## 10 条核心发现

1. **车=值、路=宿主 Actor**：车只是 `CVec<LaneCar>` 值；`Lane`/`SwitchLane` 才是 Actor。进车按 `position` 线性排序插入，交接时以 `next_hop_interaction` 下标 + `offset` 保持位置连续。
2. **IDM 与相位错峰**：`a=b=0.4、s0=4、delta=4、max_decel=-5`，安全时距 T=2/3/2/1；`dt÷6` 人为慢放。跟驰与寻路按 `ticks % 10 == instance_id % 10`，障碍物推送用 `(ticks+1) % 10 == partner % 10`。
3. **信号配时**：`timings[(ticks/30) % len]`，每槽 30 tick=10 模拟秒；相位时长=该相位连接车道原型数（非固定）；`yellow_to_green/yellow_to_red` 只写不读。
4. **规划不增量**：`calculate_result` 每步全量重算；增量只在 `PrototypesSpatialGrid`（100m 格、content_hash、归并 diff）与 `KnownState` 差分；而 `KnownPlanResultState` 每帧 clone 整张网格上传。
5. **施工屏障与预览**：动作组固定 Destruct→Morph→Construct，`pending_constructables` 清空才进下一组且无超时；`Lane/SwitchLane::morph` 是空操作；`corresponding_action` 对 Morph 按新 id 匹配导致预览对 Morph 不显示。
6. **kay 运行时**：每 crate `build.rs` 调 `kay_codegen::scan_and_generate("src")` 生成 `kay_auto.rs`；`Fate::Die` 回收实例；`Time::progress` 每帧循环 `speed`（0~32）次全局 tick 广播；`wake_up_in(Ticks(k))` 实为 k+1 tick 后醒；`static mut SYSTEM` 驱动 WASM 主线程。
7. **路由与 Trip**：地标车道需 ≥3 前驱且非路口；`on_routes` 只收地标、≤3 跳或同地标路由；`learned_from` 来源撤销 + 15 相位防抖。`Trip` 7 种 `TripFate`、无超时；失败/到达即 `Fate::Die`；`TripCreator` 用 `thread_rng` 洗牌两两配对。
8. **客户端建筑与热重载**：仅 `FamilyHouse` 走 YAML 规则树，其余 5 风格硬编码；`seed((lot.original_lot_id, ident))` 确定性且共享 ident 产生联动（栅栏缺口=铺装起点）。`ConfigFileWatcher` 解析失败 `expect` 崩模拟、删除条目不广播 `None`、每次变更触发全城重建。
9. **持久化**：`ActorSystem::new_mmap_persisted` + 全 Actor `derive(Compact)`；`External<T>` 隔离浏览器 UI 与文件监听状态；`__cb_version.txt` 只警告不迁移；`Log` 无界增长。
10. **高风险缺陷**：WASM 缺 `move_gesture_point/insert_control_point/split_gesture/set_n_lanes` 四个导出；`Log::get_after` usize 下溢致日志不返回；`Lane::destruct` 丢弃 `Fate::Die`；拆路 `disconnect` 会清空邻居车道全部车；`PlanManager::implement` 失败丢项目；经济估时 `ASSUMED_AVG_SPEED=10` 对 8 m/s+÷6 偏乐观约 7.5 倍；`Household` 衰减时钟偏快 3 倍、`top_problems` 升序取最小、`and_then` 重复推 `step_id`、`update_for` 重复判断。

> 说明：`kay`/`compact` 外部 crate 源码不在仓库，涉及内部语义的判断均已在主文件标 `[推断]`；未改动主报告与 `EXTRA_INDEX.md`。
