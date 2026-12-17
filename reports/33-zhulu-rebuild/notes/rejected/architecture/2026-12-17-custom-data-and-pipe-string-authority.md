# Agent Note: 以宿主 custom_data + 竖线位置串作为权威存档（被否路线）

Status: rejected — 读档时序不可靠且字段错位不可维护，被 Schema v5 强类型分区快照取代

## Problem

（冻结提案时的动机）逐鹿需要在宿主存档里持久化三十余个领域系统的状态：天命、官制、国策、财政、科举、党争、史册等。宿主 WorldBox 没有为 Mod 提供扩展存档字段，只给了 `Kingdom.custom_data` / `MapStats.custom_data` 这类 `Dictionary<string, string>` 容器；同时 Mod 要尽量少引入自己的文件 IO，避免「Mod 快照与游戏档不同步」的第二份状态。

## Proposal

（冻结保留）把全部业务状态写进宿主 `custom_data` 的字符串容器，作为唯一权威源：

- 每个王国一条 `Dictionary<string, string>`，键是系统名（`offices`、`policies`、`treasury`、`succession`、`vassal`、`claims`、`corruption`、`chronicle`、`identities` 等），值是该系统自己拼的竖线分隔位置协议串。例：`MandateData[kid] = "has_mandate|mandate_value|below6_since|dynasty|era|emperor|trend0|trend1|trend2"`；`Treasury[kid] = "tre|tre_in|tre_sal|tre_upk|tre_def|tre_reveff"`；`Succession[kid] = "heir_id|reign_start|regency"`；`Vassal[kid] = "suzerain|vassals|vassal_since|independence_cooldown"`（`Scripts/Persistence/ZhuluSnapshot.cs:32-47, 61-73`）。
- 全局数据（天命历史 `MandateHistory`、游牧王庭 `NomadicCourtHistory`、赔款 `Reparations`、个人史册 `PersonHistories`、身份缓存 `Identities`、派系与王室档案 JSON 串）同样用 `Dictionary<string, string>` / `Dictionary<long, string>` 平铺（`ZhuluSnapshot.cs:95-106`）。
- 读档时由 `ZhuluSaveCore` 从 `custom_data` 逐键 `Split('|')` 解析回内存；系统新增字段就在串尾追加，解析端同步改下标。

## Alternatives considered

- **独立快照文件 + 强类型分区注册表（Schema v5）** — 当时认为它的代价是「第二份文件、与宿主存档可能不同步、新增系统要写 `ISnapshotSection<TState>`」。后来被采纳：它的分区注册与原子写/备份能同时解决时序与错位两个问题（见 [快照即权威：Schema v5 分区注册表](../../implemented/architecture/2026-12-17-snapshot-v5-single-source-of-truth.md)）。
- **只把 `custom_data` 里的竖线串换成 JSON 字符串（仍以 custom_data 为权威）** — 当时认为改动小、结构可读。未采纳：JSON 解决了字段错位，但解决不了 `custom_data` 读档时序不可靠的根因（`Scripts/Persistence/ZhuluSnapshot.cs:13-16` 的记录：曾致天命消失/串档）。
- **双写：`custom_data` 与快照文件互为备份** — 当时认为可防单边丢失。未采纳：两个权威源必然出现不一致，读档时以谁为准没有可靠判据；最终采用「快照为唯一权威 + `custom_data` 只存 `zlr_world_id` 做防串档校验」的单权威方案（`Scripts/Persistence/ZhuluSaveCore.cs:20-21, 419-444`）。

## Risks

该路线为何被否（对应 `ZhuluSnapshot.cs:13-16` 的结论与后续 v2→v5 演进）：

1. **读档时序不可靠**：`custom_data` 由宿主在 `loadWorld` 流程中迟到恢复，Mod 在回调时读到空值或旧值；曾导致天命消失与串档。独立快照文件在 `loadWorld` Postfix 里同步可读，不再依赖宿主恢复顺序。
2. **位置协议错位**：竖线串靠下标解析，任何系统加字段都要同步改两端；漏改一处即静默错位，且 v4 单一大类把三十余个系统揉在一起（`ZhuluSnapshot.cs:21` `Version = 4`、`32-106` 平铺字段），Collect/Restore 是巨型函数，新增系统必改核心。
3. **没有世界身份校验与损坏隔离**：`custom_data` 随宿主世界走，无法区分「新世界沿用旧数据」，也没有版本号与分区级容错。

若重提此路线，须先满足：宿主提供可保证在 `loadWorld` 回调前完成恢复的扩展存档 API，且字段协议有 schema 版本与校验；否则不应回退到 `custom_data` 为权威源。`custom_data` 里仍保留的辅助值（`power`、`tre`、`stability`、`heir_id` 等）只能视为快照的派生镜像，不能反向作为权威。
