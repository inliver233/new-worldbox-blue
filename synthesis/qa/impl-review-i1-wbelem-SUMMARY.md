# I1 `wb_world::elem` 实现审校摘要（commit `e6c673a`）

**结论：有条件通过（Conditional Pass），总评 7.8/10；P0×0 / P1×3 / P2×14。** 门禁全绿：`cargo fmt --check` 0、`clippy --workspace --all-targets -- -D warnings` 0、`cargo test --workspace` 全过（`wb_world` 87 lib 含 43 elem＝3+40、8 契约、1 doctest；`wb_core` 87+4）；`#![forbid(unsafe_code)]`、仅依赖 `wb_core`、零第三方依赖；报告基准 3 次中位与 `results/elem_run1.txt` 吻合（0.001/0.105/1.707/5.446 ms，粗格 16k 0.523 ms）。审校方式：只读全部源码/测试/报告，worktree 内复跑门禁与 `bench_elem`（并发负载下绝对数慢 1.3–1.6×，趋势一致），仓库外临时探针复核 3 个疑点（已删）；未改 game 仓库。

**通过项**：`ElemChunk` 4096 B（kind/aux/temp_cx10 偏移 0/1024/2048、align 2）、`ElemMoved` 128 B、`AirCell` 16 B、`HeatCell` 8 B、粗格 48 B 与 §1.4/INV-07 逐项一致；`ElemLayer` 懒分配/回收/`pending_bridge` 保护/内存统计/游标轮转正确；24 元素表与 19 章 §2.4 一致、四阈值仅温度启用、18 条反应纯数据表驱动且无跨元素硬编码（#19/#20 为「无反应」注记）；五段顺序、奇偶扫描、`moved` 位图、`p=v/40` 有理数门、`derive_seed` R0 公式与 120 tick 双实例一致均正确；桥接仅在 `wb_world` 侧占位、未写热层；性能与原型同量级且**超预算如实声明不达标**（16k 超 2.2–3.5×、64k 超 9.8–11.6×、粗格超 ~5×）。

**P1（需修或合入后立即补丁）**：
1. **欠账/上限语义只约束 transition/update**：`step.rs:191-204, 487-491` 的 `move_phase` 与 `build_active` 仍用全部活跃块；探针（cap=1、两块各 1 沙）证实 `backlog_cells=1` 的欠账块沙仍移动，违反 19 §9.3，`active_elem_cap` 不限移动工作量，T-ELEM-22 不可达。
2. **热传导忽略邻格热导**：`step.rs:232-257, 293-318` + `table.rs:1447-1474` 仅以发起格 `heat_conduct` 门控；探针证实 Stone 左/上邻 Wall(conduct=0) 时 Wall 200→300，反向则阻断，违「0=绝热」且方向不对称。
3. **热路径堆分配**：`bridge.rs:238` 每 tick `collect()` keys `Vec`；`step.rs:452-456` 逐格向 `BTreeMap` 插入 HeatAdd 后又 flush 到 `NullBridgeSink` 丢弃；违 `DEV_STANDARDS` §5（稳态零分配/禁 collect）。

**P2（14 条，主要）**：validate 非「一次报全」且缺项、`speed=40000` 被误拒；反应 `needs_heat` 哨兵（实现 i16::MAX vs 19 的 i16::MIN）与 ΔT 未扩 4 邻；0/100 °C 阈值逐 tick 振荡（探针确认，报告已列 open）；19 章 §2.4 与 §6.1 的 Snow/Ash 冲突未点名（实现按 §2.4）；桥接放热 +4/−2 自身格 vs 19 §5.3（Lava +8/Ice −4/4 邻）且 Ignite/TileEdit 未生成；寿命耗尽 tick 仍放热；`layer.rs:43-50` `f64` 展示函数与「无 f32/f64」声明/门禁冲突；回收不清 wake、cursor 用 active_list 下标、cap 块粒度超限；内存口径漏计槽数组/scratch；运行时表/参数未接入热路径；lib.rs 仅导出 SYS_ELEM 且缺 main 的 `# Panics` 文档；报告 64k「4.3–5.8 ms/8.5–11.6×」与原始 run 不符（应 4.92–5.80/9.8–11.6×）；缺 validate 负例/欠账整步/绝热邻居/属性测试；提交信息非 Conventional Commits、bench 无断言。

**合并性**：与 main 仅冲突 `crates/wb_world/src/elem.rs`（取分支超集并保留 main 的 `# Panics` 文档）与 `crates/wb_world/src/lib.rs`（保留 main 的 `WorldMap` 主名/别名与文档 + 本分支扩展后的 elem 再导出）；`Cargo.toml` 无冲突。`wb_core` 新 `SystemId::{ELEM,AIR,HEAT}` 与 `derive_seed/stream` 公式、`SplitMix64::next_u32` 与本分支本地实现逐位一致，可平滑切换（`RngStream` 与 `SplitMix64` 类型不同需适配 `chance_ratio` 签名）；`WorldMap` 别名/`set_water` 清 FRESH 与元素层无代码耦合（仅 `layer.rs:3` 文档引用 `WorldGrid` 建议改 `WorldMap`）。

**建议**：解决 2 处冲突合并并跑全量测试（含 main `property.rs`）→ 立即修 3 条 P1 并各补 1 条测试 → INBOX 已登记。

详版：`synthesis/qa/impl-review-i1-wbelem.md`。
