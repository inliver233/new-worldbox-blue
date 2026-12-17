# 主进程裁决 · R0 v0.4 草案（C-01…C-24 / Q-01…Q-20）与 v0.4 发布口径

- **裁决日期**：2026-12-18
- **已回写（2026-12-18，`apply-r0-v04-rulings`）**：本裁决已回写至 `synthesis/blueprint/CONTRACTS-R0-v0.4-DRAFT.md`（顶部状态行、§3/§5 各加“主进程裁决（2026-12-18）”列并标 `✅ 已裁`、§4 分组清单与新增 §4.7 派生任务/覆盖关系）与 `synthesis/qa/r0-v04-draft-log.md`（追加“裁决回写”记录）；**本文件裁决内容未改动**。`CONTRACTS-R0.md` 仍为 v0.3.2（发布任务 `doc-r0-v04-publish`）。
- **输入**：`synthesis/blueprint/CONTRACTS-R0-v0.4-DRAFT.md`（65 条去重候选 V04-01…V04-65；24 条冲突 C-01…C-24；20 条未决 Q-01…Q-20）
- **裁决原则**：D38/U38 分层与唯一真源、M-13/M-14 哈希单源、D42 敏捷可玩优先（不阻塞 V0 的条目进 v0.4 登记而实现可后置）、不破坏既有存档/回放/金值的条目优先。

## 一、裁决总则

**采纳草案 §3/§5 的全部建议裁定**，具体如下（逐条）；其中 3 处主进程明确口径：

1. **`PowerHandler` 最终形态（C-08/Q-05/Q-18）**：`preview` + `resolve` + `apply(&mut dyn PowerHost)`，preview=resolve=apply 同源；`V04-40`“移除 apply”标 **superseded**；`WB_API_VERSION` **保持 1**（1.0 前占位期，在 `wb_api` 文档注 `[CONTRACT-CHANGE]`），发布 1.0 时再评估 major。
2. **`wb_net` 时间控制（C-09/Q-06）**：`CommandKind` 15 变体 + `Command::encode/decode` 进 v0.4；`wb_net` 的 `TimeCtrl` 允许作为**已登记偏差**保留在 23 章 §2.2/§2.5（迁移到 `CommandKind::{Pause,Step,Speed}` 作为后续优化，不阻塞）。
3. **发布节奏**：v0.4 在 **V0 垂直切片合并稳定后** 由一次专门任务发布（届时 `CONTRACTS-R0.md` 从 v0.3.2 升 v0.4，纳入以下“已裁”条目；本裁决先冻结口径，不立即改版本号）。

## 二、逐条裁决（C）

| # | 裁决 |
|---|---|
| C-01 | 采纳：`TYPE-36 = ArtDef/SpeciesArt`（关闭 9 处既有引用）、`TYPE-37 = OverlayOp+PatchOp`、`WorldSeedDoc = TYPE-38`（随 I-07 P1 延后）。 |
| C-02 | 采纳：段 4 主名 `data_hash`（`content_hash` 仅注记别名）；03 `WorldHeader` 字段改名/加注 `gen_content_hash`；端口 `content_hash` = `data_hash`；`SaveMetaView` 补 `rule_hash/epoch/seq/highwater`；passport 两列并陈。 |
| C-03 | 采纳：规范类型 `wb_core::hash::HashCadence`；`wb_api` `pub use` 重导出；删除 `wb_net` 本地 `HashCadence` 副本；arch 报告“wb_api 收拢”表述以 M-14 为准回改。 |
| C-04 | 采纳：六层 `wb_api::Layer`（Ground=0,Water=1,Bed=2,Air=3,Cave=4,Sky=5）；`wb_world::terrain::Layer` → `FieldLayer`（保留别名）；v0.4 注记“旧 v0.2 占位数据不兼容”；`wb_save`/`wb_net` 复核序列化读端。 |
| C-05 | 采纳：`wb_core::sys::Phase` 唯一规范；`wb_sim::phase::Phase` 改为 `pub use`/别名+deprecated；由 `arch-p0-types-unify` 执行；不入 R0 四表。 |
| C-06 | 采纳：`wb_data::q12::Q12` 改为 `wb_core::Q12` 的 serde newtype（单一算法）；内容 schema `social` 固定 Q12 整数 raw∈[0,4096]；由 `arch-p0-types-unify` 执行。 |
| C-07 | 采纳：段 4 = `data_hash`（blake3-256 最终内容态）；段 3 = `rule_hash`；`gen_content_hash` 仅 03 `WorldHeader` 展示/同版本比对、不硬拒绝；另立任务把 `wb_data` 切 `wb_core::blake3`、`Hasher256` 切 blake3 + bump `GEN_VERSION` 重录金值（`fix-m14-hash-patrol-c` 在飞部分覆盖）。 |
| C-08 | 见总则 1。同时同步 R0 `TYPE-05` 与指南 §G6/§71。 |
| C-09 | 见总则 2。`CommandSink` 作为 UI 唯一命令出口保留。 |
| C-10 | 采纳：`TickClock` 作为“纯整数宿主表现节奏层”例外留在 `wb_api::session`（不进哈希/存档/回放），`V04-35` 写明“超上限丢弃、不累积欠账”；修暂停态逐步 `last_due` 报告；速度/暂停控制状态单一真源。 |
| C-11 | 采纳：`SaveMetaView` 增补 `rule_hash/epoch/seq/highwater`；`SessionSaveSource`（会话级）与 `SaveSectionProvider`（段级）明确分工（可保留双 trait 但文档写清）；`TerrainPlane` 布局 owner = `wb_world`（提供 `TerrainBase` 平面互转）；`SectionWriter` 补 version/flags；V0-03 合并前闭合。 |
| C-12 | 采纳：`V04-39` 按 13 字段精确登记；`needs[4]` 槽位/量化与 `ContentBundle` 解析表在 V0-04/V0-06 补（不阻塞 v0.4 登记）。 |
| C-13 | 采纳：维持 D-B4 选项 A（地形重试与历史 Genesis 独立、分别入 `gen_meta`）；v0.4 仅确认语义；实现任务 D2 补 `StageSlot 16`。 |
| C-14 | 采纳：`V04-64` 给出 canonical 键集合与二进制编码；删重复 `seed_gen_version`（复用 `gen_version`）；`seed_card` 不入 `gen_meta`（或另置段 1 meta）；缺省哈希用零值；旧档缺省兼容。 |
| C-15 | 采纳：`C-04/MEM-05` 改 **168 B/块**（注“旧 156 B 为名义值”），02/03/13/PB 同步；不压紧。 |
| C-16 | 采纳：运行期 `set_water(0)` 清 `FRESH|BRACKISH|LAKE_OUTLET`（`Chunk::set_water` 与 `edit::SetWater` 同源）；`ReplayCommand` kind 1..6 收敛单一实现；写进 `C-01/INV-04` 注。 |
| C-17 | 采纳：**驳回改合同**——`recover` 保持 0–20（恢复季度）；植被量入冷侧表（`veg/target_veg`）；`aux` 子编号启用时再登记。（`i6-eco-fix` 已按此修。） |
| C-18 | 采纳：以 12 §10.5 字段为准登记 `BranchMeta`/`BranchId`/`BranchDelta`/`base_state_hash`（`V04-58`）；明确 `KeyframeRef` 偏移语义；delta >25% 全量再锚定；命名空间复用段 1 `header_toc` 可选 meta JSON（不占 0–22 段号）；`lab` 复用 `branches` 命名空间。 |
| C-19 | 采纳：R0 v0.4 不新增 `Pressure` 字段；19 章压力相变保持 v1 禁用；27 章术语表加消歧注。 |
| C-20 | 采纳：`FaithWorld` 唯一权威、`FaithState.favor` 仅投影不入哈希（`V04-59`），`R0-DEC-06` 补一句。 |
| C-21 | 采纳：07 改名 `CustodyReceipt`；R0 不改类型（章内）。 |
| C-22 | 采纳：随 `V04-31` 正式统一 `DetL1/DetL2/DetL3`、`LOD0–LOD3`；旧称仅别名。 |
| C-23 | 采纳：`SimDriver::state_hash()` 返回 `wb_api::StateHash`（合并前改；若过渡期用 `u64` 必须挂 TODO 并在 `V04-45` 按 `StateHash` 写）。 |
| C-24 | 采纳：维持 E 组（不进 v0.4）；`wb_arena` 3 哈希角色仅 V2 候选层；主线巡检门禁 `cargo tree -p wb_sim` 不得出现 `wb_arena`/`wasmi`。 |

## 三、未决问题 Q

| # | 裁决 |
|---|---|
| Q-01 | 采纳：36=ArtDef、37=OverlayOp+PatchOp、38=WorldSeedDoc。 |
| Q-02 | 采纳：段 4 主名 `data_hash`（`content_hash` 别名）；`SaveMetaView` 补 `rule_hash/epoch/seq/highwater`。 |
| Q-03 | 采纳：`wb_core::hash::HashCadence` 唯一 + `wb_api` 重导出 + 删 `wb_net` 副本。 |
| Q-04 | 采纳：v0.4 注记旧 v0.2 占位数据不兼容；`wb_save`/`wb_net` 复核读端。 |
| Q-05 | 采纳 `V04-49`（preview/resolve/apply）；`V04-40` superseded。 |
| Q-06 | 采纳：15 变体进 v0.4；`wb_net` `TimeCtrl` 登记偏差保留，迁移后续。 |
| Q-07 | 采纳：`wb_api::session::TickClock` 例外保留；写“丢弃不累积”；修 `last_due`；控制状态单一真源。 |
| Q-08 | 采纳：`SessionSaveSource`/`SaveSectionProvider` 明确分工；`TerrainPlane` owner=`wb_world`；`SectionWriter` 补 version/flags；V0-03 合并前闭合。 |
| Q-09 | 采纳：canonical 键集+二进制编码；删 `seed_gen_version`；`seed_card` 不入 `gen_meta`。 |
| Q-10 | 采纳：清 `FRESH\|BRACKISH\|LAKE_OUTLET`；收敛 `ReplayCommand` kind 1..6。 |
| Q-11 | 采纳：驳回改合同、`recover` 0–20；`aux` 启用时再登记。 |
| Q-12 | 采纳：段 1 `header_toc` 可选 meta JSON（不占段号）；明确偏移语义；`lab` 复用 `branches`。 |
| Q-13 | 采纳：`Chunk` 168 B（不压紧）。 |
| Q-14 | 采纳：改 `wb_api::StateHash`（或过渡注记）。 |
| Q-15 | 采纳：`FaithWorld` 唯一权威、`FaithState` 投影不入哈希。 |
| Q-16 | 采纳：`OreVein` 入 `world_hash`；`WorldHeader` 仅 `data_hash`；`PendingBridge` 归 18C/瞬态。 |
| Q-17 | 采纳：维持 E 组不进 v0.4。 |
| Q-18 | 采纳：`WB_API_VERSION` 保持 1 + `[CONTRACT-CHANGE]` 注记（见总则 1）。 |
| Q-19 | 采纳：`V0_PLAYABLE_SLICE` §6.2 #8 第一权威；M9 必测 ONB-01…08/11/12 子集；toast 3。 |
| Q-20 | 采纳：I-07 P0 收尾不依赖 v0.4，单列实现任务。 |

## 四、派生的实现任务（不阻塞 V0；按需插入）

| 任务 | 内容 | 优先级 |
|---|---|---|
| `arch-p0-types-unify` | C-05/C-06/C-03/C-04 等类型单一来源（`Phase`/`Q12`/`HashCadence` 重导出/删 `wb_net` 副本/`Layer` 六层回写） | V0 后 / 若冲突则提前 |
| `fix-m14-hash-patrol-c`（在飞） | C-07：`wb_data`→`wb_core::blake3`、`HashCadence` re-export、WBH2 显式拒绝 | 在飞 |
| `i6-powers-fix`（在飞） | C-08/C-09：`PowerHandler` 统一（V0-01 风格 preview/resolve + PowerHost apply）、CommandKind 15 变体与 wb_net 对齐 | 在飞（V0 阻塞级） |
| `v0-01-wbapi-fix`（在飞） | C-10/C-11/C-12/C-23：`TickClock` 例外/`last_due`、`SaveMetaView`、`EntityExtView` 13 字段、`state_hash` 类型 | 在飞（V0 阻塞级） |
| `gen-history-slot16` | C-13：`StageSlot 16 = GEN_HISTORY` 实现 | V1 |
| `water-flag-unify` | C-16：`set_water(0)` 清三标志 + `ReplayCommand` 收敛 | V0 后（金值/回放相关，需重录） |
| `doc-r0-v04-publish` | 在 V0 切片稳定后一次性发布 `CONTRACTS-R0.md` v0.4（纳入 65 条已裁） | V0 收尾 |
| `arch-p0-types-unify` 外 | `Chunk 168B` 文档同步、`wb_net` TimeCtrl 偏差登记、`TYPE-36/37/38` 修正 | docs（随 v0.4 发布） |

## 五、下一步

1. 文档 agent 将本裁决回写 `CONTRACTS-R0-v0.4-DRAFT.md`（§3/§5 标“主进程已裁（采纳）”，§4 分组按裁决更新）与 `r0-v04-draft-log.md`；`queue.md` 登记派生任务；
2. 记录 D45 到 `directives.csv`/`CLAUDE.md`/`AGENTS.md`（D45 = R0 v0.4 草案裁决采纳 + 发布节奏 + 总则 3 条）；
3. `CONTRACTS-R0.md` 当前权威仍 v0.3.2；v0.4 发布任务在 V0 收尾阶段执行（发布时 `V04-01…65` 全部以本裁决为准）。

---

> **C-08 PowerHandler 措辞修正（2026-12-18 追加；依据 game main `b0eeaf6` 现状）**：`PowerHandler` 只读 **`preview` / `resolve`**（handler 不持有 `apply`）；**`apply` 在 `PowerHost` / `PowerRuntime`**（由 `SimSession` 实现 PowerHost 并驱动执行）。原总则 1 中“`preview` + `resolve` + `apply(&mut dyn PowerHost)` 同源”的表述按此修正，语义不变（preview=resolve=apply 同源、`V04-40` 移除 apply 标 superseded、`WB_API_VERSION` 保持 1）。
