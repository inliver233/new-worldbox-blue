# R0 契约 v0.3.2 最小勘误清单（r0-v032-changes）

> 日期：2026-12-18｜修订者：apply-master-rulings-r2（M-13）｜依据：`synthesis/qa/R2_ISSUES_REGISTRY.md` 的 NEEDS-MASTER 主进程批量裁决 M-13（R2I-0141 / R2I-0059 / R2I-0060 / R2I-0175 / R2I-0143）；`r2-early-review-wave34b.md` X-20 / X-21 / X-34；`r2-early-review-wave34.md` N-13；`fix-r2-batch-log.md` §3-1；`master-rulings-m13-log.md`。
> 性质：**最小勘误，不改已冻结数字/编号**（SystemId 74 行、存档段 0–22、预算数字、crate/类型编号均未变）。
> 同步：`CONTRACTS-R0.md`（v0.3.1 → v0.3.2）、`CONTRACTS-R0-SUMMARY.md`、`02-技术栈与架构.md`（HeatSources 段号行）、`02-技术栈与架构.fusion-notes.md`。

## 1. 条目

| 编号 | 台账 | 裁决要点 | v0.3.2 落点 |
|---|---|---|---|
| X-04 | R2I-0141 | §3.2.1 归属说明「`Wake` 由 09 权威定义」→ **07 为 owner**（`enum Wake` 定义于 07 §1.2；09 仅约定 `Wake::Path(Cell)` 触发，不重定义） | §3.2.1 归属说明 |
| R2I-0059 | X-20 | `HeatSources`（`BTreeMap<Cell,i16>`，owner 19/21）存档段定为 **18C**，入 `world_hash`；02 旧写 18B/16C 以 18C 为准 | `C-03/SAVE-18` 18C；§3.4 引言 v0.3.2 段 |
| R2I-0060 | X-21 | 18C 新增内容按三张稀疏表登记：`ElemChunkRec`（`kind`/`aux`/`temp_cx10`，按 `chunk_idx` 升序）、`FieldBlockRec`（粗格持久扰动块，8×8 粗格 × 24 B `CoarsePersist`）、`BridgeRec`（未 flush 的 `PendingBridge`）；`chunks_state` 行增 `elem_backlog_cursor`（及 `coarse_backlog`） | `C-03/SAVE-18` 18C；`C-03/SAVE-10` |
| R2I-0175 | X-34 | §2.1/§2.4 登记 `StageSeeds[16]=GEN_HISTORY` 槽及派生式：`StageSeeds[16] = derive_seed(world_seed, WORLDGEN, 16, Tick(0), GEN_STAGE_SALT)`；`attempt_seed(attempt) = derive_seed(StageSeeds[16], WORLDGEN, attempt as u64, Tick(0), GEN_HISTORY_ATTEMPT_SALT)`（`attempt=0..MAX_ATTEMPTS` 默认 8；固定标签非计数器；不新增 SystemId，仍用 `WORLDGEN` 域）；17–31 仍预留 | §2.1 新增要点、§2.4 世界生成子种子、`C-02/SYS-0001` |
| R2I-0143 | N-13 | FD 计数口径统一为 **`FD-01…FD-73`**（以 13 章为准；74 个 SystemId − 1 个非周期 `WORLDGEN` = 73） | §7 `R0-OPEN-09` |

## 2. 版本/索引

- 文件头版本 v0.3.2（2026-12-18）；四表标题 v0.3.2；§6 增 v0.3.2 变更行；§6.1 增 `R0-DEC-24`；`R0-OPEN-01` 注明 v0.3.2 纳入 M-13 最小勘误；`R0-OPEN-09` FD 口径改 `FD-01…FD-73`。
- 未改：全部冻结数字/编号（1024² 常规 2.32/峰值 4.00 ms、规划峰值 0.80、PathQueue 1.0 峰值上限、时间轮 4096、SystemId 74 行、存档段 0–22、TYPE 35、GATE/DEG 清单）。
- 联动（章级，最小）：`02-技术栈与架构.md` 登记行 19 的 `Burns / HeatSources` 存档段改为 `Burns` 18B / `HeatSources` 18C（v0.3.2 勘误）。
- 说明：`r0-v031-changes.md` §3 Q5 中历史文字 `FD-01..FD-74` 为历史快照，不改；现行口径以本文件与 `CONTRACTS-R0.md` §7 为准。

## 3. 自检

- 编号/表未变：SystemId 74 行、CRATE 14、TYPE 35、SAVE 0–22、STG/BUD/GATE/DEG 无增删。
- 本轮核对：`Wake`（07）、18C 三子块 + `HeatSources`、SAVE-10 `elem_backlog_cursor`/`coarse_backlog`、`GEN_HISTORY` 槽与两步派生式、`FD-01…FD-73`、v0.3.2 版本标记四处表题 + 头 + 尾。
