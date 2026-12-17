# Agent Note: 五信号时间管理器与慢更新 10 桶轮转

Status: implemented

## Problem

模拟里有三类频率截然不同的工作：角色每帧的移动/状态机与 Lua `OnFastUpdate`（如门的开合动画）必须逐帧；有组件的家具与 stockpile 的 `OnUpdate`（如 `Stockpile_UpdateAction` 每次检查并可能创建任务、`AirPump_OnUpdate` 每帧搬运气体）数量随建筑数增长，每帧全跑会让中后期卡顿；电力/流体网络、温度扩散、任务检查只需固定游戏时间间隔（0.2 s、1 s、5 s）。同时需要暂停、模态对话框、6 档倍速与“下一帧再做”的延迟执行，而且不能把时间逻辑散落在各系统的 `Update()` 里。

## Decision

`GameController.Update` 只调 `TimeManager.Instance.Update(Time.deltaTime)`（`Assets/Scripts/Controllers/GameController.cs:71-74`）；所有系统通过 `TimeManager` 的五个 C# 事件或 `IUpdatable` 注册获得节拍。

- **五信号**（`Assets/Scripts/Models/Time/TimeManager.cs:66-86`）：`EveryFrame(time)`（传未缩放实时 delta）、`EveryFrameNotModal(time)`、`EveryFrameUnpaused(deltaTime)`、`FixedFrequency(TotalDeltaTime)`（暂停也触发）、`FixedFrequencyUnpaused(TotalDeltaTime)`。`Update` 顺序为：`deltaTime = time * TimeScale` → `EveryFrame(time)` → 执行并清空 `nextFrameActions` → 非模态 `EveryFrameNotModal(time)` → 若未暂停 `GameTime += deltaTime`；`EveryFrameUnpaused(deltaTime)`；`ProcessUpdatables(deltaTime)` → 若 `TotalDeltaTime >= GameTickDelay`（0.2 s 游戏秒，`GameTickPerSecond=5`）触发两个 FixedFrequency 事件并重置累计 → `TotalDeltaTime += deltaTime`（`TimeManager.cs:175-221`）。
- **订阅者**：`World.AddEventListeners` 订 `EveryFrameUnpaused += TickEveryFrame`（内部只调 `GameEventManager.Update` 与 `ShipManager.Update`）与 `FixedFrequencyUnpaused += TickFixedFrequency`（`PowerNetwork.Update`、`FluidNetwork.Update`，各自再按 `secondsToTick=1.0f` 节流）；`TemperatureDiffusion` 订 `FixedFrequency`（含暂停）；`Scheduler` 构造时订 `EveryFrameUnpaused += Update`；`QuestController` 订 `FixedFrequencyUnpaused` 并按 5 s 节流（`World.cs:209-213, 576-590`；`TemperatureDiffusion.cs:25-32`；`Scheduler.cs:32-38`；`QuestController.cs:18-33`）。
- **快/慢 IUpdatable**：`RegisterFastUpdate` 每帧调 `EveryFrameUpdate(dt)`；`RegisterSlowUpdate` 把对象放进 10 个桶（`FramesInSlowUpdateCycle=10`）中当前最短的桶（`OrderBy(list => list.Count).First()`），`ProcessUpdatables` 每帧只更新当前 `timePos` 的桶并传入 `accumulatedTime.Sum()`（10 帧累计 delta），同时环形推进 `timePos`（`TimeManager.cs:32-37, 223-250, 306-312`）。角色在 `CharacterManager.Create` 注册快更新（`CharacterManager.cs:58-62`）；家具按 `RequiresFastUpdate/RequiresSlowUpdate`（由 `EventActions.HasEvent("OnFastUpdate"/"OnUpdate")` 或组件的 `RequiresFastUpdate/RequiresSlowUpdate` 决定）注册（`Furniture.cs:153-155`；`FurnitureManager.cs:79-87`）。
- **下一帧队列**：`RunNextFrame(Action)` 入队，下一帧 `Update` 最前执行（`TimeManager.cs:182-190, 327-330`）；用于 `TemperatureDiffusion` 在 `FloodFillEnded`/`Resize` 后延迟 `RebuildMap`（`TemperatureDiffusion.cs:82-94`）与 `Utility.UpdateGrid` 复位 `gridUpdatedThisFrame`（`Utility.cs:551-559`）。
- **暂停与倍速**：`GameController.IsPaused = TimeManager.IsPaused || IsModal`（`GameController.cs:26-37`）；倍速由 `possibleTimeScales = {0.1, 0.5, 1, 2, 4, 8}`（默认位置 2）乘到 `deltaTime`（`TimeManager.cs:30, 45-49, 256-280`）；`WorldTime` 由 `GameTime * 90` 换算为 2999 年起的 15 天/季、4 季/年历法（`TimeManager.cs:118-129`；`WorldTime.cs:18-77`）。

## Alternatives considered

- **用 Unity 的 `Update()`/`FixedUpdate()`/`InvokeRepeating` 直接驱动各系统** — 最强论据是符合 Unity 惯例、零框架代码、可自由调 `Time.timeScale`；但 Unity `Time.timeScale` 无法让 UI/模态对话框保持实时而只冻结模拟；固定步长的相位由引擎决定，各系统各自 `Update` 无法保证“全局阶段顺序”；Lua 的 `OnFastUpdate` 与调度器需要统一的游戏时间；暂停/倍速/模态统一语义无法表达。故弃用。
- **所有系统统一每帧更新，仅靠把重逻辑做成 Lua 协程/延迟** — 最强论据是实现最简单，没有 10 桶轮转的状态与 `accumulatedTime` 累计误差；但建筑数增长后每帧家具 `FixedFrequencyUpdate` 与 Lua 回调成为主瓶颈，而项目又不能在 Lua 侧调度（`Scheduler` 依赖时间管理器），且轮转能把峰值摊到 10 帧。故采用轮转。
- **基于调度器的离散事件（每对象注册下一次 tick 的时间戳，最小堆驱动）** — 最强论据是每个慢对象的周期严格一致，不依赖桶数与注册顺序；但当时 `Scheduler` 本身挂在 `TimeManager` 上、且家具的 `OnUpdate` 是与“每帧动画插值”混在一个 `FixedFrequencyUpdate` 中，改造面大。此路更适合自研，记录为本仓库未选的更优解。

## Consequences

- **收益**：单一入口即可实现暂停/倍速/模态；新增系统只需订事件或实现 `IUpdatable`；慢更新轮转把 stockpile 等每帧建任务的 Lua 负载摊到 10 帧；`RunNextFrame` 解决了在事件回调/遍历中重建图与重置状态标志的重入问题；`WorldTime` 与 `GameTime` 分离让历法显示与游戏速度解耦。
- **代价与已知上限**：固定频率用“累计后清零”而非补步，低帧率下实际节拍慢于 5 Hz，且 `FixedFrequency`（含暂停）与 `FixedFrequencyUnpaused` 两类订阅的暂停语义不一致（温度在暂停时仍演化，电/水不跑）；慢更新桶按“最短桶”动态分配，谁在哪个桶、何时被调取决于历史，缺乏确定性；`EveryFrameUnpaused` 传缩放后 delta 而 `EveryFrame` 传实时 delta，易误用；10 桶累计 delta 在丢帧/暂停恢复时可能跨过大间隔；`ProcessUpdatables` 每帧为快/慢列表复制数组（分配 GC）；`TimeManager` 为静态单例但生命周期由 `WorldController.Destroy` 手动置空（`WorldController.cs:205-211`），场景切换后新实例会重置 `IsPaused=false`，这是“主菜单 `MainMenuController.Start` 设 `IsPaused=true`，切到 `_World` 后靠 `CleanInstancesBeforeLoadingScene → Destroy → 懒建新 TimeManager` 才恢复运行”的隐式机制（`MainMenuController.cs:45`；`SceneController.cs:105-113`）。
- **重访信号**：需要确定性模拟/回放或远程联机时，必须改为固定步长累加器（每帧 `while (acc >= step && steps < max) { Step(step); }`）、统一每秒系统周期为步长整数倍、并把慢更新从“桶轮转”改为按显式周期（每 N 步）调度；若帧率波动导致慢更新视觉不同步，也需重访。
