# Agent Note: 事件驱动离散时间 + 局部确定性 RNG 的惰性调度

Status: implemented

## Problem

Worlds 模拟的是“世界史”尺度（400×200 = 80,000 格，速度可到 1000 年/秒乃至 Unlimited）。若按帧遍历每格做人口/文化/政体更新，算力会在“绝大多数格、绝大多数年份没有变化”上空转；若用全局随机数，则结果依赖遍历顺序、无法增量重算、存档后无法复现，也无法在后台线程安全地生成或重算局部地形。需要一种“时间跨度与 CPU 成本解耦、随机性与执行顺序解耦”的调度底座。

## Decision

- **时间是离散事件，不是帧**：世界只保存 `CurrentDate`（天，`long`；`World.YearLength = 365`，`Assets/Scripts/WorldEngine/World.cs:29`）。所有未来工作项是 `WorldEvent` 子类（`TriggerDate/SpawnDate/CanTrigger()/Trigger()/Cleanup()`，`Assets/Scripts/WorldEngine/Events/WorldEvent.cs:10-211`），按 `TriggerDate` 排入 `BinaryTree<long, WorldEvent> _eventsToHappen`（`World.cs:290`、`:1701-1718`）。
- **无事件就跳日期**：`World.EvaluateEventsToHappen()` 只处理当前日期或更早的最早事件；若最早事件 `TriggerDate > CurrentDate`，就把 `_dateToSkipTo` 夹到 `min(TriggerDate, CurrentDate + MaxTimeToSkip)` 并返回（`World.cs:1347-1496`）。`World.Update()` 末尾把 `CurrentDate = _dateToSkipTo` 并以 `dateSpan` 返回（`World.cs:1498-1694`）。`MaxTimeToSkip` 由速度档位换算：`maxSpeed = ceil(selectedSpeed * MaxDeltaTimeIterations)`（`Assets/Scripts/2D/GuiManagerScript.cs:2426-2432`、`World.cs:894-913`、`Assets/Scripts/2D/Speed.cs:58-70`）。
- **每帧实时预算**：`GuiManagerScript.Update()` 用 `while ((lastUpdateDate + maxDateSpanBetweenUpdates) > world.CurrentDate)` 循环推进；单帧最多耗 `MaxDeltaTimeIterations = 0.02f` 秒（`GuiManagerScript.cs:24`、`:685-747`），`_maxAccTime = 1.0f` 秒（`:313`）。超过预算即 `break`，余量顺延到后续帧。
- **持续过程写成解析解/跨度采样**：人口 `PopulationAfterTime(dt)` 直接给出闭式结果（`Assets/Scripts/WorldEngine/Groups/CellGroup.cs:2393-2476`）；文化属性 `timeEffect = dt/(dt+C)` 让“每 5 年更新”与“每 1 万年更新”得到同一长期轨迹（`Assets/Scripts/WorldEngine/Cultures/Preferences/CellCulturalPreference.cs:78-102`）。
- **每个实体自适应更新周期**：`CellGroup.CalculateNextUpdateDate()` 以迁徙压力、技能/知识适应度、人口偏差、prominence 四个乘子把下次更新跨度夹在 `QuarterGenSpan=1825` 天与 `MaxUpdateSpan=GenerationSpan*8000` 之间（`CellGroup.cs:13-18`、`:2265-2391`）。
- **随机性是纯函数**：`TerrainCell.GetLocalRandomInt(date, queryOffset, max)` 以 `seed + lon/lat + (date%256 + date%7843) + offset` 查 `PerlinNoise.GetPermutationValue` 取模（`Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-977`、`Assets/Tools/Scripts/PerlinNoise.cs:6`）；`RngOffsets` 为每类调用分配互不重叠的 offset（`Assets/Scripts/WorldEngine/RngOffsets.cs:1-55`）；`GetLocalRandomFloat = int / 16777216f`（`TerrainCell.cs:979-991`）。生成阶段才使用 `UnityEngine.Random` 并按 `Seed` 初始化（`World.cs:560-564`、`:2731-2765`）。

## 调度与确定性契约

- 事件必须实现幂等/可重复校验的 `CanTrigger()`；`World.EvaluateEventsToHappen` 在触发前调用（`World.cs:1452`），触发后无论成败都 `Destroy()`（`:1489-1495`）。
- 任何运行时容器若参与序列化，必须有固定遍历顺序（`CellGroup.NeighborGroups` 按 North→Northwest，`CellGroup.cs:406-430`；`CellGroup.Synchronize()` 以 List 重载保持顺序，`:3520-3546`）。
- 瞬态事件（`DoNotSerialize=true`，如 `UpdateCellGroupEvent`、`MigratePopulationEvent`、`TribeFormationEvent`）由宿主 `CellGroup` 的持久字段在 `FinalizeLoad()` 重建并重新入树（`CellGroup.cs:3665-3696`）。

## Alternatives considered

- **固定帧 tick + 每格每帧更新**：实现最直接、也最容易对 WorldBox 式逐帧单位行为建模；但 80,000 格 × 60fps 的成本与“1000 年/秒”目标直接冲突，且大部分格无事可做。被否。
- **全局 `UnityEngine.Random`（或单一全局 RNG 实例）**：调用简单、无 offset 维护成本；但结果依赖遍历顺序、不能局部重算、存档不可复现、不能并行，`SaveLoadTest` 类的回归也无从谈起。被否。
- **统一固定时间片（所有实体每 N 年更新一次）**：比每帧遍历省，但要么 N 太小（算力浪费）要么 N 太大（错过关键变化时刻）；自适应跨度的四个乘子使高频集中在动荡格。被否。
- **保留 `OpenSimplexNoise` 作为主噪声/随机源**：仓库内有完整的 `Assets/Tools/Scripts/OpenSimplexNoise.cs`（2588 行，含 2D/3D/4D `eval`），`World.cs:407` 与 `:3464-3470` 仍留着被注释的 `_openSimplexNoise` 与 3D 采样方法；但当前全部地形与局部随机都走 `PerlinNoise` 与 `RngOffsets`。放弃原因源码未写，推断与性能/一致性/迁移成本有关。仅作为备选记录，不采用。

## Consequences

- **收益**：模拟成本主要与事件数相关而非格数×帧数；速度档位直接映射到日期跳跃，1000 年/秒不需要更多每帧计算；局部 RNG 让结果与遍历顺序/存读档/后台线程无关（参见 [SaveLoad 确定性回归](../testing/2026-12-17-deterministic-save-load-regression.md)）。
- **代价与已知上限**：① 所有持续系统必须能写成解析式或可跨度采样，否则无法接入（本项目 `Tribe.UpdateInternal` 因此为空实现，行为全交给事件脚本，`Tribe.cs:128-130`）；② `RngOffsets` 是手工常量表，新增调用点/重排 offset 会改变历史，必须配回归测试；③ 日期用 `long` 且有大量边界异常路径（`World.cs:1376-1389`、`:1676-1685`）；④ 极端倍速下事件稀疏可能让玩家觉得“什么都没发生”，需要事件消息/时间轴 UI 兜底。
- **重访信号**：当需要逐 tick 的微观系统（战斗、移动、火焰蔓延）时，应在事件驱动层旁增加固定步长子层，而不是把整个模拟改成逐帧。
