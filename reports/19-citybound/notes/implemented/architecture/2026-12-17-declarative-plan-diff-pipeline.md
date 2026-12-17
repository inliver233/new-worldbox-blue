# Agent Note: 声明式规划历史经纯函数推导与内容哈希差分生成建造动作

Status: implemented

## Problem

城市建造类模拟需要同时满足四件事：玩家在浏览器里拖拽手势时能实时看到预览；一次编辑可以撤销/重做且不污染已建成世界；服务端与浏览器两边对"同一份编辑会得到什么"没有歧义；施工过程可以分帧、分阶段进行而不阻塞主循环。如果让 UI 直接改世界对象，预览、撤销、跨端同步与断点续建都会各自长出一套状态机。

## Decision

`cb_planning` 把规则设计成"不可变输入 → 纯计算 → 结构化差异 → 动作队列"四段，具体城市规则通过泛型参数注入：

- 玩家输入是 `Gesture<GI>`，按 `GestureID`（UUID）存入 `Plan`，一次编辑步骤有一个 `StepID`；`PlanHistory` 按 `steps: CVec<StepID>` 记录全部步骤顺序，`gestures: CHashMap<GestureID, VersionedGesture<GI>>` 记录每个手势的最新版本与所属步骤（`cb_planning/src/lib.rs:27-81`）。`Project` 持有 `undoable_history`/`ongoing`/`redoable_history` 三段（`cb_planning/src/lib.rs:230-276`）。
- 推导是纯函数：`PlanningLogic::calculate_result(&PlanHistory)` 依次调用 `planning_step_functions()` 返回的 `PlanningStepFn`，把前者产出的原型并入 `PlanResult` 供后者读取（`cb_planning/src/lib.rs:746-777`）。具体城市实现是 `CBPlanningLogic`，步骤顺序固定为道路 → 分区 → 植被（`cb_simulation/src/planning/mod.rs:19-25`）。
- 原型身份是内容哈希：`PrototypeID(u64)` 由 `seed(influences).next_u64()` 与 `seed((self.0, influences)).next_u64()` 派生（`cb_planning/src/lib.rs:632-643`）；道路连接车道把 `(gesture_id, step_id, offset_i)` 作为 influences（`cb_simulation/src/transport/transport_planning/mod.rs:339`），路口把相遇原型 ID 列表与首点浮点位模式纳入 influences（`cb_simulation/src/transport/transport_planning/mod.rs:289-298`）。
- 差分是集合运算：`PlanResult::actions_to(other)` 先用 `PrototypesSpatialGrid::difference` 以 100m 单元内容哈希快速跳过相同单元、逐单元归并出只在一边的 `PrototypeID`（`cb_planning/src/lib.rs:362-472`），再把新原型按 `morphable_from` 尽量匹配为 `Action::Morph(旧, 新)`，剩余新原型为 `Construct`、剩余旧原型为 `Destruct`，输出顺序固定为 `[Destruct 组, Morph 组, Construct 组]`（`cb_planning/src/lib.rs:489-568`）。
- 施工由 `Construction<PK>` Actor 分阶段执行：`implement` 只入队动作组和新原型；`Temporal::tick` 仅在 `pending_constructables` 为空时取出一个 `IndependentActions` 组并对其逐个 `start_action`，每个子构造对象完成后回调 `action_done` 从 pending 中移除自身（`cb_planning/src/construction/mod.rs:70-160`）。
- 规划落地在 `PlanManager<Logic>::implement`：把项目的 undoable 历史叠加进 `master_plan`，重算 `PlanResult`，与 `master_result` 求差得到动作组，再调用 `ConstructionID::global_first(world).implement(...)`，最后替换 `master_result` 并清空预览缓存（`cb_planning/src/plan_manager/mod.rs:76-107`）。

## 端到端链路

1. 浏览器拖拽 → WASM 导出函数 `set_intent(project_id, gesture_id, intent, commit)` 向 `CBPlanManagerID::global_first(world)` 发消息（`cb_browser_ui/src/planning_browser/mod.rs:62-78`）。
2. 服务端 `PlanManager::set_intent` 写入 `Project.ongoing`，`is_move_finished` 为真时 `start_new_step()`，同时 `ui_state.invalidate(project_id)`（`cb_planning/src/plan_manager/interaction/mod.rs:176-207`）。
3. 浏览器 `BrowserPlanningUI::on_frame` 带 `KnownProjectState`/`KnownPlanResultState` 拉取 `get_all_plans` 与 `get_project_preview_update`（`cb_browser_ui/src/planning_browser/mod.rs:245-274`）；服务端 `try_ensure_preview` 重算预览并缓存（`cb_planning/src/plan_manager/interaction/mod.rs:101-154`）。
4. `implement_project` 触发 `PlanManager::implement`，`Construction::tick` 逐组调用 `Constructable::construct/morph/destruct`，如 `RoadPrototype::construct` 生成 `LaneID::spawn_and_connect` 与交叉口连接车道（`cb_simulation/src/transport/construction/mod.rs:25-75`），`LotPrototype::construct` 生成 `VacantLot` 或 `Building`（`cb_simulation/src/land_use/construction/mod.rs:11-26`）。

相关笔记：[车道聚合微观交通](./2026-12-17-lane-aggregated-microtraffic.md)、[服务端权威与 WASM UI 同步](./2026-12-17-server-authoritative-wasm-ui-sync.md)。

## Alternatives considered

- **UI 直接构造/修改世界对象（命令式编辑）** — 最强理由是最直接、预览即真实对象、无需推导层。但这样撤销/重做要求每类对象都实现逆操作，跨端同步要复制对象级命令，且玩家拖到一半的非法几何会进入世界；当前方案把非法输入挡在 `calculate_result` 的 `AreaError` 返回里（`cb_planning/src/lib.rs:758-775`），所以未采用。
- **用自增 ID 或指针身份标识原型** — 最强理由是简单、可读、便于调试。但同一输入在服务端与客户端重算时必须得到能对齐的 ID，否则增量同步与 diff 无法只比较 ID 集合；内容哈希让 `update_for`/`difference` 可以用集合差而不是逐对象深比较，故未采用自增 ID。
- **每次编辑重算并全量替换世界** — 最强理由是无需差分与 `morphable_from`，逻辑最少。但全量替换会打断正在进行的 `Trip`、家庭任务与建筑重连，且每帧拖拽都会造成全图重建；`PrototypesSpatialGrid` 的单元哈希差量与 `Morph` 动作正是为避免这一点（`cb_planning/src/lib.rs:424-472, 495-530`），故未采用。

## Consequences

- **收益**：预览、撤销/重做、增量同步、分阶段施工共享同一份 `PlanResult` 与 `Action` 语义；预览失败只记录日志不改变世界（`cb_planning/src/plan_manager/mod.rs:97-106`）；施工可按组等待所有子对象完成（`cb_planning/src/construction/mod.rs:136-159`）。
- **代价与已知上限**：推导是全量纯函数，每次拖拽都重算并清空预览缓存，代码自留 TODO "can we update only part of the preview for better rendering performance while dragging?"（`cb_planning/src/plan_manager/interaction/mod.rs:200-201`）；`morphable_from` 判定粗糙（如 `IntersectionPrototype` 只比较区域近似，`cb_simulation/src/transport/transport_planning/mod.rs:144-147`；`LotPrototype` 自述 TODO，`cb_simulation/src/land_use/construction/mod.rs:28-33`），不满足时退化为拆建；`uuid()` 用 `thread_rng` 生成 `GestureID`/`StepID`（`cb_util/src/random.rs:42-44`），导致跨会话原型 ID 不稳定。
- **重访信号**：当手势规模增大到单次拖拽的 `calculate_result` 成为帧时间主因，或需要在多人协作下合并并发 `Project` 时，需要把推导增量化并把 ID 改为会话无关的确定性来源。

## Verification

- 纯函数入口与顺序：`cb_planning/src/lib.rs:753-777`、`cb_simulation/src/planning/mod.rs:19-25`。
- 动作生成与分组：`cb_planning/src/lib.rs:489-568`、`cb_planning/src/construction/mod.rs:120-160`。
- 撤销/重做与预览失效：`cb_planning/src/lib.rs:254-276`、`cb_planning/src/plan_manager/interaction/mod.rs:176-217`。
