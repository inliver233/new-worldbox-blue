# R2 早期一致性审校摘要 · 波次 3/4 第三批（18/19/22 章）

范围：`18-启动提示词.md`、`19-元素与网格物理(CA/气压/热/化学).md`（实际为嵌套目录链）、`22-宏观历史与涌现叙事.md`；依据 CONTRACTS-R0 **v0.3**（19:36 盘上版）与 SHARED_CONTEXT §9–§11 M-01…M-08。详版 `synthesis/qa/r2-early-review-wave34b.md`。

**结论**：三章结构全过（audit 1 error 为 18:317 问句误报；warning 13）；无 P0，可进入 R2 全量。共 **X×16（P1 9/P2 7）、V×12（P0 0/P1 2/P2 10）、N×10**。

**最严重 3 条**：
1. **V-20**：19 未引用已落盘的 weather-elem-bench 实测（1024² dense 64k 2b=4.956/5.987 ms，超峰值 0.50 ms 约 9–10×；16k=1.487/1.731；粗格 16k=0.260/0.321），仍写“2b 数字均为设计估算，不是实测（GAP-P15）”；13 章（§2.4/O-13-13）与 21:1213 均已如实引用并标“不达标/待裁”。
2. **X-28**：`IgniteCause`/`ExtCause` 归属与变体三章冲突——19:784 定义 5 变体，04:460 用 Lightning/Meteor/Dragon/Human，21:266 用 `IgniteCause::Lightning`。
3. **X-27/X-29**：`ScheduledOp` 22:307 自建字段集 vs 21 owner（fusion-notes:103）；`Reaction`/`ReactionTable` 19 元素反应 vs 05/20 生物关系表同名。

**其他 P1**：V-19（19 允许 2048² `field_cell=8` vs R0 v0.3 `CELL=4` 冻结）；X-20/X-21（`HeatSources` 段归属、18C 子块/`elem_backlog_cursor` 未在 12/R0 登记）；X-23（08 未合入 `ChronicleEntry` 4 字段/`ChronKind`）；X-24（02 行 39 owner 错挂 22、缺 22 类型）；X-26（14C 待 12 确认）；X-30（22 `DoomStart/DoomEnd` vs 21 `DoomStarted/DoomEnded`）。

**P2 要点**：19 元素表 vs validate 规则 5/§6.1 自相矛盾（snow/leaves/ash）、`SALT_ELEM_OP` 未定义、`CoarsePersist` 18 B 写 24 B；22 §3.3 与 §5.1 的 70 分档规则矛盾、`HistoryEvent` derive Copy、Genesis 派生式与 R0 §2.4 不符、O-22-02 已过时（13 已 4096）；18:81 “13 唯一来源”与 v0.3 三层分工冲突、并行占位把 ≤3/20–32 说成 00 §6 当前口径（现文 ≤9）、§3.1 状态表滞后。

**需主进程裁决**：weather-elem 预算重裁（ENV-02/STG-2B/ENV-04）；`IgniteCause` owner；`ReactionTable`/`ScheduledOp` 命名与归属；`HeatSources`/18C 子块登记；`StageSeeds[16]` 槽；02 类型登记；Doom 事实名；19/20 嵌套文件名；`CELL=4`；18 占位与旧文同步。
