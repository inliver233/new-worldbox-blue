# 分册 R2 后最终签核摘要（volumes-final-signoff-SUMMARY）

- 对照 R0 v0.3.1 复核 01–07（含 04 附录、14 Notes、EXTRA_INDEX）；只读，未改分册。
- **P0=0**。R2 的 4 条 P1：R2-01（01:506 预算）**PASS**；R2-02（05 Command/Intent/Issuer）**PASS**；R2-03（05 salt/ctr）**PASS**；R2-04（v0.3 同步）**PARTIAL**——05 已对齐（FreqSpec sym/enabled、768 B、过绘分档、DetL1–3、GATE-12/13、INTEGRATE 默认关均 PASS；唯 05:679 仍写每 50 tick 取 world_hash，未落 StateHash@50/world_hash@400），01/02/03/04/06/07 仍有余项（版本引用、render-demo/script-bench 过时状态、INTEGRATE 未标默认关、price_q12:i32、SAVE-08 owner、缺 INV-09）。
- **最终评级**：01 A-、02 A-、03 A-、04 A-、05 **A-（升）**、06 A-、07 A-。残留 **P1 8 条**（均一行式）、**P2 17 条**。
- 跨册一致：crate 13+1、SystemId 74、段 0–22+16/18 子区、预算 2.32/4.00 与 0.80、4096 桶、历法、群系后者覆盖、人口术语一致；M-01 门限 02/03/07 缺注；DetL 别名仅 05 有。R0 引用 856 个，抽样 20/20 可解析；Notes verify 双 ok；EXTRA_INDEX 22/22。
- **冻结**：严格口径七册暂缓，完成约 30 行机械同步（0.5–1h）后全部可冻结；若主进程豁免 R2-04，01–04/06/07 可即冻，05 仍宜先改 05:679 一行。
- 报告：`synthesis/qa/volumes-final-signoff.md`；已向 INBOX 追加 1 条。
