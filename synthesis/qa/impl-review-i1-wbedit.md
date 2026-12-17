# I1 实现审校报告：`i1-wbedit`（`wb_world::edit` 编辑管线，commit `ad0a891`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i1-wbedit`，分支 `feat/i1-wbedit`，commit `ad0a891`（`impl(I1): wb_world::edit canonical edit ops, invariants, dirty/effects, edit log, pending_hydro/rehydro + benches`），基线 `b210788`；`git diff --stat b210788..ad0a891`：12 文件 / +6583，仅 `crates/wb_world/src/edit/**`（新增 7 文件 6390 行）、`crates/wb_world/src/lib.rs`（+5）、`crates/wb_world/results/edit_run{1,2,3}.txt`、`docs/I1_WBEDIT_REPORT.md`。**未改** `grid.rs/chunk.rs/terrain.rs/eco.rs/elem.rs/error.rs`、其他 crate、根配置；`WorldMap` 未加字段。
> 权威依据：`synthesis/blueprint/CONTRACTS-R0.md` v0.3.1（§1.2–1.7 `C-01/H-01..12`、`INV-01..09`、`W-01`、`§1.6` 写入者矩阵；`§2.2` `SYS-0011/0012/0014/0016/0019`；`§3.4` `SAVE-18` 18D `edit_log`、`pending_hydro` 不入档 T-12；`§4.2`）；R1 稿 03 §7（`WorldMap::edit`/`EditKind`/`EditReceipt`/`EditLog`/`rehydro`）、19 章 §8（`BridgeOp::TileEdit` 只经 `edit`、`T-ELEM-11` Acid→`SetTree/SetBiome`）、21 章 §3.12（灾害 `edit` 批、`SetWater` 唯一溺水路径、`SetState` 等）。
> 审校方式：只读审查全部 `edit/**` 源码、测试、基准、报告；在 worktree 内独立运行 `cargo fmt --check`、`cargo clippy --locked --workspace --all-targets -- -D warnings`、`cargo test --locked --workspace`、release 基准 1 次；另在 worktree 外临时目录（`E:/rust/tmp-review-wbedit/`）编译独立复现程序验证 `pending_hydro` 中途合并假设；在游戏仓库用 `git show`/`git merge-file` 做只读合并模拟。**未修改 game 仓库/worktree 任何文件，未做 git 写操作**（复核后 worktree `git status --short` 为空）。
> 环境：`rustc 1.100.1 (20ddd0171 2026-11-25)` / `cargo 1.100.1`；`CARGO_TARGET_DIR=E:\rust\target-review-wbedit`（未写 C 盘）。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass），8.4 / 10。无 P0；P1×2；P2×13。** 实现范围克制（只改 `edit/**` + `lib.rs` 5 行 + 报告/基准结果），13 种 `EditOp`、`prepare_op` 只读校验 + `commit_prepared` 经 `write_cell`/`set_aux`+`wake_cell` 落盘的单 op 原子模型、BestEffort/Atomic 批、不变量归一/拒绝、`EditEffect`/`EditLog`/`EditReceipt`/`EditState` 侧挂、`pending_hydro` 登记 + 分片/全量等价（无中途重编辑时）、双实例确定性均实现到位且测试扎实；门禁全绿（fmt 0、clippy 0、workspace 测试全过；`wb_world` lib 89 passed = 既有 51 + 本模块 38 `#[test]`，1 ignored bench；doctest 2 个含 `edit` 模块示例通过）；基准复现数量级一致，`rehydro_full` 1024² 未达蓝图 ≤60 ms 推算目标已在报告中如实标注。

**两条 P1（不阻塞合并本身，但须在后续任务闭合）**：
1. **P1-1（已独立复现，代码缺陷）** `pending_hydro` 作业进行中（`cursor>0`）对**已被处理且 9 邻环全部已在 `targets` 中**的格再次编辑时，`register_changed_cells` 因 `added == false` 不重置 `cursor`/`order_dirty`（`hydro.rs:196-219`），该格不会被重算 → 排水不变量被破坏（复现得到 `IsolatedWater` 违例），与一次性作业结果不一致。现有 `rehydro_merge_mid_job_matches_one_shot` 测试（`tests.rs:2886-2942`）只覆盖了“合并引入新目标 → 重置游标”的路径，未覆盖此分支。
2. **P1-2（跨模块/ crate 内语义冲突，报告 open #2 已声明简化）** `rehydro` 把 `flow_level` 定义为“到出口步数（封顶 31）”，且给**所有**有更低邻格的已处理格（含旱地）写非零 `flow_dir`（`hydro.rs:267-317`）；而 crate 内 `terrain::river_class`（`terrain.rs:249-262`，`C-01/H-10A`）与 main 上已合并的 `wb_world::gen`（85801d1，`gen/hydro.rs`、`steps_*`）把 `flow_level` 解释为汇流量指数 `flux = 1 << level`（仅河/湖格有 `flow_dir`）。在 main 的 gen 世界上做一次小编辑并 `rehydro_step` 会把受影响区写成“步数等级”，令 `river_class` 把普通坡地/远上游误判为 Creek…Mega，并写出 gen 约定为 0 的旱地 `flow_dir`。任务书授权“简化 priority-flood/D8”且报告 open #2 明示“flow_level 为到出口步数”，故按已声明偏差登记；但必须在 04/09 消费 `river_class` 前统一口径或隔离（建议主进程立跟踪项，见 §10 修复建议）。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. `EditOp`（13 变体）与不变量强制（flow/flags/biome/范围/资源/笔刷/戳） | 9.0 | 校验/自动归一/拒绝路径齐全，单 op 原子；与 03 `EditKind` 变体名/集合、19/21 桥接需求（`SetState`/`SetTree`/`SetVeg`/`SetOwner`/`SetMoist`/`SetSnow`）有已声明差距。 |
| 2. 原子性与批（BestEffort / Atomic 回滚、上限） | 9.0 | `prepare→commit` 分离；Brush/Stamp 整刷/整戳原子有测试；Atomic 逆序恢复热/暖层数据、`pending`/`log`/`revision`；回滚不撤销 `Chunk.revision`/dirty/active 与 Eco 块分配（已声明/见 P2-6）。 |
| 3. dirty/active/`EditEffect`/`EditLog`/`EditReceipt`/`EditState` 侧挂 | 9.0 | 不改 `WorldMap` 布局；`write_cell`/`set_flow`/`set_aux`+`wake_cell` 唯一入口；`EditLog` 环形 + `edits_since`/`prune_before` + 18D 定长 LE 占位；多格 op 日志有损（P2-2）。 |
| 4. `pending_hydro` / `rehydro_step` 分片与全量等价、排水不变量 | 6.5 | 分片=一次、分片全量=`rehydro_full`、合并（引入新目标时）等价与幂等均测；**P1-1** 中途同环重编辑漏算；“无孤立水”等弱不变量成立；**P1-2** 等级语义与 `river_class`/gen 冲突；排空基准 `changed=0`（P2-12）。 |
| 5. 确定性 | 9.5 | 全整数、无 HashMap/墙钟（仅 bench）/随机（仅测试）；`BTreeSet` + `(surface, idx)` 全序；双实例逐 op 哈希/日志/pending 相等。 |
| 6. 测试质量（38 项） | 8.5 | 正/反/边界/随机 1000 op/双实例/分片/全量/违例检测齐；缺 P1-1 场景用例；无 proptest（有 SplitMix64 随机）；测试内自造 FNV `world_hash`（P2-9）。 |
| 7. 基准与报告诚实 | 8.5 | 数字复现同量级（本次独立 run：10.38 / 104.28 / 37.33 / 131.55 ms）；未达 ≤60 ms 如实标 `[实测·最小实现，未达标待优化]`；报告 open #1–#8 诚实；结果文件头与 `bench.rs` 实际输出不一致（P2-1）。 |
| 8. 可合并性（基于 b210788） | 9.0 | 仅 `lib.rs` 为双方共改文件；`git merge-file` 三方模拟 **exit 0 无冲突**；根导出与 main 新增 `elem/gen` 符号无重名；合并后建议补 `lib.rs` 模块表/文档（P2-7）并跑集成测试（P1-2/P2-8）。 |
| **总评** | **8.4 / 10** | 可实现合并；P1-1 建议合并后立即可跟进补丁（~3 行 + 1 回归测试），P1-2 立跟踪项。 |

---

## 1. 门禁独立复核

| 检查 | 命令（worktree 内，`CARGO_TARGET_DIR=E:\rust\target-review-wbedit`） | 结果 |
|---|---|---|
| 格式 | `cargo fmt --check` | **PASS**（exit 0） |
| Lint | `cargo clippy --locked --workspace --all-targets -- -D warnings` | **PASS**（exit 0，0 告警） |
| 测试 | `cargo test --locked --workspace` | **PASS**（全 workspace 通过；`wb_world` lib `89 passed; 0 failed; 1 ignored`） |
| 模块测试 | `cargo test --locked -p wb_world --lib edit::` | **PASS**（`running 39 tests`，`38 passed; 1 ignored`；`#[test]` 计数 = 38 ✓，既有 lib 测试 51 ✓，doctest `edit/mod.rs:47` 通过） |
| Release 基准 | `cargo test --locked --release -p wb_world --lib edit::bench -- --ignored --nocapture` | **PASS**（内置校验断言全过；数字见 §8） |
| 无 unsafe | `#![forbid(unsafe_code)]`（`lib.rs:67`）+ workspace `unsafe_code="forbid"`（`Cargo.toml:35`） | **PASS** |
| 工作区洁净 | 复核前后 `git status --short` | 空 ✓ |

---

## 2. `EditOp` 13 变体、不变量强制与 03/19/21 一致性 — **PASS（附差异，PARTIAL 于 19/21 映射）**

### 2.1 变体与校验/归一（`edit/op.rs:277-390`、`edit/apply.rs:454-828`）

| # | 变体 | 校验/自动归一 | 原子性 | 测试 |
|---:|---|---|---|---|
| 0 | `SetElev{cell,dm}` | 界内；`i16` 全值域 | prepare→commit | `set_elev_raise_lower_and_noop` |
| 1/2 | `Raise{delta:u16}` / `Lower{delta:u16}` | `i32` 中间量越 `i16` → `ElevOverflow{cell,value}`（整 op 拒绝） | ✓ | `elev_overflow_and_underflow_rejected_atomically` |
| 3 | `SetWater{level}` | `level==0` 自动清 `FRESH`（`normalized`+1）；不自动置/清 `BRACKISH` | ✓ | `set_water_drain_auto_clears_fresh`、`set_water_does_not_auto_set_fresh_and_keeps_brackish` |
| 4 | `SetBiome{id}` | `id>=26` → `InvalidBiome` | ✓ | `set_biome_and_set_terrain_atomic` |
| 5 | `SetTerrain{biome,elev,water}` | 三元组原子；`biome>=26` 拒；`water==0` 清 `FRESH`；其余 9 列保持 | ✓ | 同上 + `set_terrain_preserves_other_fields` |
| 6 | `SetFlags{flags}` | `FRESH|BRACKISH` → `ConflictingWaterFlags`；`SPARE4/SPARE7` → `ReservedFlag`；`FRESH && water==0` → `FreshWithoutWater` | ✓ | `set_flags_whole_byte_validation` |
| 7 | `SetFlag{flag,value}` | `Fresh`/`Brackish` 互斥自动清对方（`normalized`）；置预留位拒；置 `Fresh` 需 `water>0`；清预留位合法 | ✓ | `set_flag_fresh_brackish_mutual_exclusion_and_reserved` |
| 8 | `SetResource{kind,abundance}` | 各 `>15` → `InvalidResource`；写 `(kind<<4)|abundance` | ✓ | `set_resource_boundaries` |
| 9 | `SetFertility{fertility}` | 写暖层 `EcoDynamic.aux`；`set_aux`+`wake_cell`；热层不 dirty（仅 active） | ✓ | `set_fertility_writes_eco_aux_and_wakes_chunk` |
| 10 | `SetFlow{dir,level}` | `dir>7||level>31` → `InvalidFlow`；`level==0 && dir!=0` → dir 归一 0（`normalized`+1） | ✓ | `set_flow_normalizes_and_rejects` |
| 11 | `Brush{center,radius,shape,op}` | `center` 界内；`radius>1024` → `InvalidBrush`；圆/方几何 + 边界裁剪；行主序；逐个 `apply_brush_cell` 失败 → **整刷 0 写入**；`BrushOp` 7 种（含 `SetFertility` 走暖层） | ✓ | `brush_*`（5 项） |
| 12 | `Stamp{origin,w,h,cells}` | `0` → `ZeroDim`；`>64`/`len>4096` → `DimTooLarge`；`len!=w*h` → `LenMismatch`；越界 → `OutOfBounds`（不裁剪）；逐格 `validate()` → `InvalidStampCell{index,..}` | ✓ | `stamp_applies_blueprint_and_rejects_invalid` |

- 通用兜底：`push_hot_cell` 对 `after != before` 再跑 `after.validate()` → `InvariantViolation`（`apply.rs:434-451`）；`commit_prepared` 仅经 `WorldMap::write_cell` / `eco_mut().set_aux` + `wake_cell`（`apply.rs:831-844`），经由既有 `Chunk::write_cell`/`set_flow` 的 `touch` 自动 bump `revision`、置 dirty/active、维护 `min/max_elev`（`chunk.rs:527-533, 601-622`）。
- **边界测试**：`out_of_bounds_rejected_for_all_ops` 覆盖 12 个单格/笔刷变体 + `(0,64)` 纵轴越界；`Stamp` 越界在 stamp 测试中覆盖；`batch_too_large_rejected` 验证 `EDIT_BATCH_MAX=8192` 在两种模式下均整批拒绝且 0 副作用。

### 2.2 与 03 §7.2 / 19 / 21 的差异（均已在报告 §0/§9 open #4 披露；P2-3、P2-4）

- **命名/签名**：蓝图 `EditKind`（含 `RaiseBy(i16)`、`SetFlowDir`、`SetTree`、`SetVeg`、`SetOwner`、`SetState{mask,value}`、`SetMoist`、`SetSnow`）+ `TerrainEdit{cell,kind}` + `WorldMap::edit(&[TerrainEdit], Tick) -> EditReceipt`；本实现为 `EditOp` 13 变体 + `EditBatch{cause,tick,mode,ops}` + `WorldMap::edit(&mut self, &mut EditState, &EditBatch) -> Result<EditReceipt, EditError>`，无 `TerrainEdit`/`EditKind`/`EditEvent`/`HydroJob` 类型名（对应物 `EditOp`/`EditOpKind`/`EditLogEntry`/`PendingHydro`）。
- **操作集缺口**：无 `SetState`（火/冰位，19 桥接 `fire/ice→SetState`、03 §7.2 明示“19/21 桥接与神力经此”）、`SetTree`/`SetVeg`（19 `T-ELEM-11` Acid 溶树 `SetTree/SetBiome`）、`SetOwner`（21 册封/割让）、`SetMoist`/`SetSnow`（21 天气神力；`SetSnow` 可等价 `SetFlag(Snow)`，`moist` 无路径）。21 §3.12 的灾害批（`Raise/Lower/SetWater/SetBiome/SetResource`）与 19 落沙/灰（`Raise`/`SetResource`）、水（`SetWater`）可映射；**火/冰/酸溶树/整格 state 写入当前无法经 `EditOp` 表达**（需扩变体或走 03 §7.1 规则 2 字段 owner `set_*`）。
- **`EditReceipt` 字段**：缺 `hydro_full`（03 §7.2 有），字段名为 `changed_cells/changed_chunks/ops/accepted` 而非 `cell_count/chunk_count`；`bbox` 为 `Option<BBox>`（蓝图 `(Cell,Cell)`、含 1 圈邻格——本实现 bbox 为改变格不含邻格，与蓝图语义不同）。
- **`EditLogEntry` 对多格 op 有损**（P2-2）：仅单热层格变更填 `before/after`；`Brush`/`Stamp` 只存 `params`（半径/形状/BrushOp 打包；w/h/len）与计数/bbox，**不存逐格 before/after 或 Stamp 矩阵**（`log.rs:29-60, 65-100`；`apply.rs:910-918`）。12 章撤销页若仅凭 `EditLog` 无法重建 Brush/Stamp 编辑（须调用方另存 `EditEffect.changed`）。报告 §3 称“op 摘要”与 §9 #3“撤销页归 12 章”已部分披露，但未明说“不可逆”。
- **`SetFertility` 启用 `EcoDynamic.aux`**（P2-5）：R0 `C-01/W-01` 与 `R0-OPEN-03` 明确“`aux` 语义须另立子编号后方可启用（默认不分配）”。本实现只在显式 `SetFertility`/`BrushOp::SetFertility` 时分配 `aux`，默认世界不受影响；报告 open #5 已标“占位，需 R0 另立子编号后再正式启用语义”。仍建议向 INBOX 提一条 `[CONTRACT-CHANGE]` 或在 04 接入前禁用该 op 的公开使用。

---

## 3. 原子性与批事务 — **PASS（附已声明偏差）**

- **单 op 原子**（`apply.rs:132-152, 567-844`）：`prepare_op` 只读计算全部候选（`Vec<CellChange>`/`Vec<EcoChange>` + `normalized` + chunks/bbox），任一校验失败直接 `Err`，世界/日志/pending/修订号均不变（测试 `elev_overflow_*`、`brush_atomic_rejects_on_error_without_partial_write`、`stamp_*`、`out_of_bounds_*` 均断言哈希/修订号/日志/pending 不变）。
- **修订号**：单 op 与批内 accepted op 共享一个编辑修订号；失败 op、0 accepted 的 BestEffort 批与空批不增号（`apply.rs:142-143, 240-251, 305-316`；测试 `batch_best_effort_accepts_and_rejects` 末尾、`batch_atomic_inherent_world_edit_and_empty_batch`）；no-op 仍占修订号、写 `changed_cells=0` 日志、不登记 hydro（测试 `noop_edit_still_bumps_revision_and_logs_zero_changes`）。
- **BestEffort**：逐 op `prepare+commit`，非法计 `rejected`/`first_error` 并继续；日志按 accepted 的 `op_index` 记录（`apply.rs:208-261`）。小 nit（P2-10）：若 `commit_prepared` 在写入循环中途返回 `Err`（`WorldError`），先前已写格不会回退且该 op 仍计 rejected；因 prepare 已校验且坐标已查界，按现有 `write_cell`/`set_aux` 实现实际不可达，建议 `debug_assert!` 或注释说明。
- **Atomic**（`apply.rs:263-319, 847-883`）：顺序提交并记录 `applied_hot: (cell, before)` / `applied_eco: (cell, aux_before)` + 批前 `pending` 快照；任一 op `prepare`/`commit` 失败 → 逆序 `write_cell`/`set_aux` 恢复数据、恢复 `pending`、不写日志、不增号，返回 `RolledBack{index, cause}`。测试 `batch_atomic_rolls_back_on_failure` 覆盖热层+暖层+清 `FRESH` 后在第 4 op 失败回滚（哈希逐字节恢复、aux 恢复、修订号/日志/pending 不变），并验证修正后 Atomic 成功提交共享 1 个修订号。
- **已声明偏差**：回滚不撤销 `Chunk.revision`/dirty/active 递增（`C-01/INV-05` 单调；报告 §2.4/open #7）；P2-6：`rollback_cells` 对暖层只恢复 `aux` 值，若批内 `set_aux` 新分配了 Eco 块，回滚后块仍为已分配全零（数据等价，`allocated_blocks` 元数据不回退；`eco.rs:410-425` 写 0 不释放）。建议在报告/open 或后续阶段 8 `reclaim_zero_blocks` 说明。

---

## 4. 不变量、dirty/active、`EditEffect`/`EditLog`/`EditState` 侧挂 — **PASS**

- **`WorldMap::edit` 与唯一入口**（`apply.rs:352-391`、`mod.rs:111-117`）：`WorldMap::edit(&mut self, state, batch)` 委托 `EditState::apply_batch`；`EditState::apply/apply_with/apply_observed/apply_batch/apply_batch_with_effects` 与自由函数 `apply/apply_batch/apply_op` 全部汇入同一 `prepare_op → commit_prepared` 路径，无旁路逻辑。如实说明：既有 `set_elev/set_water/set_biome/write_cell` 仍为 `pub`（gen 与字段 owner 系统按 03 §7.1 规则 2 使用），故“唯一入口”是约定而非编译期强制；无 T-ELEM-20 式静态扫描（P2-3，非本任务范围）。
- **侧挂**：`EditState{log, pending, revision, hydro_revision, full_runs}` 不进入 `WorldMap`；16 B 热层/152 B 块头/`memory_bytes` 口径未变（未改 `grid.rs`/`chunk.rs`）。`WorldMap::edit` 以 `impl WorldMap` 块加在 `edit/apply.rs`，不触碰 `grid.rs`。
- **dirty/active**：热层经 `write_cell`/`set_flow` 的 `touch` 置该格 dirty + `dirty_any` + `active` 并 bump revision；暖层 `set_aux` 置 eco 块 dirty + `wake_cell` 置块 active；`refresh_active` 3×3 膨胀由 `dirty_and_active_propagation` 验证（9 块；角块 4 块；`clear_dirty` 后归零）。
- **`EditEffect`**（`op.rs:648-693`）：`revision/tick/cause/op/op_index/changed(行主序升序、仅真变化)/eco_changes/chunks(升序去重，含暖层唤醒块)/bbox/normalized/hydro`。`edit_effect_changed_bbox_and_chunks` 验证 5×5 方刷跨 32 边界 → chunks `[0,1,4,5]`。
- **`EditLog`**（`log.rs`）：`EDIT_LOG_CAP=4096` 环形（逐出推进 `pruned_before`）、`edits_since(since)`（`revision > since`）、`prune_before(rev)`（删 `revision < rev`）、`next_revision` 维护；测试覆盖记录/游标/裁剪/环形逐出（容量 2 保 rev 4,5、`pruned_before=3`）。18D 编码：头 30 B（`WEDL`+version u16+`next_revision` u64+`pruned_before` u64+`capacity` u32+`count` u32）+ `count×103 B` 定长 LE（复算 `8+8+1+1+4+8+12+4+4+4+1+16+16+16=103` ✓）；解码校验 magic/版本/长度/条目数溢出/编码域（cause/op/flag 保留位），截断/坏字节/多余字节返回 `InvalidLogEncoding{offset,reason}`；往返含空日志相等 ✓。P2-13：解码不校验 `bbox` 合法性（`x0<=x1`）与条目内 `TerrainBase::validate()`，且 `BBox::cell_count`（`op.rs:103-105`）在 `x1<x0` 时下溢（debug panic）——占位格式，建议后续补校验。
- **`EditReceipt` / `EditObserver`**：`build_receipt`（`apply.rs:935-970`）并集 chunks/bbox、合计 changed/normalized、`hydro_done = !has_pending_hydro()`；`apply_observed` 成功回调、失败不回调（`cause_tick_and_observer_receipt`）。`EditLog`/`pending_hydro` 不入档、`pending_hydro` 不入账本（`C-03/SAVE-18` v0.3.1 T-12 ✓；报告 open #3）。

---

## 5. `pending_hydro` 与 `rehydro` — **PARTIAL（P1-1、P1-2）**

### 5.1 规则与实现（`hydro.rs`）

- 表面 `surface = elev + water`（`i32`）；D8 固定序 `E,SE,S,SW,W,NW,N,NE`（0..=7；`D8_DX/D8_DY` 与 main `gen::hydro::DIR8` 数值一致 ✓）；出口 = 边界水格（`water>0`）或局部洼地（无严格更低 surface 的界内邻格）；其余格 `dir` 取 surface 最小的邻格（并列取最小 D8 索引），`level = min(31, 下游.level + 1)`（`hydro.rs:267-317`）；仅当 `new_code != cell.flow_dir` 时经 `WorldMap::set_flow` 写回（bump revision、dirty/active）。
- 登记：编辑生效且 `op.affects_hydro()` 且确有热层格变化时，把改变格 + 8 邻（界内）并入 `targets`（小批 ≤256 排序去重；大批走全图位图，`hydro.rs:130-220`）。
- 顺序：`order` 按 `(surface, idx)` 升序全序；下游 surface 严格更低 ⇒ 先于上游被处理，等级计算读取的下游等级已终态 ✓。
- `hydro_invariants_ok`（`hydro.rs:436-507`）：`InvalidCell`/`DownstreamOutOfBounds`/`DownstreamNotLower`/`BoundaryWaterHasFlow`/`IsolatedWater`；`hydro_invariant_violations_are_detected` 验证 4 类可检出与 `rehydro_full` 修复。
- **等价性（无中途编辑时成立）**：分片（任意预算）与一次排空逐字节一致（`rehydro_step_sharded_equals_one_shot`，预算 7）；`schedule_full_hydro` 分片与 `rehydro_full` 逐字节一致（`rehydro_schedule_full_sharded_equals_rehydro_full`，预算 97）；`rehydro_full` 幂等（`rehydro_fixes_isolated_water_and_boundary_outlets`、bench 断言）；`rehydro_step` 完成/none 语义与 `hydro_revision` 推进正确（`rehydro_budget_zero_and_empty_pending`）。**原因分析**：`build_order` 在作业开始时按当时 surface 排序；若不重置，一旦编辑改变了已处理/未处理格的 surface，旧顺序不再保证“下游先于上游”。即便修复 P1-1 的 `cursor` 重置，无条件重建 `order` 能恢复正确性（本报告已核验该修复方向足够）。

### 5.2 P1-1：作业中途“同环重编辑”漏算（已独立复现）

- **位置**：`crates/wb_world/src/edit/hydro.rs:196-219`
  ```rust
  let mut added = false;
  ... // 仅当新索引不在 targets 时才 added = true
  if added {
      self.order_dirty = true;
      self.cursor = 0;
  }
  ```
- **触发条件**：`pending` 非空且 `cursor > 0`（分片已推进）；新编辑改变的格其“改变格 + 8 邻”全部已存在于 `targets`（最典型：对同一格连续两 tick 编辑，或 edits 落在既有 ring 内），且该格在旧 `order` 中位于 `cursor` 之前（例如它是低洼格 surface 最低 → 排在最先）。
- **独立复现**（worktree 外 `E:/rust/tmp-review-wbedit`，链接本 worktree `wb_world`，64×64 平地）：
  1. `apply(SetElev{(10,10), -100})` → `pending.targets = 9`（该格 + 8 邻），surface 最低 → `order[0] = (10,10)`；
  2. `rehydro_step(budget=1)` → 处理 `(10,10)`（changed=0，洼地），`cursor=1`，`remaining=8`；
  3. `apply(SetWater{(10,10), 200})` → ring 仍是同一 9 格，`added=false` → `cursor` 仍为 1、`order_dirty=false`；
  4. 排空（`budget=256`）→ 只处理剩余 8 邻格；(10,10) 不再重算。
  输出：`A inv=Err(HydroViolation { cell: (10,10), kind: IsolatedWater }) cell(10,10) water=200 flow_dir=0 flow_level=0 dir=0`；一次性作业 `B inv=Ok(()) cell(10,10) water=200 flow_dir=1 flow_level=1 dir=0`；`chunks equal=false`；块 revision 累加 A=2 vs B=3。即 **排水不变量被破坏、状态发散了**，与模块文档（`mod.rs:35-37`、`hydro.rs:29-33`）及报告 §4.3“作业中途合并新编辑后与一次性等价”的声明不符。
- **测试缺口**：`rehydro_merge_mid_job_matches_one_shot`（`tests.rs:2886-2942`）中 `edit2` 在 `(20,12)` 引入新目标 → `added=true` 重置游标，故未覆盖“`added=false`”分支；`random_1000_ops_keep_all_invariants`（`tests.rs:2395-2473`）每 25 op 排空且每次新 op 坐标随机，几乎必然引入新目标，同样未触发。
- **建议修复**（最小且可证等价）：`register_changed_cells` 只要 `new_indices` 非空即无条件 `self.order_dirty = true; self.cursor = 0;`（重建 order 基于当前 surface 的并集目标，与一次性作业语义一致）；如担心大作业反复重置的成本，可另维护 `recheck: BTreeSet<u32>`（本轮已处理中被再次触达的格）并在 `build_order` 时并入、把 `cursor` 定位到最小受影响位置亦可，但“无条件重置”已满足等价性且实现最简单。补一条回归测试：把上述 4 步写成测试，断言 `hydro_invariants_ok` 与一次性对齐。

### 5.3 P1-2：`flow_level`/`flow_dir` 语义与 `river_class`/gen 冲突（已声明简化，须立跟踪项）

- **事实**：
  - `hydro.rs:7-8, 266-317`：`flow_level = min(31, 下游.level + 1)`（到出口步数）；且除边界水与洼地外，**任何**存在更低邻格的格（不论 `water` 是否为 0）都被写入 `flow_dir = (dir<<5)|level`。编辑后登记 ring 内的旱地坡格也会在 `rehydro_step` 被写入非零 `flow_dir` 与较高 `level`。
  - `terrain.rs:249-262`（`C-01/H-10A` 的 crate 内实现）：`river_class(flow_dir, gen_t)` 把 `flow_level` 当汇流量指数，`flux = 1u64 << level` 与 `gen_t/3·/9·/27·gen_t` 比较；`level=0 ⇒ None`。一个 10 步上游格 `level=10 ⇒ flux=1024`，对典型 `gen_t∈[64,4096]` 会落入 `Creek..Mega`。
  - main 已合并的 `wb_world::gen`（85801d1，`gen/hydro.rs:9-17`、`gen/steps_*`）：世界生成按 03 §4.5–4.6 写 `flow_level = flux.ilog2().min(31)` 且**只有河/湖格**写非零 `flow_dir`，其余陆地 `flow_dir=0`；`resource` 等后续逻辑读 `river_class(flow_dir[i], gen_t)`。
- **后果**：在 main 的 gen 输出上做一次小编辑后 `rehydro_step`，受影响 ring 会（a）把 gen 的流量等级改写成步数等级，（b）在旱地写出 `flow_dir`，下游 `river_class` 消费者（04 河网/湿地、09 通行、渲染调试图层）将误判河道；并且 `hydro_invariants_ok` 不检查 `level` 与汇流一致性，问题不会被自检发现。本简化模型**不做**湖面抬升/水深/展宽/`FRESH`/`LAKE_OUTLET`/雨影（任务书授权简化；报告 open #1/#2 已声明）。
- **定性**：属“已声明的简化偏差”，不阻塞合并；但 main 已含 gen，04/09 尚未接入、故尚无消费者被实际破坏。建议主进程在 `impl_tasks.csv`/INBOX 立跟踪项（R3 / 03 完整 rehydro：Flood/Flux/Extract + 自适应半径 + `RH_SYNC_LIMIT` 同步收敛），并在统一前：
  - 至少不要在 gen 世界上默认启用 `rehydro_step` 写回（或限定为“仅水格/水利相关格”）；或在 `process_one` 中把 `flow_level` 改为 gen 同口径（对 ring 内补给降雨单位做局部 flux 累加取 `ilog2`，并只对 `flux>=gen_t` 或 `water>0` 的格写 `flow_dir`，其余清 0），同时补“gen 世界 → edit → rehydro → 旱地 `river_class==None` 且 `hydro_invariants_ok` 成立”的集成测试。
  - 无论采用哪种，`hydro_invariants_ok` 可增加“level 与下游 level 的关系/饱和”一致性校验以尽早暴露口径混用。
- 其余与 03 §7.5 的差距（自适应半径 24→48→96→128、溢出检测、`Flood/Flux/Extract` 阶段、`RH_MAX_FRAMES`、同步 ≤2 ms 自动收敛、`LakeFormed/RiverChanged` 事件）：报告 open #1/#8 已逐项如实列出，本审校核对属实。

---

## 6. 确定性 — **PASS**

- 代码静态核对：`edit/{op,apply,log,hydro}.rs` 无 `Instant/SystemTime`、无 `f32/f64`、无 `HashMap/HashSet`、无随机源（`grep` 0 命中；`Instant` 仅在 `#[cfg(test)] mod bench`）；surface/等级/编码均为整数（`i16/u8/i32/u64`）。
- 遍历全序：单格 op 固定；Brush/Stamp 行主序；`pending` 目标 `BTreeSet<u32>`（行主序线性下标）；`order` 按 `(surface, idx)` 升序（`sort_unstable` 对全序键确定）；并列取最小 D8 索引；chunks `BTreeSet`；位图路径 `trailing_zeros` 升序；`count_chunks_touched` 按改变格顺序累计只计数不产出顺序。
- 测试：`random_1000_ops_keep_all_invariants` 双实例逐 op 比对 `world_hash`、每 25 op 排空后比对 `chunks()`，最终比对 `chunks/哈希/revision/log/pending_hydro/hydro_revision` 全相等；`two_instances_same_edit_sequence_hash_equal` 200 随机 op + `rehydro_full` 比对回执/哈希/编码字节相等。测试哈希为自造 FNV-1a（`tests.rs:50-80`，仅测试内；P2-9 命名易与 `wb_hash`/`gen_hash` 的 blake3 混淆，建议改名 `test_hash`）。未做跨进程/跨平台金值（非本模块职责）。

---

## 7. 测试质量（`edit/tests.rs`，38 个 `#[test]` + 1 `#[ignore]` bench）— **PASS（附缺口）**

- 分布与报告 §7 一致（复核计数）：单格 op 11、暖层 1、笔刷/蓝图戳 5、effect/dirty/log/observer 6、批 5、随机/确定性/唯一入口 3、rehydro 7 = 38。
- 优点：正/反/边界齐全（`i16::MAX/MIN` 恰好合法 vs 溢出拒绝、资源 15/16、群系 25/26、笔刷半径 0/2/1024/1025、印章 0 维/超限/长度不符/越界/非法蓝图格、`SetFlags` 三错误、out-of-bounds 全变体）；失败路径均断言世界哈希/修订号/日志/pending 不变；`Brush` 原子性覆盖“中途溢出前 3 格已算但不落盘”；`Stamp` 覆盖 no-op/部分变化/错误；`EditLog` 编解码往返 + 5 类坏输入；`random_1000_ops_keep_all_invariants` 1000 随机 op（约 900 accepted / 100 rejected）保证每步 `validate_all()==Ok` 与双实例一致；`rehydro` 覆盖孤立水修复、边界水出口、幂等、分片=一次、分片全量=`rehydro_full`、合并、预算 0、违例检出。
- 缺口（P1-1 的根因）：① 无“`cursor>0` 后对已处理格的同环重编辑”用例；② 合并路径未比对“先推进再同格重编辑”；③ 未与 main `gen` 输出对接的集成测试（P1-2）；④ `RH_SYNC_LIMIT` 无测试（未实现）；⑤ 无 `proptest`（随机用 SplitMix64 手写，可接受但可后续统一到 `proptest` 风格）；⑥ 测试内 `world_hash` 为 FNV（见上）。

---

## 8. 基准复核（release，`edit/bench.rs`）— **PASS（附口径说明）**

实测（本次独立 run，`rustc 1.100.1`，`CARGO_TARGET_DIR=E:\rust\target-review-wbedit`，`--ignored --nocapture`）：

| 指标 | 报告 3-run 中位 | 本次独立 run（同机，负载较低） | 结论 |
|---|---:|---:|---|
| `edit_10k_single_ms_median`（1024²，10k 单格 op 6 类混合） | 18.992 ms | **10.380 ms**（≈1.04 µs/op） | 复现，优于报告 |
| `brush_full_1024_ms_median`（方刷 radius 512 全图 1,048,576 格） | 182.443 ms | **104.275 ms**（≈99 ns/格） | 复现，优于报告 |
| `rehydro_step_pending_1024_ms_total`（1,048,576 pending 按 256/帧排空，4096 帧） | 68.286 ms | **37.328 ms**（≈9.1 µs/帧） | 复现；但该场景 `changed=0`（平地全洼地），**不含写回路径**（P2-12） |
| `rehydro_full_1024_ms_median`（斜坡，785,407 格写回） | 167.050 ms | **131.551 ms**（≈125.5 ns/格） | 复现；**未达蓝图 ≤60 ms【推算，GAP-P16】**，报告已如实标 `[实测·最小实现，未达标待优化]` ✓ |

- 内置断言全部通过（`validate_all()==Ok`、`hydro_invariants_ok()==Ok`、全图刷 `changed==1,048,576`/`pending.target_count()==1,048,576`/`chunk_count()==1024`、排空 `processed==1,048,576`、`rehydro_full` 幂等第二次 `changed==0`、10k 编辑后 `log.len()==4096`/`next_revision==10001`）。
- **P2-1 溯源**：`results/edit_run{1,2,3}.txt` 前 4 行（`wb_world edit pipeline microbench (blueprint 03 §7; ...)`、`command:`、`host:`、`run:`）**不是** `bench.rs:41` 实际 `println!` 的内容（`wb_world edit bench (release; std::time::Instant; 3 reps -> median)`），说明结果文件经手工加头或由另一版本产生；数值本身与报告三 run 一一对应、且本次复现同量级。建议重跑 `bench.rs` 原样落盘（或让 bench 自行打印 command/host/run 行）。
- **P2-12**：基准 3“分片排空”是 `changed=0` 的退化场景（全图同高 → 全洼地），只测了 `build_order` 排序 + 邻域比较 + 登记/消费开销，不含 `set_flow` 写回；报告 §6 表已注“本场景平地全洼地 changed=0”，但主标题“rehydro 分片排空 68 ms”易被误读为含写回的排空成本（斜坡世界预计接近 `rehydro_full` 的 130–170 ms 量级）。另 `bench.rs:10` 注释列 4 种 op，实际混合 6 种（含 `Lower`、`SetFlag`，`bench.rs:63-90`）。
- 报告“同机并发较高，三 run 离散度大”与本次更快的结果一致，数字口径诚实。

---

## 9. 可合并性（基于 `b210788`，对照 main 现状）— **PASS（合并建议见下）**

- **改动面**：分支只改 `crates/wb_world/src/lib.rs`（+5 行：`pub mod edit;` 与 `pub use edit::{...}`）、新增 `crates/wb_world/src/edit/**`（7 文件）、`results/edit_run{1..3}.txt`、`docs/I1_WBEDIT_REPORT.md`。`Cargo.toml`/`Cargo.lock` 未动。
- **main 现状**（`E:/新worldbox项目调查/game`，当前 `main` tip `68ad7c2`；`b210788..main` 在 `crates/wb_world` 上新增/修改 32 文件：`gen/**`、`elem/**`（含 `bridge.rs`）、`elem.rs`/`lib.rs`/`Cargo.toml`、`examples/bench_elem.rs`、`results/*`）。**双方共改文件仅 `lib.rs`**。
- **文本合并模拟**：用 `git show` 取 base(`b210788`)/branch(`ad0a891`)/main 三版 `lib.rs`，以 `git merge-file -p --diff3` 在临时目录（`E:/rust/tmp-review-wbedit/merge/`，不在仓库内）模拟：**exit 0，无冲突**；合并结果同时含 `pub mod edit;`、`pub mod r#gen;`、`pub use edit::{...}` 与 main 扩展的 `pub use elem::{...}`/`pub use r#gen::{...}`/`pub mod worldgen`。`crates/wb_world/Cargo.toml` 仅 main 改动（新增 `wb_world_gen_bench` bin），无冲突。新文件目录 `edit/**` 与 main 的 `elem/**`/`gen/**` 无路径重叠。
- **根导出/符号冲突**：分支新增 `BatchMode, BrushOp, BrushShape, CellPos, EditBatch, EditCause, EditError, EditLog, EditOp, EditReceipt, EditState, rehydro_full, rehydro_step`；与 main 根导出（`elem::{... CellCoord, BridgeOp, TileRead, ...}`、`gen::{...}`、`eco/chunk/grid/terrain` 原集合）无重名（`BridgeOp`≠`BrushOp`、`CellCoord`≠`CellPos`、`ExtCause`≠`EditCause`、`Extract?` 无）。名称冲突检查 0 命中。
- **合并顺序建议**：① 在 `feat/i1-wbedit` 上 `git merge main`（或 rebase 到 main）：`lib.rs` 自动合并；② 同步更新 `crates/wb_world/src/lib.rs` 顶部模块表与“不实现”描述（main 改过这段文档，合并后不含 `edit` 行，P2-7）；③ `cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`（预期：main 现有 gen/elem/sim 等测试 + 本模块 38 测试 + doctest）；④ 合并提交中同时登记 P1-1 修复（若主进程愿在合并前修，可在 worktree 直接补 3 行 + 回归测试，再合并更干净）与 P1-2 跟踪项。
- **合并后的语义跟进（非文本冲突，但需主进程知悉）**：
  1. **P1-2**（§5.3）：`edit::hydro` 步数等级/旱地 `flow_dir` vs `gen` 流量等级/仅河湖 `flow_dir`；在 04/09 接入前统一或隔离，并向 `CONTRACTS-R0`/03/INBOX 回写口径。
  2. **P2-8 重复表/重复坐标类型**：`edit::hydro::{D8_DX,D8_DY}`（`hydro.rs:52-55`）与 main `gen::hydro::DIR8`（同值同序 ✓）可收敛为一份；`edit::CellPos`（`op.rs:25-30`）与 main `elem::CellCoord`/`wb_api::Cell` 后续统一（当前无重名冲突）。
  3. **19 桥接接线**：main `elem/bridge.rs` 的 `BridgeOp::TileEdit { kind: TileEditStub }` 占位可在后续任务映射到 `EditOp`（水→`SetWater`、落沙/灰→`Raise`/`SetResource`；火/冰/酸溶树需扩 `EditOp` 或走字段 owner `set_*`，见 §2.2）。
  4. **04/09 消费者**（如 `wb_sim`/`wb_path` 已有 crate 分支）可开始按 `EditState::edits_since`/`prune_log_before` 与 `rehydro_step(budget)` 接口对接，但须以 P1-1 修复后语义为准。

---

## 10. 问题清单（P0/P1/P2）

### P0
- 无。

### P1
| ID | 级别 | 位置 | 问题 | 证据/建议 |
|---|---|---|---|---|
| P1-1 | 代码缺陷（已复现） | `crates/wb_world/src/edit/hydro.rs:196-219`（`register_changed_cells` 的 `if added` 块） | `pending_hydro` 分片推进中（`cursor>0`）对已处理格的同环（ring 全部已在 `targets`）重编辑不重置 `cursor`/`order_dirty` → 该格不重算，破坏“无孤立水/下游严格更低”不变量且与一次性作业结果不一致 | §5.2 独立复现：A `IsolatedWater` vs B `Ok`、`chunks equal=false`；修复：`new_indices` 非空即无条件 `order_dirty=true; cursor=0`（或并入 `recheck` 集）；补回归测试（`tests.rs:2886` 附近） |
| P1-2 | 语义冲突（已声明简化，须跟踪） | `crates/wb_world/src/edit/hydro.rs:7-8, 266-317` vs `crates/wb_world/src/terrain.rs:249-262`（`river_class`）与 main `wb_world::gen`（85801d1：`gen/hydro.rs`、`gen/steps_*`） | `flow_level`=步数（封顶 31）且旱地也写 `flow_dir`，与 `river_class`/gen 的 `flux=1<<level`、仅河湖写 `flow_dir` 冲突 → 编辑+rehydro 后 `river_class` 误判坡地/上游为河流 | §5.3；报告 open #2 已声明“步数而非汇流量等级”；须在 04/09 消费前统一口径（Flux/Extract 或仅水格/清旱地）并补 gen→edit→rehydro 集成测试；本项不阻塞合并 |

### P2
| ID | 级别 | 位置 | 问题 | 建议 |
|---|---|---|---|---|
| P2-1 | 基准溯源 | `crates/wb_world/src/edit/bench.rs:41` vs `crates/wb_world/results/edit_run{1,2,3}.txt:1-4` | 结果文件头 4 行（pipeline microbench/command/host/run）非 `bench.rs` 当前输出，来源不一致 | 用当前 `bench.rs` 重跑原样落盘，或令 bench 自行打印 command/host/run |
| P2-2 | 日志有损 | `edit/log.rs:29-60, 65-100`；`edit/apply.rs:910-918` | 多格 op（Brush/Stamp）只存摘要/计数/bbox，无逐格 before/after 与 Stamp 矩阵；`before/after` 仅单热层格；12 章撤销页无法仅凭 `EditLog` 重建（须另存 `EditEffect.changed`） | 报告/模块文档明示“多格 op 日志不可逆”；12 章/18D 接入时定稿 |
| P2-3 | 契约命名/签名 | `edit/op.rs:277-390`；`edit/apply.rs:352-365`；`edit/log.rs:472-495` | 与 03 §7.2 的 `EditKind`/`TerrainEdit`/`EditEvent`/`HydroJob`/`EditReceipt.hydro_full` 名称与字段不一致；“唯一入口”靠约定（`set_*`/`write_cell` 仍 pub，无静态扫描） | 在 03/R0 或 INBOX 登记映射与偏差；后续统一命名或提供类型别名 |
| P2-4 | 19/21 操作集缺口 | `edit/op.rs:277-390` | 缺 `SetState`（火/冰）、`SetTree/SetVeg`（19 T-ELEM-11 Acid 溶树）、`SetOwner`、`SetMoist`、`SetSnow`（21 天气神力）；`Raise/Lower(u16)` 对 03 `RaiseBy(i16)` | 19/21 接线前扩变体（`SetState{mask,value}` 等）或明确走 03 §7.1 规则 2 字段 owner `set_*`；报告 open #4 已列 |
| P2-5 | R0 OPEN-03 | `edit/apply.rs:690-700, 749-759`；`edit/op.rs:184-199` | `SetFertility`/`BrushOp::SetFertility` 启用 `EcoDynamic.aux` 并分配 4096 B/块，而 R0 `C-01/W-01`/`R0-OPEN-03` 要求“语义须另立子编号后方可启用（默认不分配）” | 走 INBOX `[CONTRACT-CHANGE]` 登记 aux 子编号/内存；正式启用前可标 `#[doc(hidden)]` 或 gate；默认世界不受影响 |
| P2-6 | 回滚残余 | `edit/apply.rs:870-883`；`eco.rs:410-425` | Atomic 回滚恢复数据但 `Chunk.revision`/dirty/active 单调递增（已声明），且 Eco 块若批内新分配则回滚后保留已分配全零块（`allocated_blocks` 不回退）；报告仅提 chunk 元数据 | 报告/open 补注 Eco 分配残余（阶段 8 `reclaim_zero_blocks` 可回收）；数据层面已验证逐字节恢复 |
| P2-7 | 文档 | `crates/wb_world/src/lib.rs:14-24`（模块表）/合并后顶部说明 | `lib.rs` 模块表未加入 `edit`；合并 main 后顶部说明仍无 `edit` 语义（且 main 版写“不实现生成管线”已过时） | 合并提交同步更新 lib.rs 模块表与 crate 文档 |
| P2-8 | 重复表/类型 | `edit/hydro.rs:52-55` vs main `gen/hydro.rs:9-17`；`edit/op.rs:25-30` vs main `elem/bridge.rs:26-39`（`CellCoord`） | D8 表两份（值/序一致 ✓）；格坐标类型 `CellPos`/`CellCoord`/`wb_api::Cell` 并存 | 收敛为一份 D8 表与统一 Cell 类型（后续 I1/I6 整理） |
| P2-9 | 测试命名 | `edit/tests.rs:50-80` | 测试内 FNV `world_hash` 与项目真实 blake3 `world_hash`/`gen::hash` 同名易混 | 改名 `test_hash`，或后续接入 `wb_hash` |
| P2-10 | 健壮性注释 | `edit/apply.rs:216-229`；`edit/hydro.rs:314-316` | BestEffort 的 commit 中途失败可能已部分写入且计 rejected（prepare 已校验 → 实际不可达）；`process_one` 在 release 下 `set_flow` 失败会静默丢弃（仅 `debug_assert`） | 加 `debug_assert!`/`unreachable` 注释或把单点提交失败上抛；不影响当前正确性 |
| P2-11 | 未用常量 | `edit/hydro.rs:47-50` | `RH_SYNC_LIMIT=4096` 已定义但无任何代码/测试使用（“同步完成上限”未实现同步自动收敛） | 报告 open #8 已声明；注释标明“预留，R3 启用” |
| P2-12 | 基准场景 | `edit/bench.rs:10, 122-166` | 基准 3 为 `changed=0` 退化场景（平地全洼地），测的是排序/登记/邻域比较，不含写回；文档注释列 4 种 op 与实际 6 种不符 | 增加斜坡/部分含水场景的分片排空基准并如实标注；修注释 |
| P2-13 | 解码校验 | `edit/log.rs:187-248`；`edit/op.rs:103-105` | 18D 占位解码不校验 `bbox` 顺序（`x1<x0` 时 `BBox::cell_count` 会下溢）与条目内 `TerrainBase::validate()` | 占位阶段可接受；12 章定稿编码时补全字段域校验并在文档标明“不可信输入” |

---

## 11. 报告 open 与诚实性核对（`docs/I1_WBEDIT_REPORT.md`）

- 范围声明 ✓（diff 仅 12 文件，未改列出的既有文件与根配置）。
- 操作表/错误表/`EditBatch`/`EditReceipt` 字段/日志 103 B 布局/编码头 30 B ✓ 与代码一致（逐一复算）。
- 差异声明（§0 表）：侧挂 `EditState`、`apply/apply_batch` 入口形态、批 Atomic 模式、简化 rehydro、`world_hash`/存档不在本任务、`SetTree/...` 未纳入、`SetFertility`→aux 占位、`Stamp` 最小 stub、回滚不撤销元数据、`apply` 不自动同步 rehydro——**均有代码依据，诚实**。
- 基准：`rehydro_full` 167 ms 未达 ≤60 ms 明确标 `[实测·最小实现，未达标待优化]` 并给主因（每格 `cell` 读 8 邻 + 1M 排序）；`rehydro_step` 同步 ≤2 ms 档未实现明示；三 run 数值与结果文件一致；仅结果文件头溯源瑕疵（P2-1）与分片基准 `changed=0` 口径（P2-12）。
- open #1–#8 与审校发现基本对齐；**建议补充/更正**：① open #2 增加“与 main `gen`/`terrain::river_class` 的 `flow_level` 语义冲突及对 04/09 的影响”（P1-2）；② §4.3“作业中途合并新编辑后与一次性等价”在当前实现下**不成立**（P1-1），须在修复前删改该句或随修复一并更新；③ open #7 补 Eco 块分配残余（P2-6）；④ 说明 `EditLog` 对多格 op 不可逆（P2-2）。
- 测试/基准计数：`38 #[test]` ✓、lib `89 passed`（51+38）✓、workspace 全过 ✓、clippy/fmt ✓；commit message 为 Conventional Commits 且带 `Co-Authored-By: Claude Code <noreply@anthropic.com>` ✓。

---

## 12. 复审/合并建议（按优先级）

1. **合并前（推荐，成本极小）**：修 P1-1（`hydro.rs:216-219` 改为 `new_indices` 非空即重置；或等价实现）+ 回归测试；同步修正报告 §4.3 表述与 open #2。修复后本审校可快速复验（目标：条件通过 → 通过）。
2. **合并**：`feat/i1-wbedit` 合并 `main`（`lib.rs` 自动合并，已验证 exit 0）→ 补 `lib.rs` 模块表（P2-7）→ `fmt/clippy/test --workspace` 全绿后提交；可顺带把 `results/edit_run*.txt` 用当前 `bench.rs` 重跑覆盖（P2-1）。
3. **合并后 P1/P2 跟踪**（写入 `impl_tasks.csv`/INBOX）：P1-2（`flow_level`/`flow_dir` 口径统一，R3 / 03 完整 rehydro；04/09 接入前必须闭合）；P2-2/P2-4（12 章撤销页与 19/21 桥接所需 `EditOp` 扩展/日志有损）；P2-5（aux 子编号）；P2-8（D8/坐标统一）；其余 P2 可随下次触碰模块时处理。
