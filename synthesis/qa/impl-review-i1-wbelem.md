# I1 实现审校报告：`wb_world::elem`（task `i1-wbelem`，commit `e6c673a`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i1-wbelem`，分支 `feat/i1-wbelem`，commit `e6c673a`（基于 `9f9c76d`，`git show --stat`：11 文件 / +6011 −31，仅 `crates/wb_world/**` + `docs/I1_WBELEM_REPORT.md`）。对照 main（已含 `i1-wbapi` 7550a77 与 `i1-wbworld` d795002，HEAD `a07f3d9`）做合并冲突/API 差异核查。
> 权威依据：`synthesis/blueprint/CONTRACTS-R0.md` §1.4（`C-01/W-02`、`K-03`、`W-05`、`W-06`、`INV-07`、`INV-09`）、§1.7、§2.2（`SYS-0012..0014`）、§2.4（`HASH-01`）、§4.2（`STG-2B`、`ENV-02/03/04/06`、`DEG-02`）、§4.7、§5.1；`从零开始…/19-元素与网格物理(CA/气压/热/化学).md` v0.1 R1（下称 19 章，1214 行）；`synthesis/blueprint/prototype-results-weather-elem.md`；`game/docs/{DEV_STANDARDS,TESTING}.md`。
> 审校方式：只读审查全部源码/测试/报告；在 worktree 内独立运行 `cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`、release `bench_elem`；另在仓库外（`E:/rust/review-wbelem-scratch`，已删除）以路径依赖链接 worktree 的 `wb_world` 运行 3 个只读探针，复核「欠账块是否仍移动」「绝热墙是否漏热」「0/100 °C 阈值是否振荡」。未修改 game 仓库任何文件；审查后 worktree `git status --short` 为空。
> 环境：`rustc 1.100.1 (20ddd0171 2026-11-25)`；`CARGO_TARGET_DIR=E:\rust\target-review-wbelem`（未写 C 盘）。注：合并模拟使用过一次 `git merge-tree --write-tree`（仅写 git 对象，未改任何 ref/分支/工作区）。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass）—— 结构方向正确、门禁全绿、报告总体诚实，但存在 3 条 P1 需在合入前修或合入后立即打补丁；无 P0。** 主要问题：① 活跃元素上限/欠账只约束了 transition/update，`move_phase` 与粗格场派生仍使用全部活跃块（实测欠账块内的沙仍移动），违反 19 章 §9.3 且使 `active_elem_cap` 无法约束移动工作量；② 热传导只以「发起格」的热导门控，邻格 `heat_conduct=0`（墙/绝热）失效（实测 Stone 左/上邻 Wall 时 Wall 吸热升温；反向则阻断），违反 `heat_conduct 0 = 绝热`；③ 热路径有每 tick 堆分配（`BridgeQueue::flush` 的 `collect()`、逐格 `BTreeMap` 插入/删除、懒分配 `Box::new`），与 `DEV_STANDARDS` §5 的稳态零分配/禁 `collect()` 冲突，且基准 64k/16k 负载下 2b 远超 0.25/0.50 ms 预算（报告已如实声明不达标）。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. `ElemChunk` 布局 + `ElemLayer` 管理 | 9.0 | 4096 B / 128 B / 16 B / 8 B / 48 B 逐项吻合；懒分配/回收/cursor 基本正确；回收不清 wake、内存口径漏计（P2）。 |
| 2. 元素表 / 相变 / 反应 | 8.0 | 24 元素全表与 19 §2.4 一致、数据表驱动、无跨元素硬编码、18 条反应与表序一致；validate 缺项/哨兵不一致/缺负例测试（P2）。 |
| 3. 更新顺序与瓶颈 | 7.0 | 五段顺序、奇偶、`moved`、`p=v/40`、R0 派生随机均正确；**欠账块仍参与 C 阶段与粗格派生（P1-1）**；0/100 °C 阈值振荡（P2）。 |
| 4. 桥接占位 | 8.5 | 只在 `wb_world` 侧定义、未写热层、占位标注清楚；仅产出 `HeatAdd` 且自身格 +4/−2，`flush` 丢弃到 `NullBridgeSink`（报告已列）。 |
| 5. 性能与零分配 | 6.5 | 原始输出与报告 3 次中位逐项吻合；本机复跑因并发负载慢 1.3–1.6×，趋势/量级一致；超预算如实（原始 3 次运行：16k 超 2.2–3.5×、64k 超 9.8–11.6×、粗格超 ~5×）；**非零分配热路径（P1-3）**；报告 64k 下界数字略有不实（P2）。 |
| 6. 测试与规范 | 8.0 | 87 测试全过（43 elem＝3+40）、`#![forbid(unsafe_code)]`、零第三方依赖、fmt/clippy 干净；测试质量好但缺 validate 负例/欠账整步/绝热邻居/属性测试；报告有少量不精确表述（P2）。 |
| 7. 可合并性 | 8.0 | 与 main 仅在 `elem.rs`、`lib.rs` 两文件冲突，均易解；与 `wb_core` 新 `SystemId/derive_seed/stream` 公式逐位一致、可平滑切换；`set_water` 清 FRESH 与元素层无耦合。 |
| **总评** | **7.8 / 10** | 可合并；P1 建议修复后合入或在合入后立即补丁并补测试。 |

问题计数：**P0 × 0 / P1 × 3 / P2 × 14**。

---

## 1. `ElemChunk` 布局与 `ElemLayer`（检查项 1）— **PASS（带 P2）**

**布局（`elem.rs:265-277, 388-395`）**：`#[repr(C)] ElemChunk { kind: [u8;1024], aux: [u8;1024], temp_cx10: [i16;1024] }`，字段顺序/尺寸与 `C-01/W-02` 及任务书 §1.4 一致；编译期断言 `size_of == 4096`、`align_of == 2`、`offset_of(kind)==0 / aux==1024 / temp_cx10==2048`（`elem.rs:273-277`）；`ElemMoved { bits: [u64;16] }`＝128 B、align 8（`elem.rs:388-395`）；测试 `elem_chunk_layout_matches_contract`（`elem.rs:465-484`）与 `layout_sizes_and_coarse_memory_match_contract`（`elem/tests.rs:42-63`）覆盖 `AirCell 16 B / HeatCell 8 B / ElemProps <= 48 B / FIELD_BYTES_PER_COARSE 48`；1024² 粗格 3 MiB、512² 0.75 MiB 实算吻合 `C-04/MEM`。

**`ElemLayer`（`elem/layer.rs`）**：
- 块映射 `(bx,by)=(x>>5,y>>5)`、块索引行主序 `by*blocks_x+bx`、块内局部 `(y&31)*32+(x&31)`（`:193-203`）；`chunks/moved` 均为 `Vec<Option<Box<..>>>`（`:59-60`），未分配块读取恒 0（`:259-288`）；`set_cell/set_kind/set_temp_cx10/set_aux` 仅在非零写入时 `ensure_block` 懒分配 `ElemChunk + ElemMoved`（`:215-226, 296-380`）；写 0 到未分配块为无操作（`:307-309`）。
- 活跃块：`wake: Vec<u64>` 位图（`:62, 205-213`）、`dirty: Vec<bool>`、`active_list: Vec<u32>`；`refresh_active` 扫描已分配块（非空 ∪ wake）升序输出并清 wake（`:483-495`），等价于 19 §9.2「非空块恒活跃」的定义；`collect_active_cells` 从 `backlog_cursor` 轮转、按块累加非空格数、超 cap 记 backlog 并把游标指向下一块（`:503-553`）。
- 回收：`reclaim_empty_blocks` 仅释放 `kind` 全 0 的块，`pending_bridge` 指向的块保留（`:557-604`）；`pending_bridge` 空时走快路径；测试 `active_blocks_allocate_reclaim_and_memory_stats`、`reclaim_keeps_blocks_referenced_by_pending_bridge`（`tests.rs:704-765`）验证分配、回收、重新分配、内存计数；未分配块等价全零与 `C-01/INV-06/INV-09` 方向一致（存档/哈希规范化不在本任务范围，报告 §8.9 已注）。
- **备注**：① `reclaim_empty_blocks` 释放块时不清 `wake` 位，若该块在 step 内被清空并置 wake，回收后下一 tick 仍会进入 `active_list` 并由 `build_active` 唤醒 8×8 粗格（P2-8）；② `memory_stats` 只计 `allocated×(4096+128)`，未计 `chunks/moved` 槽数组（每块 16 B@64 位）、`dirty`、`wake`、`active_list`、`scratch_cells` 与 `BridgeQueue`（P2-9）。

---

## 2. 元素表、相变与反应（检查项 2）— **PASS（带 P2）**

- **24 个元素**：`ElemKind` 0..=23 与 `ElemId(u8)` 并存（`elem.rs:84-166`）；`ELEM_PROPS[24]`（`elem/table.rs:225-826`）逐项对照 19 章 §2.4 表（密度/热导/比热/默认温/高低温阈值与目标/易燃/速度/扩散/黏度/`blocks_air`/腐蚀/寿命/`life_decay_every`/`aux_kind`/flags/`burn_target`）**一致**；`ELEM_KEYS`（`:218-222`）与表同序；`ElemProps` 为 `#[repr(C)]` 且 `size_of <= 48` 编译期断言（`:136`，实算 48 B）。`props_values_match_chapter_table`（`tests.rs:88-126`）核对关键数值，`move_fraction_a03_table_matches`（`:128-166`）逐项核对 A-03 归约分数（水 1/20、熔岩 1/80、烟/蒸汽 3/40、毒气 1/20、油 1/40、酸 3/80、泥 1/200、沙 1/5、土/盐 3/20、砾 1/4、种子 1/10 等）。
- **四阈值相变**：`PhaseThreshold::{HighTemp, LowTemp, HighPressure, LowPressure}`（`table.rs:830-893`）；v1 仅温度两阈值启用，压力字段以 `NO_PRESSURE=i32::MIN` 禁用且 `validate()` 拒绝启用（`:995-997`），测试 `pressure_thresholds_are_disabled_in_v1`；高温优先、其次低温（`:897-902`），温度边界严格 `>=`/`<=`；相变保留 `temp_cx10`、按新元素重置 `aux`（`Life → ceil(life/decay_every)`）（`:906-917`），测试 `transition_cell_preserves_temp_and_resets_aux`、`phase_thresholds_water_ice_lava_stone_steam`。
- **18 条反应**：`REACTIONS[18]`（`table.rs:1103-1316`）对应 19 §3.3 的 #1–#18（原表 #19 `Water+Oil`、#20 `Acid+Sand` 为「无反应」注释，不构成行；报告 §3 已说明）；逐行核对 a/b/result_a/result_b/概率/ΔT/consume/needs_heat/tag 与 19 章表一致，组内表序（即优先级）与 19 章一致；`ReactionTable::from_rows` 以 `by_a` 固定 24 项索引（`:1355-1370`），`candidates` 越界安全（`:1374-1382`）。
- **数据驱动 / 无跨元素硬编码**：`step.rs/layer.rs/field.rs/bridge.rs` 中无 `match kind` 元素名特判（grep 确认仅 `ElemKind` 枚举/测试使用）；分派只按 `ElemCategory`、`flags::{STATIC,EMITS_LIGHT,COLD,BUOYANT}` 与数值字段；`table.rs` 以 `ELEM_PROPS` 查表。`flags` 位定义（`:57-74`）与 19 §2.3 一致。
- **依据**：物理量（水 4184/冰 2093/沸腾 100 °C/熔岩凝固 700 °C/油 250 °C/木 300 °C/寿命 600/200/1200/20/4 等）与 19 §2.4/R-WG 一致；其余为 `[设计]` 初值，注释/报告已注明「M2 调参只改 RON 不改代码」。
- **Solid/STATIC 矛盾（点名）**：19 章 §2.3 规则 5 写「`category == Solid ⇒ 必须 STATIC`（唯一例外 Snow，可无 STATIC 且允许 `move_speed_mmps > 0`，按 Powder 移动）」，而 §2.4 表 Snow/Leaves 为 Solid 且无 STATIC、速度 0，Ash 为 Solid 速度 0；§6.1 表又写 Snow `3000 (3/40)`、Ash 「Powder 4000 (1/10)」——**19 章内部三处互相矛盾**。实现（`table.rs:1030-1051`）按 §2.4 落表，并把 validate 放宽为「带速度的 Solid 必须 STATIC；`move_speed>0` 仅允许 Powder/Liquid/Gas/Energy」——因此 Snow 若按 §2.3 例外设 `move_speed>0` 会被 validate 拒绝、按 §6.1 设 3000 则不移动，且 Ash 在实现中是 Solid 不移动（`move_phase` 跳过非 Powder/Liquid/Gas）。报告 §8.2/§8.5 已披露 STATIC 放宽与 Snow/Leaves 不动，但**未点名 §6.1 的 Snow/Ash 速度与 §2.4 的冲突**（P2-4）。建议 R2 统一 19 章 §2.3/§2.4/§6.1 并决定 Snow 是否按 Powder 行为移动。
- **其他 P2**：`ElemTable::validate`/`ReactionTable::validate` 遇首错即返回，但 `table.rs:966` 文档写「一次报全为 Err((id, 原因))」，与 `DEV_STANDARDS` §6「一次收集全部再报告」和 19 §2.3/M-19-03 不符；缺 `result_a/result_b` 合法 id、`needs_heat` 可达性告警、`b==0` 通配排序、`heat_conduct>250` 告警/钳制、`key` 唯一等检查；`speed=40000` 经 `reduce_speed` 得 1/1、被 `move_den < 2` 拒绝（`validate` 对 19 §2.3 允许上限 40000 的合法表会误拒）；`Reaction::needs_heat_cx10` 的「无限制」哨兵实现用 `NO_PHASE=i16::MAX`（`table.rs:18, 1092`；`step.rs:354`），19 §3.2 写 `i16::MIN`——当前判定 `ta < needs` 对两者恰好都放行，但与 RON/wb_data 契约不一致且未校验；19 §3.2 注释写 `temp_delta_cx10`「加到 a/b 两格与 4 邻」，实现只加 a/b 两格（`step.rs:379-382`）。（P2-1、P2-2）

---

## 3. 更新顺序、瓶颈与确定性（检查项 3）— **PARTIAL（P1-1）**

- **五段顺序**：`step`＝`field_phase → transition_phase → update_phase → move_phase → bridge_phase`（`step.rs:751-764`），与 19 §4.1「A 场 → B 过渡 → C update → D 移动 → E 桥接」一致（仅报告 §4 的阶段字母写成 A/B/C/D 与 19 的 B/C/D/E 错位，P2-12）。`field_phase` 顺序：`refresh_active → set_coarse_cap → build_active → tick_active → collect_active_cells → clear_moved`（`:185-204`）；粗格双缓冲 `src→dst→swap`，只算活跃粗格与上一 tick 活跃粗格，非活跃格复制保持双缓冲等价（`field.rs:482-520`）；空活跃集不迭代（测试 `coarse_field_zero_source_steady_state`）。
- **过渡（A/B）**：按 `scratch_cells`（块升序、行主序）逐格：右/下成对热传导（`chance(ca,250)` 门控 + 热容加权通量，`table.rs:1447-1474`，内能守恒测试 `conduct_pair_conserves_internal_energy_within_rounding`）→ 与粗格热场环境交换（`chance(ca,250)`、`q=(T_amb−T)/8`）→ 相变（命中写 `moved` 并 `continue`）→ 反应表（每非空格 1 次 `next_u32()%1000`，邻序固定 下/左/右/上，`by_a` 表序取首个 `roll<prob` 且两端温度 `>= needs_heat`，写回两格 + ΔT + 新产物 `aux` 重置，两格置 `moved`）（`step.rs:207-289, 293-409`）。相变/反应格在 `update_phase` 因 `is_moved` 跳过，测试 `moved_bitmap_blocks_reentry_within_tick`、`water_freezes_in_transition_and_does_not_move_same_tick`。
- **update**：`AuxKind::Life` 按 `(tick + derive_seed(seed,ELEM,key,0,SALT_LIFE)%every) % every == 0` 时 `aux -= 1`，`aux<=1` → Empty（`:431-444`），测试 `life_decay_expires_gases_and_sparks_by_phase`（steam 60→50/100 tick、smoke/steam 到期）；`EMITS_LIGHT → HeatAdd(+4)`、`COLD → HeatAdd(−2)` 入 `pending_bridge` 同格累加（`:445-456`）。
- **move**：活跃块升序 → 块内 `y` 自下而上（`ly in (0..32).rev()`）、`x` 按 `parity=(tick&1)==0` 奇偶翻转（`:485-505`）；`moved` 跳过、`STATIC` 跳过；`Powder/Liquid/Gas` 过 `chance_ratio(move_num, move_den)`（即 `p=v/40` 归约分数，`chance_ratio` 实现 `num==0→false, num>=den→true, next_u32 % den < num`，`step.rs:90-99`，统计 1/20 的 4σ 测试在 `tests.rs:169-191`）；Powder：正下→对角下（`SALT_ELEM_DISP` 决定左右）；Liquid：正下→侧向相邻空格（`dispersion` 仅保留参数）；Gas：`BUOYANT` 正上→风平流（`粗格风+背景风`，`|wx|>=WIND_MIN_Q8=64` 顺风否则 `SALT_ELEM_DISP` 随机侧）→斜上→反向；`Energy`/松散 Solid 不动；移动为搬移或密度置换（`can_enter`：空、或非 STATIC 且 `mover.density > np.density` 且 `chance((256−viscosity)/256)`），交换/搬移不复制，目标与源（置换时）置 `moved`（`:563-736`）；越界出底/顶 → 清空并计 `external_pool`（测试 `boundary_elements_leave_to_external_pool_and_oob_is_safe`）。守恒测试 `conservation_under_moves_and_density_swaps`（119 格 80 tick 恒定）、`cross_block_move_allocates_target_block_and_sets_moved`、`parity_changes_scan_order_but_not_result_for_isolated_cell`。
- **随机确定性**：本地 `derive_seed(seed, sys:u16, entity, tick, salt)` 与 `stream`＝`SplitMix64::new(derive_seed)`（`step.rs:73-84`），公式逐字镜像 R0 §2.4 `HASH-01`，测试用独立重写的 `my_mix64` 交叉校验（`tests.rs:194-226`）；salt 标签 1–8 与 19 §4.3 一致；全整数、无墙钟、无 `HashMap` 迭代、`BTreeMap` 有序；两实例 120 tick 逐字节一致（`tests.rs:1284-1305`），回收后重扫确定（`:1307-1323`）。

**P1-1（实测确认）——欠账/上限语义只约束 transition/update，不约束 move 与粗格派生**
- 文件:行：`step.rs:191-198`（`field_phase` 用全部 `elem.active_chunks()` 调 `coarse.build_active`，且 `collect_active_cells` 的截断结果不传给后续阶段）、`step.rs:487-491`（`move_phase` 用 `elem.active_take()` 即完整 `active_list` 遍历所有活跃块）；对照 19 章 §9.3 注「未处理的块不执行 A/B/C（保持原状），粗格场只算已处理块的块 + 1 圈」。
- 证据：独立探针（64×64，block 0 与 block 1 各 1 粒沙，`active_elem_cap=1`，选 tick=3 使 block1 过移动门而 block0 不过）：`step` 返回 `active_cells=1, backlog_cells=1, moved=1`，`sand(5,2)` 未动、`sand(40,2)`（欠账块）移动到 `(40,3)`。即：欠账块只跳过过渡/update，却照常执行移动；`active_elem_cap` 不能约束移动阶段工作量，统计 `active_cells` 也低估实际处理量；同时粗格场为欠账块（及 wake 空块）派生 8×8 活跃粗格。T-ELEM-22 要求的「超限终态 == 无超限路径」在此设计下无法成立。
- 修法：`collect_active_cells` 记录并暴露本次实际处理的块列表（如 `processed_blocks: Vec<u32>` 或返回 `&[u32]`）；调整 `field_phase` 顺序为先收集（或至少先确定 processed blocks）再 `build_active(processed_blocks, blocks_x)`；`move_phase` 只遍历 processed blocks；把 `active_cells`/`backlog_cells`/`moved` 纳入欠账等价测试；注意 19 §9.3 与 M-19-12 的「轮转后最终状态一致」需补一条可执行的等价测试。

**P2-3（实测确认）——阈值边界振荡**：`water` 高阈值 1000/低阈值 0 与 `ice` 高阈值 0、`steam` 低阈值 1000 对称，严格 `>=`/`<=` 使恰好 0 °C 的水↔冰、恰好 100 °C 的水↔蒸汽逐 tick 互变（探针：`water(0)→ice(0)→water`、`water(1000)→steam→water`），每次相变都置 `moved` 而跳过 update/移动，元素卡死。报告 §8.3 已如实列为 open（原型用 1001/−1 滞回）；需 R2 在 19 章裁决滞回常数/阈值，随后补「不振荡」测试。实现按 19 章字面正确，故列 P2（但功能上应优先处置）。

**P2-6**：`update_phase` 中 `Life` 到期把格写为 Empty 后仍继续用旧 `p.flags` 入队 `HeatAdd`（垂死活 tick 仍放热）；`if EMITS_LIGHT … else if COLD` 使同时带两位的属性只放热不吸热（当前表无此组合）。

---

## 4. 桥接占位（检查项 4）— **PASS**

- `elem/bridge.rs` 仅定义 `wb_world` 侧占位：`CellCoord`、`IgniteCause{5}`、`ExtCause{4}`、`TileEditStub`（显式注明不是 03 `EditKind` 的复制，待对齐）、`BridgeOp::{HeatAdd, Ignite, Extinguish, TileEdit}`（`bridge.rs:22-136`）、`BridgeQueue`（`BTreeMap<(cell_key, rank), BridgeOp>`，`HeatAdd` 同格累加/钳制 ±200/归零删除，其余同格后写覆盖，按 `(cell 行主序, rank)` 升序 flush，单次 ≤ `BRIDGE_FLUSH_CAP=1024`，余量留队）（`:163-262`）；`BridgeSink` trait 与 `NullBridgeSink`（`:265-309`）；`HeatSources`（`BTreeMap<u64,i16>`，`heat_add` 累加钳制 ±200、归零删条目，`local_heat`，`decay_tick(decay_pm)` 截断并删零，`iter` 升序）（`:315-377`）；`TileRead` trait 默认返回 0（`:380-410`）。模块头与各类型文档均标注「占位/待对齐 03/04/21」；`HEAT_DECAY_DEFAULT_PM=990` 注明「待 04 确认」。`elem/field.rs/step.rs/layer.rs` 无任何 `WorldGrid/WorldMap/Chunk/terrain` 写入或导入（除 `layer.rs:3` 文档链接），满足「无越界写热层」；测试 `bridge_queue_dedups_sorts_and_honors_flush_cap`、`heat_sources_add_clamp_decay_and_zero_removal`、`update_phase_emits_heat_by_flags_and_bridge_flush_cap` 覆盖队列/上限/累加/删零。
- **备注（P2-5）**：`step` 仅产出 `HeatAdd`（`update_phase`），`Ignite/Extinguish/TileEdit` 已备但未由 `step` 生成；`bridge_phase` flush 到 `NullBridgeSink` **直接丢弃**（真实 sink 未接）；放热/吸热为 `EMITS_LIGHT→+4`、`COLD→−2` 仅自身格，与 19 §5.3 的 Ember 4 邻 +4、Lava 自身/4 邻 +8、Ice/Snow 自身/4 邻 −4/−2 有差（报告 §8.6 已说明「仅自身格/未扩 4 邻」与「丢弃」，但未点出 Lava +8、Ice −4 的数值差）。`HeatSources` 未参与 `step`（仅 `coarse.temp_at` 读粗格热场，无 `local_heat` 叠加）；`TileRead` 未被 `step` 使用。作为最小占位可接受，但接入 `wb_sim` 前必须把 null sink 替换并补 `Ignite/TileEdit` 生成点，否则暖桥接事件会静默丢失。

---

## 5. 性能与零分配（检查项 5）— **PARTIAL（预算未达标，如实；零分配未达标 P1-3）**

**门禁与环境**：`cargo fmt --check` 退出码 0；`cargo clippy --workspace --all-targets -- -D warnings` 退出码 0；`cargo test --workspace` 全过（`wb_world` 87 lib＋8 `terrain_contract`＋1 doctest，`wb_core` 87＋4 doctest；43 项元素测试＝`elem.rs` 3＋`elem/tests.rs` 40，与报告一致）。依赖仅 `wb_core`，`#![forbid(unsafe_code)]`。

**报告基准复核**：`results/elem_run1.txt` 3 次完整运行与报告 §6 表逐项吻合（3 次中位：N=0 0.001 ms；N=1k 0.105 ms；N=16k 1.707 ms；N=64k 5.446 ms；仅粗格 16k 0.523 ms；全图 65,536 粗格 0.542 ms）。我在 worktree 内复跑 1 次 release `bench_elem`（同一 worktree/配置）：`step_sum`＝N=0 0.002 / 1k 0.135 / 16k 1.901 / 64k 8.260 ms，独立 `step()`＝0.002/0.122/3.364/7.490 ms，粗格 16k 0.758 ms（全图 1.267）。本机并发审校负载下绝对数慢 1.3–1.6×（64k 独立 step 抖动尤大：3.36 vs 1.90 分项和），**量级/趋势与结论一致**；原始 3 次运行的离散同样表明该基准无稳定控制（P2-14）。

**与预算对照（如实，不称达标）**：
- N=0：0.001–0.002 ms，远低于 0.25/0.50 ms（空闲近零成本）。
- N=1k：0.08–0.14 ms，在 0.25/0.50 ms 内。
- N=16k（13.7k 处理格、2,201 活跃粗格）：1.12–1.90 ms，超峰值 0.50 ms **2.2–3.8×**。
- N=64k（55.0k 处理格、6,280 活跃粗格）：4.92–8.26 ms，超峰值 **9.8–16.5×**（报告 3 次运行 4.92–5.80 ms，约 9.8–11.6×）；分项主耗时为 transition（2.66–4.72 ms）与 move（1.16–1.91 ms），粗格 field 0.45–0.68 ms。
- 仅粗格 16k：0.52–0.76 ms，超 `C-04/ENV-04`「AIR+HEAT ≤0.10 ms」约 5–7×（约 33–47 ns/粗格）。
- 与同设计原型（`prototype-results-weather-elem.md` 表 1：dense N=0/1k/16k/64k 为 0.001/0.102/1.487/4.956 ms、仅粗格 16k 0.260 ms）对照：实现 run1（1.12/4.92/0.52）与原型（1.49/4.96/0.26）同量级（粗格约为原型 2×，因多算热场与完整字段）。报告 §6 的结论「0.50 ms 峰值预算在满负载 64k 活跃格下不成立」成立，与 `GAP-P15` 一致。
- 报告数字小瑕疵（P2-12）：§6 行 117 写 64k「4.3–5.8 ms，超峰值约 8.5–11.6×」与原始 3 次 run（4.917/5.801/5.446 ms → 9.8–11.6×）不符；同行「相变/反应 ~2.3–3.2 ms」实际 2.663–3.216 ms。其余行（16k 1.12–1.74/2.2–3.5×、1k 0.08–0.11、粗格 0.52/5×）与原始数据吻合。

**P1-3（静态确认）——热路径非零堆分配，违反 `DEV_STANDARDS` §5**
- 文件:行：`elem/bridge.rs:238` `let keys: Vec<(u64,u8)> = self.ops.keys().take(cap).copied().collect();`（每 tick flush 在热路径 `collect()` 一个最多 1024 项的 `Vec`，即使会话很小也分配）；`elem/step.rs:452-456` `update_phase` 对每个 `EMITS_LIGHT/COLD` 格调用 `BridgeQueue::push_heat_add`，向 `BTreeMap` 插入/删除节点（每 tick 为每个发光/冷源元素分配）；随后 `bridge_phase` 又 flush 到 `NullBridgeSink` 丢弃，形成「每 tick 分配→丢弃」；`elem/layer.rs:216-221` `ensure_block` 中 `Box::new(ElemChunk::new())`/`Box::new(ElemMoved::new())`（懒分配设计允许，但热路径首次触块会分配）；`reclaim_empty_blocks` 在 pending 非空时建 `BTreeSet`（`layer.rs:579`）。依据 `docs/DEV_STANDARDS.md:173-181`：「稳态零堆分配：热路径每 tick 的堆分配次数目标为 0」「禁止在循环内 `collect()`、`format!`、`String` 拼接、`Box::new`…、临时 `HashMap` 插入、大结构 `clone()`」。
- 影响：桥接 0.03–0.06 ms 的开销虽在当前 bench 中不占主导，但 Lava/Ember/Spark 密集场景会放大 BTreeMap churn；且未来 `alloc_per_step.p95 == 0` 门禁会被直接触发。报告 §8.8 提到了块内切片/位图/并行等优化方向，但未提这一条。
- 修法：`flush` 改为按 `BTreeMap` 有序键范围 `split_off`/游标迭代或 `mem::take` 后在栈上/预分配 `Vec` 复用（`clear()` 保留容量）；`BridgeQueue`/`HeatSources` 的每 tick 热源增量先在可复用的小缓冲/数组里合并（或直接写入 `HeatSources` 的持久 `BTreeMap` 并让 `bridge_phase` 只负责提交给 sink），避免「入队→flush→丢弃」的分配循环；为 `reclaim_empty_blocks` 的 touched 集合复用 `Vec`/位图。

---

## 6. 测试与规范（检查项 6）— **PARTIAL（覆盖好，负例/属性缺口 P2）**

- **门禁**：`cargo fmt --check` 0；`cargo clippy --workspace --all-targets -- -D warnings` 0 warning；`cargo test --workspace` 全过；`wb_world` 87 lib（43 elem＋原有 44 地形/生态等）＋8 `terrain_contract`＋1 doctest；`wb_core` 87＋4 doctest；无回归。`#![forbid(unsafe_code)]`（`wb_world/src/lib.rs:69`）；`crates/wb_world/Cargo.toml` 仅依赖 `wb_core`，零第三方依赖。
- **测试质量**：43 项元素测试覆盖布局/表校验/概率门换算与统计/派生种子/四阈值/相变/热传导守恒/反应表与具体反应（Water+Lava、Acid+Stone、Ember+Wood、Seed+Soil 最低温门控）/moved 防重入/粉液气移动与奇偶/跨块分配/活跃块分配回收内存/回收尊重 pending_bridge/cap 轮转欠账/寿命相位/放热入桥接与 flush 上限/桥接队列去重排序 2500 条/HeatSources/粗格零源稳态/墙清速度/热扩散/活跃粗格派生与上限/预算档位/统计/水结冰本 tick 不动/边界外部池/守恒/120 tick 双实例一致/回收后重扫确定 —— 正/反/边界/确定性/守恒类别齐全。
- **测试缺口（P2-13）**：① 无 `ElemTable::validate`/`ReactionTable::validate` 的负例测试（重复 `(a,b)`、`(a,b)`↔`(b,a)` 互斥、`prob>1000`、永动放热环、非法 id、`needs_heat` 不可达、`move_den<2` 等，19 T-ELEM-18 要求「均被拒绝」）；② 无满 cap 下整步 `step` 的欠账等价/「欠账块保持原状」测试（若有则能拦住 P1-1）；③ 无「邻格 `heat_conduct=0` 绝热」及热传导方向对称测试（能拦住 P1-2）；④ `liquid_spreads_sideways_bounded_by_dispersion`（`tests.rs:554-577`）在第一次横向移动即 break，只验证了「移动 1 格且 |dx|≤5」，未验证 `dispersion` 上界或多次扩散后的边界；⑤ 无 `heat_conduct>250` 钳制、`move_speed_mmps=40000` 边界测试；⑥ 无 std-only 随机序列/属性测试（TESTING T1、I1 验收「单测/属性测试/确定性回归」）；
  ⑦ 无内存分配计数（`alloc_per_step`）或 `BridgeQueue` 分配行为测试。
- **panic 面**：正常路径无 panic；`ElemChunk` 按 `local` 索引的访问器在 `local>=1024` 时 debug `debug_assert` / release 数组越界 panic（内部调用受控，`ElemProps` 越界回退 Empty `table.rs:151-158, 951-958`）；`ensure_block` 用 `unreachable!("ensure_block invariant")`（`layer.rs:224`，建议加 `// invariant:` 注释）；`ElemChunk` 访问器缺 main 已加的 `# Panics` 文档（P2-11）；`transition_cell` 对 `ELEM_PROPS[target.0]` 直接索引（`table.rs:913`），自定义表目标越界会 panic（当前仅内置表使用且 validate 保证，P2-10）；`set_cell` 对非法 kind（>=24）在 release 静默 `Ok(())`（debug 触发断言），属已记录口径（`elem.rs:326-332`）。
- **报告诚实性**：报告整体如实（明确写出 0.50 ms 峰值预算实测不达标、写出 P1 级别的 19 章矛盾与 open 列表、列出未实现项）——值得肯定。需修正的表述：§4「全部整数/定点、无 `f32/f64`」与 `layer.rs:43-50` 的 `f64` 展示函数冲突（P2-7）；§6 的 64k 下界数字与原始 run 不一致（P2-12）；§4 阶段字母与 19 章错位；报告头写依据 R0 v0.2，任务权威为 v0.3（合并时升级引用）。报告 §7 门禁结果经复核属实。

---

## 7. 可合并性（检查项 7）— **冲突 2 文件，均可自动解决时的注意点**

- **合并模拟**（`git merge-tree main feat/i1-wbelem`，base `9f9c76d`，main `a07f3d9`）：仅 2 个冲突文件：
  1. `crates/wb_world/src/elem.rs`：main 的 `i1-wbworld`/`d795002` 在桩文件里补了 `# Panics` 文档（`kind_at/aux_at/temp_cx10_at/is_moved`，见 main 版本）+ 桩测试；本分支重写了该文件（超集：多了 `ElemId`/`from_u8`/`is_id`/setter/`ElemMoved` 完整方法/新测试）。**建议取分支版本**，并顺手保留 main 的 `# Panics` 文档段落（减少 `missing_docs`/文档回归；main 的 `elem_chunk_stub_defaults_to_empty` 已被更丰富的 `elem_chunk_cell_accessors_roundtrip` 取代，可删）。
  2. `crates/wb_world/src/lib.rs`：main 把 `WorldGrid` 改名 `WorldMap`（保留 `pub type WorldGrid = WorldMap` 别名），改了文档/示例；本分支扩了 `pub use elem::{...}` 与文档。**解决**：保留 main 的 `WorldMap` 主名/文档/示例与 `pub use grid::{MemoryStats, WorldGrid, WorldMap}`，同时保留本分支扩展后的 `pub use elem::{AIR_CELL_BYTES, …, step, transition_phase, update_phase}`；把文档表 `elem` 行从「类型桩（不做物理）」改为本分支的元素层描述；`lib.rs` 文档中「元素层随机用本地 derive_seed/stream（待 wb_core 升级后切换）」在合并后应更新。
  3. `Cargo.toml`（根/workspace）**无冲突**（本分支未改）；`crates/wb_world/tests/terrain_contract.rs`、`examples/bench_terrain.rs`、`tests/property.rs` 等 main 改动无冲突（合并后须全跑，尤其是 main 新增的 `property.rs`）。
- **API 兼容性**：
  - main 的 `wb_core` 已落地 `SystemId::{ELEM,AIR,HEAT}`（0x0012/13/14）、`WorldSeed`、`Tick`、`derive_seed(WorldSeed, SystemId, entity, Tick, salt)`、`stream(...) -> RngStream`（`crates/wb_core/src/{sys,rng}.rs`）；本分支用本地 `SYS_ELEM/AIR/HEAT: u16` 与本地 `derive_seed(seed, sys:u16, ...)`。逐项比较：公式相同（`seed ^ mix64(sys+1)` → 三次 `mix64` 与三个奇数乘常数）；`SplitMix64::next_u32` 在 base 与 main 都是 `(next_u64() >> 32) as u32`；因此**本地流与 `wb_core::stream(…SystemId::ELEM…, Tick)` 逐位一致**，切换不改行为/金值。建议合并后把 `SYS_*` 改为 `SystemId::ELEM as u16` 等常量，把 `derive_seed`/`stream` 改为调用 `wb_core::derive_seed/stream` 或保留一层薄封装并加金值测试（注意 `RngStream` 与 `SplitMix64` 类型不同，`chance_ratio` 目前签 `&mut SplitMix64`；最小改动是 `SplitMix64::new(wb_core::derive_seed(WorldSeed(seed), SystemId::ELEM, entity, Tick::new(tick), salt))`，或把 `chance_ratio` 泛化/改收 `&mut RngStream`）。
  - `WorldGrid → WorldMap` 别名：本分支代码不依赖 `WorldGrid/WorldMap`（仅文档 `layer.rs:3` 引用 `crate::WorldGrid`，别名存在不会编译失败，但建议改 `crate::WorldMap`；`bridge.rs` 文档已写 `WorldMap::edit`）。main 的 `set_water(0)` 清 `FLAG_FRESH` 等只影响热层，与元素层无交集。
  - 本分支 `wb_world::lib` 只再导出了 `SYS_ELEM` 未导出 `SYS_AIR/SYS_HEAT`（`lib.rs:89`），而 `elem.rs` 有 `pub use step::{… SYS_AIR, SYS_HEAT …}`；合并时补全或统一（P2-11）。
  - 合并后重新生成的改动：`docs/I1_WBELEM_REPORT.md` 依据版本 v0.2→v0.3、§8.1 待切换项标记为可切换/已切换。
- **合并建议**：先合并 `feat/i1-wbelem`（解决 2 处冲突，合并后 `cargo test --workspace`）→ 立即修补 P1-1/P1-2/P1-3（都是局部改动 + 补测试）→ 更新报告与 INBOX。若主进程希望先合并再修，建议在合并提交信息中登记三条 P1 跟踪项。

---

## 8. 问题清单（P0×0 / P1×3 / P2×14）

### P0（阻断）— 0 条
无。

### P1（应在合入前修复，或合入后立即补丁）

**P1-1　欠账/活跃上限语义只约束 transition/update；`move_phase` 与粗格派生仍使用全部活跃块（实测确认）**
- 文件:行：`crates/wb_world/src/elem/step.rs:185-204`（`field_phase` 在 collect 前用全部活跃块 `build_active`）、`:478-559`（`move_phase` line 487 `let blocks = elem.active_take()` 遍历全 `active_list`）；依据 19 章 §9.3（`:910-917` 伪代码注「未处理的块不执行 A/B/C（保持原状），粗格场只算已处理块的块 + 1 圈」）、`CONTRACTS-R0.md:671-679`（`ENV-02/ENV-03`、`DEG-02`）。
- 问题/证据：探针（64×64、两个块各 1 沙、`active_elem_cap=1`）中 `step` 返回 `active_cells=1, backlog_cells=1, moved=1` 且欠账块沙从 `(40,2)` 移到 `(40,3)`；`active_elem_cap` 不能限制移动阶段工作量，欠账块状态部分推进（仅 C 段），「超限终态 == 无超限」（T-ELEM-22/INV-E8）不可达；粗格场还把欠账块与 wake 空块计入活跃粗格。
- 修法：`collect_active_cells` 产出并保存 processed 块列表；`build_active` 改用 processed blocks；`move_phase` 仅遍历 processed blocks；补「cap 小于活跃格时欠账块完全不变、无移动统计」测试。

**P1-2　热传导忽略邻格热导（`heat_conduct=0` 绝热失效、方向不对称，实测确认）**
- 文件:行：`crates/wb_world/src/elem/step.rs:225-257, 293-318`（`conduct_with` 只把发起格 `p.heat_conduct` 传给 `conduct_pair`）、`crates/wb_world/src/elem/table.rs:1447-1474`（`conduct_pair` 仅 `if ca_cond == 0` / `chance_ratio(ca_cond.min(250),250)`）；依据 19 章 §2.3「`heat_conduct: 0..=255（0=绝热）`」、§5.3（`:675-695`）。
- 问题/证据：探针 Stone(10,10) 1000 与 Wall(11,10) 200（Wall conduct=0）→ 过渡后 Stone=815（环境交换）、**Wall=300**（吸热）；反向 Wall(20,10) 与 Stone(21,10) 则 Wall 保持 200（因 Wall 为发起格 gate 0）。即墙/绝热格在作为右/下邻格时被加热并把热量困住，热导率仅在「左/上发起」方向生效；低热导元素（水 29、木 40）在右侧时也会被高导热发起格以更高概率加热。
- 修法：`conduct_pair` 增 `cb_cond` 或调用方传 `min(p.heat_conduct, np.heat_conduct)`（任一侧 0 则不通）；同步建议 R2 把 19 §5.3 的签名/语义改为双侧；补「Wall 邻格两方向均不导热」「不同热导方向对称」测试。

**P1-3　热路径堆分配违反 `DEV_STANDARDS` §5（每 tick `collect()` + `BTreeMap` 分配/丢弃 churn）**
- 文件:行：`crates/wb_world/src/elem/bridge.rs:234-256`（line 238 `collect()` 建 `Vec<(u64,u8)>`）、`crates/wb_world/src/elem/step.rs:445-456`（逐格 `push_heat_add` 写 `BTreeMap`，随后 `bridge_phase:740-746` flush 到 `NullBridgeSink` 丢弃）、`crates/wb_world/src/elem/layer.rs:216-221`（懒分配 `Box::new`）、`:579`（`BTreeSet`）；依据 `game/docs/DEV_STANDARDS.md:173-181`（稳态零堆分配目标；禁止循环内 `collect()`/`Box::new`/临时集合插入）。
- 问题：即便最小场景，每个有 `EMITS_LIGHT/COLD` 的格每 tick 触发一次 BTreeMap 节点分配+删除，且 `flush` 每 tick 必分配一个 keys `Vec`，分配结果在 `NullBridgeSink` 被丢弃；与 M-19-14/DEV 门禁方向不一致，Lava/Ember 密集场景会放大。
- 修法：`flush` 改为 `split_off`/有序键游标或复用预分配缓冲；热源增量直接并入可复用的 `HeatSources`/批量缓冲并在 `bridge_phase` 一次提交；`reclaim` 的 touched 集合复用位图/`Vec`；补分配计数测试或说明豁免。

### P2（记录 / 后续清理）

**P2-1　`validate()` 未「一次报全」且缺项；`move_speed=40000` 被误拒**
- `elem/table.rs:966-1054`（`ElemTable::validate` 首错返回，文档 `:966` 写「一次报全」；缺 `key` 唯一/正则、`heat_conduct>250` 告警、`result` id 范围、`needs_heat` 可达性、`b==0` 通配排序检查）、`:1391-1419`（`ReactionTable::validate` 首错返回，缺 `result_a/result_b` 合法性）、`:148-154`（`reduce_speed(40000)=(1,1)`，`:986` 要求 `move_den>=2` 故合法上限 40000 被拒）；依据 `DEV_STANDARDS.md` §6、19 §2.3/M-19-03。修法：返回 `Result<(), Vec<(id, &'static str)>>` 或收集器；补检查；对 `move_speed==40000` 特判 `(1,1)` 或把 `den>=2` 限定在 `num>0 && den<40000`（需 R2 确认）。

**P2-2　反应 `needs_heat_cx10` 无限制哨兵与 19 章不一致；ΔT 未扩展 4 邻**
- `elem/table.rs:18, 1092`（`NO_PHASE=i16::MAX` 当归一化无限制）、`elem/step.rs:354-359`；19 §3.2（`:419`）写 `i16::MIN = 无限制`，且注释（`:417`）称 `temp_delta_cx10` 加 a/b 与 4 邻；实现（`step.rs:379-382`）只加 a/b。修法：统一哨兵常量（建议 `NO_HEAT_LIMIT: i16 = i16::MIN` 或 `Option<i16>`）并校验；明确是否扩 4 邻。

**P2-3　阈值边界振荡（0 °C 水↔冰、100 °C 水↔蒸汽）**
- `elem/table.rs:225-826`（Water high 1000/low 0、Ice high 0、Steam low 1000）与 `:845-893` 严格 `>=`/`<=`；探针确认逐 tick 互变。报告 §8.3 已披露；修法：R2 裁决滞回（如 Ice high 1 °C / Water low −0.1 °C，或阈值 1001/−1）并补「边界不振荡」测试。

**P2-4　19 章 §2.4 与 §6.1 的 Snow/Ash 冲突与 §2.3 Snow 例外未完全落地**
- 19 章 `:266, 269`（Snow/Ash 速度 0，Ash Solid）vs `:729-730`（Snow 3000、Ash Powder 4000）；实现 `table.rs:326-350, 402-425` 按 §2.4，validate `:1030-1051` 不允许 Solid 带速度（Snow 的 `move_speed>0` 例外会被拒）。报告未点名 §6.1 两行；修法：R2 统一并二选一落表（若 Snow 按 Powder 移动需同步 `move_phase` 对 Solid 的跳过条件与验证）。

**P2-5　桥接放热/吸热与 19 §5.3 的数值/范围差；`Ignite/Extinguish/TileEdit` 未生成；flush 丢弃**
- `elem/step.rs:445-456, 461-464`（统一 +4/−2、仅自身格）、`bridge.rs:503-509`（sink 丢弃）、`step.rs:324-409`（反应仅写元素，不产 Ignite/TileEdit/SetWater）。与 19 §5.3（Ember 4 邻 +4、Lava 自身/4 邻 +8、Ice/Snow 自身/4 邻 −4/−2）、§1.2/§8.1（水并入 ≥32、Lava 遇 tile 水→Steam/SetWater、点燃 tile）存在差距；报告 §8.6 已声明最小占位，但未列全这些数值差。建议在接入 `wb_sim` 前登记为 I3 桥接任务并保留测试接口。

**P2-6　`update_phase` 寿命耗尽当 tick 仍按旧 flags 入队放热；`EMITS_LIGHT|COLD` 用 `else if`**
- `elem/step.rs:431-456`：`aux<=1` 写空后未 `continue`，仍以旧 `p.flags` 产生 `HeatAdd`；若未来元素同时带两位只放热。修法：到期后 `continue`（或明确「垂死 tick 仍放热」并测试）；两 flag 独立判断。

**P2-7　`f64` 展示函数与「无 `f32/f64`」声明/静态门禁冲突**
- `elem/layer.rs:42-50`（`persistent_mib/total_mib -> f64`，公开 API）；`elem.rs:27` 注释、报告 §4 写「无 `f32/f64`」；19 §11.5 CI 门禁 3 要求「`wb_world::elem` 内无 `f32`/`f64`（裁决路径）」。修法：改为整数 KiB/MiB 格式（`u64` 除法+余数）或移到基准/展示模块；同步报告与静态门禁白名单说明。

**P2-8　回收空块不清 `wake`；`backlog_cursor` 绑定 `active_list` 下标；cap 块粒度可超 cap**
- `elem/layer.rs:557-604`（释放后未清 `wake` 位，下一 tick 空块仍入 `active_list` 并被 `build_active` 唤醒 8×8 粗格）、`:497-553`（`backlog_cursor` 是 `active_list` 下标；活跃块集合变化时游标指向不同块，19 §9.3 写「指向下一块」）、`:525-541`（整块累加，实际 `processed_cells` 可超 cap 最多 1023）；修法：回收时清 wake 位（或 `refresh_active` 过滤未分配块）；游标改存 `chunk_idx`；文档/上限口径说明块粒度。

**P2-9　内存口径漏计层内记账结构**
- `elem/layer.rs:630-638`（仅 `allocated × (4096+128)`；未含 `chunks/moved` 槽数组 `16 B/块@64 位`、`dirty: Vec<bool>`、`wake` 位图、`active_list`、`scratch_cells`、`BridgeQueue`）；报告 §2「每分配块 4096+128（ElemMemoryStats 统计）」易被读作总内存。修法：新增 `index_bytes/scratch_bytes/pending_bridge_bytes` 字段或在文档注明口径。

**P2-10　运行时 `ElemTable`/`ReactionTable`/`GridPhysicsParams` 未接入热路径**
- `elem/step.rs:226, 280, 308, 429, 514, 580` 直接使用 `ELEM_PROPS`/`reaction_table()`；`ElemTable::from_static` 自定义表不会被 `transition_cell`/`step` 使用（`table.rs:906-917` 也是对 `ELEM_PROPS`）；`field.rs:104-105` `GridPhysicsParams` 只是 `AirParams` 别名，无热场/桥接/操作参数。修法：I2 `wb_data` 接入时把 `&ElemTable`/`&ReactionTable` /`&GridPhysicsParams` 传入 `step`/`transition_cell`；当前报告 §2 已标「待 RON 加载替换」，但需在任务书登记为硬前置。

**P2-11　导出/文档合并项**
- `wb_world/src/lib.rs:83-91` 仅再导出 `SYS_ELEM` 缺 `SYS_AIR/SYS_HEAT`；`elem/layer.rs:3` 文档链接 `crate::WorldGrid` 应改 `crate::WorldMap`；`elem.rs` 相对 main 缺少 `# Panics` 文档段落；报告头依据写 v0.2（任务权威 v0.3）。合并时一并处理。

**P2-12　报告数字/口径不精确**
- `docs/I1_WBELEM_REPORT.md:117` 64k「4.3–5.8 ms / 8.5–11.6×」应据 `results/elem_run1.txt` 改为 4.92–5.80 ms / 9.8–11.6×，transition「2.3–3.2 ms」应为 2.66–3.22 ms；`:78`「无 f32/f64」不符 `layer.rs`（P2-7）；`:70-76` 阶段字母 A/B/C/D 与 19 章 A–E 错位；`:4` 依据版本 v0.2→v0.3；`:115-119` 其余数值与原始 3 次 run 核对一致。

**P2-13　测试缺口**
- `elem/tests.rs`：缺 `ElemTable`/`ReactionTable` validate 负例（T-ELEM-18）、满 cap `step` 欠账等价（T-ELEM-22，可拦 P1-1）、绝热邻居/方向对称（可拦 P1-2）、`heat_conduct>250` 与 `speed=40000` 边界、属性/随机序列测试（TESTING T1）；`liquid_spreads_sideways_bounded_by_dispersion`（`:554-577`）实际只验证首步 1 格，未验证 `dispersion` 上界。

**P2-14　提交信息与基准无断言**
- commit `e6c673a` 标题 `impl(I1): ...` 非 `DEV_STANDARDS` 要求的 Conventional Commits（与 i1-wbapi/i1-wbworld 同现状）；`examples/bench_elem.rs` 仅打印无 checksum/守恒断言（参考 main `bench_terrain` 已加断言），本机复跑在并发负载下 64k 独立 step 3.36 ms vs 分项和 1.90 ms，离散大；建议加 `assert` 守卫（如总格数/终态统计）并在报告中注明「3 次运行取中位」的噪声口径。

---

## 9. 复核命令与输出摘要

环境：`export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' CARGO_TARGET_DIR='E:\rust\target-review-wbelem'`；worktree `E:/新worldbox项目调查/game-worktrees/i1-wbelem`。全程只读，复核后 `git status --short` 为空。

1. `rustc --version` → `rustc 1.100.1 (20ddd0171 2026-11-25)`。
2. `cargo fmt --check` → 退出码 0。
3. `cargo clippy --workspace --all-targets -- -D warnings` → 退出码 0，0 warning。
4. `cargo test --workspace` → 退出码 0：`wb_world` 87 lib（含 43 项 elem 测试）＋8 `terrain_contract`＋1 doctest；`wb_core` 87＋4 doctest；其余占位 crate 0。
5. `cargo run --release -p wb_world --example bench_elem`（1 次）：
   ```
   elems=0      field=0.002 trans=0.000 update=0.000 move=0.000 bridge=0.000 sum=0.002 direct=0.002
   elems=1000   field=0.023 trans=0.064 update=0.010 move=0.034 bridge=0.003 sum=0.135 direct=0.122
   elems=16000  field=0.218 trans=1.013 update=0.205 move=0.431 bridge=0.034 sum=1.901 direct=3.364
   elems=64000  field=0.684 trans=4.721 update=0.865 move=1.905 bridge=0.084 sum=8.260 direct=7.490
   coarse_only active=16000 build+tick=0.758 ms；全图 65,536 = 1.267 ms
   ```
   （提交的 3 次原始输出 `results/elem_run1.txt` 中位：0.001 / 0.105 / 1.707 / 5.446 ms；粗格 0.523 / 0.542 ms。）
6. 只读探针（仓库外临时 crate，路径依赖 worktree `wb_world`，已删除）输出：
   ```
   A backlog: tick=3 active_cells=1 backlog_cells=1 moved=1 sand(5,2)=8 sand(5,3)=0 sand(40,2)=0 sand(40,3)=8
   B adiabatic: tick=5 stone(10,10)_temp=815 wall_right(11,10)_temp=300 | wall_left(20,10)_temp=200 stone_right(21,10)_temp=903
   C threshold@0C: water->Some(3)(3) -> Some(13)(13)
   C threshold@100C: water->Some(18)(18) -> Some(13)(13)
   ```
7. `git -C game merge-tree --write-tree main feat/i1-wbelem` → 冲突文件 `crates/wb_world/src/elem.rs`、`crates/wb_world/src/lib.rs`（其余自动合并）。

---

## 11. 复验（修复提交 `43dca04` / main 合并 `410b7f1`）

> 复验对象：主仓 `E:/新worldbox项目调查/game`（main HEAD `410b7f1`，合并 `b210788` + `43dca04`；`43dca04` 含 `fe5f589` 合并 main），`git show --stat 410b7f1` 含 `elem.rs`/`elem/*`/`bench_elem.rs`/`results/elem_run1.txt`/`docs/I1_WBELEM_REPORT.md`（11 文件 / +6807 −31）。复验方式：只读检查主仓 `crates/wb_world/src/elem/*`、`elem.rs`、`lib.rs`、`docs/I1_WBELEM_REPORT.md`、`results/elem_run1.txt`，并用独立 target（`CARGO_TARGET_DIR=E:\rust\target-review-wbelem2`，`--locked`）重跑 `cargo test -p wb_world`；未改任何文件。**结论：初版 3 条 P1 全部闭合，无回归；初版 P2 实质闭合 11 条，余 P2-3（阈值滞回）/P2-4（19 章 Snow/Ash 矛盾）/P2-10（运行时表接入）留 R2/I2，另有 1 条文档小瑕疵。复验后状态：通过（Pass）。**

### 11.1 三项 P1 闭合核验

| P1 | 核验（主仓 410b7f1 文件:行） | 判定 |
|---|---|---|
| **P1-1** 欠账/上限约束 move 与粗格 | `layer.rs:514-568` `collect_active_cells` 记录 `processed_blocks`（块索引游标 `backlog_cursor` 指向下一欠账块，`partition_point` 起轮转）；`step.rs:190-212` `field_phase` 先 collect 再 `coarse.build_active(elem.processed_blocks(), blocks_x)`、`tick_active`，只清已处理块 `moved`；`step.rs:552-636` `move_phase` 仅遍历 `processed_blocks`；`ElemStepStats` 增 `processed_chunks`。测试 `backlog_block_untouched_in_step_and_cursor_rotates`（`tests.rs:1385-1464`：cap=1、两块各 1 沙 → `processed_chunks=1/backlog=1/moved=0`、欠账块位置/温度/aux 不变、粗格仅 81 格且全在块 0 范围 `(c%32)<=8 && (c/32)<=8`、下 tick 从块 3 游标继续）与 `backlog_rotation_conserves_and_large_cap_equals_unlimited`（`:1465+`）。与 19 §9.3 一致。 | **闭合** |
| **P1-2** 热传导双侧取 min | `table.rs:1487-1505` `conduct_pair` 增 `cb_cond`，`eff = ca_cond.min(cb_cond)`，任一侧 0 原样返回，`chance_ratio(eff.min(250),250)`；`step.rs:318` `conduct_with` 传 `np.heat_conduct`。测试 `adiabatic_neighbor_blocks_conduction_both_directions`（`tests.rs:1529-1598`）：表级双向 cond=0 不变、29/128 与 128/29 同种子流结果对称且 RNG 状态相同、min 门控统计一致；步级 Stone/Wall 两方向 Wall 均保持 200。 | **闭合** |
| **P1-3** 热路径分配/`collect()` | `bridge.rs:165-350` `BridgeQueue` 改为 `ops/incoming/merged: Vec<(u64,u8,u64,BridgeOp)>` + 单调 `seq`，`push_*` O(1) `incoming.push`，`canonicalize` 线性归并（不重复排序 pending），`flush` 用 `ops.drain(..n)`，三张缓冲容量跨 tick 复用（`heap_bytes()` 暴露）；`layer.rs:574-608` `reclaim_empty_blocks` 用复用 `reclaim_scratch: Vec<usize>` 替代 `BTreeSet`；`processed_take/put`、`active_take/put`、`scratch_cells` take/restore 均复用；`update_phase` 5 邻放热走复用 incoming。测试 `steady_state_hot_path_reuses_buffers_without_growth`（`tests.rs:1758-1819`）验证 60 tick 后 `index_bytes/bridge_bytes/scratch_bytes/allocated_blocks` 不增长及 `BridgeQueue` 50 轮 `heap_bytes` 不变。核 code：热路径无 `collect()`/`BTreeMap`/`BTreeSet`（`HeatSources` 自身仍按契约 W-05 为 `BTreeMap`，不在 `step` 热路径中）。注：首次触块 `Box::new` 属懒分配设计；真正 `alloc_per_step.p95==0` 计数分配器门禁待 `wb_headless bench`（GAP-P11），报告已如实注明。 | **闭合**（稳态零增长；分配计数门禁待 GAP-P11） |

### 11.2 P2 处置核对（12/14 声称项）

- 已核对落地：validate 改为 `Result<(), Vec<(u8, &str)>>` 一次报全（`table.rs:969-1055`）；`NO_HEAT_LIMIT=i16::MIN`（`:22, 1100`）且 `step.rs:362` 用其判定；反应 ΔT 加四邻（`step.rs:417-440`）；寿命到期 `continue` 不再放热 + 放热量按 `default_temp` 数据驱动（Lava +8、Ember +4、Ice −4、Snow −2）并扩至自身+4 邻（`step.rs:479-538`）；`layer.rs` 无 `f64`（MiB 展示改整数），`memory_stats` 增 `index_bytes/scratch_bytes/bridge_bytes`；回收清 `wake` 位（`layer.rs:606`）且测试 `reclaim_clears_wake_and_empty_block_stays_inactive`；`BacklogCursor` 改块索引；`lib.rs` 再导出 `SYS_AIR/SYS_ELEM/SYS_HEAT`；`elem.rs` 补 `# Panics`；`step.rs:21-34` 改用 `wb_core::{SystemId, Tick, WorldSeed, derive_seed, stream}`（`SYS_* = SystemId::*.raw()`）；`bench_elem` 增 `nonempty/blocks/checksum` 列与断言；报告升 v0.3 并重写。
- 仍留项（与实现方声明一致）：P2-3 阈值滞回（0/100 °C 振荡）待 R2；P2-4 19 章 §2.4/§6.1 Snow/Ash/Solid 矛盾待 R2；P2-10 运行时表/参数接入 `step` 待 I2 `wb_data`；P2-14 提交信息（`fix(i1-wbelem): ...` 已接近规范，首段 `impl(I1)` 属此前提交）。
- 小瑕疵：报告 §5 写「wb_world 98 lib + 8 契约 + 120 属性 + 1 doctest」；主仓实测为 98 lib（50 elem）＋**10** `terrain_contract`＋**5** `property`＋1 doctest（报告计数为旧值，非功能问题）。

### 11.3 复验门禁与基准

- `cargo test -p wb_world --locked`（独立 target）：`98 passed`（lib，含 50 项元素测试）、`property.rs 5 passed`、`terrain_contract.rs 10 passed`、doctest `1 passed`，0 failed（注：首次复用旧 `CARGO_TARGET_DIR` 时 cargo 误用旧 `wb_core` 产物报错，换全新 target 后通过；与主仓源码无关）。
- `results/elem_run1.txt` 3 次运行与报告 §6 一致：N=0 0.001 ms、N=1k 0.076–0.078 ms、N=16k 1.143–1.160 ms、N=64k 4.495–4.872 ms（中位 4.498 ≈ 4.50 ms；较初版 5.446 ms 降约 17%，主因 transition 2.26 ms、bridge 0.47 ms、move 1.01 ms）；粗格 16k 0.422–0.427 ms。仍超 0.25/0.50 ms 预算（16k 约 2.3×、64k 约 9.0–9.7×）且报告如实标注不达标；结论与 GAP-P15 一致。
- 合并对齐：`elem.rs`/`lib.rs` 冲突已按 §7 建议解决（`elem.rs` 保留 `# Panics`，`lib.rs` 保留 `WorldMap` 主名/别名 + 扩展 elem 再导出、`SYS_AIR/SYS_ELEM/SYS_HEAT`）；本地 `derive_seed/stream` 已切换 `wb_core` v0.3，行为逐位一致（初版测试向量仍通过）。

**复验结论：通过（Pass）。初版 P0×0 / P1×3 全部闭合、P2 实质闭合 11–12 项，无回归；余 3 项 P2 已登记为 R2/I2 前置，不阻断合并。**
