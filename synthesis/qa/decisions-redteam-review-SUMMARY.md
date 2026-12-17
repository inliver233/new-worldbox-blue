# 决策红队审校摘要

总体 6.8/10；28 项；P0 8/P1 12/P2 6（详版 decisions-redteam-review.md）。

1. **R0 双契约冲突（P0）**：CONTRACTS-R0 与 DECISIONS-BASELINE 的 TerrainBase 偏移、SystemId、crate 依赖、存档段（0–22 vs 0–28）、阶段数（8 vs 9）不一致，后者仍称前者不存在；须合并为唯一 v1.0。
2. **16B 注册表多口径（P0）**：A-01/D-01/theme-01 为 11 字段（无 resource、state 位 4–7 保留），CONTRACTS-R0/R-WG/PB 为 12 字段（含 resource、state[7:4]=stage、flags.SNOW）；theme-02 仍写 flags.FIRE/ICE/rsv；R-WX 又要占 state 位 4–7。群系语义 D-07 后者覆盖 vs theme-02 priority+break 相反。
3. **wb_script 与 I-01 冲突（P0）**：I-01 裁 C-lite deferred（不建 crate、不公开 ABI），但 D-09、CONTRACTS-R0 SYS-0004/CRATE-06/GATE-13、R1 简报仍按在建；OnThink→Intent 超出 C-04 四类。
4. **积分/预算/锁步未闭合（P0）**：2048² CA 7.74ms 占 8ms 96.8%，预算依赖远区积分；D-02 却要求等价否则禁用且无 fallback；误差界与 D9 world_hash 相等不可兼得。GAP-P17 未闭合：C-04 擅改 PB 预算（planning 1.00、commit 0.40<10k 移动 0.47ms）且墙钟 1ms 作门禁；固定工作量三套。D-04 锁步缺 L2/内容哈希门控，48KiB/120s 对 64MiB 约 136s 超时。
5. **数字治理与状态过时（P1）**：EV-P01…16 未入 evidence-ledger §8；原型戳三套且缺 fixture/test；待裁决队列未清、I-02/I-03 已完成仍写“在飞”、glossary 122 vs 158；script-bench 有源码但 results 空。

其他 P0：D-07 句③ Auto-Evo-lite 与默认不跑矛盾；随机缺 step/排序归约；“离屏”违背镜头无关；grazed 10 vs 4 tick。
P1：ElemChunk 布局/内存/10 vs 24；粗格场 CELL=4 vs 16×16；world_hash 空块规范化；D-05 Q12 i32 溢出、T3 稳定度双写、09/15 共享账本；crate 表双稿/Bevy 规则；L1/L2/L3 重名；DAY_TICKS 双历法；I-02/I-03 边界。
结论：方向可保留；R1 前先完成 P0 与 EV-P 入台账/统一原型戳。
