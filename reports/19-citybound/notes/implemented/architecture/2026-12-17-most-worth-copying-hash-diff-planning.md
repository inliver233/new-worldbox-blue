# Agent Note: 最值得抄的架构决策：以内容哈希原型为纽带的声明式规划差分管线

Status: implemented

## Problem

一个持续演化、可被玩家/剧本/系统修改的模拟世界，反复遇到同一个问题：如何让"意图"（玩家画的路、分区、建筑、脚本注入的事件）以可预览、可撤销、可跨端同步、可分帧落地的方式变成世界状态。传统"命令直接改世界"的做法会让预览、撤销、重放、多人同步各自长出一套逆操作与冲突逻辑；而"全量重建"又会在每次拖动时重建整个城市。

## Decision

Citybound 把这个问题的答案拆成一条首尾相接的管线，其枢纽是**用内容哈希作为原型的身份**：

- 意图层：`Gesture<GI>` 按 `GestureID` 存进 `Plan`，`Plan` 按 `StepID` 排进 `PlanHistory`，编辑中的项目是 `Project{undoable_history, ongoing, redoable_history}`（`cb_planning/src/lib.rs:27-81, 230-276`）。
- 推导层：`PlanningLogic::calculate_result(&PlanHistory)` 顺序执行 `planning_step_functions()`（`cb_planning/src/lib.rs:753-777`），Citybound 的城市实现将道路 → 分区 → 植被三步组合（`cb_simulation/src/planning/mod.rs:19-25`），返回 `PlanResult{prototypes: CHashMap<PrototypeID, Prototype<PK>>, grid: PrototypesSpatialGrid<PK>}`（`cb_planning/src/lib.rs:475-479`）。
- 身份层：`PrototypeID(u64)` 由 inputs 经 FNV 种子链派生——`PrototypeID::from_influences(influences) = seed(influences).next_u64()`，`add_influences(extra) = seed((self.0, extra)).next_u64()`（`cb_planning/src/lib.rs:632-643`）。道路连接车道的 influences 是 `(gesture_id, step_id, offset_i)`（`cb_simulation/src/transport/transport_planning/mod.rs:339`），路口再加入相交原型 ID 列表与首点坐标 bit（`mod.rs:289-298`），空置地块加入 zone 标签与边界点坐标（`cb_simulation/src/land_use/zone_planning/mod.rs:394-414`）。
- 差分层：`PlanResult::actions_to(other)` 先由 `PrototypesSpatialGrid::difference` 以 100m 单元 `content_hash` 跳过未变单元、对变化单元按有序 `members` 归并出双方独有 ID（`cb_planning/src/lib.rs:362-472`），再尽量把旧/新原型配成 `Action::Morph(old, new)`（由 `PrototypeKind::morphable_from` 判定），余下生成 `Construct`/`Destruct`，固定输出 `[Destruct 组, Morph 组, Construct 组]`（`cb_planning/src/lib.rs:489-568`）。
- 落地层：`PlanManager::implement` 合并历史→重算→差分→`ConstructionID::global_first(world).implement(actions, new_prototypes, world)`（`cb_planning/src/plan_manager/mod.rs:76-107`）；`Construction` Actor 仅在 `pending_constructables` 清空时领下一个动作组，组内逐动作调用 `construct/morph/destruct`，子对象完成后回调 `action_done`（`cb_planning/src/construction/mod.rs:70-160`）。
- 增量同步层：浏览器每次带 `KnownHistoryState`/`KnownProjectState`/`KnownPlanResultState`，服务端分别用 `PlanHistory::update_for`（首个分歧步骤之后的 steps/gestures）、`Project::update_for`（`None/ChangedOngoing/ChangedCompletely`）、`PlanResult::update_for`（`difference` 后只回新增原型与要删 ID）返回最小增量（`cb_planning/src/lib.rs:146-228, 290-328, 570-608`；`cb_browser_ui/src/planning_browser/mod.rs:245-274`）。

**为什么它是"最值得抄"的一条**：它同时解决了预览（`calculate_result` 结果即预览）、撤销/重做（`Project` 三段历史 + `update_for`）、协作/跨端同步（内容 ID + KnownState 增量）、一致施工（`Construction` 动作组）、外部注入（`implement_artificial_project` 走同一管线，`cb_planning/src/plan_manager/mod.rs:109-130`）五件事，且每一层都有明确的数据结构边界，不依赖特定渲染或网络实现。相关细节见 [声明式规划历史笔记](./2026-12-17-declarative-plan-diff-pipeline.md) 与 [服务端权威与 WASM UI 同步笔记](./2026-12-17-server-authoritative-wasm-ui-sync.md)。

## 这条管线必须守住的不变量（迁移时对照）

- **ID 只由内容/输入决定**：同一输入两端重算必须得到同一 ID 集合，diff 才可只比较 ID。`uuid()`/`thread_rng` 进入 `GestureID`/`StepID`（`cb_util/src/random.rs:42-44`）是现行实现中最需要修正的破口。
- **推导函数无副作用**：所有随机都从 `(lot.original_lot_id, ident)` 或 `PrototypeID` 派生（`cb_simulation/src/land_use/buildings/architecture/language.rs:28-35`、`cb_simulation/src/land_use/buildings/architecture/mod.rs:88, 107`），否则重算不可复现。
- **动作必须可分阶段执行且有完成回执**：`Constructable::morph/destruct` 与 `Construction::action_done` 是"组间屏障"（`cb_planning/src/construction/mod.rs:22-31, 70-73`）。
- **推导失败不得改变世界**：`PlanManager::implement` 在 `Err(err)` 时只记日志并保留 `master_result`（`cb_planning/src/plan_manager/mod.rs:97-106`）。

## Alternatives considered

- **命令式世界编辑（UI 直接改对象）** — 最强论据是最直接、低延迟、无需推导层与 ID 体系；但撤销/重做需要每类对象实现逆操作，拖拽中的非法几何会进入世界，多人/跨端需复制对象级命令，预览与真实对象无法区分，故未采用。
- **自增 ID + 全量状态同步** — 最强论据是实现简单、ID 语义直观；但无法在服务端与浏览器各自重算后对齐结果，`KnownState` 增量只能退化到对象路径深比较，且全量同步在每次拖拽时成本过高，故未采用。
- **每次编辑全量重建世界** — 最强论据是无需 `morphable_from`/`Morph`/动作组；但重建会打断在途 `Trip`、家庭任务与建筑道路挂接，且预览拖动无法承受，故未采用。

## Consequences

- **收益**：五类需求共享一份语义；服务端与客户端只需共享 `cb_planning` + 城市 `PlanningLogic` 类型；`implement_artificial_project` 让植被、开发经理等系统拥有与玩家同等的编辑能力（`cb_simulation/src/environment/vegetation/mod.rs:255-265`、`cb_simulation/src/economy/immigration_and_development/mod.rs:263-290`）。
- **代价与已知上限**：推导是全量纯函数，拖拽时 `ui_state.invalidate(project_id)` 后下次查询整项目重算（`cb_planning/src/plan_manager/interaction/mod.rs:200-202` 留有 TODO）；`morphable_from` 判定粗糙（`cb_simulation/src/transport/transport_planning/mod.rs:144-147`、`cb_simulation/src/land_use/construction/mod.rs:28-33`），不匹配时退化为拆+建；`CDict<_, COption<_>>` 序列化缺陷迫使浏览器 UI 做 workaround（`cb_browser_ui/src/households_browser/mod.rs:48-60`）。
- **重访信号**：当单次手势推导超过帧预算、或需要多人同时编辑同一 `Project` 时，应把 `calculate_result` 改为增量推导，并为 `Project` 引入基于内容 ID 的三方合并；同时把 `GestureID`/`StepID` 改为会话无关的确定性来源。
