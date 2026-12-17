# Agent Note: 服务端权威模拟 + 浏览器 WASM 同构 UI Actor + 基于 KnownState 的增量同步

Status: implemented

## Problem

城市模拟进程与浏览器渲染分离后，存在三个现实约束：浏览器端无法承受把完整模拟世界再跑一遍；服务端不应为每种视图计算并发送渲染网格；用户拖拽规划时需要连续预览与大量实时几何，不能每帧整包同步；同时浏览器崩溃或刷新不应影响模拟继续运行。需要一个明确的状态归属与同步协议。

## Decision

Citybound 采用"服务端是唯一模拟所有者、浏览器是另一 kay 节点上的 UI Actor"的结构：

- **同一套 crate 两端编译**：服务端 `cb_server/main.rs:51-61` 用 `ActorSystem::new_mmap_persisted(Networking::new(0, [bind_sim, "ws-client"], batch_msg_bytes, ok_turn_dist, skip_ratio), &city_folder, ...)` 创建节点 0 并调用 `cb_simulation::setup_common` 与 `spawn_for_server`（`cb_server/main.rs:64-73`；`cb_simulation/src/lib.rs:33-58`）。浏览器 WASM `cb_browser_ui/src/lib.rs:66-72` 以节点 1 创建 `ActorSystem`，读取 `window.cbNetworkSettings` 后同样调用 `setup_common`，再注册并 spawn 仅在浏览器存在的 `Browser*UI` Actor（`cb_browser_ui/src/lib.rs:74-96`）。浏览器并不调用 `spawn_for_server`，因此 `Time`、`PlanManager`、`Market`、`Lane` 等模拟根 Actor 只存在于服务端。
- **UI trait 作为下行事件通道**：模拟侧定义 `TransportUI`、`LandUseUI`、`VegetationUI`、`HouseholdUI`、`TimeUI`、`PlanningUI`、`LogRecipient` 等 trait（如 `cb_simulation/src/transport/ui/mod.rs:20-38`、`cb_simulation/src/land_use/ui/mod.rs:7-26`）；服务端各模块 `setup` 只注册 trait 与消息类型（`cb_simulation/src/transport/ui/mod.rs:184-186`），实现者 `Browser*UI` 在浏览器注册（如 `cb_browser_ui/src/transport_browser/mod.rs:244-251`）。模拟侧状态变化时用 `XxxUIID::global_broadcast(world).on_...(...)` 广播（如 `cb_simulation/src/transport/ui/mod.rs:151-182`、`cb_simulation/src/land_use/buildings/rendering/mod.rs:18-36`）。
- **上行命令走 JS 导出函数 + `global_first`**：TSX 通过 `window.cbRustBrowser` 调用 WASM 导出函数（`cb_browser_ui/src/citybound.tsx:122-123, 233`；`cb_browser_ui/src/planning_browser/GestureCanvas.tsx:16-35`），导出函数直接对 `CBPlanManagerID::global_first(world)`、`TimeID::global_first(world)`、`LaneID::global_broadcast(world)` 发消息（`cb_browser_ui/src/planning_browser/mod.rs:21-135`、`cb_browser_ui/src/time_browser/mod.rs:12-17`、`cb_browser_ui/src/debug/mod.rs:62-69`）。
- **应用程序级增量协议**：规划预览不发送全量状态，浏览器每次携带 `KnownHistoryState`/`KnownProjectState`/`KnownPlanResultState`，服务端分别用 `PlanHistory::update_for`（首个分歧步骤索引 `zip().take_while().count()`）、`Project::update_for`（比较末位 undoable / 首位 redoable / ongoing 的 `step_id`，返回 `None`/`ChangedOngoing`/`ChangedCompletely`）、`PlanResult::update_for`（`PrototypesSpatialGrid::difference`）返回最小增量（`cb_planning/src/lib.rs:146-228, 290-328, 570-608`）。`BrowserPlanningUI` 维护 `master_plan`/`projects`/`result_preview`/`actions_preview` 并以 `awaiting_preview_update` 保证同一时刻最多一个未决预览请求（`cb_browser_ui/src/planning_browser/mod.rs:157-172, 245-274`）。
- **客户端程序化几何**：服务端只向下行事件传语义数据——车道传 `LinePath` 与 `on_intersection` 标志（`cb_simulation/src/transport/ui/mod.rs:20-38`），建筑传 `id, lot: &Lot, households, style`（`cb_simulation/src/land_use/ui/mod.rs:8-17`），植被传 `PlantPrototype`（`cb_simulation/src/environment/vegetation/ui/mod.rs` 与 `cb_browser_ui/src/vegetation_browser/mod.rs:314-322`）。浏览器拿到后再调用共享的几何/网格函数生成 mesh：如 `BrowserLandUseUI::on_building_constructed` 调用 `build_building(lot, style, &self.architecture_rules, households, world)`（`cb_browser_ui/src/land_use_browser/mod.rs:68-136`），建筑规则经 `ConfigUser<ArchitectureRule>` 缓存并由服务端热重载广播（`cb_browser_ui/src/land_use_browser/mod.rs:47-63`；`cb_util/src/config_manager/mod.rs:33-57`）。
- **Rust→JS 数据通道**：所有渲染更新通过 stdweb `js!` 调用 `window.cbReactApp.boundSetState(oldState => update(oldState, {… "$set"/"$add"/"$unset" …}))`（immutability-helper 语法），网格顶点/索引与实例数组以 `TypedArray<f32>` 通过 `unsafe { slice::from_raw_parts }` 零拷贝展平后传入（`cb_browser_ui/src/browser_utils/mod.rs:7-42`；`cb_browser_ui/src/lib.rs:131-141`）。`on_frame` 由 `FrameListenerID::local_broadcast(world).on_frame(world)` 驱动（`cb_browser_ui/src/lib.rs:121-125`），各 UI Actor 在此拉取所需数据（`cb_browser_ui/src/transport_browser/mod.rs:59-97`、`cb_browser_ui/src/time_browser/mod.rs:30-49`）。

## 端到端链路

1. TS 侧 `PlanManager` 按钮调用 `cbRustBrowser.implement_project(currentProject)`（`cb_browser_ui/src/planning_browser/PlanningMenu.tsx:19-26`）。
2. WASM 导出函数 `implement_project` → `CBPlanManagerID::global_first(world).implement(...)`（`cb_browser_ui/src/planning_browser/mod.rs:94-99`）。
3. 服务端 `PlanManager::implement` 重算并差分 → `ConstructionID::global_first(world).implement(actions, new_prototypes, world)`（`cb_planning/src/plan_manager/mod.rs:76-107`）。
4. `Construction::tick` 逐组执行动作 → `LaneID::spawn_and_connect(...)`/`BuildingID::spawn(...)` → 相应 `on_build`/`on_add` 调 `TransportUIID::global_broadcast(...).on_lane_constructed(...)` / `LandUseUIID::global_broadcast(...).on_building_constructed(...)`（`cb_simulation/src/transport/construction/mod.rs:135-156`；`cb_simulation/src/land_use/construction/mod.rs:11-26`；`cb_simulation/src/land_use/buildings/rendering/mod.rs:18-36`）。
5. 浏览器 `BrowserTransportUI`/`BrowserLandUseUI` 收到回调：前者用 `lane_mesh`/`marker_mesh` 更新 `MeshGrouper`，后者用 `build_building` 生成材质网格与道具实例，再 `js!` 写入 React state（`cb_browser_ui/src/transport_browser/mod.rs:101-166`；`cb_browser_ui/src/land_use_browser/mod.rs:68-163`）。
6. React `onFrame()` 调用 `Camera.onFrame` 与渲染器（`cb_browser_ui/src/citybound.tsx:170-175, 233`），`Stage.js`/WebGL 消费 state 中新的网格与实例数组。

相关笔记：[声明式规划差分管线](./2026-12-17-declarative-plan-diff-pipeline.md)、[车道聚合微观交通](./2026-12-17-lane-aggregated-microtraffic.md)。

## Alternatives considered

- **浏览器端完整重放模拟（客户端预测/独立模拟）** — 最强理由是零网络延迟、可离线运行。但当前世界状态由服务端 mmap 持久化并持有全部实体 Actor，客户端没有世界快照来源，重放还会引入双份模拟与一致性问题；因此客户端只跑 UI Actor，不调用 `spawn_for_server`（`cb_browser_ui/src/lib.rs:90-96` 对比 `cb_simulation/src/lib.rs:48-58`），故未采用。
- **服务端生成 mesh，浏览器只做渲染** — 最强理由是服务端与渲染格式单一、客户端更薄。但网格体量大（顶点/道具实例）且建筑几何依赖的 `modding/architecture_rules.yaml` 可以热重载；把规则同步到客户端并在浏览器生成，可复用 `michelangelo` 几何代码且避免每帧传大缓冲（`cb_browser_ui/src/land_use_browser/mod.rs:76-120`），故未采用。
- **每帧推送全量状态（无 KnownState）** — 最强理由是无状态、实现简单。但规划手势拖拽会连续触发重算与预览，全量下发 `PlanHistory`/`PlanResult` 与 diff 的差别在数据量上是整表与增量的区别；当前方案在每个请求都带 `Known*State`（`cb_planning/src/plan_manager/interaction/mod.rs:40-98`），故未采用。

## Consequences

- **收益**：模拟进程与 UI 进程故障隔离——UI 崩溃时页面提示 "The simulation is most likely still running! Try just reloading this browser window to reconnect"（`cb_browser_ui/index.html`），服务端 panic 才写 `cb_last_error.txt`（`cb_server/init.rs:142-193`）；规划同步只传语义与增量；建筑外观可随 YAML 热重载在所有客户端重生成（`cb_browser_ui/src/land_use_browser/mod.rs:52-62`）。
- **代价与已知上限**：车辆渲染仍是每帧全量拉取并展平（`cb_browser_ui/src/transport_browser/mod.rs:59-97`，容量预留 600,000），规模上升后需要改为脏区/增量；`networking_finish_turn` 的 `skip_turns` 只是跳过回合而不做插值或回滚（`cb_browser_ui/src/lib.rs:149-156`、`cb_server/main.rs:97-104`）；跨节点 Actor 寻址依赖两端一致的 Actor 类型 ID 映射（`cb_browser_ui/src/lib.rs:84-86` 导出 `get_actor_type_id_to_name_mapping`）；`static mut SYSTEM` 标明 "not thread safe for now"（`cb_browser_ui/src/lib.rs:37-38`）；UI 更新全部经 `js!` 字符串模板调用 React，类型约束留在 TS 侧 `declare module`（`cb_browser_ui/src/citybound.tsx:57-80`）。
- **重访信号**：当需要客户端预测、多人并发编辑同一规划或每帧车辆/粒子数超过全量拉取预算时，需要引入增量渲染缓冲与带版本冲突处理的编辑协议。

## Verification

- 两端节点启动：`cb_server/main.rs:51-73`；`cb_browser_ui/src/lib.rs:40-107`。
- UI trait 定义与实现：`cb_simulation/src/transport/ui/mod.rs:20-38, 151-186`；`cb_browser_ui/src/transport_browser/mod.rs:99-251`。
- 增量协议：`cb_planning/src/lib.rs:146-228, 290-328, 570-608`；`cb_browser_ui/src/planning_browser/mod.rs:245-360`。
- 客户端几何生成：`cb_browser_ui/src/land_use_browser/mod.rs:47-146`；`cb_browser_ui/src/browser_utils/mod.rs:7-42`。
