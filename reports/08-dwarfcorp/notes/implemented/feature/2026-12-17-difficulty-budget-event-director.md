# Agent Note: 难度预算与预告队列的世界事件导演

Status: implemented

## Problem

殖民/世界模拟需要不断投放"有压力但不致命"的世界事件（怪物袭击、商队、瘟疫、贡金勒索），既不能长时间平安无事导致经营失去张力，也不能在玩家刚建好基地时连来三波袭击。纯随机定时会在小样本下扎堆或长期沉默；按固定周期投放又无法对玩家强弱/事件难度做出反应。需要一个能用少量状态维持"事件强度预算"的调度器。

## Decision

DwarfCorp 在 `World/Events/Scheduler.cs` 实现了"难度预算 + 预告队列"的事件导演：

- 状态：`CurrentDifficulty=5`、`TargetDifficulty=5`、`MaxDifficulty=30`、`DifficultyDecayPerHour=0.5`、`MaxForecast=2`、`MinSpacingHours=1`、`MaxSpacingHours=4`、`MinimumStartTime=8`、`Forecast: List<EventEntry{Event, Date}>`、`ActiveEvents`（`DwarfCorp/World/Events/Scheduler.cs:10-30`）。
- 每游戏小时（`Update` 以 `now.Hour` 去重，`Scheduler.cs:122-147`）：`TargetDifficulty = 0.1*MaxDifficulty + 0.9*TargetDifficulty`（缓慢收敛到 3）；`CurrentDifficulty = max(CurrentDifficulty - 0.5, 0)`；若 `now > Forecast[0].Date` 则 `PopEvent → ActivateEvent`，`ActivateEvent` 执行 `CurrentDifficulty += event.Difficulty`（`Difficulty` 可为负）并 `Trigger(world)`（`:31-47`）；随后补足预告。
- `ForecastDifficulty(now)` 先按小时衰减未来每个预告日期再累加其 `Difficulty`（`:49-63`）。
- `AddRandomEvent`（`:82-119`）：候选事件须满足 `ForecastDifficulty(now) + ev.Difficulty <= TargetDifficulty`、不与上一条同名、和平难度（`CombatModifier==0`）只选 `SpawnOnTranquil`；在候选里按 `Likelihood` 加权抽签（最多 100 次重试）；时间取 `now + (8 + randInt(1,4), 0, 0)` 或 `上一条日期 + randInt(1,4) + CooldownHours`，并按 `AllowedTime`（仅白天/仅夜晚）向后顺延整小时。
- 事件内容为 JSON 定义、由 `$type` 指定 `ScheduledEvent` 子类（如 `DwarfCorpContent/World/Events/SendTradeEnvoy.json` 中 `Difficulty=-10`、`AllowedTime=OnlyDayTime`、`CooldownHours=4`；`DwarfCorp/World/Events/ScheduledEvent.cs:10-61, 193-222`）。

## Alternatives considered

- **固定间隔随机抽事件** — 最强论据是实现最短、无状态、玩家可预期平均节奏；但无法避免连续高难度事件叠加，也无法让"和平事件"为后续硬事件让路；预算模型只用几个浮点状态就获得了反馈调节，因此被采纳。
- **按玩家财富/人口/军队等指标直接查表决定强度** — 最强论据是能精确"针对玩家"；但需要维护大量衡量函数与阈值，且事件之间的叠加仍会失控。DwarfCorp 的预算通过 `Difficulty` 把异质事件折算成统一量纲，难度配置散落在事件 JSON 中，调整内容即可调平衡。
- **不做预告、到点直接触发** — 最强论据是更突然、更有惊吓感；但预告队列同时承担了"最多 2 个待发事件""避免同名连发""按冷却顺延""给 UI 展示未来难度"四项职责，若没有队列就需在每个事件里重复这些状态，因此保留预告结构（其内容也会显示在控制台 `FORECAST` 面板，`DwarfCorp/GameStates/Play/PlayState-Input.cs:415-418`）。

## Consequences

- **收益**：事件强度长期均值受控；内容定义者只需填 `Likelihood/Difficulty/AllowedTime/CooldownHours` 与 `$type` 子类即可扩展；负难度事件（商队）自然形成"危机后喘息"节奏；玩家可通过面板看到未来难度变化。
- **成本与已知上限**：预告最多 2 条且 `Snapshot` 无存档独立性说明（`Scheduler` 由 `WorldManager` 重新创建，`DwarfCorp/World/WorldManager-Loading.cs:216-222` 处与任务/教程一起初始化，`Forecast` 本身为运行态）；事件逻辑必须写 C# 子类，JSON 不能表达新行为；`AddRandomEvent` 仅 100 次重试，事件库稀疏或预算过紧时可能长期不补预告；随机来自全局 `MathFunctions.Rand`，不可回放。
- **重访信号**：若发现某难度下长时间没有事件或反复同一事件，应检查 `TargetDifficulty` 收敛值与候选过滤；若事件需要玩家交互或链式后续，应把 `Forecast`/`ActiveEvents` 纳入存档并加冷却字段；若要确定性模拟，应把 `Random` 注入为世界级种子流。

## Verification

- 调度常量与更新：`DwarfCorp/World/Events/Scheduler.cs:10-30, 122-147`。
- 预算与抽签：`DwarfCorp/World/Events/Scheduler.cs:49-63, 82-119`。
- 事件基类与 JSON 实例：`DwarfCorp/World/Events/ScheduledEvent.cs:10-61, 193-222`；`DwarfCorpContent/World/Events/SendTradeEnvoy.json`。
