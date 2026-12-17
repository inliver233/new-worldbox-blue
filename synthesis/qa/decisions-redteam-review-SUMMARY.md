# 决策红队审校摘要

总体 6.8/10；审 28 项；P0 8/P1 12/P2 6（RT-01…26，详版 decisions-redteam-review.md）。

1. **R0 双契约冲突（P0）**：CONTRACTS-R0 与 DECISIONS-BASELINE 在 TerrainBase 偏移、SystemId、crate 依赖、存档段（0–22 vs 0–28）、阶段数（8+Publish vs 9）上不一致，后者仍称前者不存在；须合并为唯一 v1.0。
2. **16B 注册表多口径（P0）**：A-01/D-01/theme-01 为 11 字段（无 resource、state 位 4–7 保留），CONTRACTS-R0/R-WG/PB 为 12 字段（含 resource、state[7:4]=stage、flags.SNOW）；theme-02 仍写 flags.FIRE/ICE/rsv；R-WX 又要占 state 位 4–7。群系语义 D-07“后者覆盖、rocky-wasteland 首位”与 theme-02/volume-02“priority+命中即 break”相反。
3. **wb_script 与 I-01 冲突（P0）**：I-01 裁 C-lite deferred（不建 crate、不公开 ABI），但 D-09、CONTRACTS-R0 C-02/SYS-0004/C-03/CRATE-06/C-04/GATE-13、volume-05、R1 简报仍按在建；OnThink→Intent 超出 C-04 四类。
4. **积分/预算/锁步未闭合（P0）**：2048² CA 7.74ms 占 8ms 的 96.8%，预算依赖远区积分；D-02 却要求等价否则不得启用且无 fallback，CONTRACTS-R0 已把 INTEGRATE 列活跃；D12-08“误差界”与 D9“world_hash 相等”不可兼得。GAP-P17 未闭合：C-04 擅改 PB 预算（planning 1.00、commit 0.40<EV-P09 10k 移动 0.47ms）且以墙钟 1ms 作门禁；固定工作量数值三套。D-04 锁步缺 L2/内容哈希门控，照搬 48KiB/120s（压力档 64MiB 约 136s>120s）。
5. **数字治理与状态过时（P1）**：EV-P01…16 未入 evidence-ledger §8；原型戳三套且缺 fixture/test；待裁决队列未清、I-02/I-03 已完成仍写“在飞”、IDEAS_REGISTRY 仍 open、glossary 122 vs 158；script-bench 有源码但 results 空。

其他 P0：D-07 句③做 Auto-Evo-lite 与末句默认不跑矛盾；随机缺 step/排序归约；“离屏”违背镜头无关；grazed 衰减 10 vs 4 tick。
P1 要点：ElemChunk 四套布局/4.125 vs 4.25 B 格/10 vs 24 元素；粗格空气场 CELL=4 vs 16×16 瓦片；world_hash 懒分配层空块规范化；D-05 价格 Q12 i32 溢出（上限 524,288 vs 2^24）、T3 稳定度双写、09/15 共享账本；crate 表双稿与 Bevy 规则；L1/L2/L3 与 LOD/测试层重名；DAY_TICKS=240 vs 400 tick/年；I-02 100ms 算 1.1%（4ms 单步约 27.5%）；I-03 旧单链与 wb_content。
结论：方向可保留；R1 波 1 前完成 P0 并把 EV-P 入台账/统一原型戳列为开工门禁。
