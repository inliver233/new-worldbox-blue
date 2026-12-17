# Agent Note: SaveLoad 确定性回归与瞬态事件重建

Status: implemented

## Problem

这个项目的模拟建立在“局部确定性 RNG（格子+日期+offset 哈希）+ 事件驱动跳日期 + 自适应更新跨度”之上（见 [事件驱动惰性调度](../architecture/2026-12-17-event-driven-lazy-scheduling.md)）。任何看似无害的改动——遍历顺序、`RngOffsets` 偏移、一次额外的随机调用、事件生成顺序、`NormalizeProminenceValues` 的舍入——都可能让同一 seed 的世界走向不同的历史。作者需要能证明“存档→读档→继续模拟”与“不存档一直模拟”结果一致，并且能从庞大的事件流中定位第一次分歧。

## Decision

- **端到端测试 `SaveLoadTest`**：继承 `AutomatedTest`，阶段枚举为 `Generation → GenerationIterations → SavePrecheck → Save → SaveIterations → LoadPrecheck → Load → LoadIterations`（`Assets/Scripts/Tests/SaveLoadTest.cs:15-28`）；每帧迭代上限 `MaxIterationsPerUpdate = 500`、`MaxCallsToGroupUpdate = 1000`、`MaxTimePerUpdate = 0.1f`（`:31-34`）。
- **以“事件快照 + 调用计数”做对比**：测试记录存/读/继续模拟前后的事件列表及 `WorldEventSnapshot`（`WorldEvent.GetSnapshot()`，`WorldEvent.cs:142-145`；`CellGroupEvent.GetSnapshot()`，`CellGroupEvent.cs:36-39`），并统计 `AddMigratingPopulation / AddGroupToUpdate / GroupUpdate / GetNextLocalRandom` 的调用次数（`SaveLoadTest.cs:71-80`），用于在首个分歧点打印调用栈与调试消息。
- **调试消息溯源基础设施**：`Manager.TracingData{GroupId, PolityId, FactionId, ClusterId, RegionId, Longitude, Latitude, Priority, LastSaveDate}` 与 `Manager.RegisterDebugEvent`（`#if DEBUG`，`Manager.cs:129-151`）；各实体的 `Update/AddGroupToUpdate/Generate...` 在关键处按 ID 精确命中时输出 `SaveLoadTest.DebugMessage`（如 `World.cs:1393-1408`、`CellGroup.cs:1796-1828`、`Faction.cs:547-554`）。`TerrainCell.GetNextLocalRandomInt` 还能在 `#if DEBUG` 下用 `Manager.TrackGenRandomCallers` 回溯调用者（`TerrainCell.cs:913-958`）。
- **存档契约服务于确定性**：`World.Synchronize()` 把运行时容器折叠为有序 List（`World.cs:618-723`）；`CellGroup.Synchronize()` 以 `List` 重排 prominence 并重建字典，保证与存档文件顺序一致（`CellGroup.cs:3520-3546`）；`Identifiable` ID 为 `InitDate:D1:idSuffix:D19` 字符串（`Identifiable.cs:68-71`），避免依赖对象引用；`NormalizeProminenceValues` 以 `RoundToSixDecimals` 规避浮点“隐藏位”（`CellGroup.cs:3077-3078`）。
- **瞬态事件读档重建**：`UpdateCellGroupEvent / MigratePopulationEvent / TribeFormationEvent` 构造时 `DoNotSerialize = true`（`UpdateCellGroupEvent.cs:16`、`MigratePopulationEvent.cs:92`、`TribeFormationEvent.cs:13`），序列化时被过滤（`World.cs:958-966`）；读档时 `CellGroup.FinalizeLoad()` 依据 `NextUpdateDate/UpdateEventSpawnDate`、`HasMigrationEvent/Migration*`、`HasTribeFormationEvent/TribeFormationEventDate` 重新构造并 `World.InsertEventToHappen`（`CellGroup.cs:3665-3696`）。
- **读档重算地形再叠改动**：`Manager.LoadWorld()` 反序列化后 `StartInitialization(justLoaded:true)` → `GenerateTerrain(TerrainNormal)`（`SkipIfLoaded` 保留 `Modified` 格）→ `FinishInitialization` → `World.FinalizeLoad` 8 段固定顺序（`Manager.cs:1599-1668`、`World.cs:2350-2514`、`:3528-3539`）；`TerrainCellAlterationList` 只存被改格（`World.cs:690-701`、`:725-735`）。
- **语言生成也有独立测试**：`LanguageGenerationTest` 生成 10 个语言并打印冠词/示性/翻译例句（`LanguageGenerationTest.cs:11-120`）。

## Alternatives considered

- **只做单元测试（对每个类单独断言）**：快、定位准；但无法覆盖“全局事件顺序 + 随机偏移 + 存读档重建”这类跨系统耦合导致的历史分歧——而这正是本项目最易坏的维度。被否。
- **用录屏/回放（record & replay 输入）验证**：能验证表现层，但无法捕捉纯模拟层的隐性随机/顺序变化，且无头运行成本高、失败定位差。被否。
- **实时断言式校验（每次 prominence 归一化/每次随机调用做幂等检查）**：在 `#if DEBUG` 下已有部分（如 `if (float.IsNaN(...)) throw`、`TotalPolityProminenceValue > 1` 警告，`CellGroup.cs:2793-2826`、`:3080-3084`）；但全量校验会显著拖慢模拟且只能抓“不变量被破坏”，抓不到“合法的另一种历史”。作为补充保留，未作为主验证手段。
- **完全依赖外部确定性框架/回放引擎**：成本高、与 Unity 主线程/生命周期耦合；项目选择自研 `AutomatedTest` + 快照对比。

## Consequences

- **收益**：把“改代码不能改变历史”变成可执行回归；为 RNG 局部化、双缓冲提交、瞬态事件重建等设计提供护栏；调试消息在分歧点可复现定位。
- **代价与已知上限**：① 测试代码与调试钩子散落全工程（`#if DEBUG` 大量块、`SaveLoadTest.DebugMessage` 注释掉的调用，如 `World.cs:917-935`），增加阅读噪声与维护成本；② 测试本身依赖全局静态注册表与 Mod 加载顺序，用例脆弱；③ `SaveLoadTest` 的断言仍以事件/调用计数为主，对“数值漂移但事件序列一致”的文化/prominence 误差不敏感；④ 没有显式的存档版本号/迁移器，读档一致性更多依赖“重算 + 重建”的约定（`[推断]`）。
- **重访信号**：若把模拟移到多线程/并行，需要为每实体 RNG 与事件合并顺序补充新的确定性契约；若存档格式改为二进制/JSON，需要重新验证 `Synchronize/FinalizeLoad` 的顺序假设。
