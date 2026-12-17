# DEEP_DIVE_traffic_planning_actor 摘要（Citybound 交通 / 声明式规划 / kay Actor）

本专项基于对 `repos/19-citybound/` 50+ 核心源码文件的全文精读与 44 个 `kay_auto.rs`（6,378 行）的统计，覆盖七个专题：交通微观模拟、声明式规划、kay Actor 运行时、landmark 路由与 Trip、客户端程序化建筑与 KnownState 同步、mmap 持久化与热重载、字段表/迁移设计/避坑清单/对主报告的校正。全文约 1.7 万中文字，全部结论带 `路径:行号` 锚点，对仓库外 crate（`kay`/`compact`）语义的判断均标 `[推断]`。一句话结论：Citybound 用「车道 Actor + 车内值数组 + IDM + 相位错峰」支撑单线程微交通，用「内容哈希原型 + 空间格差分 + 三阶段动作组施工」实现声明式规划，用「编译期代码生成的单线程消息运行时」把服务端与 WASM 客户端统一为 Actor 系统；其「YAML 规则树」只用于建筑外观，不参与规划推导。同时确认 30 余处可验证缺陷与前端漂移，并给出面向自研 WorldBox-like 的 Must/Should/Nice 迁移设计与 34 条避坑项。

## 10 条核心发现

1. **车=值、路=宿主 Actor**：车只是车道 `CVec<LaneCar>` 里的值，`Lane`/`SwitchLane` 才是 Actor；进车按 `position` 线性排序插入，交接时用 `next_hop_interaction: Option<u8>` 与 `offset` 维持位置连续（`cb_simulation/src/transport/microtraffic/mod.rs:79-109, 155-222`）。
2. **IDM 与相位错峰**：`s0=4、a=b=0.4、delta=4、max_decel=-5`，安全时距 T 取 2/3/2/1，`dt÷6` 人为慢放；跟驰与寻路按 `ticks % 10 == instance_id % 10`，跨车道障碍物推送提前一 tick 用 `(ticks+1) % 10 == partner % 10`（`microtraffic/mod.rs:44, 151-152, 254-255, 448-450`；`intelligent_acceleration.rs:3-35`）。
3. **信号配时**：`timings[(ticks/30) % len]`，每槽 30 tick＝10 模拟秒；相位绿灯时长＝该相位所含连接车道原型数（非固定），且 `yellow_to_green/yellow_to_red` 只写不读（`transport_planning/intersection_connections.rs:352`；`microtraffic/mod.rs:257-284`）。
4. **规划不做增量推导**：`calculate_result` 每次全量重算三步纯函数；增量只存在于 `PrototypesSpatialGrid`（100m 格、content_hash、有序成员归并 diff）与 `KnownState` 差分；而客户端每帧上传的是 clone 的整张网格（`cb_planning/src/lib.rs:424-477, 570-608`；`cb_simulation/src/planning/mod.rs:19-27`）。
5. **施工屏障与预览**：动作组固定 Destruct→Morph→Construct，等 `pending_constructables` 清空才进下一组且无超时；`Lane/SwitchLane::morph` 是空操作；`corresponding_action` 把 Morph 记在新 id 上，导致客户端预览对 Morph 不显示（`cb_planning/src/construction/mod.rs:136-160`；`cb_planning/src/lib.rs:664-670, 710-743`）。
6. **kay 运行时**：每个 crate 的 `build.rs` 调 `kay_codegen::scan_and_generate("src")` 生成 `kay_auto.rs`；`Fate::Die` 回收实例；`Time::progress` 每帧循环 `speed`（0~32）次跨节点 tick 广播；`wake_up_in(Ticks(k))` 实为 k+1 tick 后醒；WASM 侧由 `static mut SYSTEM` 驱动（`cb_time/src/actors/mod.rs:35-67`；`cb_browser_ui/src/lib.rs:37-38`）。
7. **路由与 Trip**：地标需 ≥3 前驱且非路口车道；`on_routes` 只收地标、≤3 跳或同地标；`learned_from` 来源撤销 + 15 相位防抖。`Trip` 7 种结局、无超时，结束即 `Fate::Die`；`TripCreator` 用 `thread_rng` 洗牌两两配对（`transport/pathfinding/mod.rs:37-171, 350-352`；`pathfinding/trip/mod.rs:32-41, 220-238`）。
8. **客户端建筑与热重载**：仅 `FamilyHouse` 走 YAML 规则树，其余 5 风格硬编码；`seed((lot.original_lot_id, ident))` 确定性且共享 ident 产生联动（栅栏缺口=铺装起点）。`ConfigFileWatcher` 解析失败 `expect` 崩模拟、删除条目不广播 `None`、每次配置变更触发全城建筑重建（`land_use/buildings/architecture/mod.rs:99-360`；`cb_util/src/config_manager/mod.rs:47-57, 102-113`）。
9. **持久化**：`ActorSystem::new_mmap_persisted` + 全 Actor `derive(Compact)`；`External<T>` 隔离浏览器 UI 与文件监听状态；`__cb_version.txt` 只警告不迁移；`Log` 无界增长（`cb_server/main.rs:37-61`；`cb_util/src/log/mod.rs:21-26`）。
10. **高风险缺陷**：WASM 缺 `move_gesture_point/insert_control_point/split_gesture/set_n_lanes`；`Log::get_after` usize 下溢致日志不返回；`Lane::destruct` 丢弃 `Fate::Die`；拆路 `disconnect` 清空邻居车道全部车；`PlanManager::implement` 失败丢项目；经济估时 `ASSUMED_AVG_SPEED=10` 对 8 m/s＋÷6 偏乐观约 7.5 倍；另有 Household 衰减时钟快 3 倍、`top_problems` 升序截断、`and_then` 重复推 `step_id`、`update_for` 漏判等（详见主文件 §7.4）。

> 说明：未改动主报告与 `EXTRA_INDEX.md`（后者应由主进程登记）；未创建 `notes_probe` 记录（可选项）。主文件：`reports/19-citybound/DEEP_DIVE_traffic_planning_actor.md`。
