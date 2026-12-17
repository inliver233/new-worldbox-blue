# 分册审校 Round 2 摘要（volumes-review-round2-SUMMARY）

- **对象与权威**：01–07 册（含 04 附录、14 篇 Note、EXTRA_INDEX），对照 `CONTRACTS-R0.md` v0.3（19:36 落盘；七册末次修订 19:22–19:30，按 v0.2）、`r0-v03-changes.md`、`PERF_BUDGET` v1.1、`evidence-ledger` v1.2。
- **VR 关闭**：25 条中 **22 关闭、3 部分（VR-02、VR-06、VR-08）、0 未关闭**。
- **新评级（旧→新）**：01 B→**A-**；02 B→**A-**；03 B→**A-**；04 A-→**A-**；05 B→**B+**；06 B+→**A-**；07 A-→**A-**。
- **残留**：**P0 0；P1 4；P2 10**。
  - P1：① 01:506 仍为旧九行预算（2b 0.50–0.60、总 4.5–4.6 ms 等）；② 05:172–181 旧 `Command`/`Intent` 与 `CommandKind{Player,Mod,Narrative,Net}`（与同册 305/747 矛盾）；③ 05:201/659 `stream(…, ctr)` 计数器入档；④ v0.3 时序滞后集（`SAVE-08` owner 06/16、`INTEGRATE` 未标默认关、`price_q12:i32`、缺 `INV-09`、render-demo/script-bench 仍写未出/不存在、`NET-01`/`PATH-01`/DetL 命名、PB/ledger 版本引用）。
  - P2：02:695 `STAGE-2B`、05:120 `SYS-ALIAS` 两个坏 token；05 旧类型名；01 `OrderKey.priority:i16` 与 `TYPE` 前缀；M-01 门槛缺注；04 `F-06/F-07` 混入 R0 括号与附录条目数；12 处 `〔R0-DEC-…〕` 写法；EXTRA_INDEX 两条旧描述等。
- **跨册一致性**：crate（13 active+1 reserved）、SystemId、存档段 0–22、预算（2.32/4.00、规划 0.80=0.30+0.50、PathQueue 1.0 峰值上限/0.2–0.4 摊销、4096 桶）、术语全部一致。R0 引用 826 个（814 标准）；抽样 42 条全部命中 R0 行号，全量仅 2 个坏 token。Notes verify 实跑通过（14 篇）；EXTRA_INDEX 已登 01–04 主文；摘要汉字 364–732 全部 ≤800（非空白字符仍超）。
- **结论**：可进入分册定稿，但须先完成一次日清打回（约 0.5–1 人日）：05、01 三处 P1 定点修 + 全册 R0 v0.3 同步 pass（若主进程豁免 v0.3 同步需明示）；**05 未清前暂缓作为 R1 引用源**。
- **报告**：`synthesis/qa/volumes-review-round2.md`；本摘要 `synthesis/qa/volumes-review-round2-SUMMARY.md`；已向 `synthesis/blueprint/INBOX.md` 追加 1 条。
