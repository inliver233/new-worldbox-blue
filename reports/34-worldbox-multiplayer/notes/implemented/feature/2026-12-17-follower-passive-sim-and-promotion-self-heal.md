# Agent Note: Follower 被动模拟子集与晋升自愈

Status: implemented

## Problem

在“King 运行真实模拟、Follower 镜像”的模型下，Follower 若完全不运行游戏模拟，移动插值、动画、掉落物下落、弹道飞行、云漂移、城市人口显示都会冻结；若原样运行完整模拟，Follower 的本地 AI、溺水/饿死、建筑建造、爆炸地形与火又会与 King 分叉，甚至本地杀死 King 仍存活的单位。更棘手的是，Follower 的对象是“借用 King id 的镜像”，一旦房间主离开、Follower 被提升为新的 King，本地从未推进的 id 计数器、被冻结的 AI 状态、残留的 zone/销毁队列与悬空链接会让接管后的完整模拟立刻崩溃或冻结。

## Decision

Follower 运行一个**被裁剪的被动模拟子集**，同时在所有会改变权威状态的游戏入口加 Prefix 拦截；并在角色从 Follower 变为非 Follower 的瞬间执行一次**晋升自愈**。

### 被动模拟子集

`GameHooks.Apply` 在 `MapBox.updateSimulation(float)` 上加 Prefix `PassiveSim_Prefix`：非 Follower 原样放行全量模拟；Follower 返回 `false` 并按游戏原顺序手动调用视觉/移动所需步骤（`src/Client/Mirror/GameHooks.cs:786-861`）：

1. `EnemiesFinder.clear()`、`AnimationHelper.updateTime(elapsed, dt)`、`MapBox.updateMapLayers(elapsed)`（水/岩浆/动画层）；
2. `units.checkContainer → prepareForMetaChecks → calculateVisibleActors → update(pElapsed) → checkObjectsToDestroy`（移动插值、渲染、动画、尸体延迟清理）；
3. `StatusManager.checkDead()`（在 `RefreshList(statuses)` 后，丢弃 King 标记结束的 status）；
4. `BuildingManager.update(elapsed)`、`BuildingZonesSystem.update()`、`City.updateCityStatus()`；
5. 对 10 个元管理器 `RefreshList`（`checkLists` + `beginChecksUnits`），保证 `list` 与成员列表缓存不过期；
6. `drop_manager.update`、`projectiles.update`、`stack_effects.update`、`era_manager.updateEffects`（只做表现/视觉，不推进时代进度）。

每个子调用包在 `Safe()` 中，单个异常只记录前 6 条日志，不打断本帧（`GameHooks.cs:863-869`）。此外 `BatchBuildings.updateVisibility`、`ActorManager.fillVisibleObjects` 等脆弱渲染点在 Follower 上用 Finalizer 吞异常（`GameHooks.cs:285-298,946-976`）。

### 写入口拦截

Follower 上以下入口被 Prefix 切断（仅 `ApplyingRemote` 回放神力冲击时短暂放行命中反馈）：

- `Actor.b6_updateAI`（AI 决策）、`Actor.updateStats`（派生属性，改由 King 下发）、`Actor.die` / `Actor.getHit`（本地死亡/伤害）、`Actor.addStatusEffect`（本地状态）；
- `MapAction.terraformTile`、`WorldBehaviourActionFire.addFire`、`BuildingManager.addBuilding`、`Drop.land`（爆炸）、`Projectile.checkHitOnNearbyUnits`（本地命中）；
- 相关证据：`GameHooks.cs:456-468,533-537,618-702,743-753,768-774,897-909`。

### 晋升自愈

`CheckLeftFollower()` 在 `Pump` 每帧开头及 King/idle 的模拟钩子中调用；检测到“上一帧是 Follower、现在不是”时执行（`src/Client/Mirror/MirrorManager.cs:1994-2017,2156-2159`；`GameHooks.cs:796`）：

- `RaiseIdCounters()`：遍历 `MapBox` 上所有 `BaseSystemManager` 字段，读取其 `type_id`，把 `MapStats.id_<type>`（`statuses` 特判为 `id_status`）推进到该 Manager `dict` 最大 id + 1；
- `PurgeStaleZoneBuildings()`：从各 zone 的 `buildings_all` 移除已不在 `buildings.dict` 的引用；
- `ResetActorAi()`：对每个存活单位 `cancelAllBeh()`，清掉 Follower 模式残留的不匹配 action/task 状态；
- `PurgeDestroyQueue(buildings/units)`、`PurgeStaleSet(buildings,"occupied_buildings")`；
- `ClearVisualProjectiles()`：移除 Follower 上无 kingdom 所有权的视觉弹道；
- `ClearDanglingLinks()`：清 actor 对已删除元对象的 8 类引用（family/clan/army/culture/religion/language/city/kingdom）。

实现细节见 `MirrorManager.cs:2026-2154`。提交 `547be84133d7c5d1329a7b421eb1c0688b260817` 的标题即为 “make a promoted follower's world run cleanly”。

## Alternatives considered

- **Follower 完全不跑模拟（纯数据驱动渲染）** — 最强论据是：最安全，彻底没有本地分叉风险，Follower 的 CPU 占用最低。未采用：闭源 WorldBox 的渲染/移动/掉落物/弹道/云/特效耦合在模拟管理器的 `update` 里；不跑这些 update 则单位不动画、掉落物悬停、弹道不飞、城市人口显示为 0，且 Follower 渲染依赖 `is_visible`/`buildings_render_list` 等模拟侧缓存，需要逐处手工重建，体验与维护都不可接受（注释记录了大量“为渲染补调游戏内部 update”的补丁，`GameHooks.cs:300-361,811-858`）。
- **Follower 完整跑模拟、定期快照纠正** — 最强论据是：不用逐个找写入口，视觉天然完整。未采用：本地 AI/伤害/地形/火/建造会持续产生与 King 不同的状态，快照重载破坏性大（项目已禁用周期快照，`MirrorManager.cs:155-159`）；注释记录了 Follower 本地溺水/饿死导致“King 的 Roin 7 人 vs Follower 2 人”的分叉（`GameHooks.cs:76-84`；`MirrorManager.cs:1171-1175`）。
- **晋升时从旧 King 或服务端请求全量新快照再接管** — 最强论据是：不依赖本地镜像世界的完整性，逻辑最干净。未采用/当前机制不采用：服务端不存世界（`IPlayerStore` 只有账号数据），旧 King 往往已离开；新 King 只能以本地镜像世界为起点接管。项目选择“清理本地镜像不变量 + 继续运行”，并用提交标题确认该方向。**代价**是接管后依赖 30 秒对账与滚动全量慢慢消除残余差异；[推断] 若晋升瞬间 epoch 不一致，还可能阻断其它 Follower 接收新 King 消息（见 rejected 笔记）。

## Consequences

- **收益**：Follower 保留流畅的移动/动画/掉落物/弹道/云/时代暗化与城市统计显示；本地写入口被切断后世界状态只来自 King；晋升自愈把“镜像对象借 id/借状态”的隐式债务显式清理，避免原版 id 撞车导致的冻结与每 tick 异常。
- **代价与已知上限**：
  - 被动模拟依赖对游戏内部调用顺序与私有方法的反射，游戏更新时 `hook MISS` 或签名变化会直接破坏渲染/移动（`GameHooks.cs:386-390`；`MirrorManager.cs:96-125`）。
  - 仍要在 Follower 上跑部分模拟，Follower 不是“零 CPU 客户端”；且任何漏拦的本地写入口都会造成分叉，需要靠 `hook MISS` 日志与双开实测发现。
  - 晋升自愈的清理项来自逆向枚举；新增游戏系统（新的 Manager 字段/队列/缓存）需手工加入清单，否则晋升仍可能出问题。
  - `ResetActorAi()` 让所有单位在晋升瞬间重新决策，[推断] 可能出现短暂行为抖动；`ClearVisualProjectiles()` 会丢弃飞行中的视觉弹道（权威 King 若仍在则之后由新事件补发）。
  - **重访信号**：如果游戏更新加入新的“本地可写”系统，或自研引擎不再与闭源模拟耦合，应废弃被动模拟补丁体系，在自研中直接做 Sim/View 分层，Follower 不实例化 Sim 系统。

## Verification

- 被动模拟子集：`src/Client/Mirror/GameHooks.cs:786-861`，子调用 `Safe()`：`863-869`。
- 写入口拦截：`GameHooks.cs:618-702,743-753,768-774,897-909`。
- 晋升自愈入口与实现：`src/Client/Mirror/MirrorManager.cs:1994-2017`、`2026-2154`。
- 本笔记与 `[三层事件差分同步与快照切换重放](../architecture/2026-12-17-three-tier-change-sync-and-snapshot-cutover.md)` 共享同一权威主机决定，后者定义了晋升时 id 与基线的前置条件。
