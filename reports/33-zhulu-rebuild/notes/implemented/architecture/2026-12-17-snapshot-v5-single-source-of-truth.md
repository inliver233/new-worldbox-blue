# Agent Note: 快照即权威：Schema v5 分区注册表 + world_id 防串档 + 原子写

Status: implemented

## Problem

Mod 的持久化状态分散在三十余个领域管理器里（天命、官制、国策、财政、科举、党争、史册……）。旧方案把系统数据序列化成竖线分隔的字符串，塞进宿主的 `Kingdom.custom_data` / `MapStats.custom_data` 作为权威源，读档时再逐段解析回内存。这条路线在真实存档里暴露了两个不可修复的缺陷：

1. **读档时序不可靠**：`custom_data` 由宿主在 `loadWorld` 过程中迟到恢复，Mod 在 `loadWorld` 回调里读到的可能是空值或旧值；天命消失、串档由此而来（`Scripts/Persistence/ZhuluSnapshot.cs:13-16` 的注释原文：「不再依赖王国 custom_data（其读档时序不可靠——曾致天命消失/串档）」）。
2. **字段错位不可维护**：每条记录是一个位置协议串（如 `has_mandate|mandate_value|below6_since|dynasty|era|emperor|trend0|trend1|trend2`，见 `ZhuluSnapshot.cs:34-35`），任何系统加一个字段都要同步改序列化与解析两端，漏改一处就是静默错位。

同时，宿主存档本身会随世界生成/读档出现「读错档」「新世界沿用旧世界 ID」的串档问题：同一次游戏会话里先后读两个档、或在主菜单新建世界但 `MapBox.generateNewMap` 未触发（`ZhuluSaveCore.cs:211-213` 注释记录 0.51.2 主菜单新世界不触发该钩子），旧数据就会污染新世界。

另有一层：宿主存档是游戏自己写的，Mod 的快照是另写的文件，两者不是一次事务——快照写失败而宿主存档成功，会留下「游戏档是新的、Mod 数据是旧的」的残缺档，比存不了档更糟（`ZhuluSaveCore.cs:51-54`）。

## Decision

存档以**快照文件为唯一权威源**（`zhulu_snapshot.json`），结构为 Schema v5：注册表驱动的分区字典，每个系统声明强类型 State POCO 并注册一次；读档同步恢复，不依赖 `custom_data` 里的业务数据。`custom_data` 只保留一个字段 `zlr_world_id` 作为世界身份标记（`ZhuluSaveCore.cs:20-21`）。

### 1. 分区接口与注册表（`Scripts/Persistence/ZhuluSaveSchema.cs:25-135`）

```csharp
public interface ISnapshotSection { string SectionName { get; } }
public interface ISnapshotSection<TState> : ISnapshotSection where TState : class
{
    Dictionary<string, TState> CaptureStates();          // 内存 → 状态；World 未就绪返回空字典
    void ApplyStates(Dictionary<string, TState> data);   // 状态 → 内存；缺键 = 不动内存
}
```

- `ZhuluSaveSchema.Register<TState>(owner)` 幂等，同名重注册以最后一次为准并告警；注册时把 `CaptureStates`/`ApplyStates` 烘焙成闭包 `SnapEntry{Name, StateType, CaptureBoxed, ApplyBoxed}`，运行期零反射（`ZhuluSaveSchema.cs:43-93`）。
- `CollectAll(snap)` 遍历注册表，任一分区异常即上抛（严格存档依赖此语义）；`RestoreAll(snap)` 遍历注册表，段缺失跳过，JToken 按登记的 `StateType` 用 `MakeGenericType` 显式转回 `Dictionary<string, TState>`，单个分区损坏只记 Error 不连坐其他分区（`ZhuluSaveSchema.cs:95-133`）。
- 载荷约定：键 = 王国 ID 或 `"__global__"`；`TState` 允许是 `string`（历史卷轴协议原样保留）。
- 系统侧只需实现接口并在 `ZhuluSaveCore.EnsureSchemaRegistered` 追加一行 `Register`；新增持久化系统零改 SaveCore 的 Collect/Restore 主路径（`ZhuluSaveCore.cs:271-304`，当前 25 个分区）。

### 2. 容器与版本（`Scripts/Persistence/ZhuluSnapshotV5.cs:11-45`）

`ZhuluSnapshotV5{Version=5, WorldId, SavedAtYear, Sections}`，`Serialize` 用 Newtonsoft 缩进 JSON；`Deserialize` 对 `Version < 5` 返回 null（本版本不承担旧档迁移，由调用方提示并按新世界初始化）。`Version` 字段留在快照顶层，读档前先 `SnapshotVersionOf(probe)` 判版本（`ZhuluSaveCore.cs:174-184, 353-371`）。

### 3. 保存：收集 → 严格模式 → 原子写 → 轮转备份（`ZhuluSaveCore.cs:55-158`）

- `Save(saveFolder)` 由 `ZhuluSavePatch.SaveWorld_Prefix`（`SaveManager.saveWorldToDirectory` 的 Prefix）调用，先 `ZhuluChineseNameService.TickAuthority()` 捕获玩家改名，再 `ZhuluSaveCore.Save`（`Scripts/Adapters/ZhuluSavePatch.cs:102-121`）。
- 收集失败或写入失败且 `ZhuluConfig.StrictSave == true` 时抛 `ZhuluSaveBlockedException`；`SaveWorld_Prefix` 不吞这个异常，让 Harmony Prefix 异常上抛，中止本次宿主存档（`ZhuluSaveCore.cs:44-86, 306-324`；`ZhuluSavePatch.cs:110-116`）。`strict_save=false` 回退旧宽松模式（记 Error 继续）。
- `AtomicWrite` 先写 `path + ".tmp"` 再 `File.Replace(tmp, path, null)`，失败回落删-移路径（`ZhuluSaveCore.cs:89-124`）；写存档目录前 `RotateBackups` 轮转 `.bak.1`~`.bak.2`（`BackupDepth = 3`，`ZhuluSaveCore.cs:127-158`）。
- 快照同时写 `.runtime/zhulu_snapshot.json` 工作副本与存档目录，两处同一份 JSON。

### 4. 读取：回退链 → 版本 → world_id → 恢复（`ZhuluSaveCore.cs:164-242`）

- `TryReadRawSnapshot` 依次尝试主文件 → `.bak.1` → `.bak.2` → 旧版 `.bak`；`ZhuluSnapshotCodec` 按 gzip 魔数 `1F 8B` 自动识别压缩/纯文本，不依赖扩展名或配置（`ZhuluSaveCore.cs:326-351`；`Scripts/Persistence/ZhuluSnapshotCodec.cs:25-60`）。
- `Version < 5` → `ResetAllSystems()` + 写新 world_id + 按新世界初始化。
- 无可用快照 → 干净初始化（`ResetAllSystems` + 读/生成 world_id）。
- `WorldId` 与宿主 `MapStats.custom_data["zlr_world_id"]`（反射 `MapBox.map_stats` 的 internal 字段读取，`ZhuluSaveCore.cs:408-430`）不一致 → 拒绝恢复并 `ResetAllSystems()`。
- 快照存在但 `WorldId` 为空（主菜单新世界漏跑 `NewWorld()`）→ 无条件补初始化 `NewWorld()` + `EnsureFreshFactionsForExistingWorld()`。
- 否则 `EnsureSchemaRegistered()` → `ZhuluSaveSchema.RestoreAll(snap)` → 设 `WorldId`/`WorldInitialized` → `LlmEmperorService.ResetForNewWorld()` → 把运行时副本重写一次。
- 读档后**不**立刻做国名同步：探针实测 `loadWorld` 触发时 `World.world` 仍是旧世界（`ZhuluSavePatch.cs:22-29`），所以 `LoadWorld_Postfix` 只置 `_pendingNameSync = true`，到 `MapBox.finishMakingWorld` 的 Postfix 再消费（`ZhuluSavePatch.cs:126-158, 185-217`）。
- 新世界：`MapBox.generateNewMap` 的 Postfix 调 `ZhuluSaveCore.NewWorld()` 生成新 GUID、写 `custom_data`、`ResetAllSystems()`、删运行时副本（`ZhuluSavePatch.cs:163-183`；`ZhuluSaveCore.cs:245-263`）。

### 5. 卸载旧协议的边界

`ZhuluSnapshot`（v4 容器）不再参与任何序列化落盘，仅作为 Orthodox / Nomadic / Chronicle 三个分区适配器在内存里调用遗留竖线协议时的中转载体（`ZhuluSnapshot.cs:7-17`；`Scripts/Domain/OrthodoxMandateManager.cs:1894-1922` 的 `OrthodoxState{History, Data}` 原样保留 scroll 协议）。`KingdomDataExt` 的 `custom_data` 仍随宿主存档写一部分辅助值，但同名数据以快照为准。

## Alternatives considered

- **保留 `custom_data` 为权威源，只修时序** — 最强论据：数据跟着宿主存档走，天然随游戏存档一起备份、复制、云同步，不需要第二个文件，也不会出现快照与游戏档不一致。被否：读档时序由宿主控制且已实证不可靠（天命消失/串档）；竖线位置协议每加字段都要两端同步，字段错位静默失败；且 `custom_data` 容量与类型（字符串容器）也不适合存强类型结构。
- **继续用 v4 单一大类 + 竖线串，只把 `custom_data` 换成独立文件** — 最强论据：改动最小，所有系统已有序列化/解析代码可复用。被否：位置协议和字段错位问题原样保留，新增系统仍要改 `ZhuluSnapshot` 大类和 Collect/Restore 两个巨型函数；注册表驱动让新增系统只需 `Register` 一行（`ZhuluSaveCore.cs:271-304` 的注释「全部接完后的总切换提交会替换 Collect/Restore 主路径」即此意）。
- **v4 到 v5 自动迁移** — 最强论据：不丢玩家旧档。被否：v5 设计稿 §2.5（仓库外）明确不承担旧档迁移；`Version < 5` 时按新世界初始化并留 Error 日志（`ZhuluSaveCore.cs:174-184`），换来的是不需要维护两套解析器。若将来要支持旧档，应作为独立的一次性迁移器，而不是让 v5 的读取路径兼容 v4。

## Consequences

- **收益**：新增持久化系统 = 声明 State POCO + 实现 `ISnapshotSection<TState>` + `Register` 一行，SaveCore 零改动；强类型 POCO 让 JSON 可读可 diff，不再有位置协议错位；`world_id` 双向写入 + 读档校验堵住串档；原子写 + 3 代备份 + gzip 魔数识别使新旧档都能读；单分区损坏不连坐；`strict_save` 宁可阻断存档也不存残缺档。
- **代价与已知上限**：v4 旧档直接作废（不迁移）；`strict_save=true` 时玩家可能遇到「存不了档」，需要靠 Error 日志与 `FeatureFlags.json` 回退；`StrictSave` 抛异常能否真的中止宿主存档取决于宿主是否吞掉 Harmony Prefix 异常（未实机验证）；`RestoreAll` 每分区用 `JToken.ToObject` 做一次反射泛型转换（读档时一次性开销）；`ResetAllSystems` 是手写的三十行清单（`ZhuluSaveCore.cs:373-402`），新增系统若忘了加 `ResetRuntime()` 会跨档残留——这是注册表之外仍需同步的第二个清单，与「注册一次即可」的承诺有缺口。自检 `ZhuluCompatibilityReport.cs:41-44` 仍硬编码期望 23 个分区而实际已注册 25 个，已漂移；下一步应改为从 `ZhuluSaveSchema.RegisteredCount` 派生，或删掉硬编码期望。
- **何时重访**：`ResetAllSystems` 的手写清单应改为由注册表驱动（例如注册时同时登记 reset 委托）；若 `Sections` 里分区多到读档明显卡顿，考虑按需懒加载分区；旧档迁移需求出现时另写迁移器。

## Verification

- `Tests/SchemaV5Tests.cs:42-153`（套件「批次10-A1 SchemaV5 引擎」，`Tests/TestRunner.cs:64`）：POCO 往返、string 载荷、缺段跳过、旧版本拒绝。
- `Tests/SnapshotRoundtripTests.cs`、`Tests/SnapshotCodecTests.cs`（`Tests/TestRunner.cs:63, 77`）：快照往返与 gzip 往返/旧档兼容/回滚。
- `Scripts/Persistence/ZhuluSaveCore.cs:271-304`：25 个分区注册点；`Scripts/Adapters/ZhuluSavePatch.cs:32-93`：四个手工钩子（保存 Prefix、读档 Postfix、新地图 Postfix、世界就绪 Postfix）。
- 相关被否路线见 [custom_data 与竖线串为权威](../../rejected/architecture/2026-12-17-custom-data-and-pipe-string-authority.md)。
