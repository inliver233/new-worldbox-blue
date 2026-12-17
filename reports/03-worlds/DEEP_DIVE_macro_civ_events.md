# Worlds / World History Simulator 子系统二次深挖：事件驱动离散时间、PolityProminence 归一化向量、解析人口与自适应周期

- 仓库：`repos/03-worlds`（C# + Unity 6000.2.7f2，MIT，commit `ef2bba6880ba6319d38755150062fbfc2589ffa4`）
- 文档性质：对 `reports/03-worlds/REPORT.md` 的二次深挖，不重复总览结论，聚焦实现级公式、数值推演、边界行为、静态审计发现的缺陷与可迁移设计。
- 本文覆盖专项主题 1–3 与第 5 部分的字段表/迁移设计入口；主题 4（DSL）、主题 5（世界生成与脏格渲染）、主题 6（字段表、迁移蓝图、避坑清单）见同目录 `DEEP_DIVE_macro_civ_events_part2.md`。
- 证据口径：全部结论来自对源码的静态阅读（未启动 Unity、未运行测试），行号均指 commit `ef2bba6` 对应文件、从 1 开始计数。标注约定：`[推断]` 表示由代码静态推导但未运行验证；`[归纳]` 表示跨多处代码归纳；`[证据]` 表示代码注释或 changelog 直接写明。
- 路径约定：文中锚点均相对 `repos/03-worlds/`，例如 `Assets/Scripts/WorldEngine/World.cs:1347-1496`。为行文简洁，在所属目录已明确的段落中也使用 `World.cs:1347`、`CellGroup.cs:1887` 这类“文件名:行号”简写，其完整路径分别为 `Assets/Scripts/WorldEngine/World.cs`、`Assets/Scripts/WorldEngine/Groups/CellGroup.cs`（其余同理，均可在仓库中以文件名唯一检索到）。

本文新增（相对主报告）的重点增量：

1. 事件队列 `BinaryTree` 的静态审计：`RemoveNode` 不递减 `Count`，在“存档时清理无效内部事件”路径上可造成 `Count` 漂移，并存在后续空树非空计数导致空引用的推导路径；同日事件 LIFO 顺序在存读档后反转。
2. 日期跳跃的完整状态机：`_dateToSkipTo` 在 `EvaluateEventsToHappen`、`Update`、`SetMaxTimeToSkip` 三处的收缩/覆盖规则，以及“每帧最多推进 `speed*0.02` 天”与 20ms 真实时间预算的精确关系。
3. 局部确定性 RNG 的真实熵源与碰撞面：`PerlinNoise.GetPermutationValue` 只取坐标低 8 位，`Longitude` 相差 256 的格点可能共享同一随机流；字符串 `GetHashCode()` 进入持久化偏移量。
4. `PolityProminence` 归一化不是守恒的：`CalculateProminenceDeltaOffset` 的全局平移 + 归一化会扭曲比例，本文给出数值对照。
5. `CalculateNextUpdateDate` 每个因子的取值范围、数值算例与上下界（5 年–16 万年），以及闭式人口公式“20 年/100 年/1000 年”的数值表。
6. 迁徙从压力、相对价值、有效占用、概率、旅行时间到落地合并/拆分的全公式链，以及海陆迁徙数值例。

---

## 1. 事件驱动离散时间模拟

### 1.1 三函数契约与端到端调用链

Worlds 的模拟时间以“天”为唯一单位（`World.YearLength = 365`，`World.CurrentDate` 为 `long` 天数，见 `Assets/Scripts/WorldEngine/World.cs:28`）。模拟推进不是“每帧 tick”，而是由 `GuiManagerScript.Update` 在每帧驱动下面这条链：

```
GuiManagerScript.Update()                                  [Assets/Scripts/2D/GuiManagerScript.cs:681-760]
 ├─ EnterPlayMode 累加 _accDeltaTime += Time.deltaTime      [GuiManagerScript.cs:693]
 ├─ maxSimulationDateSpan = ceil(speed * _accDeltaTime)     [GuiManagerScript.cs:703]
 ├─ if (_simulationDateSpan < maxSimulationDateSpan)        [GuiManagerScript.cs:707]
 │   ├─ maxDateSpanBetweenUpdates = ceil(speed * 0.02)      [GuiManagerScript.cs:709]
 │   ├─ while ((lastUpdateDate + maxDateSpan) > CurrentDate) [GuiManagerScript.cs:717]
 │   │   ├─ world.EvaluateEventsToHappen()                  [World.cs:1347-1496]
 │   │   ├─ if (!TryResolvePendingDecisions()) break        [GuiManagerScript.cs:721-725]
 │   │   ├─ dateSpan += world.Update()                      [GuiManagerScript.cs:730]
 │   │   └─ 真实耗时 > 0.02s 则 break（每帧时间预算）        [GuiManagerScript.cs:744-748]
 │   └─ _simulationDateSpan += dateSpan
 └─ 可选自动存档、事件消息出栈
```

`World` 对外只暴露三个时间推进入口，三者职责严格分离：

| 入口 | 锚点 | 职责 | 关键前置/后置条件 |
|---|---|---|---|
| `Iterate()` | `World.cs:1271-1276` | 组合调用 `EvaluateEventsToHappen()` + `Update()` | 测试/非 GUI 路径使用 |
| `EvaluateEventsToHappen()` | `World.cs:1347-1496` | 决定“下一天跳到哪”，并**至多触发一个**当天事件 | 入口 `CellGroupCount <= 0` 直接返回（连 `_dateToSkipTo` 都不设置） |
| `Update()` | `World.cs:1498-1694` | 真正推进世界状态一整套阶段，并把 `CurrentDate` 跳到 `_dateToSkipTo` | 左端事件仍在 `CurrentDate` 时直接 `return 0`，不更新任何状态 |

“每次只处理一个事件”是理解整套时序的钥匙。`EvaluateEventsToHappen` 在移除并触发一个当天事件后即返回（`World.cs:1440-1493`）；若同日还有更多事件，下一轮循环再次调用它。而 `Update()` 开头会重新 `FindLeftmost`，只要最左事件日期仍等于 `CurrentDate` 就 `return 0`（`World.cs:1503-1516`）。因此同一天的事件总是**先全部触发，再统一执行一次世界更新**；世界更新时看到的是当天所有事件的全部效果。

`World.Update()` 的完整阶段序列（`World.cs:1520-1626`，共 18 个调用点，顺序即代码顺序）：

1. `UpdateGroups()`（`World.cs:989-999`）：遍历 `_groupsToUpdate` 调 `CellGroup.Update()`，然后清空列表。
2. `MigratePopulations()`（`World.cs:1055-1072`）：两趟——先所有 `SplitFromSourceGroup()`，再所有 `MoveToCell()`。
3. `PostUpdateGroups_BeforePolityUpdates()`（`World.cs:1074-1089`）：先对全部已更新组跑 Step1，再统一跑 Step2。
4. `ExecuteDeferredEffectsOnGroups()`（`World.cs:1091-1097`）。
5. `RemoveGroups()`（`World.cs:1099-1107`）：对 `_groupsToRemove` 调 `Destroy()`。
6. `UpdateTerritories()`（`World.cs:1235-1259`）：对每个政体领土先 `RemoveCells`、再 `AddCells`、再 `Update`。
7. `SetNextGroupUpdates()`（`World.cs:1109-1117`）：对每个已更新组 `SetupForNextUpdate()`，并清空 `_updatedGroups`。
8. `RemoveFactions()`（`World.cs:1156-1160` 附近）。
9. `UpdateFactions()`。
10. `UpdatePolities()`（`World.cs:1224-1233` 附近）。
11. `RemovePolities()`。
12. `PostUpdateGroups_AfterPolityUpdates()`（`World.cs:1119-1141`）：处理受政体更新影响的组，再处理 `_groupsWithPolityCountChange`、`_groupsWithCoreCountChange`。
13. `UpdateTerritories()` 再次执行（注释明说“政体更新后边界可能又变了”，`World.cs:1592-1597`）。
14. `CalculateProminenceDistancesToCores()`（`World.cs:1001-1054`）：多源 BFS 更新核心距离。
15. `AfterUpdateGroupCleanup()`（`World.cs:1143-1151`）。
16. `ApplyFactionStatusChanges()`。
17. `TryAssignGroupEvents()`（向 CellGroup 钩子派发 mod 事件）。
18. `TryAssignFactionEvents()`。

随后“跳到下一个事件日期”（`World.cs:1639-1670`），计算 `dateSpan = _dateToSkipTo - CurrentDate`，赋给 `CurrentDate`，重置 `GroupsHaveBeenUpdated`/`PolitiesHaveBeenUpdated`，最后 `CleanupFactions()` 并返回 `dateSpan`（`World.cs:1672-1693`）。

**增量发现 1（静默冻结）**：`EvaluateEventsToHappen` 在 `CellGroupCount <= 0` 时于设置 `_dateToSkipTo` 之前就返回（`World.cs:1349-1350`），`Update` 同样在 `CellGroupCount <= 0` 时返回 0（`World.cs:1500-1501`）。这意味着世界一旦暂时没有任何人口组，即使事件队列里还有未来的部族/派系事件，时间也不会前进；只能等玩家/Mod 新建组或读档。`[推断]`

### 1.2 日期跳跃规则与 `_dateToSkipTo` 生命周期

`_dateToSkipTo` 是唯一记录“下一步走到哪天”的字段（`World.cs:360`），初始为 `long.MaxValue`（World.cs 字段初始化附近）。围绕它共有四条规则：

**规则 A：每次评估事件都先重置为“当前日期 + 最大可跳天数”。** `World.cs:1356`：

```csharp
_dateToSkipTo = CurrentDate + (Manager.SimulationPerformingStep ? 1 : MaxTimeToSkip);
```

`MaxTimeToSkip` 由 UI 速度决定（见 §1.6），默认值在 `World.cs:31` 为 `MaxPossibleTimeToSkip = int.MaxValue / 10 = 214,748,364` 天（约 58.8 万年）。`SimulationPerformingStep` 为真时本次只允许走 1 天。

**规则 B：若最左事件在未来，则跳两次中的较小者，并把单步标记消费掉。** `World.cs:1418-1436`：

```csharp
long maxDate = CurrentDate + MaxTimeToSkip;
if (Manager.SimulationPerformingStep) {
    maxDate = CurrentDate + 1;
    Manager.SetToPerformSimulationStep(false);
}
if (maxDate >= MaxSupportedDate) Debug.LogWarning(...);
if (maxDate < 0) throw new Exception(...);
_dateToSkipTo = (eventToHappen.TriggerDate < maxDate) ? eventToHappen.TriggerDate : maxDate;
```

注意 `eventToHappen.TriggerDate < maxDate` 是严格小于；相等时取 `maxDate`，数值相同无影响。`maxDate < 0` 只在 `CurrentDate` 接近 `long.MaxValue` 溢出时触发，而 `MaxSupportedDate = long.MaxValue`（`World.cs:27`），这是一个“理论上不可达但已防御”的分支。

**规则 C：更新阶段结束后再按新的最左事件二次收缩。** `World.cs:1639-1670`：`Update` 末尾重新 `FindLeftmost`；若存在未来事件且 `futureEvent.TriggerDate < _dateToSkipTo`，把 `_dateToSkipTo` 改小为该事件日期；若该日期 `<= 0` 直接抛异常。这就是“事件日期一定被命中”的保证：一次 `Update` 最多只推进到下一个事件的前一刻（事件当天到达，留给下一轮 `EvaluateEventsToHappen` 处理）。

**规则 D：UI 改速度只会把 `_dateToSkipTo` 往小压。** `SetMaxTimeToSkip`（`World.cs:894-913`）：

```csharp
MaxTimeToSkip = (value > 1) ? value : 1;
long maxDate = CurrentDate + (Manager.SimulationPerformingStep ? 1 : MaxTimeToSkip);
...
_dateToSkipTo = (_dateToSkipTo < maxDate) ? _dateToSkipTo : maxDate;
```

`SetMaxTimeToSkip` 对 `MaxTimeToSkip` 的 1 天下限、对 `_dateToSkipTo` 的“取 min”意味着它不能在当前评估周期内把日期**增大**；真正的增大发生在下一轮 `EvaluateEventsToHappen` 的规则 A。

**异常与日志**：`EvaluateEventsToHappen` 会发现 `TriggerDate < CurrentDate` 或 `> MaxSupportedDate` 并抛异常（`World.cs:1378-1389`）；`Update` 在最终 `CurrentDate > MaxSupportedDate` 时抛“unnoficial end of the game”（原文拼写如此，`World.cs:1688-1690`）。另外 `EvaluateEventsToHappen` 只检查 `CellGroupCount`，不检查是否有事件；队列为空时 `_dateToSkipTo` 停留在 `CurrentDate + MaxTimeToSkip`，随后 `Update` 会一直跳到上限或下一个新插入事件的日期。

**单步的精确语义**：单步并不是“走完当前日期”，而是“把 `_dateToSkipTo` 限制到 `CurrentDate + 1`”；若最左事件恰在明天（`TriggerDate == CurrentDate + 1`），`TriggerDate < maxDate` 为假，仍取 `maxDate`，结果相同。若最左事件就是今天，走的是当天事件分支，单步标记不会被消费（`SetToPerformSimulationStep(false)` 只在未来事件分支调用），这点在连续单步时值得留意。`[推断]`

### 1.3 事件队列 `BinaryTree` 的静态审计

事件队列是 `World._eventsToHappen`，类型 `BinaryTree<long, WorldEvent>`（`World.cs:290`），键为 `TriggerDate`。`BinaryTree` 是自写的**非平衡二叉搜索树**（`Assets/Tools/Scripts/BinaryTree.cs`），还带 `_leftmostItem`/`_rightmostItem` 缓存与父指针。

**插入语义（同日事件 LIFO）**：`BinaryTree.Insert`（`BinaryTree.cs:89-159`）在比较结果 `> 0` 时走右子树，否则（`<= 0`，含相等）走左子树：

```csharp
int comp = Comparer.Compare(item.Key, node.Key);
if (comp > 0) {
    isLeftmost = false;
    if (node.Right == null) { item.Parent = node; node.Right = item;
        if (isRightmost) _rightmostItem = item; break; }
    node = node.Right; continue;
} else {
    isRightmost = false;
    if (node.Left == null) { item.Parent = node; node.Left = item;
        if (isLeftmost) _leftmostItem = item; break; }
    node = node.Left; continue;
}
```

也就是说，**同一天的事件后插入者会成为更靠左的节点，先被 `FindLeftmost`/`RemoveLeftmost` 取出，表现为 LIFO**。这一行为没有显式设计说明，属于实现细节。`[归纳]`

**存读档会反转同日顺序。** `World.Synchronize()` 用 `_eventsToHappen.GetValues(FilterEventsToHappenNodeForSerialization, FilterEventsToHappenNodeEffect, true)` 导出事件（`World.cs:620`）；`GetValues` 是**中序遍历**（左→节点→右，`BinaryTree.cs:365-469`），所以列表顺序是“最左到最右”。读档时 `FinalizeLoad` 按该列表顺序逐个 `InsertEventToHappen(e)`（`World.cs:2464-2473`），而插入相等键仍是入左子树：原先左序遍历为 `[C, B, A]` 的三个同日事件，重新插入 `C → B → A` 后最左变成 `A`，触发顺序从 `C,B,A` 反转为 `A,B,C`。`[推断]` 依赖前提是列表中确有键相同的事件；`UpdateCellGroupEvent`、`MigratePopulationEvent` 等在下一次到期前可以同键，Mod 事件在同一 `TimeToTrigger` 下也会同键。

**静态审计发现：`RemoveNode` 不递减 `Count`。** `RemoveLeftmost`/`RemoveRightmost` 都会 `Count--`（`BinaryTree.cs:245-294` 等），但通用删除 `RemoveNode`（`BinaryTree.cs:296-363`）没有 `Count--`。而 `GetValues` 在 `removeNodesMarkedForRemoval == true` 时对 `MarkedForRemoval` 的节点调用 `RemoveNode(currentNode)`（`BinaryTree.cs:415-421`），只是当该节点恰为最左/最右时会转调 `RemoveLeftmost`/`RemoveRightmost`。`World.Synchronize()` 正是以 `removeNodesMarkedForRemoval: true` 调用 `GetValues`，且 `ValidateEventsToHappenNode` 会把“已失效/日期不匹配”的事件标 `MarkedForRemoval`（`World.cs:915-956`）；因此：

- 若一个被剔除的失效事件不是当时的最左/最右节点（队列中部），`RemoveNode` 把它摘掉但 `Count` 不变 → `Count` 虚高。
- `World.EvaluateEventsToHappen` 在 `_eventsToHappen.Count <= 0` 为假时直接取 `eventToHappen = _eventsToHappen.Leftmost` 并访问 `TriggerDate`（`World.cs:1364-1378`）；`Update` 也在 `Count > 0` 时访问 `Leftmost.TriggerDate`（`World.cs:1508-1516`）。`[推断]` 若存档后继续在同一个 `World` 实例运行，虚高的 `Count` 可以大于实际节点数；当实际节点最终被 `RemoveLeftmost`（会递减）清空后，残余正计数会让代码进入 `Leftmost == null` 分支而触发空引用异常。该路径需要满足“存档清理了中部失效事件且之后继续运行到队列耗尽”，但它是真实存在的状态不一致，修复只需在 `RemoveNode` 中补 `Count--` 并同步端点缓存。
- 同样由于 `GetValues` 在遍历中删除节点（`RemoveNode` 不提供安全迭代保证），遍历依赖 `Marked` 标志，删除后的指针悬挂是否在所有形状下都安全只能靠推理，建议单独写单元测试。`[推断]`

**复杂度**：非平衡 BST 在日期单调递增或大量同键时退化为链表：插入 O(n)、`FindLeftmost`/`RemoveLeftmost` O(1)（有左端点缓存与父指针），但插入会逐层比较。事件量级与人口组数量同阶（每组一个下轮更新事件 + 少量迁徙/部族事件），在数百到数千组时单次插入 O(n) 最坏在可接受边缘；对自研实现应换成堆/有序跳表，并把“同日批次”显式建模。`[归纳]`

### 1.4 事件对象模型、延迟/周期事件与序列化

`WorldEvent`（`Assets/Scripts/WorldEngine/Events/WorldEvent.cs`）是所有事件的基类，关键字段（`WorldEvent.cs:29-53`）：`Id`、`TriggerDate`、`SpawnDate`、`World`、`DoNotSerialize`、`FailedToTrigger`、`PrevId`、`AssociateNode` 相关标注等。生命周期方法（`WorldEvent.cs:127-210`）：

| 方法 | 语义 | 典型实现 |
|---|---|---|
| `AssociateNode(node)` | 插入树时把树节点回填给事件，便于后续 `RemoveNode` | 基类保存节点引用 |
| `IsStillValid()` | 触发/清理前判断目标是否仍存在 | 组/派系事件检查关联对象仍在 |
| `CanTrigger()` | 到期时的二次条件校验 | `MigratePopulationEvent` 重算迁移人口 |
| `Trigger()` | 执行效果 | 抽象方法 |
| `Cleanup()` / `Destroy()` | 触发后或失效清理 | Mod 事件在销毁时解绑 `EventSetFlag` 并可重挂 |
| `Reset(newTriggerDate)` | 复用事件对象再入队 | 见下 |
| `FinalizeLoad()` | 读档后恢复运行时引用 | `CellGroup.FinalizeLoad` 重建瞬态事件 |

**延迟/周期事件一览**（均插入同一棵事件树）：

| 事件 | 产生处 | 周期/延迟 | 序列化 | 说明 |
|---|---|---|---|---|
| `UpdateCellGroupEvent` | `CellGroup.SetupForNextUpdate`（`CellGroup.cs:1112-1171`） | `CalculateNextUpdateDate()` 自适应，下限 5 年、上限 16 万年 | `DoNotSerialize = true`；读档由 `CellGroup.FinalizeLoad` 用 `NextUpdateDate` 重建（`CellGroup.cs:3665-3695`） | 触发时把组加入更新队列 |
| `MigratePopulationEvent` | `ConsiderLandMigration`/`ConsiderSeaMigration`（`CellGroup.cs:1345-1534`） | 到达日期 `CurrentDate + travelTime`（4 天～数万年） | `DoNotSerialize`；`FinalizeLoad` 重建 | `CanTrigger` 重算可迁移人口，`Trigger` 调 `SetMigratingPopulation` |
| `TribeFormationEvent` | `CellGroup.PolityUpdateEffects`（`CellGroup.cs:2031-2068`） | 由知识值决定的指数等待，见下 | `DoNotSerialize`；`FinalizeLoad` 重建 | 一次性；条件不满足可被清理 |
| Mod 事件（`CellGroupModEvent`/`FactionModEvent`/`PolityModEvent`） | `EventGenerator.TryGenerateEventAndAssign` | `CurrentDate + (long)timeToTrigger + 1` | 序列化（`WorldEvent` 派生类） | 由 `EventSetFlag` 防重复挂载；可选 `repeatable` |
| 旧版发现事件等 | 历史加载器 | — | — | 与 mod 无关 |

周期事件的核心是“一个组同一时刻最多一个下次更新事件 + 最多一个迁徙事件”。`CellGroup` 持有 `UpdateEvent`/`PopulationMigrationEvent`/`TribeFormationEvent` 引用并复用（`Reset` 后重新入树，例如 `SetupForNextUpdate` 在 `UpdateEvent == null` 时 new，否则 `Reset(NextUpdateDate)`，`CellGroup.cs:1140-1154`）。因此正常情况下队列规模 O(组数)，而不是 O(时间步长)。

`TribeFormationEvent.CalculateTriggerDate`（`Assets/Scripts/WorldEngine/Events/Event Generation/TribeFormationEvent.cs:26-63`）给出可计算的时间尺度：

```
randomFactor = r^2, r = 格点局部随机浮点
socialOrganizationFactor = clamp(((socialOrganiationValue - 2)/(100 - 2))^2, 0.001, 1)
dateSpan = (1 - randomFactor) * (GenerationSpan * 100) / socialOrganizationFactor
targetDate = CurrentDate + dateSpan + GenerationSpan
```

`GenerationSpan = 7300` 天（20 年，`CellGroup.cs:14`），故基础等待为 `730,000` 天（2000 年）量级，除以 `socialOrganizationFactor` 后最快约 2000 年 + 20 年；`randomFactor` 减小可把等待推到 2000 年。`CanSpawnIn`（同文件 `:65-80`）要求人口 ≥ 部族最低人口、满足 `can_form_tribe` 属性且社会组织知识值 ≥ 6（`MinSocialOrganizationKnowledgeTribeFormation` 来自 `Clan.MinSocialOrganizationValue`）；`CanTrigger` 额外要求 `TotalPolityProminenceValue == 0`（`TribeFormationEvent.cs:82-103`），即只有完全无政体影响的组才能成部族。

**事件 ID 与溢出风险**：`CellGroupEvent.GenerateUniqueIdentifier`（`CellGroupEvent.cs:45-56`）的构成为

```
(triggerDate * 1,000,000,000) + (longitude * 1,000,000) + (latitude * 1,000) + eventTypeId
```

`long` 上限约 9.22e18，因此当 `triggerDate > 9.22e9` 天（约 2526 万年）时乘法溢出；而 `World.MaxSupportedDate` 是 `long.MaxValue`，`CalculateNextUpdateDate` 只与 `World.MaxSupportedDate` 比较（`CellGroup.cs:2234-2360`），并未把单个组的下次更新日期限制在 9.22e9 以内。所以理论上长期模拟（或极大时间跨度 Mod）会让事件 ID 碰撞/为负。`[推断]` 现实游玩很难到 2500 万年，但自研实现若沿用“日期×常量拼 ID”的写法，应改成独立的单调 UID 或把日期分离为键。

**序列化与读档**：`World.Synchronize()` 把有效且 `DoNotSerialize == false` 的事件写入 `EventsToHappen`（`World.cs:620`），保存前调用每个事件的 `Synchronize()`；`DoNotSerialize` 的瞬态事件不入档，而由宿主对象（`CellGroup`）在 `FinalizeLoad` 里依据 `NextUpdateDate`/`Migration*` 等已存字段重建（`CellGroup.cs:3588-3700`）。这保证了“保存时不丢周期计划，也不持久化事件树结构”。读档阶段 `FinalizeLoad` 的 Segment 7 会 `InsertEventToHappen(e)` 重建事件树（`World.cs:2464-2473`）。

### 1.5 局部确定性 RNG：公式、熵源与碰撞面

Worlds 不维护全局随机数流，而采用**无状态、按 (Seed, 格坐标, 日期, queryOffset) 寻址的局部随机函数**。核心实现在 `TerrainCell.GetLocalRandomInt`（`Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-977`）：

```csharp
public int GetLocalRandomInt(long date, int queryOffset, int maxValue)
{
    if (maxValue < 2) return 0;
    maxValue = Mathf.Min(PerlinNoise.MaxPermutationValue, maxValue);
    int dateFactor = unchecked((int)((date % 256) + (date % 7843)));
    int x = MathUtility.ProtectedAbs(unchecked(World.Seed + Longitude + queryOffset));
    int y = MathUtility.ProtectedAbs(unchecked(World.Seed + Latitude + queryOffset));
    int z = MathUtility.ProtectedAbs(unchecked(World.Seed + dateFactor + queryOffset));
    int value = PerlinNoise.GetPermutationValue(x, y, z) % maxValue;
    return value;
}
```

`PerlinNoise.GetPermutationValue(int x,int y,int z)`（`Assets/Tools/Scripts/PerlinNoise.cs:67-88`）取 `X=x&255, Y=y&255, Z=z&255`，经 512 项置换表三次查表得 24 位值：`AB + BB*256 + CB*65536`，范围 `[0, 16,777,215]`。`GetLocalRandomFloat` 再用 `value / (float)MaxPermutationValue`（`TerrainCell.cs:979-991`）。

它的优点非常突出：

- **调用顺序无关**：任何代码何时调用都不会扰动别的实体/格子的随机序列，天然适合“并行潜力 + 可重放”。
- **重放稳定**：给定 Seed 与日期，同一格子同一 offset 的随机结果恒定；`SaveLoadTest` 可以在每步后重放整世界来比对（`Assets/Scripts/Tests/SaveLoadTest.cs` 的迭代框架）。
- **无需序列化状态**：随机流不是状态，存档无需保存 PRNG 内部状态（但仍需保存 `Seed` 与 `CurrentDate`）。

同时它也有五个值得在自研项目里规避的局限：

1. **低 8 位碰撞与 256 周期**：`x,y,z` 只有低 8 位参与查表，而 `x = |Seed + Longitude + queryOffset|`、`y = |Seed + Latitude + queryOffset|`、`z = |Seed + dateFactor + queryOffset|`，三个坐标同时把 `queryOffset` 加上 256 会导致 `X,Y,Z` 完全不变 → 同一格同一天、相差 256 倍的 offset 得到同一随机值。同理，`WorldWidth = 400`（`Manager.cs:160`）大于 256，经度相差 256 的两列在纬度相同、`ProtectedAbs` 不跨符号边界时，`X` 相同、`Y` 相同、`Z` 相同，将共享同一随机流。`[推断]` 这不是理论问题，而是 400 宽世界的常态结构（列 0 与 256、1 与 257……）。
2. **日期项的可分辨性有限**：`dateFactor = (date % 256) + (date % 7843)`，两个不同日期若同时满足模 256 与模 7843 同余（最小公倍数 2,007,808 天 ≈ 5500 年）就会得到相同的 `z` 低 8 位分量；`z` 的低 8 位本身只依赖 `dateFactor + queryOffset`，实际上变成周期不超过 256 的循环向量。`[推断]`
3. **模偏差**：`GetPermutationValue % maxValue` 的 24 位值分布对非 2 的幂 `maxValue` 有微小偏差（最大偏差 < 1/2^24，可忽略）。
4. **浮点分辨率**：`GetNextLocalRandomFloat` 只有 2^24 个可能值（约 6e-8 步长），且返回值 ∈ [0, 1 - 2^-24]，永不为 1；对“除以随机数”“阈值极敏感”的公式要留意。
5. **字符串哈希进入持久化偏移**：`EventLoader` 把 `e.id.GetHashCode()` 存为 `IdHash`（`Assets/Scripts/WorldEngine/Events/Event Generation/EventLoader.cs:138`），`ModDecision` 构造函数用 `IdHash = id.GetHashCode()`（`Decisions/Decision Generation/ModDecision.cs:45-47`），`ModAction`、`PreferenceLoader` 等同样。若 C# 运行时对 `string.GetHashCode()` 做进程级随机化（.NET Core/.NET 5+ 默认开启），这些偏移量跨进程不一致，会导致读档后同一天同一目标的事件/决策随机结果改变、破坏跨平台/跨版本存档确定性；Unity Mono 下通常稳定，但属于隐藏假设。`[推断]`

偏移量约定集中在 `Assets/Scripts/WorldEngine/RngOffsets.cs`：如 `CELL_GROUP_CALCULATE_NEXT_UPDATE = 3`、`CELL_GROUP_PICK_MIGRATION_DIRECTION = 7`、`CELL_GROUP_UB_ACCULTURATION = 10`、`CELL_GROUP_PROM_ACCULTURATION = 11`，知识与偏好按 `10000/10100` 等分段，政体效果 `POLITY_UPDATE_EFFECTS = 50000`，部族/氏族/姓名各占一段，部族形成 `TRIBE_FORMATION_EVENT_CALCULATE_TRIGGER_DATE = 900003`。实体级再叠加 `GetHashCode()`（`Polity`/`Faction` 的哈希来自 `Identifier` 的 `InitDate` 与 `_idSuffix` 两个 long，见 `Identifiable.cs`/`Identifier.cs`）。分层偏移是“按域隔离、按实体展开”的好做法；缺陷是哈希与常量共用同一 int 空间且对 256 取模后可能撞车，并且表达式系统还会把“构造顺序”变成新的偏移来源（见 part2 §4）。

### 1.6 倍速、暂停与单步如何映射

倍速档位是静态数组 `Speed.Levels`（`Assets/Scripts/2D/Speed.cs:58-77`），单位是“天/秒”：

| 档位 | 值（天/秒） | 说明 |
|---|---|---|
| 1 | 1 | Max 1 Day / Sec |
| 2 | 7 | Max 7 Days / Sec |
| 3 | 30 | Max 30 Days / Sec |
| 4 | 365 | Max 1 Year / Sec |
| 5 | 3650 | Max 10 Years / Sec |
| 6 | 36500 | Max 100 Years / Sec |
| 7 | 365000 | Max 1000 Years / Sec |
| Max | `MaxPossibleTimeToSkip = int.MaxValue/10 = 214,748,364` | Unlimited |

映射链有三层：

1. **选档 → 世界最大步长**：`SetMaxSpeedToSelected`（`GuiManagerScript.cs:2465-2486`）计算 `maxSpeed = ceil(selectedSpeed * MaxDeltaTimeIterations)`（`MaxDeltaTimeIterations = 0.02f`，`GuiManagerScript.cs:24`），再 `Manager.CurrentWorld.SetMaxTimeToSkip(maxSpeed)`（`GuiManagerScript.cs:2480`）。所以每次 `EvaluateEventsToHappen` 默认最多推进 `ceil(speed * 0.02)` 天。例：1 年/秒 → `ceil(365*0.02)=8` 天/次；1000 年/秒 → `ceil(365000*0.02)=7300` 天/次；Unlimited → `ceil(214,748,364*0.02)=4,294,968` 天/次（约 11,767 年/次）。
2. **每帧 → 最多推进多少日期跨度**：`_accDeltaTime += Time.deltaTime`（`GuiManagerScript.cs:693`）；若 `_accDeltaTime > _maxAccTime(1.0f)`，则取整数秒扣除并**清空 `_simulationDateSpan`**（`GuiManagerScript.cs:695-701`）——这是防止卡顿后补偿性爆发的“丢时间”策略。`maxSimulationDateSpan = ceil(selectedSpeed * _accDeltaTime)`（`:703`）；只有 `_simulationDateSpan < maxSimulationDateSpan` 时才进入模拟循环（`:707`），循环上限是一帧内把时间推到 `lastUpdateDate + maxDateSpanBetweenUpdates`。每帧最多跑多少轮没有硬编码次数限制，而是由真实耗时阈值 `MaxDeltaTimeIterations(0.02s)` 截断（`:744-748`）。
3. **一轮循环 = 评估事件 + 决议 + 更新世界**：循环条件 `while ((lastUpdateDate + maxDateSpanBetweenUpdates) > world.CurrentDate)` 中的 `lastUpdateDate` 在循环前固定（`:713`），因此一帧内可能多次 `Update`，每次推进量 ≤ `maxDateSpanBetweenUpdates`，直到覆盖本帧预算或真实时间耗尽。若中间遇到需要玩家输入的决策，`TryResolvePendingDecisions()` 返回 false 则 `break`，本帧停止，等对话框处理（`:721-725`）。

**数值例**：1 年/秒档、60 FPS（`deltaTime ≈ 0.0167s`）。`maxSimulationDateSpan = ceil(365*0.0167) = 7`；`maxDateSpanBetweenUpdates = 8`；循环通常执行 1 次，世界推进 8 天，`_simulationDateSpan` 变成 8 ≥ 下一帧的 7，于是下一帧跳过模拟，累计帧时间追上后再跑。平均仍是 ~365 天/秒，但呈“8 天一跳、隔帧跳”的阶梯。若掉到 20 FPS（`deltaTime=0.05s`），`maxSimulationDateSpan=ceil(18.25)=19`，循环需跑 3 次（8×3=24 ≥ 19）才退出，若 3 次总计真实耗时超过 0.02s 则会提前截断，长期实际速度低于标称值——高倍速下单帧模拟算力是硬约束。`[推断]`

**暂停**：`PlayerPauseSimulation(bool state)` 设 `_pauseButtonPressed` 并 `HoldSimulation`；`HoldSimulation` 依次触发 UI 事件、`SetSimulationSpeedStopped`、`Manager.InterruptSimulation(state)`、`ResetAccDeltaTime()`（`GuiManagerScript.cs:3126-3157`）。模拟运行条件为 `Manager.SimulationCanRun && (Manager.SimulationRunning || Manager.SimulationPerformingStep)`（`GuiManagerScript.cs:683-684`），其中 `Manager.SimulationCanRun` 要求存在当前世界且 `CellGroupCount > 0`（`Manager.cs:384-392`）。`InterruptSimulation(bool state)` 用于“事件性暂停”（决策对话框、输入请求等），设 `_pausingConditionActive` 并同样 `HoldSimulation`（`:3137-3145`）；它与手动暂停是独立的两个布尔量，恢复时需两者都为假。`ResetAccDeltaTime()` 把 `_accDeltaTime` 与 `_simulationDateSpan` 清零（`:2515-2519`），防止暂停期间积累的时间在恢复瞬间“追帧”。

**单步**：`Manager.SimulationPerformingStep` / `SetToPerformSimulationStep(bool)` 只保留给调试与测试（`World.cs:1418-1426`）；`EvaluateEventsToHappen` 在未来事件分支把它改写成 `CurrentDate + 1` 并清除标记。注意 `World.Update` 在左端事件恰为当前日期时会返回 0，因此连续单步时“今天的事件”不会消耗单步标记（同规则 D 的补充）。

### 1.7 性能与复杂度小结 `[归纳]`

- 时间推进成本：不依赖帧率也不依赖“年”的长度，而依赖**到期事件数**与**被更新的组数**。队首事件日期之前的所有日期都不做任何格子级计算。
- 每帧上限：`maxSimulationDateSpan = ceil(speed * deltaTime)` 天内，受 20 ms 真实耗时预算限制；高倍速下每次 `Update` 最多推进 `ceil(speed*0.02)` 天，因此高倍速（例如 Unlimited）下每次 `Update` 直接把日期推进百万天级，人口用闭式公式一步补齐，而不是逐 tick 迭代——这是它能“一跳十万年”的原因（见 §3）。
- 事件树最坏 O(n) 插入（非平衡、同键入左）；建议自研使用最小堆或分层时间轮，并保持“一个实体一个计划事件”的对象复用。
- `EvaluateEventsToHappen` 一次只处理一个事件，同日 k 个事件需要 k 次外层循环 + 一次 `Update`；每次循环都重新 `FindLeftmost`（有缓存，廉价）。同日批量极大时，`Update` 的早期 `return 0` 会阻止阶段执行，成本仅为 k 次树操作。
- `World.Synchronize()` 做全图 80,000 格的 `GetTerrainCellAlteration` 扫描（`World.cs:698-710`），保存成本是 O(格子数) 而非 O(脏格数)；这是存档侧而非模拟侧开销。

环境的自动化提示（`CellGroup.MinChangeRate` 未使用、`World._eventsToHappenNow` 未使用、`PerformTerrainAlterationDrainageRegen` 标记 TODO unused 等）见 part2 避坑清单。

---

## 2. PolityProminence 归一化向量模型

### 2.1 表达方式与不变量

`PolityProminence` 是“某个 CellGroup 上某个 Polity 的影响权重”，存于 `CellGroup._polityProminences`（`Dictionary<Identifier, PolityProminence>`，`CellGroup.cs:227-228`）。所有政体的 `Value` 与“未组织群体（Unorganized Bands, UB）”的份额共享单位 1：

- `Value ∈ [0, 1]`；`TotalPolityProminenceValue = Σ Value ≤ 1`（属性，`CellGroup.cs:142-152`）；`UB = 1 - Total`（`GetUBandsProminenceValue`，`CellGroup.cs:2835-2838`）。
- 同一格上可能叠加多个政体（`PolityProminences` 列表用于高频遍历，`CellGroup.cs:258` 附近），U 最高者为 `HighestPolityProminence`，它决定该格归入哪个 `Territory`（`Territory.HasThisHighestPolityProminence`，`Territory.cs:143-146`）。
- **最小人口约束**：`MinProminencePopulation = 2`（`CellGroup.cs:28`）。任何政体在一个格上的支撑人口 `ExactPopulation * newValue < 2` 时，要么被标记移除，要么（`afterPolityUpdates` 之后）被抬到 `2 / ExactPopulation`（`SetPolityProminenceValue`，`CellGroup.cs:2967-3013`）。这避免了“极小数值无限存在”的浮点蠕变，也意味着每个格上每个政体的最小可表示份额约为 `2/人口`，人口越少可容纳的政体数越少。

主要字段（`Assets/Scripts/WorldEngine/Polities/PolityProminence.cs:8-114`）：

| 字段/属性 | 类型 | 含义 |
|---|---|---|
| `Value` | float | 归一化影响值 [0,1] |
| `Group` / `Polity` | 引用 | 所属组与政体 |
| `FactionCoreDistance` / `PolityCoreDistance` | float（-1 表示未计算） | 到最近派系核心/政体核心的加权距离（见 §2.5） |
| `ClosestFaction` / `ClosestFactionId` | 引用/Identifier | 最近核心所属派系 |
| `AdministrativeCost` | float 属性 | `Population * Value * (1 + FactionCoreDistance/500)`，上限 `Polity.MaxAdminCost / PolityProminenceCluster.MaxSize`（`PolityProminence.cs:75-89, 340-357`） |
| `NeighborProminences` | `HashSet<PolityProminence>` | 相邻格同政体的 prominence 集合 |
| `NeighborProminencesInPolity` | 枚举 | 邻格中属于同一政体的 prominence（含方向键），注释明确“顺序不保证，不得用于序列化或有顺序依赖的算法” |
| `Cluster` | `PolityProminenceCluster` | 行政区聚类 |
| `LastCoreDistanceSet` / `PrevCoreDistanceSet` / `LastCoreDistanceReset` | long | 距离缓存时间戳 |
| `MigrationPressure` | float | 本格该政体的迁徙压力 |

`NeighborProminences` 的维护由 `SetAllNeighborProminences` 等驱动（`PolityProminence.cs:475-496`），而距离计算依赖邻格集合。

### 2.2 每次更新的归一化流水线（含伪代码与数值反例）

所有来源的修改都先期写入三个“待处理量”：`_unorgBandsPromDelta`（UB 增量）、`_polityPromDeltas`（按政体累加的增量）、`_polityProminencesToRemove`。组更新后调用 `PostUpdatePolityProminences`（`CellGroup.cs:2675-2712`）：

```
CalculateNewPolityProminenceValues(afterPolityUpdates)   [CellGroup.cs:3094-3124]
 ├─ AddProminenceValuesToDeltas()                         [CellGroup.cs:2917-2934]
 │     UB delta += 1 - TotalPolityProminenceValue
 │     对每个现存 prominence：delta[p] += p.Value
 ├─ offset = CalculateProminenceDeltaOffset()             [CellGroup.cs:2936-2956]
 │     offset = min(0, UB delta, 所有 polity delta)        // 负值
 ├─ total = UpdateProminenceValuesWithDeltas(offset, after) [CellGroup.cs:3015-3050]
 │     对每个有 delta 的政体：
 │         newValue = delta[p] - offset
 │         SetPolityProminenceValue(...)；若返回 null 则把 newValue 并入 UB
 │     UB 份额 = UB delta - offset；若 ExactPopulation*UB >= 2 才计入 total
 ├─ NormalizeProminenceValues(total)                       [CellGroup.cs:3052-3086]
 │     p.Value = RoundToSixDecimals(p.Value / total)
 └─ RemovePolityProminences / CalculateProminenceValueTotals
```

**关键点 1：offset 是“全局平移”，不是守恒转移。** 作者在 `CalculateProminenceDeltaOffset` 里留下注释：“This is not a proper solution. A better one would require … recording transactions …”（`CellGroup.cs:2937-2941`）。`offset` 取所有增量（含 UB）中的最小值（若非负则为 0）。把每个增量都减去这个负 offset，等价于给所有分量同时加一个正数 `|offset|`，之后整体归一化：

- 某个增量原本把 A 打到负数时，A 变成 0，其余分量统一“被放大”；归一化后其他政体分到的份额取决于放大后的总和，而不是最初语义意图中的“A 溢出的部分按比例给谁”。
- **数值对照**：设 A=0.1、B=0.2、UB=0.7；三个增量使 A 变到 -0.1（减 0.2）、B 变到 0.15（减 0.05）、UB 变到 0.69（减 0.01）。`AddProminenceValuesToDeltas` 后三者为 UB: 0.69、A: -0.1、B: 0.15；`offset=-0.1`。平移后 A=0、B=0.25、UB=0.79，`total=1.04`，归一化：A=0、B≈0.2404、UB≈0.7596。若按“A 只能丢到 0，超出部分视作补回 UB”的朴素守恒修补：A=0、B=0.15、UB=0.79，`total=0.94`，归一化：B≈0.1596、UB≈0.8404。两种做法对 B 的差异约 8 个百分点——offset 方案让 B 少得了份额。这解释了为什么“占比之和=1”在这种系统里与“变化守恒”是两件事：归一化只保证和，不保证谁该得多少。`[归纳]`
- 取整到 6 位小数（`MathUtility.RoundToSixDecimals`，`Assets/Tools/Scripts/MathUtility.cs:136-148`）是为避免浮点位级序列化差异（见 `NormalizeProminenceValues` 注释），但每次更新后 `Total` 可能略偏离 1（误差 O(10^-6 × 政体数)），`CalculateProminenceValueTotals` 会对 `> 1.0` 打警告（`CellGroup.cs:2787-2829`）。

**关键点 2：`SetPolityProminenceValue` 的“最小人口”分支会改变归一化分母。** 若 `ExactPopulation * newValue < 2` 且无法移除该 prominence（或处于 `afterPolityUpdates`），则 `newValue = 2 / ExactPopulation`（`CellGroup.cs:2975-2992`）。若 `SetPolityProminenceValue` 返回 null（被标记移除），`UpdateProminenceValuesWithDeltas` 把这个 `newValue` 并入 UB（`CellGroup.cs:3031-3039`）；而 UB 只有在 `ExactPopulation * UB份额 >= 2` 时才计入 `totalValue`（`CellGroup.cs:3042-3046`）——否则这部分份额在归一化前被直接丢弃，于是所有政体份额被放大到总和 1。这实际上是在“格子上没有足够人口撑起 UB 份额”时把 UB 份额重新分给政体。

**关键点 3：移除阶段与“政体更新后不可移除”。** `PostUpdatePolityProminences` 先 `RemovePolityProminences(!afterPolityUpdates)`（`CellGroup.cs:2678`），所以“之前”阶段可以真正移除，之后阶段只能保留并压到最小值。`AddPolityProminenceValueDelta` 对“已标记移除却又收到正增量”的情形：`ignoreRemoval=true` 会撤销移除标记，否则警告并 return；负增量直接 return（`CellGroup.cs:2856-2901`）。`CalculateNewPolityProminenceValues` 在 `afterPolityUpdates=false` 与 `true` 中都会被调用（前者在 `PostUpdate_BeforePolityUpdates_Step1` 链的 `PostUpdatePolityProminences()`，后者在 `PostUpdate_AfterPolityUpdates`），并各自归一化，因此同一次世界更新内一个组的 prominence 可能被归一化两次（若它既被组更新命中又被政体更新影响）。`[推断]` 这解释了 `PostUpdate_AfterPolityUpdates` 注释所说的“可能已经做过一次，没关系”。

### 2.3 五类写入来源与公式

**（1）政体自身的“向心漂移”——`Polity.GroupUpdateEffects`**（`Assets/Scripts/WorldEngine/Polities/Polity.cs:1347-1396`）。每个政体在每个受影响组的更新中调用一次：

```
T = totalPolityProminenceValue
coreDistancePlusConstant = coreFactionDistance + 10000      // CoreDistanceEffectConstant = 10000
distanceFactor = 10000 / coreDistancePlusConstant            // 0<f<=1，核心中心为 1
r = groupCell.GetNextLocalRandomFloat(POLITY_UPDATE_EFFECTS + polity.GetHashCode())
minTarget = 0.8 * T
targetTotal = (1 - minTarget) * (r * distanceFactor) + minTarget   // T 的 80%~100%
value_i = (targetTotal - T) * prominence_i / T
prominence_i' = prominence_i + value_i
timeFactor = timeSpan / (timeSpan + TimeEffectConstant)     // TimeEffectConstant = GenerationSpan*2500 = 18,250,000 天
delta = prominence_i * (-timeFactor) + prominence_i' * timeFactor
```

合并后即 `delta = (prominence_i * (1 + (targetTotal - T)/T) - prominence_i) * timeFactor = prominence_i * ((targetTotal - T)/T) * timeFactor`。含义：把“总政体份额”向当前值的 80%~100% 拉（距离越近越可能维持高位；`r` 是均匀[0,1)乘 `distanceFactor`），再按各自当前份额比例分配给各政体，之后用时间因子做指数趋近。`TimeEffectConstant = GenerationSpan * 2500 = 18,250,000` 天（5 万年），所以 1000 年的 `timeSpan` 下 `timeFactor = 365000/(365000+18250000) ≈ 0.0196`，漂移非常慢。若组不满足成部族属性（`HasRequiredTribeFormationProperties` 为假）则调用 `group.SetPolityProminenceToRemove(this)` 并返回（`Polity.cs:1357-1362`）。

**（2）文化同化驱动的此消彼长——`CellGroup.EvaluateAcculturation`**（`CellGroup.cs:1919-2006`）。对每个 prominence（跳过 `FactionCoreDistance < 0` 与待移除者）：

```
timeFactor = timeSpan / (timeSpan + GenerationSpan)
coreDistFactor = (FactionCoreDistance / 1000)^2          // 到派系核心距离的平方归一化
ubCoreDistanceFactor = 3 - coreDistFactor
ubOpenness = 1 - polityCulture.IsolationPreference
promOnUB = prominence.Value
if (ubCoreDistanceFactor < 0) { ubOpenness = 1 - groupCulture.IsolationPreference; promOnUB = 1; }

if (ubCoreDistanceFactor < 0 || TotalPolityProminenceValue < 1) {
    ubRandom = 0.8 + 0.4 * localRandom(CELL_GROUP_UB_ACCULTURATION + polityIdHash)
    ubAcculturation = clamp(ubOpenness * ubCoreDistanceFactor * promOnUB * ubRandom * timeFactor,
                            -0.75, 0.75)
    AddUBandsProminenceValueDelta(-ubAcculturation)
}

others = TotalPolityProminenceValue - prominence.Value
if (others > 0) {
    promRandom = 0.8 + 0.4 * localRandom(CELL_GROUP_PROM_ACCULTURATION + polityIdHash)
    promAcculturation = clamp((1 - polityCulture.IsolationPreference) * others * promRandom
                              * timeFactor * coreDistFactor, 0, 0.5)
    AddPolityProminenceValueDelta(prominence.Polity, -promAcculturation)
}
```

这组公式有两个反直觉但自洽的性质：

- **距离越远，政体越“掉份额”，且到 1732 以远，UB 反向“夺回”份额**。`coreDistFactor = (d/1000)^2`。`d=0` 时 `coreDistFactor=0`：UB 侧增量为 0，政体间互蚀项也为 0 → 核心处稳定。`d=1000` 时 `coreDistFactor=1`，`ubCoreDistanceFactor=2`：UB 项为负（`-ubAcculturation` 为负，即 UB 让渡给政体），政体互蚀项最大（`coreDistFactor=1`）。`d>√3·1000≈1732` 后 `ubCoreDistanceFactor<0`：`-ubAcculturation` 变为正，UB 份额增加（从政体份额中挤出，经归一化实现）。同时 `ubCoreDistanceFactor<0` 时改用本组孤立偏好、`promOnUB=1`，不再依赖当前 prominence 值——边远地区无论政体多弱，UB 都按距离平方增长。`[推断]` 由公式直接推得，未运行验证。
- **政体间互蚀只发生在“他者存在”的格**：`others>0` 才有项，且与 `others` 成正比、与 `coreDistFactor` 成正比、被 `clamp(0, 0.5)`；核心处为 0，所以两个政体在共同核心附近不会互相蚕食，争锋集中在 1000–1732 距离带。`[推断]`

**（3）迁徙的拆分与合并——`MigratingPolityPopulation` / `MigratingUnorganizedBands`。** 迁徙事件触发时 `CellGroup.SetMigratingPopulation` 依据 `ProminencePercent`、`_prominenceValueDelta` 与目标格构造迁徙体（`CellGroup.cs:507-664`）；落地时 `SplitFromSourceGroup` 先从源组扣减（`SourceGroup.AddPolityProminenceValueDelta(Polity, -_prominenceValueDelta)`，`MigratingPolityPopulation.cs:92`），目标格 `MergeIntoGroup` 再增加（同文件 `:134`）；UB 迁徙同理调用 `AddUBandsProminenceValueDelta(±_prominenceValueDelta)`（`MigratingUnorganizedBands.cs:90,115`）。注意 `MigratePopulationEvent.CanTrigger` 会在触发时用当前人口重算：`popToMigrate = (promPop - 2) * ProminencePercent + 2`，取整后 `ProminencePercent = _population / promPop`，`_prominenceValueDelta = ProminencePercent * promValue`（`MigratePopulationEvent.cs:120-145`）；也就是说延迟期间源组人口变化会被吸收，且迁徙者永远至少带走 `MinProminencePopulation` 对应的份额。合并时用 `percentageOfPopulation = Population / (target.Population + Population)` 的混合比例调整目标格的 prominence（`MigratingPolityPopulation.cs:110-139`）。海上迁徙到空格新建 `CellGroup` 时，构造参数 `addProminence = polityPop.Type != MigrationType.Sea`（`CellGroup.cs:308` 附近），即跨海落地的殖民点初始不携带原政体 prominence——这是 0.3.4 alpha 2 之后“政体只能通过迁徙扩张、且只允许在核心区迁徙”的配套设计（`changelog.md:5-21`）。

**（4）建部族时的初始占位——`Tribe`。** `Tribe` 构造函数（`Polities/Tribe.cs:35-61`）在把部族写入格子的 prominence 时，初始值取 UB 份额的 0.5~1 倍（借助局部随机），即新部族上台时并不会立刻清零 UB，而是先占 UB 的一部分，随后由 §2.3(1)(2) 的漂移/同化继续演化。之后 `Tribe.AddProminence` 等沿用统一管线。

**（5）Mod/效果写入。** 表达式/实体层通过 `GroupEntity` 的 `add_prominence` 等属性调用 `AddPolityProminenceValueDelta`（或经 `Polity` 的 `AddProminence`）；这些写入和其他来源共用同一归一化入口，因此 Mod 作者不必自己保证和为 1（也正因如此，Mod 无法精确指定绝对份额，只能指定增量意图）。`[归纳]`

### 2.4 领土、文化、语言的统一表达

**领土**由“最高 prominence”决定而非单独字段：`PolityProminence.Cluster` 只在政体领土内存在；`CellGroup.SetHighestPolityProminence` 在最高值变化时更新 `Territory`：先从旧领土移除、再加入新领土，并触发 `ApplyCoreHighestProminenceChange`（`CellGroup.cs:718-739, 800-826`）。`FindHighestPolityProminence`（`CellGroup.cs:3391-3412`）取严格 `>` 的当前最高者，所以并列时谁先出现在字典迭代顺序里谁赢——字典顺序在 .NET 中不应被视为契约，且 `PolityProminences` 列表与字典的填充顺序有关，这会影响领土归属的确定性。`[推断]`

**文化**不是独立的“文化格”标量，而是“每个格子自己的 `CellCulture` + 各政体通过 prominence 施加的文化影响”。`CellGroup.Update` 中先 `Culture.Update(timeSpan)`，再 `UpdatePolityProminences(timeSpan)`（同化），再 `UpdateProminenceCulturalProperties(timeSpan)`，让每个 prominence 对偏好/活动/知识按自身 `Value` 与 `timeSpan` 施加更新（`CellGroup.cs:1706-1771`; `CellCulture.cs:411-487`）。`CellCulture.UpdateProminenceCulturalProperties` 会调用具体文化属性的 `AddPolityProminenceEffect`（例如 `CellCulturalKnowledge.AddPolityProminenceEffectInternal`，`Cultures/Knowledges/CellCulturalKnowledge.cs:236-298`），其影响系数正比于 prominence 值；`Culture` 还有 `MinimumSkillAdaptationLevel()` 与 `MinimumKnowledgeProgressLevel()`（`CellCulture.cs:768-835`），作为 §3.4 自适应周期的 `circumstancesFactor` 输入。文化属性的合并/反合并（`CellCulture.MergeCulture`/`UnmergeCulture`、`CellCulturalPreference.Merge/Unmerge`、`CellCulturalActivity`）多为 TODO/近似实现（见 part2 避坑清单）。

**语言**是文化属性中最“硬”的一个：`CellCulture.PostUpdateProminenceCulturalProperties` 规定，当本格 `Language == null`，或 `prominence.Value >= Group.HighestPolityProminence.Value` 时，把本格 `Language` 直接替换为 `polityCulture.Language` 并标记该格更新（`CellCulture.cs:493-509`）。也就是说语言不做平滑插值，而是“最高者（含并列）整格替换”；`PolityCulture` 自身的语言来自其核心格（`PolityCulture.cs:18-35`），并在核心变更/新派系文化时生成新语言（`PolityCulture.GenerateNewLanguage`，同文件 `:42-84`）。这解释了为什么语言地图通常比政体/文化地图更“块状”——它是最高 prominence 的分段常值函数。

### 2.5 核心距离、行政成本与簇分裂

**核心距离**是 prominence 的系统级“场”：`World.CalculateProminenceDistancesToCores`（`World.cs:1001-1054`）使用队列做多源 BFS：从 `_promsWithCoreDistToCalculate` 出发，弹出 prominence 调 `CalculateNewCoreDistances()`；若其距离发生变化，则把邻格中需要重算的 prominence 入队，并对默认最近派系的 prominence 调 `SetDefaultClosestFaction`。`PolityProminence.CalculateNewCoreDistances`（`PolityProminence.cs:188-233`）在 `NeighborProminencesInPolity` 上取 `FactionCoreDistance + edgeCost` / `PolityCoreDistance + edgeCost` 的最小值，另提供 `CalculateShortestFactionCoreDistance`/`CalculateShortestPolityCoreDistance`/`CalculateShortestCoreDistance`（`:259-335`）作为辅助。边的代价与 `TerrainCell` 的邻居距离（`NeighborDistances`，含海拔差的 3D 欧氏距离，`TerrainCell.cs:1265-1294` 的 `CalculateDistance`）相关；`MaxCoreDistance = 1e12`（`PolityProminence.cs:10`）用作不可达上限。`PostUpdate`/`RequireRecalculations`（`:453-473`）在 prominence 变化时把自身加入待重算集合，`ResetCoreDistances`/`ResetNeighborCoreDistances`（`:362-448`）负责清空与初始化。由于 `NeighborProminencesInPolity` 顺序不保证，并列最短距离的决胜依赖集合迭代顺序——与 2.4 的并列问题同源，属于确定性隐患。`[推断]`

**行政成本与行政负载**：单个 prominence 的 `AdministrativeCost = Population × Value × (1 + FactionCoreDistance / 500)`，上限 `Polity.MaxAdminCost / MaxSize = 1e12 / 50 = 2e10`（`PolityProminence.cs:12-13, 340-357`）。`Polity.RunCensus`（`Polity.cs:921-969`）累加各簇的成本，`CalculateAdministrativeLoad`（`Polity.cs:1759-1779`）计算 `TotalAdministrativeCost / socialOrganizationValue`；`Clan` 的负载还乘 `Influence`（`Factions/Clan.cs:194-231`）。事件触发条件里直接比较这个负载（例如氏族分裂事件对 `administrative_load` 与领袖 `wisdom` 的阈值），因此行政成本是“距离×人口×份额”三者的乘积——边远的大人口格会成为行政负担来源。

**簇（`PolityProminenceCluster`）** 用于把同一政体内地理相邻的 prominence 分组统计：`MaxSize = 50`、`MinSplitSize = 25`（`Polities/PolityProminenceCluster.cs:9-10`）；`Polity.AddToCluster`（`Polity.cs:1047-1160`）在相邻 prominence 间扩散；当簇大小超过 50 时，`Split`（`PolityProminenceCluster.cs:219-292`）从一个起点做 BFS，把至少 `MinSplitSize` 个节点移入新簇，从而让原簇回到 ≤50 的大小（“50 触发、至少 25 切开”，两簇都可继续增长）。`RequireNewCensus` 把簇标记为需要重算，`RunCensus`（`:72-91`）本应累加成本：

```csharp
foreach (PolityProminence prominence in _prominences.Values) {
    TotalAdministrativeCost =
        Mathf.Min(prominence.AdministrativeCost + prominence.AdministrativeCost, MaxAdminCost);
    float polityPop = prominence.Group.Population * prominence.Value;
    TotalPopulation += polityPop;
    ProminenceArea += prominence.Group.Cell.Area;
}
```

**这是明确的 bug**：赋值而非 `+=`，且把单项成本加了自己一遍。后果：`TotalAdministrativeCost` 等于“最后一个 prominence 的 2 倍成本（封顶）”，完全丢失累加语义；簇行政成本失真 → `Polity.TotalAdministrativeCost` 与 `CalculateAdministrativeLoad` 随字典遍历顺序波动（最后一个元素决定结果）。主报告的摘要已提及该 bug，这里补充其影响面：任何以行政负载为条件的派系/政体事件（分裂、叛乱、治理效率）都会在簇元素数 ≥2 时被低估或随迭代顺序漂移。`[推断]`

### 2.6 边界如何计算

边界完全由 `Territory` 维护（`Assets/Scripts/WorldEngine/Territory.cs`），核心字段（`Territory.cs:37-57`）：`Cells`（`HashSet<TerrainCell>` 当前领土）、`InnerBorderCells`、`OuterBorderCells`、`EnclosedAreas`、`_cellsToAdd/_cellsToRemove`、`_outerBorderCellsToValidate`、`_invalidatedEnclosedAreas`、`Polity`、`RegionAccess` 计数等。

更新流程分三步，且 `World.UpdateTerritories` 先把所有领土 `RemoveCells`、再统一 `AddCells`、最后 `Update`（`World.cs:1235-1259`），这是为了处理“同一天多个格变更归属时不要出现中间态的两格同时属于两政体/都不属于”。

- **内边界（InnerBorder）**：`IsPartOfBorderInternal(cell)` 为“该格在领土内，且至少有一个邻居不在领土内”（`Territory.cs:79-93`）。`AddCellInternal`/`RemoveCell` 会把相关格标记为内边界待验证。
- **外边界（OuterBorder）**：`IsPartOfOuterBorder(cell)` 为“该格不在领土内（`!HasThisHighestPolityProminence(cell)`），但至少有一个邻居在领土内”（`Territory.cs:269-283`）。`BuildOuterBorder(startCell)` 从边界候选做 BFS，把沿海/邻接的外圈格收入 `OuterBorderCells`（`:285-319`）；`UpdateOuterBorders` 只重算 `_outerBorderCellsToValidate` 中的候选（`:321-338`）。
- **封闭无人区自动纳入**：`AddEnclosedAreas()`（`Territory.cs:348-389`）对每个待验证的外边界起点调用 `Border.TryGetEnclosedCellSet(Cells, out enclosedSet, CanAddCellToEnclosedArea)`（`Terrain/Border.cs:38-93`）。`Border` 先判 `IsSetOutside`：若集合在矩形四边都存在“外部”格（Top 上方、Left 左侧、Bottom 下方、Right 右侧），说明集合可能被外部连到地图边缘，直接返回 false；否则从 Top 开始以非对角邻居 BFS 找被 `Cells` 围住的 `enclosed` 集合；若 `enclosedSet.Area > RectArea` 抛异常；`enclosedSet.Area == 0` 返回 false。`CanAddCellToEnclosedArea` 限定只纳入“非液体海、且 `Cell.Group == null` 的无人格”，这正是 changelog 0.3.4 写的“被领土完全包围的陆地算同一领土（但仅当无人居住）”（`changelog.md:5-21`）。资格与否由 `TryAddCell` 决定（`Territory.cs:680-775`）。
- **失效/回滚**：当某个内边界格被移除导致封闭区破口时，`InvalidateEnclosedArea` 把这些格从 `Cells` 移出并重置外边界验证（`Territory.cs:105-141`）；下一次 `Update` 再重新评估。
- **区域可达性（RegionAccess）**：`TryAddCell` 会取 `cell.GetRegion(Polity.Culture.Language)`（按语言懒生成的区域）并递增 `IncreaseAccessToRegion`，相邻非水格若属于其他区域则递减其计数（`Territory.cs:656-775, 845-887`），因此边境变化会增量影响区域通达度，进而回到 §2.3(2) 的 `coreDistFactor` 与 §3 的迁徙核心区判定。
- **两次 `UpdateTerritories`**：第一次在 `SetNextGroupUpdates` 之前，第二次在 `PostUpdateGroups_AfterPolityUpdates` 之后（`World.cs:1541-1547, 1592-1597`）。之所以需要两次，是因为 §2.3(1)(2) 的 prominence 漂移先把归属改了（第一次），政体更新又可能改核心/派系（第二次）。这也意味着同日领土可能在两个时点重算，对边界的“最终一致”是等下一轮 `Update`，而不是同一时点。

### 2.7 扩张/收缩/融合/分裂机制汇总表

| 过程 | 机制 | 主要公式 | 周期/触发 |
|---|---|---|---|
| 扩张（领土） | 最高 prominence 格被邻格吸收 + 封闭无人区自动纳入 | 无显式扩张公式；由 §2.3(1) 的漂移与迁徙合并把 prominence 抬到最高者 | 组自适应更新日 + 每次 `Update` 的 `UpdateTerritories` |
| 收缩（领土） | 最高 prominence 降为 0/被他人超过；内边界重算 | `SetPolityProminenceValue` 最小人口 2；`RemovePolityProminences` | 更新日 + 政体更新后 |
| 扩张（影响力） | `GroupUpdateEffects` 把总份额拉向 80–100% 原值（非增长）；真正增长来自他格迁徙与同化（`EvaluateAcculturation` 的 UB 项） | 见 §2.3(1)(2) | 每格每政体每次更新 |
| 融合（文化/语言） | 文化属性按 prominence 加权更新；语言最高者整格替换 | `UpdateProminenceCulturalProperties`；`prominence.Value >= Highest` 替换语言 | 组每次更新 |
| 分裂（行政簇） | 簇 >50 时 BFS 切出 ≥25 | `MaxSize=50`、`MinSplitSize=25` | 加入 prominence 时 `AddToCluster` |
| 分裂（政体） | `Polity.Split`（`Polity.cs:437-464`）、`Faction`/`Clan` 分裂事件由行政负载等条件驱动 | `administrative_load = TotalAdministrativeCost / socialOrganizationValue` | 事件驱动（mod 决策/事件） |
| 合并（迁徙） | 目标组按人口比例混合 prominence 与文化（`BufferCulture`） | `percentage = Population/(target.Population+Population)` | 迁徙事件触发时 |

---

## 3. 解析人口与自适应更新周期

### 3.1 组级状态与“人口”的两种表示

`CellGroup` 是人口与文化的聚合代理（一个格至多一个，`Cell.Group` 反向引用）。关键人口字段（`CellGroup.cs:45-105`）：

- `ExactPopulation`：`float`，精确（连续）人口；代码注释 `// TODO: Get rid of 'float' population values`（`CellGroup.cs:52`）。这是所有解析公式的状态量。
- `Population`：`int` 属性，对 `ExactPopulation` 取整（`CellGroup.cs:268`）；`PreviousExactPopulation` 记录上次更新的值（`CellGroup.cs:49, 1717`）。
- `OptimalPopulation`：`int`，每轮 `SetupForNextUpdate` 用 `Cell.EstimateOptimalPopulation(Culture)` 重算（`CellGroup.cs:1116-1120`）。
- `ChangePopulation(float popDelta)`（`CellGroup.cs:985-998`）：`ExactPopulation += popDelta; ExactPopulation = Mathf.Max(0, ExactPopulation)`；人口降到 <2 时在 `PostUpdate_BeforePolityUpdates_Step1` 标记移除（`CellGroup.cs:1035-1041`）。
- `UpdatePopulation(long timeSpan)` 即 `ExactPopulation = PopulationAfterTime(timeSpan)`（`CellGroup.cs:1887-1890`）。

`float` 的 24 位尾数意味着整数表示在 16,777,216 以上不再精确（步进 2、4…）；对动辄百万级人口的后期世界，`(int)ExactPopulation` 与人口差分会有精度抖动。`[推断]` 这在 `NaturalGrowthRate` 极小（0.075/7300 ≈ 1.03e-5/天）时尤其明显：小 population delta 会直接被 float 舍入吃掉。“每个格人口量级”估算见 §3.3 的数值例（单格上限约数万到十数万），整组超过 1600 万通常不会出现，但多个组求和、Mod 直接 `change_population` 时需注意。`[推断]`

### 3.2 闭式人口公式 `PopulationAfterTime` 与数值推演

实现：`CellGroup.cs:2393-2476`。时间参数虽命名为 `long time`（注释误写 “// in years”），实际单位是**天**，因为 `timeFactor = NaturalGrowthRate * time / GenerationSpan` 中 `GenerationSpan = 7300` 天：

```
r = 0.075 * time / 7300
若 P < K（OptimalPopulation）：
    P' = K * (1 - (1 - P/K)^(2^r))
若 P > K：
    P' = K + (P - K) * exp(-5r)
若 P == K：返回 P
```

其推导可理解为：把“缺口比例” `u = 1 - P/K` 在时间参数下按 `u' = u^(2^r)` 衰减——`2^r` 是“缺口衰减的指数倍速”。注意 `r` 每 20 年才增加 0.075，所以 `2^r` 极接近 1；这不是经典 logistic（速率与 `P(K-P)` 成正比），而是“缺口比例的对数按指数时间推进”。超载侧则是指数衰减，速率是 `5r`，比增长侧快得多。

**数值表**（设 `K=1000`，初值 `P0=0.5K=500`；超载例 `P0=2K=2000`）：

| 经过时间 | 天数 | r=0.075·t/7300 | 增长侧 P'（P0=0.5K） | 超载侧 P'（P0=2K） |
|---|---|---|---|---|
| 10 年 | 3,650 | 0.0375 | 1-(0.5)^(2^0.0375)=1-0.5^1.0263≈0.5088K | 1000+1000·e^-0.1875≈1,829 |
| 20 年 | 7,300 | 0.075 | 1-0.5^1.0534≈0.5182K | 1000+1000·e^-0.375≈1,687 |
| 100 年 | 36,500 | 0.375 | 1-0.5^1.2968≈0.593K | 1000+1000·e^-1.875≈1,153 |
| 1000 年 | 365,000 | 3.75 | 1-0.5^13.45≈0.99991K | 1000+1000·e^-18.75≈1,000.0007 |
| 160,000 年（`MaxUpdateSpan`） | 58,400,000 | 600 | 0.5^(2^600)→0，P'→K | 1000+1000·e^-3000→K（float 下 e^-3000 为 0） |

由此得到两个可迁移的结论：

1. **超载收敛比欠载追赶快约 7 倍**（同等 `r` 下：超载剩 `e^-5r`、欠载缺口剩 `e^{-0.693·2^r}`；当 r 小，2^r≈1+0.693r，`e^{-0.693(1+0.693r)}` = 常数 0.5 × e^{-0.48r}；若定义半衰期，超载约需 5r=0.693→r=0.1386→约 13,500 天 ≈ 37 年；欠载从 P=0.5K 到 P=0.75K（缺口从 0.5 到 0.25）需 2^r=2→r=1→约 97,333 天 ≈ 267 年）。`[归纳]` 这会带来“人口崩溃后恢复很慢、过冲后回落很快”的宏观手感，适合模拟马尔萨斯式波动。
2. **大跨度的安全性**：`2^600` 在 float 溢出为 `+∞`，`(1-P/K)^∞ = 0`（当 0≤底<1）→ `P'=K`；`exp(-3000)` 下溢为 0 → `P'=K`。因此闭式公式对 `MaxUpdateSpan`（16 万年）级跳跃仍收敛到 K，不会因数值溢出产生 NaN（`K` 必须 >0；`P==K` 直接返回）。当 `K==0` 且 `P>0` 时走超载分支：`0 + (P-0)*e^-5r`，会被衰减到 0，符合“无承载力→消亡”。`[推断]`

### 3.3 承载量（OptimalPopulation）的全公式与算例

`OptimalPopulation = (int)TerrainCell.EstimatePopulationCapacity(Culture)`（`TerrainCell.cs:441-452`）。`EstimatePopulationCapacity`（`TerrainCell.cs:390-441`）步骤：

```
CalculateAdaptation(culture, out foragingCapacity, out survivability)
  survivabilityFactor = clamp01((survivability - 0.25) / 0.75); <=0 则 return 0
  accFactor = 0.25 + 0.75 * Accessibility
  capacity = ( foragingActivity * 10 * Area * foragingCapacity
             + farmingActivity  *  5 * Area * farmingCapacity
             + fishingActivity  *  1 * Area * fishingCapacity
             ) * survivabilityFactor * accFactor
  返回 max(0, capacity)
```

其中常量 `PopulationForagingConstant=10`、`PopulationFarmingConstant=5`、`PopulationFishingConstant=1`（`TerrainCell.cs:67-78`）。各分项：

- `CalculateAdaptation`（`TerrainCell.cs:300-346`）：按 `PresentBiomeIds` 的**相对存在度** `GetBiomePresence(biomeId)` 加权：若文化拥有该 biome 对应的 `SkillId` 技能值 `v`，则 `modifiedForaging += presence * biome.ForagingCapacity * v`，`modifiedSurvivability += presence * (biome.Survivability + v*(1-biome.Survivability))`；无技能时只贡献 `biome.Survivability`。然后农田修正：`modifiedSurvivability = modifiedSurvivability*(1-FarmlandPercentage) + FarmlandPercentage`；`foragingCapacity = modifiedForaging*(1-FarmlandPercentage)`；最后 `survivability *= 1 - clamp01(Altitude/MaxPossibleAltitude)`。两者 >1 会抛异常（设计上要求归一化）。
- `CalculateFarmingCapacity`（`TerrainCell.cs:353-365`）：`FarmlandPercentage * AgricultureKnowledge.Value`（无该知识则 0）。
- `CalculateFishingCapacity`（`TerrainCell.cs:372-383`）：`(0.5 * ShipbuildingKnowledge.Value + 0.5) * NeighborhoodWaterBiomePresence`——没有造船知识也有 0.5 的基础捕捞系数。
- **农田比例**由 `CellGroup.UpdateTerrainFarmlandPercentage`（`CellGroup.cs:2103-2153`）动态决定：`techValue = sqrt(AgricultureKnowledge.Value)`；`areaPerFarmWorker = techValue / 5`；`maxWorkableArea = areaPerFarmWorker * farmingActivityContribution * Population`；`availableArea = Area * terrainFactor`；`farmland = maxWorkableArea/(maxWorkableArea+availableArea) * terrainFactor`（`terrainFactor` 来自 `AgricultureKnowledge.TerrainFactor`，其 `TerrainFactorModifier = 1.5`、`MinAccessibility = 0.2`，`AgricultureKnowledge.cs:46-52`）。因此人口越多、知识越高，开垦比例越高，且上限是 `terrainFactor`。
- **知识增长**（`CellCulturalKnowledge.UpdateValueInternal`，`CellCulturalKnowledge.cs:149-232`）：`randomModifier = r^2`；`randomFactor = clamp(specificModifier - randomModifier, -1, 1)`；若 `randomFactor>0`，`target = Value + (int)((Limit - Value)*randomFactor)`，否则 `target = Value - (int)((0-Value)*randomFactor)`（向 0 衰减）；`timeEffect = timeSpan/(timeSpan + TimeEffectConstant)`；`newValue = Lerp(Value, target, timeEffect)`。农业知识 `TimeEffectConstant = GenerationSpan*2000 = 14,600,000` 天（4 万年，`AgricultureKnowledge.cs:17`），社会组组织知识为 `GenerationSpan*500 = 3,650,000` 天（1 万年，`SocialOrganizationKnowledge.cs:17`）。也就是说科技演进在“单次 tick 的 `timeSpan`”上做时间常数式的逼近，和人口、prominence 的“时间因子”风格一致。
- **`Area` 的几何**：`TerrainInitialization`（`World.cs:483-534`）设 `_cellMaxSideLength = Circumference/Width = 40075/400 = 100.1875 km`；每格 `Height = 100.1875`、`Width = sin(alpha) * 100.1875`（`alpha = (j/Height)*π`，j 为纬度索引）→ `Area = Height*Width` 在赤道约 10,037 km²、向两极按 sin 收缩。`MaxArea = _cellMaxSideLength²`（`World.cs:490-492`）。

**算例（假设值，仅用于说明量级）**：赤道格 `Area≈10,037 km²`、`Accessibility=0.5`。

- 纯采集：活动贡献 0.8、foragingCapacity=0.1、survivability=0.7 → `survivabilityFactor=(0.7-0.25)/0.75=0.6`、`accFactor=0.625`；容量 = `0.8*10*10037*0.1 * 0.6 * 0.625 ≈ 3,011`。
- 农耕为主：活动贡献 0.7、FarmlandPercentage=0.6、农业知识 0.5 → `farmingCapacity=0.3`；survivability 经农田修正 `0.7*0.4+0.6=0.88` → factor `0.84`；`0.7*5*10037*0.3*0.84*0.625 ≈ 5,533`。一格的“人口天花板”就是万级，和 `World.StartPopulationDensity=0.5`、起始总人口 100–100000（`World.cs:59-63`）配合，早期数十到数百格即可承载数万到数十万人。

### 3.4 自适应更新周期：`CalculateNextUpdateDate`

这是“解析人口 + 事件驱动”能吃下任意倍速的关键：每个组的下一次更新日期不是固定 tick，而是由当前状态算出的跨度（`CellGroup.cs:2265-2391`）：

```
randomFactor   = 1 - r^4                              // r = 本格本日局部随机浮点 [0,1)
migrationFactor= (1 - MigrationPressure)^4
skillFactor    = Culture.MinimumSkillAdaptationLevel()
knowledgeFactor= Culture.MinimumKnowledgeProgressLevel()
circumstancesFactor = min(migrationFactor, skillFactor, knowledgeFactor)
populationFactor = min(K / (0.0001 + |K - P|), 8000) // MaxUpdateSpanFactor = 8000
prominenceFactor = 1
if TotalPolityProminenceValue < 1: prominenceFactor = 1 - Total
for each prominence: prominenceFactor = min(prominenceFactor, prominence.Value)
prominenceFactor = max(prominenceFactor, 1e-5)
SlownessConstant = 100 * GenerationSpan = 730,000 天
mix = SlownessConstant * randomFactor * circumstancesFactor * populationFactor * prominenceFactor
span = QuarterGenSpan + ceil(mix)                     // QuarterGenSpan = 1825 天（5 年）
if span < 0: span = MaxUpdateSpan
span = clamp(span, QuarterGenSpan, MaxUpdateSpan)      // MaxUpdateSpan = GenerationSpan*8000 = 58,400,000 天
nextDate = CurrentDate + span
```

对应常量：`QuarterGenSpan = 5*365 = 1825` 天、`GenerationSpan = 7300` 天、`MaxUpdateSpan = 7300*8000 = 58,400,000` 天 = 160,000 年、`MaxUpdateSpanFactor = 8000`（`CellGroup.cs:13-16`）。`Update` 里对 `nextDate <= CurrentDate` 或 `> MaxSupportedDate` 的防御把日期置为 `int.MinValue`（`CellGroup.cs:2361-2386`）。

**算例表**（`SlownessConstant=730,000`）：

| 场景 | K vs P | randomFactor | circumstances | populationFactor | prominenceFactor | mix（天） | span（天/年） |
|---|---|---|---|---|---|---|---|
| 稳定成熟（P≈K、各项高） | P=K | 0.8 | 0.8 | min(8000) | 1.0 | 730000×0.8×0.8×8000×1 = 3.7376e9 | 封顶 58,400,000 天 = 160,000 年 |
| 中等（P=0.5K） | |P-K|=0.5K | 0.5904 (r=0.8) | 0.5 | 2.0 | 0.5 | 730000×0.5904×0.5×2×0.5 ≈ 215,500 | ≈ 217,300 天 ≈ 595 年 |
| 最小增长（P→0 或他因触底） | | 0→1 | 0→1 | 0.0001+ | 1e-5 | ≥0 | 1,825 天 = 5 年 |

解读：

- `min(P, 1e-5)` 的 `prominenceFactor` 下限使“没有任何政体且 UB 份额为 0 的异常格”不至于除零/卡死；`prominenceFactor` 取最小 prominence 值意味着**非核心的小份额政体是更新频率的驱动器**：格上有 0.01 的小政体 → span 至少被压到约 `730,000×0.01×…` 的量级。
- `circumstancesFactor` 的三个输入覆盖了“迁徙压力、技能适应、知识进度”（`Culture.MinimumSkillAdaptationLevel` 与 `MinimumKnowledgeProgressLevel` 取所有文化属性的最小值，`CellCulture.cs:768-835`），是“越落后越慢”的实现：迁徙压力大或技能/知识最低值小 → 因子小 → 更新更频繁（注意 `migrationFactor=(1-pressure)^4`，压力大→因子小→span 小→更新更密，是在“即将迁移/状态剧烈变化”时加密观测；知识/技能因子小同样加密，逻辑是“发展水平低→文明变化快/不稳定”）。`[推断]`
- 上界 160,000 年远超人类文明史，等于“一旦某文明稳定到接近承载量且无压力，模拟几乎不再为它花时间”；下界 5 年保证最坏情况下每 5 年至少有一次更新（除非它没有下周更新事件）。在 `Unlimited` 速度下，一次 `Update` 可跨几万到百万年，各组通过 `timeSpan` 的闭式/时间因子一步收敛，所以**更新频率随模拟速度下降而不是上升**。

### 3.5 迁徙：压力 → 相对价值 → 事件 → 落地

迁徙完全由组更新内的 `SetupForNextUpdate` 触发（每轮只有一次 `HasMigrationEvent` 机会），随后是延迟事件：

1. **压力**（`CellGroup.CalculateOverallMigrationPressure`，`CellGroup.cs:2212-2263`）：
   - 若本组已有迁徙事件，压力清零返回 0；`K<=0` 时把压力置 1 返回 1。
   - `populationFactor = P/K`；**< 0.90 时直接返回 0**（`minPopulationConstant = 0.90`）。
   - `pressure = max(UB 的邻域压力, 各 prominence 的邻域压力)`，并写入每个 `prominence.MigrationPressure`；`CalculateNeighborhoodMigrationPressure`（`:2175-2205`）对邻格取 `CalculateRelativeMigrationValue` 的最大值（≥1 即提前 break），再乘 `clamp01(20 * prominenceValue)`（份额低于 5% 时分母被线性压低）。
2. **相对迁移价值**（`TerrainCell.CalculateRelativeMigrationValue`，`TerrainCell.cs:632-698`）：

```
targetOccupancy = EstimateEffectiveOccupancy(sourceCulture, isPolity)
sourceOccupancy = sourceCell.EstimateEffectiveOccupancy(sourceCulture, isPolity, isSource=true)
occRatioFactor  = (sourceOcc+1000)/(sourceK+1000) - (targetOcc+1000)/(targetK+1000)
coreRegionFactor: 源不在核心区 ×10；目标不在核心区 ×(1/1000)
optimalityFactor = 2*(targetK+1)/((targetK+1)+(sourceK+1))
altitudeFactor   = CalculateMigrationAltitudeDeltaFactor(sourceCell)   // 见下
value = occRatioFactor * coreRegionFactor * optimalityFactor * altitudeFactor
```

`EstimateEffectiveOccupancy`（`TerrainCell.cs:530-623`）是“对方文化/政体对这片土地的有效占用”：对每个本格 prominence 的人口 `Group.Population*p.Value` 乘“攻击性因子”（若对方文化与源文化不同，用 `CalculateOccupancyAggressionFactor` 比较 `aggression` 维度；相同文化且非源格时，对 `p.Value>0.5` 的份额乘 `1+5*clamp01(p.Value-0.5)*2` 的“向内迁徙惩罚”）；若迁徙者是政体，则其他政体权重 ×1/100、UB 人口权重 ×1（反之 UB 迁徙时政体权重 ×100、UB 的 `ubAggrFactor` 带 0.25 门槛）。最后 `occupancy` 被当作“占据度”与 `K` 比较并加 1000 平滑（避免 `K=0` 除零）。`CalculateMigrationAltitudeDeltaFactor`（`TerrainCell.cs:459-473`）：`Δh = max(0,targetAlt) - max(0,sourceAlt)`；`altitudeDeltaFactor = 3*Δh/(sourceArea+targetArea)`；`= |altitudeDeltaFactor + 0.5|`（下坡偏好偏移）；`= 1/(altitudeDeltaFactor + 0.5)`。下坡（Δh 负）时 `altitudeDeltaFactor` 从 0.5 往下走，因子可到 2；上坡时因子 <1。
3. **概率与百分比**：`CalculateMigrationChance`（`CellGroup.cs:1329-1340`）给 `value` 加偏移 `-0.1*(1-MigrationPressure)`（压力越低越不想走），clamp01 得格概率；`CalculateProminencePercentToMigrate`（`CellGroup.cs:1543-1565`）在海/陆候选中对每个候选格取 `cellValue=clamp01(value)`，`valueFactor = cellValue/(cellValue+1)`，随机 `r`，`prominenceValToMove = minVal + (prominenceValue - minVal)*valueFactor*r`，`promPercent = prominenceValToMove/prominenceValue`；`minVal = prominenceValue * MinProminencePopulation / promPop`，即至少带走相当于 2 人口的份额。之后用独立偏移的 `attemptValue` 与 `cellChance` 比较（陆地 `CELL_GROUP_CONSIDER_LAND_MIGRATION_CHANCE=1`；海上 `CELL_GROUP_CONSIDER_SEA_MIGRATION=2`）。
4. **旅行时间**：
   - 陆地（`CellGroup.cs:1384-1435`）：`travelFactor = clamp(altitudeFactor² * survivability² * Accessibility, 1e-4, 1)`；`travelTime = ceil(0.01 * 365 * Cell.Width / (TravelWidthFactor * travelFactor))`。`TravelWidthFactor = _cellMaxSideLength = 100.1875 km`（`World.cs:497`）。赤道满因子：`ceil(0.01*365*100.1875/100.1875) = ceil(3.65) = 4` 天；最差因子 `1e-4`：`ceil(36,568)` ≈ 100 年。
   - 海上（`CellGroup.cs:1500-1534`）：`routeLengthFactor = (routeLength/1000)^2 * routeLength`；`migrationChance = cellChance * SeaTravelFactor/(SeaTravelFactor + routeLengthFactor)`；`travelTime = ceil(365 * routeLength / SeaTravelFactor)`。`SeaTravelFactor = 25 * seafaringSkill * shipbuildingKnowledge * TravelWidthFactor * (1+NavigationRangeModifier)`（`CellGroup.cs:2158-2167`）。例：`seafaring=0.2, shipbuilding=0.2, range=0` → `SeaTravelFactor=25*0.04*100.1875≈100.19`；`routeLength=100` → `travelTime=ceil(365*100/100.19)=365` 天 = 1 年；若距离 1000，因子 `routeLengthFactor=1e6`，概率被压到 `SeaTravelFactor/(SeaTravelFactor+1e6) ≈ 1e-4`，形成“越远越不可能、且越慢”。
5. **迁徙事件与落地**：`SetPopulationMigrationEvent` 复用 `PopulationMigrationEvent` 并 `InsertEventToHappen`，置 `HasMigrationEvent` 与一串镜像字段供存档（`CellGroup.cs:1575-1618`）。`MigratePopulationEvent.CanTrigger`（`MigratePopulationEvent.cs:95-148`）重算可迁徙人口：`popToMigrate=(promPop-2)*ProminencePercent+2`，`_population=(int)popToMigrate`，再回写 `ProminencePercent` 与 `_prominenceValueDelta = ProminencePercent*promValue`。`Trigger` → `Group.SetMigratingPopulation(...)`（`CellGroup.cs:507-664`）→ 下一个 `Update` 的 `MigratePopulations` 先 `SplitFromSourceGroup`、再 `MoveToCell`（`World.cs:1055-1072`）。`MigratingPopulation.MoveToCell`（`Groups/MigratingPopulation.cs:171-202`）把迁徙体合并进目标组或新建组，`MigratingPolityPopulation.MergeIntoGroup` 按人口比例融合文化并施加 prominence delta（`MigratingPolityPopulation.cs:110-139`）。

### 3.6 阈值与性能汇总

| 参数 | 值 | 作用 | 锚点 |
|---|---|---|---|
| `NaturalGrowthRate` | 0.105-0.03 = 0.075 | 人口时间因子 | `CellGroup.cs:20-24` |
| `GenerationSpan` / `QuarterGenSpan` | 7300 / 1825 天 | 更新周期基准与下限 | `CellGroup.cs:13-14` |
| `MaxUpdateSpan` | 58,400,000 天（16 万年） | 更新周期上限 | `CellGroup.cs:16` |
| `MaxUpdateSpanFactor` | 8000 | populationFactor 上限 | `CellGroup.cs:15` |
| `MinProminencePopulation` | 2 | 政体份额最小人口 | `CellGroup.cs:28` |
| 迁徙压力门槛 | `P/K ≥ 0.90` | 低于则无迁徙 | `CellGroup.cs:2244-2248` |
| 迁徙旅行时间 | 陆地最少 4 天；海上 `ceil(365*L/F)` | 延迟事件跨度 | `CellGroup.cs:1402-1403, 1528` |
| 特有“间隔过密”保护 | `migrationFactor=(1-pressure)^4`、`randomFactor=1-r^4` | 让极端情况 span 更短、但四阶压低随机噪声 | `CellGroup.cs:2279-2288` |
| 自适应 tick 事件数 | 每组最多 1 个 Update + 1 个 Migration + 0/1 个 TribeFormation | 队列规模 O(组数) | `CellGroup.cs:1112-1171, 1575-1618` |

性能上，这一设计把“时间精度”与“计算量”解耦：普通观察者看到的逐日推进只存在于低倍速（每 `Update` 推进 ≤ 8 天）；在 1000 年/秒以上，世界每次只更新“到期的组”，而每组的内部演化由闭式公式 + 时间因子完成，所以 58.4M 天的跨度并不会造成一年多的一次迭代。`[归纳]` 代价是：(a) 事件跨越边界时（迁徙落地、政体更新、mod 事件）这些瞬时变化只在离散的到期时刻被应用，会存在“时间量化”误差；(b) `timeSpan` 越大，线性时间因子 `t/(t+c)` 的非线性漂移越接近一次性跳变，历史轨迹依赖跳的粒度（不同速度下可能不严格同轨迹）；(c) 需要确保所有状态量都能对任意 `timeSpan` 一步求解，任何遗漏（如知识为整数截断、`ExactPopulation` 为 float）都会产生速度相关的偏差。`[推断]`

---

（下文：主题 4–6 见 `DEEP_DIVE_macro_civ_events_part2.md`）
