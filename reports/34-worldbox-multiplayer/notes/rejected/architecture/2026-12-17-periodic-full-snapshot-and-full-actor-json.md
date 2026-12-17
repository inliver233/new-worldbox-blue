# Agent Note: 用周期性全量快照和每秒全量 Actor JSON 做同步兜底

Status: rejected — 周期全量快照是破坏性整世界重载，每秒全量 Actor JSON 在军队规模世界打满通道并使 Follower 永久掉队

## Problem

事件驱动同步难以覆盖游戏内部所有原地修改（AI 状态、属性、人口统计、装备、基因），容易在 Follower 上出现静默漂移。需要一种简单、无需穷举所有变更入口的“最终一致”兜底：要么定期把整份世界重载给所有 Follower，要么定期把每个单位完整数据全量重发，让 Follower 覆盖本地状态。

## Proposal

曾拟议（并在早期代码中实现过，后全部撤回）：

1. **周期性全量快照**：`PeriodicSnapshotSeconds` 设为正数，`Pump` 中 `_snapshotTimer` 到点即 `ForceSnapshotToAll()`，所有 Follower 重新走 `SnapshotChunk` 接收 → `WorldSync.Load` 整世界重载（`src/Client/Mirror/MirrorManager.cs:152-159,2233-2237,2659-2663`）。
2. **每秒全量 Actor JSON**：`extra_long_poll` 每秒把每个存活单位的完整 `ActorData` 序列化后发 `ActorResync(Full)`，不轮转、不打补丁，Follower 直接覆盖（当前 `SendActorResync`/`TryBuildActorState` 前身，注释记录于 `MirrorManager.cs:2310-2320,2359-2407`）。
3. 另外还尝试过在 King 广播 spawn 时调用 `sub.save()` 填充 `saved_chromosome_data` 基因组以让 Follower 自行推导 `isSapient` 与基础属性，结果注释记录“destabilized the follower (snapshot reload + duplicate key → world wiped)”，已回退（`MirrorManager.cs:413-418`）。

## Alternatives considered

- **事件 + 分档差分 + 30 秒对账（最终采用）** — 最强论据：稳态带宽随变化量增长而非实体数；不打断对局；长期可收敛。被采用为正式方案，替代了上述周期全量路线（见 implemented 架构笔记 `../implemented/architecture/2026-12-17-three-tier-change-sync-and-snapshot-cutover.md`）。
- **事件 + 永不兜底，仅靠快照入房对齐** — 最强论据：实现最简、带宽最省。被否：事件漏发/应用失败会永久漂移，需要 `ActorRoster` 与滚动全量作为收敛保障。

## Risks

- **周期全量快照**：`SaveManager.loadMapFromBytes` 是经 SmoothLoader 多帧执行的整世界重载，会打断玩家操作、清空/重建大量游戏对象并触发渲染重建；作者最终把 `PeriodicSnapshotSeconds = 0f` 并在注释写明 “far too disruptive to run on a timer”（`MirrorManager.cs:155-159`）。重提条件：快照加载变为增量/无打断，或只对明确漂移的单个 Follower 按需重同步（现有手动 Resync 路径）。
- **每秒全量 Actor JSON**：注释记录 “serializing EVERY actor to JSON every second saturated the channel on army-heavy worlds (hundreds of units -> megabytes/sec), followers fell minutes behind, which read as permanent desync”（`MirrorManager.cs:2314-2319`）。重提条件：仅当单位数极小且无轮转预算需求时；当前已改为 `ResyncBatchSize=60` 轮转 + 字段 Patch + 滚动全量。
- **同步 `sub.save()` 基因组**：会导致 Follower 快照重载 duplicate key、世界被清空；`sapient` 计数一致性仍标记 TODO，仅能强制 `SubSapient` 标志并用 King 下发的 stats 覆盖（`MirrorManager.cs:413-418,1099-1107`）。重提条件：找到不会在 Follower 上触发游戏存档/重复键副作用的基因组序列化路径，并有双开对比测试证明不破坏世界。
