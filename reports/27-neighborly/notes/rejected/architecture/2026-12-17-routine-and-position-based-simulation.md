# Agent Note: 基于 Routine 作息与精确位置的角色移动模拟

Status: rejected — 每角色逐时查日程拖慢运行且不服务“数百年事件史”目标，1.x 的 Routine/OperatingHours 组件与网格地图已在 2.0 移除

## Problem

社会模拟若要让角色“白天上班、晚上去酒吧”，直觉做法是给每个角色一张作息表（Routine）和一组带营业时间（OperatingHours）的地点，每步把角色从当前地点移动到日程指定地点，再按同地点共处决定相遇与交互。问题是这要求角色与地点都有精确位置、地点有容量与营业时段、角色有逐时状态；Neighborly 的模拟时间已简化为月步，这种逐时/逐日保真度没有对应的观察价值，却要让每个角色每月都查询日程并做移动与共处判定，直接拖慢长时间推演。

## Proposal

（历史方案，1.x 时期的实现思路）在角色上挂 `Routine` 组件保存按小时/时段的地点计划，在营业性建筑上挂 `OperatingHours` 组件声明开放时段；每个模拟节拍按当前时刻把角色迁移到其日程地点，按地点聚合当前在场角色，相遇、社交与事件触发只查看同地点在场者；维护网格/建筑地图与地点容量、旅行资格。项目在 1.0–2.0 之间还保留过 `Grid-style world map`、`Routine`、`OperatingHours` 与 `BuildingMap` 等设施（`CHANGELOG.md:133, 210-211`）。

## Alternatives considered

- **保留作息 + 精确位置（即本提案）**：最强理由是叙事表现力——能精确回答“谁和谁在同一时间同一地点”，也方便未来接入可视化与玩家视角；但作者的实测结论是“角色按日程在离散地点间移动会拖慢运行，因为每个角色都要查日程”，因此出于性能原因从模拟中切掉（`docs/source/location-preferences.rst:49-52`），并在 2.0.0 删除网格地图与 Routine/OperatingHours（`CHANGELOG.md:133, 210-211`）。
- **已被采纳的替代**：月度步进 + 无坐标 + `FrequentedLocations`/`FrequentedBy` 常去地点集合 + 地点偏好评分（`src/neighborly/components/location.py:19-229`、`src/neighborly/systems.py:483-569`、`src/neighborly/systems.py:838-889`），相遇按共享常去地点数加权抽样，文档明确说明这是对精确位置/日程的低保真替身（`docs/source/location-preferences.rst:6-8, 42-52`）。

## Consequences

（被否路线的教训）若未来自研项目需要“同地点、同时刻”的叙事或玩家实时观察，应把保真层与历史推演层拆开：历史层继续用月/年步进与抽象社交图，仅在当前可观察区域或玩家附近按需展开高保真的位置/日程模拟（LOD），而不是让全量人口都承担日常作息与移动成本。否则每多一个角色都增加 O(日程查询 + 移动) 的月度开销，数百年推演成本将不可接受。
