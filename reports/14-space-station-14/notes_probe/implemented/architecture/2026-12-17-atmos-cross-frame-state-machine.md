# Agent Note: 大气模拟用“跨帧状态机 + 兴奋组 + 归档快照”而不是每帧全量扩散

Status: implemented

## Problem

网格大气要在数百至数千个瓦片上同时推进扩散、区域均衡、燃烧、失压与设备更新；若每帧全量遍历所有瓦片或让一次扩散跑完整张图，单帧耗时不可控，服务器主线程会卡顿。另一方面，瓦片扩散若是“边遍历边改”，结果会依赖集合的枚举顺序，无法与客户端预测和回放保持一致。需要一种既能限时、又能被中断后安全续跑、且结果与处理顺序无关的更新结构。

## Decision

大气更新被组织为“每网格一个 11 阶段跨帧状态机 + 毫秒预算 + 活跃集合 + 兴奋组聚合 + 归档快照”：

- `AtmosphereSystem.UpdateProcessing` 在每帧对网格列表调用 `ProcessAtmosphere`，每个网格用 `Timer` 按 `AtmosTime`（默认 15 TPS）节拍进入；状态机顺序为 `Revalidate → TileEqualize → ActiveTiles → ExcitedGroups → HighPressureDelta → DeltaPressure → Hotspots → Superconductivity → PipeNet → AtmosDevices`，每阶段完成即返回 `Continue` 让同一帧继续处理下一个网格（`Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620-821`）。
- 每处理 30 个对象（失效瓦片阶段 50 个）读一次计时器，超过 `atmos.max_process_time`（默认 3ms）就返回 `Return` 并把 `ProcessingPaused=true`、剩余项留在 `CurrentRun*` 队列里，下个 tick 不重灌队列直接续跑（`AtmosphereSystem.Processing.cs:24-29,94-100,306-314,332-340`；队列字段见 `Content.Shared/Atmos/Components/GridAtmosphereComponent.cs:127-142`）。
- 只有“有压力/温度差”的瓦片留在 `ActiveTiles`；`ProcessCell` 先 `Archive` 出 `AirArchived` 快照，再用快照计算 `Share` 的摩尔与温度交换，使结果与处理顺序无关（`AtmosphereSystem.LINDA.cs:11-115,215-321`；`TileAtmosphere.cs:146-154`）。
- 相邻活跃瓦片合并成 `ExcitedGroup`，4 个周期后做一次全组平均化，16 个周期后直接解散并移出活跃集；单次移动量超过标准空气 10% 才重置冷却（`AtmosphereSystem.ExcitedGroup.cs:112-179`；`Atmospherics.cs:204-209`）。
- 区域级均衡（Monstermos）使用固定上限 200/2000 的泛洪与 O(n log n) 快路径 + O(n²) 兜底（`AtmosphereSystem.Monstermos.cs:29-371`）。

## Alternatives considered

- **每帧全量遍历所有瓦片做一次扩散** — 最强论据是简单、结果天然与遍历顺序无关、无需维护活跃集合与状态机。但瓦片数随地图线性增长，且绝大多数瓦片处于静止均衡状态，全量遍历在每帧 16ms 内不可行，因此被否。
- **一次性同步跑完整张网格的扩散（不跨帧、不分阶段）** — 最强论据是逻辑线性、易于调试、没有“阶段中断续跑”的状态管理复杂度。但单帧耗时与网格大小成正比，无法保证 3ms 预算，且无法在服务端 30 TPS 下稳定运行，因此被否。
- **只做 LINDA 成对松弛、不做兴奋组与区域均衡** — 最强论据是实现最短（约百行）、无需维护组与冷却。但已接近均衡的瓦片会每周期搬运微小气体，活跃集永不缩小，长跑后 CPU 占用高且收敛慢，因此加入兴奋组与 Monstermos 作为补充。

## Consequences

- **收益**：单帧大气耗时有硬上限（3ms 预算 + 批检查）；静止区域自动退出活跃集；结果与瓦片处理顺序无关，可预测、可回放；区域均衡把 O(n²) 收敛压到 O(n log n) 的常见路径。
- **代价与已知上限**：`Archive` 每瓦片分配新 `GasMixture`，作者注释自述约占 LINDA 1/5 耗时（`AtmosphereSystem.LINDA.cs:121-122`）；`Tiles` 为 `Dictionary<Vector2i, TileAtmosphere>` 且大量 `HashSet` 成员关系，缓存局部性差；状态机使单网格完整周期至少横跨多个 tick（`RealAtmosTime()` 把实际周期算成有效阶段数 × `AtmosTime`，`AtmosphereSystem.Processing.cs:569-581`）；`UpdateProcessing` 每帧仍会重新枚举全部 `GridAtmosphereComponent`。若未来网格数量或瓦片规模大幅增长、或需要把扩散并行化，应重访本决定（将 `GasMixture` 改为值类型/InlineArray、瓦片改密集数组）。

## Verification

`AtmosphereProcessingState` 与 `ProcessAtmosphere` 的 switch 位于 `Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:698-816`；默认参数见 `Content.Shared/CCVar/CCVars.Atmos.cs:122-129`；运行中可通过 `atmos.tickrate`、`atmos.max_process_time` 与 `atmos.excited_groups` 等 CVar 调整，且 `RealAtmosTime()` 会随关闭的阶段数自动折算设备周期。
