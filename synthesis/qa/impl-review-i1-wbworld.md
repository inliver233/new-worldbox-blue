# I1 实现审校报告：`wb_world`（task `i1-wbworld`，commit `9f9c76d`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i1-wbworld`，分支 `feat/i1-wbworld`，commit `9f9c76d`（`impl(I1): wb_world terrain 16B registry, chunk grid, active set + benches`）；`git diff main..feat/i1-wbworld --stat`：10 文件 / +4786 −10，仅 `crates/wb_world/**` + `docs/I1_WBWORLD_REPORT.md`。
> 权威依据：`synthesis/blueprint/CONTRACTS-R0.md` v0.2（§1.1–§1.7、§2.2、§4.4）、`synthesis/blueprint/PERF_BUDGET.md` §3.1/§3.2/§3.6、`game/docs/{DEV_STANDARDS,TESTING,ARCHITECTURE}.md`、`synthesis/blueprint/IMPLEMENTATION_PHASE_PLAN.md` I1。
> 审校方式：只读审查全部源码/测试/报告；在 worktree 内独立运行 `cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`、release 基准 3 次；另以独立编译程序复核 `size_of`/`align_of`/`MemoryStats`。未修改 game 仓库任何文件，未做 git 写操作（复核后 worktree `git status --short` 为空）。
> 环境：`rustc 1.100.1 (20ddd0171 2026-11-25)` / `cargo 1.100.1`；`CARGO_TARGET_DIR=E:\rust\target-review-wbworld`（未写 C 盘）。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass）。** 实现质量高、范围克制（仅 `crates/wb_world/**` 与报告），16 B 热层布局、12 字段偏移、位域、`ChunkHot`/`ChunkMeta`/`Chunk`/`EcoDynamic`/`ElemChunk`/`ElemMoved` 尺寸经独立编译复核**逐项吻合** `CONTRACTS-R0` v0.2 §1；`cargo fmt --check`、`clippy -D warnings`、`cargo test --workspace` 全部通过（`wb_world` 56 测试：47 单测＋8 集成＋1 doctest；`wb_core` 87＋4 doctest）；零第三方依赖、`#![forbid(unsafe_code)]`、无 `HashMap`/浮点/墙钟进库；基准数字在噪声范围内可复现。**无 P0。** 需处理 2 条 P1：① `set_water` 是唯一写入口却可在不报错的情况下制造 `flags.FRESH` 且 `water==0` 的非法格（`C-01/INV-04` 跨字段不变量未被入口强制，且当前没有事务回滚机制兜底）；② 缺少 R0 `INV-03`/`IMPLEMENTATION_PHASE_PLAN` I1 明列的属性/随机种子测试。另 10 条 P2（文档/命名/断言收紧/口径说明/提交规范等）。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 16 B 注册表（布局/偏移/位域/`rsv`） | 10.0 | 与 R0 §1.2 逐字节一致；编译期 `assert!`＋`offset_of!`；独立复核 16 B/align 4。 |
| 2. 位域访问器与不变量（INV-01..08） | 8.5 | INV-01/02/05 完整；INV-03 缺属性测试；INV-04 有 `set_water` 旁路；INV-06/07/08 部分延后且报告已列 open。 |
| 3. Chunk 尺寸/活跃集/确定性 | 9.5 | 32×32 结论正确（任务书 64×64 有误，报告 §8 已诚实说明）；活跃集 3×3 膨胀与升序输出确定、稳态零分配。 |
| 4. 块内存与暖层/元素桩 | 9.0 | 16 KiB / 152 B / 8200(8208) B / 4096 B / 128 B 全部实测吻合；`MemoryStats` 漏计生态槽位 Vec 2–8 KiB。 |
| 5. 性能基准 | 8.5 | 数字可复现、校验和/`revision` 独立复算一致、无预算超限；报告“3 次采样”与 example 5/7/5/7 采样不一致。 |
| 6. 测试质量 | 8.0 | 正/反/边界/确定性覆盖扎实；无属性/随机种子测试；`Chunk` 公开 `local` 索引方法缺 `# Panics`。 |
| 7. 文档/报告与可合并性 | 8.0 | 差异说明与 open 诚实；少量笔误与乐观覆盖表述；与并行分支无文件冲突。 |
| **总评** | **8.8 / 10** | 可合并；P1 建议在合入后立即补丁或由主进程登记跟踪（不影响 I1 主结构）。 |

---

## 1. 16 B 注册表（检查项 1）— **PASS**

**结论**：`TerrainBase`（`crates/wb_world/src/terrain.rs:280-322`）与 R0 v0.2 §1.2（`CONTRACTS-R0.md:40-59`、表 `:61-74`）**逐字段、逐偏移、逐类型一致**。

| R0 行 | 偏移/大小 | 字段/类型 | 实现 | 独立复核 |
|---|---|---|---|---:|
| `C-01/H-01` | 0 / 1 | `biome: u8` | `terrain.rs:284` | offset 0 |
| `C-01/H-02` | 1 / 1 | `resource: u8`（高 4 位种、低 4 位丰度） | `terrain.rs:286`，访问器 `:349-363` | offset 1 |
| `C-01/H-03` | 2–3 / 2 | `elev: i16` | `terrain.rs:288` | offset 2 |
| `C-01/H-04` | 4 / 1 | `water: u8` | `terrain.rs:290` | offset 4 |
| `C-01/H-05` | 5 / 1 | `moist: u8` | `terrain.rs:292` | offset 5 |
| `C-01/H-06` | 6 / 1 | `temp: i8` | `terrain.rs:294` | offset 6 |
| `C-01/H-07` | 7 / 1 | `veg: u8` | `terrain.rs:296` | offset 7 |
| `C-01/H-08` | 8 / 1 | `tree: u8` | `terrain.rs:298` | offset 8 |
| `C-01/H-09` | 9 / 1 | `flags: u8` | `terrain.rs:300` | offset 9 |
| `C-01/H-10` | 10 / 1 | `flow_dir: u8` | `terrain.rs:302` | offset 10 |
| `C-01/H-11` | 11 / 1 | `state: u8` | `terrain.rs:304` | offset 11 |
| `C-01/H-12` | 12–15 / 4 | `owner: u32` | `terrain.rs:306` | offset 12 |

- 无填充、总长 16 B：`const _: () = assert!(size_of == 16)`、`align_of == 4` 及 12 个 `offset_of!` 断言（`terrain.rs:309-322`）；测试 `terrain_base_layout_matches_contract`（`terrain.rs:663-727`）逐项校验 `TERRAIN_FIELDS`（`terrain.rs:536-657`，12 条，id `C-01/H-01..12`、layer=Hot、saved/hashed=true）并验证偏移连续无间隙、总长 16。
- `rsv` 不存在；`resource` 高/低 4 位访问器与资源码常量（`terrain.rs:27-50`）符合 `C-01/H-02A`（0=None … 10=WildCrop、11–15 预留）。
- **`state` 位域**（`terrain.rs:52-65, 97-155, 365-399`）：位 1:0 `fire`（`STATE_FIRE_SHIFT=0`/mask `0b11`）、位 3:2 `ice`（shift 2/mask `0b1100`）、位 7:4 `stage`（shift 4/mask `0b1111_0000`）——与 `C-01/STATE-01..03`（R0 `:87-91`）一致；`FireState`/`IceState` 仅 0/1/2，3 不可构造，`from_code(3) -> Err(InvalidFireState/InvalidIceState)`。
- **`flags` 位定义**（`terrain.rs:67-86, 157-217`）：bit0 `FRESH`、1 `BRACKISH`、2 `SNOW`、3 `BRIDGE`、4 `SPARE4`、5 `ROAD`、6 `LAKE_OUTLET`、7 `SPARE7`——与 `C-01/FLAG-00..07`（R0 `:95-104`）逐一一致，**不含火/冰位**；`Flag::ALL` 测试覆盖 8 位无重复且并集 `0xFF`。
- **`flow_dir`**（`terrain.rs:88-95, 260-271, 401-411, 483-487`）：低 5 位 `level`、高 3 位 `dir`；`encode_flow_dir` 拒绝 `dir>7`、`level>31`、`level==0 && dir!=0`（含 `8<<5` 情形）；`validate` 再次校验；与 `C-01/H-10`/`H-10A` 一致。
- **`biome`**：`BIOME_COUNT = 26`，`set_biome`/`validate` 拒绝 `>=26`（`terrain.rs:25, 472-474`；`chunk.rs:341-348`）。
- **独立复核**：编译小程序直接链接构建产物输出 `TerrainBase size=16 align=4`（见 §9）。
- **备注（不扣分/记录）**：
  - `river_class`（`terrain.rs:240-258`）用 `1u64 << level` 与 `u64` 阈值，而 R0 `C-01/H-10A` 字面为 `1u32 << level`；`level∈1..=31` 时 `flux` 数值完全一致，`u64` 仅避免 `27·gen_t` 在 `u32` 溢出（`gen_t: u32`）。报告 §2.3 已注明，属**有意的防溢出改进**；建议在 R0 或代码注释中以“偏差登记”形式写明（P2-10 nit）。
  - `TERRAIN_FIELDS[].writer` 文本为英文缩写，非 R0 `:63-74` 原文（如 H-02 缺“开采/消耗”、H-06 缩写为 `worldgen (baseline only)`）；仅元信息，测试未比对该列（nit，并入 P2-10）。
  - `C-01/K-05` 规定热层字段“只在 `wb_world::chunk` 定义一次”，本实现把 `TerrainBase`/`TERRAIN_FIELDS` 定义在 `wb_world::terrain`（`chunk.rs` 仅 `use crate::terrain::...`，未从 `chunk` 再导出）——**模块路径偏差**，见 P2-2。

---

## 2. 位域访问器与不变量（检查项 2）— **PARTIAL**

### 2.1 `set_*` 唯一写入口（`C-01/INV-05`）
- `ChunkHot` 12 列字段全部私有（`chunk.rs:47-62`），只暴露只读列访问器 `*_col()`（`:128-199`）与 `get`（`:110-126`）；写入只能经 `Chunk::set_*`/`write_cell`（`:341-535`）或 `WorldGrid::set_*`/`write_cell`（`grid.rs:303-471`，先 `locate` 校验越界）。
- 成功写入统一走 `touch(local)`（`chunk.rs:294-301`）：`revision.wrapping_add(1)`、置 dirty 位（`[u64;16]` 每格 1 bit）、`dirty_any=true`、`active=true`；`write_cell` 校验通过后 12 列一次写、`revision` 只 bump 一次（`:514-535`）。
- 校验失败路径：`set_biome/set_resource/set_flags/set_flag/set_flow/set_stage/write_cell` 先校验再写，失败不改字段/不 bump/不置 dirty（测试 `failed_writes_do_not_mutate_or_bump_revision`，`chunk.rs:786-833`；`grid.rs:810-835`）。
- `set_last_tick` 仅写元数据，不 bump revision/dirty（`chunk.rs:579-583`；测试 `:976-984`），符合报告与契约口径（元数据非热层字段）。
- `#![forbid(unsafe_code)]`（`lib.rs:66`）＋ workspace `unsafe_code="forbid"`；`ChunkHot` 无 `pub` 字段旁路。

### 2.2 `C-01/INV-01..08` 覆盖对照

| R0 不变量 | 实现/测试 | 覆盖判定 |
|---|---|---|
| `INV-01` 16 B/align 4/偏移 | `terrain.rs:309-322` 编译期断言＋`:663-727`＋集成 `:12-61` | **PASS** |
| `INV-02` `ChunkHot` 12 列 SoA、16 KiB、列序＝行序 | `chunk.rs:64-78` 编译期尺寸＋12 列偏移断言；测试 `:668-701`、集成 `:63-84` | **PASS** |
| `INV-03` `biome<26`、`flow_level==0→dir==0`、`flags&0b11!=0b11`；调试断言＋属性测试 | `validate`（`terrain.rs:471-498`）＋ `set_biome/set_flags/set_flow` 入口校验；`elev`/`water` 物理范围由 `i16`/`u8` 类型自然覆盖；**无属性/随机种子测试**（见 P1-2） | **PARTIAL** |
| `INV-04` `state` 保留码 3 永不出现；`FRESH` 仅当 `water>0`；`fire==1⇔Burns`；编辑事务回滚 | 保留码：`FireState/IceState` 枚举不可构造 3＋`validate` 拒原始 3（`terrain.rs:779-790`）；`FRESH`：`set_flags` 校验当前 `water`（`chunk.rs:425-427`），但 **`set_water` 将水置 0 时不清 `FRESH` 也不报错**（`chunk.rs:378-384`、`grid.rs:340-344`，测试 `grid.rs:1002-1016` 明确把它当“事务中间态”）；`Burns`/事务回滚不在本任务范围（报告 §9 open #2 已注明） | **PARTIAL（P1-1）** |
| `INV-05` 写入经 `set_*` 唯一入口、bump `revision`、置 dirty | 见 §2.1；`set_elev/write_cell` 同步维护 `min/max_elev`（增量+极值重扫，`chunk.rs:538-549`，测试 `:905-948` 覆盖多格同极值） | **PASS** |
| `INV-06` 懒分配/未分配≡全零/回收/确定性 | `EcoLayer` 未分配读 0（`eco.rs:278-318`），写非零才分配（`:339-389`），`reclaim_zero_blocks`（`:412-423`）升序释放，测试 `:497-588`、`:641-661`；`warm_sparse_roundtrip`（存档往返）与“稠密全零逐字节对比”随存档任务延后（open #5） | **PARTIAL（已注 open）** |
| `INV-07` `ElemChunk`==4096、32×32、仅活跃块计入预算 | `elem.rs:138-149` 编译期断言＋测试 `:246-260`；`ElemMoved` 128 B（`:204-210`）；`ElemLayer`/活跃块统计未实现（`elem.rs:16-21` TODO、报告 open #3） | **PARTIAL（已注 open）** |
| `INV-08` 热层 16/64 MiB、块头 ≤156 B/块、暖层 2 B/格、`aux` 另计 | `MemoryStats`/`memory_estimate`/`memory_bytes`（`grid.rs:38-63, 156-206`），测试 `:699-762`、集成 `:215-235`；实测输出与 PB §3.1 一致（§4） | **PASS**（元素层最坏 4 MiB/16 MiB 待 `ElemLayer`；见 P2-5 口径说明） |

### 2.3 跨字段不变量缺口（P1-1 详情）
- `Chunk::set_water`（`chunk.rs:378-384`）与 `WorldGrid::set_water`（`grid.rs:340-344`）直接把 `water` 写成 0 而不检查/清除既有 `flags.FRESH`；此时 `validate_all()` 返回 `Err((x,y,FreshWithoutWater))`，但状态已被写入 `WorldGrid`，且本任务没有任何事务/回滚入口可恢复。
- 报告 §6 表（`docs/I1_WBWORLD_REPORT.md:157`）把 `INV-04` 的 `FRESH` 覆盖写成“`set_flags`/`validate`”，未写明该旁路；`chunk.rs:378-379` 注释要求“调用方须在同事务内维护”，但事务 API 尚不存在。
- 同类检查：其它单字段 setter 与跨字段不变量无交互（`biome<26`、`flow`、`reserved flags` 均可单字段判定；`FRESH↔BRACKISH` 在 `set_flags/set_flag` 拦截）。

### 2.4 debug/release 行为
- 所有 `debug_assert!(local < CHUNK_CELLS)` 位于 `ChunkHot::get`、`touch`、`cell` 等内部路径；`Chunk::set_*` 直接以 `local` 索引 `[T; 1024]` 数组，越界时 debug 与 release 都因 Rust 边界检查 **panic**（不会 UB）；`ChunkHot::get`/`Chunk::cell`/`cell_at`/`WorldGrid::cell` 已在文档注明 `# Panics`，但 `Chunk::set_biome/.../write_cell`（`chunk.rs:341-535`）及 `EcoDynamic`/`ElemChunk`/`ElemMoved` 的 `*_at` 公开方法缺 `# Panics`（P2-1）。release 下 `debug_assert` 被剥离，但数组索引仍由编译器边界检查兜底，行为安全。

---

## 3. Chunk 尺寸差异与活跃集（检查项 3）— **PASS**

### 3.1 32×32 块 vs 64×64 块：契约核对结论
实现称“契约冻结 32×32 块，64×64 是 ECO_BLOCK”，核对结果 **实现正确、任务书第 2 点“固定 64×64 块网格”有误**：
- `CONTRACTS-R0.md:28`（`C-01/K-01`）：“块边长 `CHUNK` = **32**（每块 32×32＝1024 格；热层块 `ChunkHot`＝16 KiB）”，依据 R-WG §5.5、PB §3.1。
- `CONTRACTS-R0.md:152`（`C-01/INV-02`）：“`ChunkHot` 为 12 个 SoA 数组：每块恰好 16 KiB（`1024×16 B`）；SoA 列顺序与 `TerrainBase` 行序一致”。若 64×64 块则 `ChunkHot` 为 64 KiB，直接违反 INV-02/K-04（16 B/格×1024 格=16 KiB）。
- `CONTRACTS-R0.md:29`（`C-01/K-02`）：“`ECO_BLOCK` = **64×64**＝4096 格（2×2 个 `CHUNK`）”，即 64×64 只属于生态暖层块；`C-01/W-06`（`:118`）按 `(y>>5,x>>5)` 索引 `ElemChunk`、`(y>>6,x>>6)` 索引 `EcoDynamic`。
- `PERF_BUDGET.md:205`（§3.1 表头与行）：`chunk 数（32×32）`，512²=256（16×16）、1024²=**1,024**（32×32）、2048²=**4,096**（64×64，指 64×64 个块）；块元数据 156 B/块（1024²=156 KiB、2048²=625 KiB）与 `C-04/MEM-01..03`（`CONTRACTS-R0.md:697-699`）一致；`C-04/ROLLBACK`/PB §3.3 的“按 32×32 块并行”亦为 32。
- 实现（`chunk.rs:28-37`、`grid.rs:8-9`）与报告 §8（`I1_WBWORLD_REPORT.md:203`）均按 32×32 实现并给出修订建议，**处理正确且诚实**。若主进程真欲改 64×64，必须先按 R0 §5.3 变更流程修订 `C-01/K-01`/`INV-02`/`C-04/MEM-*` 与 PB §3.1；当前无需改动。

### 3.2 `refresh_active` 语义与确定性
- 种子：`meta.active`（由写入/`wake` 置位）或被 `refresh_active` 消费的 `take_wake()`，或 `dirty_any`（`grid.rs:514-520`）——与报告“种子＝`take_wake() || has_dirty()`”一致；`meta.active` 被消费清除，`dirty` 保留至 `clear_dirty()`。
- 8 邻域膨胀：对每个种子写 3×3 块窗口（含自身，边界裁剪 `saturating_sub`/`min`，`grid.rs:522-538`）；内部块 9 块、角/边块 4 块、`wake_all` 全图（测试 `grid.rs:838-915`；集成 `tests/terrain_contract.rs:154-169`）。供系统读 halo 的语义与 `PB §3.6`“块级有变化+8 邻活跃集”一致。
- 输出：`active_bits` 位图（`fill(0)` 后按种子升序置位）＋`active_list` 按 `trailing_zeros` 升序遍历位图，天然块索引升序（`grid.rs:540-549`）；`active_chunks()` 返回升序切片；`is_chunk_active`/`is_chunk_index_active` 越界返回 `false`。
- 生命周期：写入/唤醒 → `refresh_active` → 系统处理 → `clear_dirty` → 下次 `refresh_active` 为空集；测试覆盖（`grid.rs:838-886, 888-915`）。
- 确定性：无 `HashMap`、无随机、无墙钟；遍历顺序固定：`cells_row_major`（全局 y 外/x 内，`grid.rs:606-608`）、`cells_chunk_major`（块行主序→块内 `local=y*32+x`，`:611-616`）、`for_each_cell_row_major`（`:619-625`）；测试以 `owner=y*width+x` 验证两种全序（`grid.rs:941-983`；集成 `:238-264`），并对角/边/全图与独立网格 `chunks()/active_chunks()/memory_bytes()` 相等断言（`:986-999`）。
- 热路径零分配：`seed_scratch`/`active_list` 在 `WorldGrid::new` 以 `chunk_count` 预分配（`grid.rs:168-169`），`refresh_active` 仅 `clear()`＋`push`（不超过容量）＋`active_bits.fill(0)`，无堆分配（静态检查；无计数分配器门禁测试，GATE-07 仍 `[待实测]`、报告 open 未含此项，见 §6 备注）。
- 备注：`WorldGrid::clear_dirty` 只清热层块 dirty，不清 `EcoLayer` 块 dirty（后者需 `eco_mut().clear_dirty()`，`eco.rs:402-408`）；两者同名易误用（P2-9）。`WorldGrid` 未暴露 `&mut Chunk`，`Chunk::set_last_tick` 无法经 grid 调用（报告 open #7 已提并行写入口，P2-9）。

---

## 4. 内存口径：`ChunkHot`/`ChunkMeta`/`EcoDynamic`/`ElemChunk`（检查项 4）— **PASS（附口径说明）**

### 4.1 独立复核的尺寸（链接构建产物 `libwb_world-*.rlib` 编译运行，见 §9）

| 类型 | 实测 size / align | 预期/契约 | 判定 |
|---|---|---|---|
| `TerrainBase` | 16 / 4 | 16 / 4（INV-01） | 吻合 |
| `ChunkHot` | 16384 / 4 | 16 KiB（INV-02，`1024×16`） | 吻合 |
| `ChunkMeta` | 152 / 8 | ≤156 B（`C-04/MEM-*`） | 吻合 |
| `Chunk` | 16536 / 8 | 16384+152 | 吻合 |
| `EcoDynamic` | 8200 / 8 | 2×4096＋8（2 B/格基础） | 吻合 |
| `EcoBlock`（私有） | 8208（布局推算：8200+1 bool→对齐 8） | 2 B/格＋16 B/块开销（报告 §5.1） | 吻合（报告值，测试仅松断言 ≤8216） |
| `ElemChunk` | 4096 / 2 | 4 B/格持久（INV-07） | 吻合 |
| `ElemMoved` | 128 / 8 | 128 B 瞬态（`[u64;16]`） | 吻合 |

- `ChunkHot` 12 列偏移 `0,1024,2048,4096,5120,6144,7168,8192,9216,10240,11264,12288` 由编译期断言固定（`chunk.rs:64-78`），列序＝`TerrainBase` 行序（biome, resource, elev, water, moist, temp, veg, tree, flags, flow_dir, state, owner）。
- `ChunkMeta` 偏移：revision 0..8、last_tick 8..16、min_elev 16..18、max_elev 18..20、active 20、dirty_any 21、隐式 padding 22..24、dirty 24..152；`#[repr(C)]` 断言 `size==152`、`offset_of!(dirty)==24`（`chunk.rs:213-227`）。**隐式 2 B 填充**见 P2-7。
- `EcoDynamic`（`eco.rs:36-44`）：`grazed [u8;4096]`＋`recover [u8;4096]`＋`aux: Option<Box<[u8;4096]>>`；`aux` 仅在 `set_aux_at` 写非零/已需时 `get_or_insert_with` 分配（`:123-129`）；`EcoLayer` 懒分配：未分配块写 0 为无操作、写非零才 `Box::new(EcoBlock)`（`:321-389`）；`reclaim_zero_blocks` 升序释放全零块（`grazed/recover/aux` 全零，`aux` 已分配但全 0 也回收）并递减计数（`:412-423`）；测试 `eco.rs:497-588`、集成 `:171-195`。每块实现字节：基础 8208 B（2 B/格＋16 B 块开销；4096 格时合 2.004 B/格，与“最坏 2 B/格”预算差 +0.2%），`aux` 分配后 +4096 B（3 B/格）——与报告 §5.1 一致。
- `ElemChunk`（`elem.rs:140-149`）：`kind/aux [u8;1024]`＋`temp_cx10 [i16;1024]`＝4 B/格持久，offset 0/1024/2048；`ElemMoved`（`:204-210`）`[u64;16]`＝128 B 瞬态。R0 §1.4 `C-01/W-02`（`:113`）为 4 B/格持久＋0.125 B/格瞬态（PERF_BUDGET §3.1 合称 4.125 B/格仅算持久块），实现与 R0 一致；`ElemLayer` 懒分配/活跃块统计/`elem_backlog` 未实现但已在模块文档（`elem.rs:16-21`）与报告 open #3 明确标注 TODO；`ElemKind` 24 项名称/顺序与 `research-worldgen-climate-gridphysics.md:965-966` 草案逐一吻合（Empty=0 … Magic=23）。
- 三档内存（实测 `bench_terrain`）：1024² `chunks=1024 hot=16.00 MiB meta=152.0 KiB active=8.1 KiB total=16.15 MiB`；2048² `chunks=4096 hot=64.00 MiB meta=608.0 KiB active=32.5 KiB total=64.62 MiB`。独立复算：`16,777,216 + 155,648 + 8,320 = 16,941,184 B = 16.15 MiB`、`67,108,864 + 622,592 + 33,280 = 67,764,736 B = 64.62 MiB`，与打印一致；`meta` 152 B/块 ≤156 B/块（1024² 152 KiB≤156 KiB，2048² 608 KiB≤625 KiB，512² 38 KiB≤39 KiB）。`C-04/MEM-01..03` / PB §3.1 口径吻合。
- **口径说明/小缺口**：`MemoryStats`/`memory_bytes` 未计 `EcoLayer.blocks: Vec<Option<Box<EcoBlock>>>` 槽位数组（1024² 256×8=2 KiB；2048² 256×8=2 KiB 实际 2048² 为 32×32=1024 块→8 KiB）及 `WorldGrid` 结构/`Vec<Chunk>` 头开销，却在 `Display`/`total_bytes` 标为 total 并让 `memory_estimate == memory_bytes` 测试通过；量级可忽略但口径应注明或计入（P2-5）。`EcoDynamic`/`EcoBlock` 尺寸测试用区间断言（`>=8192 && <=8208`、`<= size+16`），未钉死 8200/8208（P2-4）。

---

## 5. 性能基准复核（检查项 5）— **PASS（数字可复现；报告采样口径有小差）**

在 worktree 以 release 构建并运行 `bench_terrain` 3 次（`CARGO_TARGET_DIR=E:\rust\target-review-wbworld`，有并行审校/实现子进程背景负载）：

| 指标（3 次中位；括号为 3 次运行各自中位） | 1024² 本审校 | 1024² 报告 | 2048² 本审校 | 2048² 报告 |
|---|---:|---:|---:|---:|
| 分配 `WorldGrid::new` | 5.517 ms（5.135/5.517/5.837） | 5.10 ms | 20.787 ms（20.787/21.356/20.233） | 21.74 ms |
| 全图写遍 `set_owner` | 1.967 ms（2.453/1.697/1.967；1.88 ns/格） | 1.71 ms（1.63 ns/格） | 6.903 ms（6.801/7.002/6.903；1.65 ns/格） | 6.85 ms（1.63 ns/格） |
| 块主序遍历（elev+owner） | 1.137 ms（1.137/0.798/1.373；1.08 ns/格） | 0.65 ms（0.62 ns/格） | 3.107 ms（3.107/3.356/2.863；0.74 ns/格） | 2.99 ms（0.71 ns/格） |
| 全局行主序遍历 | 2.550 ms（1.459/2.550/2.721；2.43 ns/格） | 1.46 ms（1.39 ns/格） | 6.682 ms（6.189/6.682/6.519；1.59 ns/格） | 6.23 ms（1.49 ns/格） |
| `refresh_active` 全图唤醒 | 0.013 ms（0.015/0.012/0.013） | 0.012 ms | 0.049 ms（0.048/0.049/0.049） | 0.049 ms |
| `refresh_active` 空集 | 0.001 ms | 0.001–0.002 ms | 0.025 ms（0.025/0.025/0.027） | 0.024–0.025 ms |
| 校验和 | 549755289600 | 549755289600 | 8796090925056 | 8796090925056 |
| `chunk0.revision`（5 遍写后） | 5120 | 5120 | 5120 | 5120 |

- **校验和独立复算**：`owner=y*size+x`，1024² `Σi = 1048576×1048575/2 = 549755289600`；2048² `Σi = 4194304×4194303/2 = 8796090925056`——与 example 输出及报告完全一致；`chunk0.revision=5120 = 1024 格×5 遍`，与 `WRITE_RUNS=5`（`examples/bench_terrain.rs:13`）一致。
- **合理性**：分配 5–6 ms / 21 ms 含 16/64 MiB 零初始化（约 3 GB/s，量级合理，一次性非 tick 预算）；全图块主序遍历 0.74–1.31 ns/格（2–3.1 ms@2048²）与 EV-P01 全图 CA 扫描 1.79 ms@1024² / EV-P02 7.74 ms@2048²（`PERF_BUDGET.md:237`）同量级且更快，远低于 4/8 ms 单步预算量级；行主序比块主序慢约 2×（SoA 连续＋少坐标除法），符合报告结论；`refresh_active` 0.012–0.049 ms 全图/0.001–0.025 ms 空集，远低于任何阶段预算；均未超任何 `C-04/STG-*` 预算，也未把微基准数字写成验收阈值（报告 §7.3 明确“不是验收阈值，DR-06”）。与 EV-P 对照：该基准是 `wb_world` 新代码自测，非原型迁移，不产生新 EV-P 编号要求。
- **报告采样方法不一致（P2-6）**：报告 §7.3（`I1_WBWORLD_REPORT.md:187-197`）写“3 次运行中位数”并列出 3 个采样值（如 `5.100/5.953/5.039`），而提交的 `examples/bench_terrain.rs:11-14` 固定 `ALLOC_RUNS=5 / TRAVERSE_RUNS=7 / WRITE_RUNS=5 / REFRESH_RUNS=7` 且只打印中位数；按当前代码无法得到报告所列 3 个原始样本。数字量级可复现，但复现方法描述需按实际 example 更新；另外基准打印 checksum 但无 `assert_eq!` 正确性守卫（TESTING.md §bench 要求“每个基准附正确性校验”），建议加断言。
- **同/不同环境可复现性**：本审校机与报告同为 Win11/rustc 1.100.1，块主序遍历 1024² 比报告慢（0.8–1.4 ms vs 0.65 ms），属背景负载噪声（报告已声明“有背景负载波动”）；不构成缺陷。

---

## 6. 测试质量、安全与零依赖（检查项 6）— **PARTIAL（缺属性/随机测试，P1-2）**

### 6.1 统计与门禁
- `cargo test -p wb_world`：**47 单测**（terrain 10、chunk 11、grid 13、eco 8、elem 3、error 2）＋**8 集成**（`tests/terrain_contract.rs`）＋**1 doctest**（`lib.rs:47`）＝**56**，0 failed；`cargo test --workspace` 全绿，`wb_core` 87＋4 doctest 亦与报告 §7.1 一致。
- `cargo fmt --all -- --check` 退出码 0；`cargo clippy --workspace --all-targets -- -D warnings` 退出码 0（0 warning，含 `missing_docs=warn` 被 `-D warnings` 提升仍通过→pub item 文档齐全）。
- `#![forbid(unsafe_code)]`（`lib.rs:66` + workspace lints）；`grep unsafe` 仅命中属性本身；**零第三方依赖**：`crates/wb_world/Cargo.toml` 仅 `wb_core` path 依赖，`cargo tree -p wb_world` 仅 `wb_world→wb_core`，`Cargo.lock` 未变（1,044 B）。
- 库代码（`src/` 非测试）静态检查：无 `unwrap()`/`expect()`（仅 `Option::unwrap_or(0)`，`chunk.rs:542,547`）；无 `panic!`；无 `HashMap/HashSet`；无 `f32/f64`；无 `std::time`/`SystemTime`；无 `unsafe`。唯一 `unreachable!("ensure_block invariant")`（`eco.rs:329`）为 `ensure_block` 内逻辑不可达分支；`WorldGrid::cell` 的 `assert!` 已写 `# Panics`（`grid.rs:281-289`）。`examples/bench_terrain.rs:7` 用 `std::time::Instant`——仅 example 计时，不进库/规则/哈希路径，符合 DEV_STANDARDS §4.1 精神但规范字面“墙钟只允许出现在 `wb_headless`”可后续把基准迁 `wb_headless bench`（记录，不扣分）。
- 无溢出/除零路径：`chunk_index`/`local` 由位移与掩码得出且先做宽高越界检查；`chunks_x*chunks_y` 经 `checked_mul`（`grid.rs:136-138`）；`chunk_index as u32` 仅理论超大世界（无法实际分配）才截断；`27*threshold` 在 `u64` 中；`bytes*100` 仅内存显示。

### 6.2 测试覆盖质量
- **正/反/边界**：布局、偏移、零填充、`size_of`/`align_of`；合法 `write_cell` 往返与 12 列一致性；每个 setter 都 bump revision＋置 dirty＋置 active（`every_setter_bumps_revision_and_marks_dirty`，`chunk.rs:749-784`）；非法值（biome 26、resource 16、FRESH 无水、FRESH|BRACKISH、SPARE、flow、stage 16、保留码 3）逐项返回正确错误且**不修改、不 bump revision/active/dirty**（`chunk.rs:787-833`）；边界坐标（0/31/32/63/127/越界）、单块 32×32、非 32 倍数尺寸拒绝；`elev` 极值增量维护含多格同极值（`chunk.rs:904-948`）；dirty 位精确到 bit 0/63/64/1023（`chunk.rs:950-974`）；活跃集内部 9/角 4/边 4/`wake_all` 全图/空集 0（`grid.rs:837-915`）；`EcoLayer` 懒分配/写 0 不分配/`aux` 第三字节懒分配/回收/非 64 倍数退化维度（`eco.rs:468-638`）；`ElemKind` 连续唯一；`MemoryStats` 三档精确值＋Display（`grid.rs:699-762`）；`error` Display 与 `std::error::Error`。
- **确定性**：`identical_edit_sequences_are_deterministic`（`grid.rs:986-999`）、`identical_edit_sequences_produce_equal_layers`（`eco.rs:641-661`）、遍历全序验证（`grid.rs:941-983`、集成 `:238-264`）、独立网格 chunks 相等（集成 `:256-263`）——均为**固定向量/固定序列**。
- **缺失（P1-2）**：无属性测试（proptest/quickcheck 或 std-only 伪随机性质测试）、无随机种子测试；R0 `C-01/INV-03`（`CONTRACTS-R0.md:153`）明确“验证方式：调试断言＋**属性测试**”；`IMPLEMENTATION_PHASE_PLAN.md:20` I1 验收写“单测/**属性测试**/确定性回归”；`TESTING.md:27` 列 T1 属性测试族。当前仅有固定用例，无法覆盖随机写序列下 `validate_all()==Ok`、dirty 位与写集一致、活跃集等于暴力 3×3 膨胀、revision 增量等性质。
- 另：未在 release 构建下跑测试（`cargo test --release` 未要求；debug_assert 剥离后行为由数组边界检查兜底，无实质差异）；无计数分配器断言（GATE-07 本身 `[待实测]`，非本任务阻断项）。

---

## 7. 文档/报告诚实度与可合并性（检查项 7 + 8）— **PASS（附小项）**

### 7.1 `docs/I1_WBWORLD_REPORT.md` 诚实度
- **诚实之处**：§0 如实声明未改 `wb_core/wb_api/根 Cargo.toml/docs/CI`（`git show --stat 9f9c76d` 证实仅 10 文件）；§7.1 门禁与测试数（56）经复核一致（`I1_WBWORLD_REPORT.md:168-174`）；§7.2 内存打印与实测一致（`:178-185`）；§7.3 声明“数字仅为本实现基准，不是验收阈值（DR-06）”（`:199`）；§8 主动说明与任务书“64×64 块”的差异并给出契约依据（`:203`）——结论正确；§9 列出 9 项 open（`wb_api` 切换、`Burns`、`ElemLayer`/元素物理、`TerritoryChunk`、存档段 18/`world_hash`、生成/气候/编辑事务、并行/dirty 传播、`EcoLayer` 生命周期、`missing_docs` 收紧），均属实且未声称已实现未验证内容；§2.3 注明 `river_class` 用 `u64` 防溢出（`:75`）。
- **小项/不精确**：
  - §7.3 “3 次运行中位数”与提交 example 的 5/7/5/7 采样不一致（P2-6）。
  - §0 称 `wb_core::sys::SystemId` “64 个十六进制编号”（`:9`），而 R0 v0.2 §2.2 总表为 **74 行**（核心 73＋Mod 区间 1，`CONTRACTS-R0.md:269`）；属对他人任务的转述笔误（不涉 wb_world 代码）。
  - §6 不变量表对 `INV-04/06/07/08` 的覆盖表述偏乐观（未标“部分/延后”；`INV-04` 未提 `set_water` 旁路；`INV-06` 未提“allocated 全零块 vs 未分配哈希等价”待处理；`INV-08` 未提元素层仅桩）（P2-8）。
  - 未提及实现把主容器命名为 `WorldGrid` 而 R0/ARCHITECTURE 称 `WorldMap`（P2-3），以及 `C-01/K-05` owner 模块路径 `wb_world::terrain` vs `wb_world::chunk`（P2-2）。
  - 提交信息 `impl(I1): ...` 不符合 DEV_STANDARDS §9 Conventional Commits（type 应为 `feat`/`fix` 等；正文仅 Co-Authored-By，缺中文“为什么/怎么做/验证证据”）（P2-10）。

### 7.2 可合并性 / 并行分支冲突风险
- i1-wbworld 改动路径（`git diff main..feat/i1-wbworld --name-only`）：仅 `crates/wb_world/{Cargo.toml? 未改,src/{lib,terrain,chunk,grid,eco,elem,error}.rs,tests/terrain_contract.rs,examples/bench_terrain.rs}` 与 `docs/I1_WBWORLD_REPORT.md`；**未改**根 `Cargo.toml`/`Cargo.lock`/`.github/workflows/ci.yml`/`rust-toolchain.toml`/`crates/wb_core/**`/`crates/wb_api/**`。
- 并行分支现状（`game` 仓库 worktree 只读检查，均为基于 `main` 393da1a 的未提交工作区改动）：
  - `fix/i0-contract`（worktree `fix-i0-contract`）：M `.github/workflows/ci.yml`、`Cargo.toml`、`Cargo.lock`、`rust-toolchain.toml`、`crates/wb_core/src/{error,fixed,lib,math,slotmap}.rs`；?? `crates/wb_core/tests/`、`crates/wb_mod/`、`crates/wb_narrative/`、`crates/wb_net/`。
  - `feat/i1-wbapi`（worktree `i1-wbapi`）：M `crates/wb_core/src/{hash,ids,lib,rng,sys}.rs`；?? `crates/wb_api/src/{content,ids,power,view}.rs`。
  - `feat/i2-wbdata`（worktree `i2-wbdata`）：M `crates/wb_data/Cargo.toml`；?? `crates/wb_data/{data/,src/{dsl,hash,q12,schema}}`。
  - `feat/i3-wbsim`（worktree `i3-wbsim`）：当前无改动。
- **文件冲突结论**：与 `fix/i0-contract`、`feat/i1-wbapi`、`feat/i2-wbdata`、`feat/i3-wbsim` 在**文件路径上零重叠**（无同一文件双方修改）。风险提示：① `fix/i0-contract` 将改根 `Cargo.toml`/workspace lints/CI；i1-wbworld 合入后需在合并后的 main 重跑 fmt/clippy/test（其 crate `[lints] workspace = true` 可能继承新 lints，如把 `missing_docs` 收紧为 `deny`——本 crate pub item 已全部文档化，预期仍过）；② `fix/i0-contract` 与 `feat/i1-wbapi` 同时修改 `crates/wb_core/src/lib.rs`（两者之间风险，非 wb_world）；③ `wb_world` 目前未依赖 `wb_api`/`wb_core::sys`，`feat/i1-wbapi` 合并后本 crate 无需立即改动（open #1 已注）；④ `docs/` 下无其他分支新增 `docs/I1_WBWORLD_REPORT.md` 同名文件，无冲突。
- **合并建议**：可先合并 `i1-wbworld`（或 rebase 到 `fix/i0-contract` 合入后的 main 重跑门禁）；P1-1/P1-2 可合入后立即修补（小改动、不涉结构）或由主进程登记到后续任务书（INV-04 由 I3 编辑事务/水文任务处理；属性测试作为 I1 收尾补丁）。

---

## 8. 问题清单（P0×0 / P1×2 / P2×10）

### P0（阻断）— 0 条
无。

### P1（应在合入后立即修复 / 收尾补丁）

**P1-1　`set_water` 可绕过 `C-01/INV-04`（`FRESH ⇒ water>0`）产生非法格，且无事务兜底**
- 文件:行：`crates/wb_world/src/chunk.rs:378-384`（`Chunk::set_water`）、`crates/wb_world/src/grid.rs:340-344`（`WorldGrid::set_water`）、`crates/wb_world/src/grid.rs:1002-1016`（测试把该行为定为“事务中间态”）、`docs/I1_WBWORLD_REPORT.md:157`（INV-04 行未提此旁路）。
- 问题：先 `set_water(...,>0)` → `set_flag(...,Flag::Fresh,true)` → `set_water(...,0)` 后，世界停留在 `flags.FRESH=1, water=0` 的非法状态，`validate_all()` 才报 `FreshWithoutWater`；当前没有 `WorldMap::edit` 事务/回滚 API，任何调用方漏清 `FRESH` 都会把非法状态带入后续系统与（未来）存档/哈希。`set_flags` 只校验写入瞬间的 `water`，反方向未校验。
- 修法（任选其一，建议 A）：A. `Chunk::set_water` 在 `water==0 && (flags & FLAG_FRESH)!=0` 时自动清 `FLAG_FRESH`（同一 `touch` 内完成，文档写明“抽干/填海会清淡水标志”）；B. 让 `set_water` 返回 `Result` 并在该情形返回 `Err(WorldError::FreshWithoutWater)`（`WorldGrid::set_water` 透传），由调用方先清 `FRESH`；C. 保持现状但新增显式事务入口（如 `edit` 批量写 + commit 时校验），并在 `set_water` 文档醒目标注前置条件。无论哪种，补正/反测试（含 `set_water(0)` 后 `validate_all()==Ok` 或返回错误、状态不变）并更新报告 §6 的 INV-04 行与 open 清单。

**P1-2　缺属性测试与随机种子测试（R0 `INV-03` 验证方式 / I1 验收明列）**
- 文件:行：`crates/wb_world/tests/terrain_contract.rs:1-264`（仅 8 条固定向量集成测试）、`crates/wb_world/src/{terrain,chunk,grid,eco,elem}.rs` 各 `mod tests`（全为固定值/固定序列）；依据 `synthesis/blueprint/CONTRACTS-R0.md:153`（“调试断言＋属性测试”）、`synthesis/blueprint/IMPLEMENTATION_PHASE_PLAN.md:20`（I1 验收“单测/属性测试/确定性回归”）、`game/docs/TESTING.md:27,41,95`（T1 属性测试族、命名 `proptest_<对象>_<性质>`）。
- 问题：未覆盖“任意合法/非法编辑序列下”的性质：随机 `set_*`/`write_cell` 调用后 `validate_all()==Ok`（对合法输入）且回读等于最后写入值；dirty 位集合精确等于被写局部下标集合；`revision` 等于成功写入次数；`refresh_active()` 结果等于对种子集合做 3×3 膨胀的暴力结果且严格升序；`reclaim_zero_blocks()` 后 `allocated_blocks()` 等于非零块数；`river_class` 随 `level` 单调不减且阈值边界正确；随机 `TerrainBase`（含保留码、非法 flags/flow）经 `validate` 的结果与手工判定一致。
- 修法：遵守零第三方依赖，在 `crates/wb_world/tests/property.rs` 用固定种子 xorshift/splitmix64（std-only）生成 ≥10,000 条随机操作序列与随机 `TerrainBase` 字节，写上述性质测试（失败时打印种子与操作序列，满足 TESTING §失败可复现）；若主进程允许 dev-dependency，则按 TESTING T1 用 `proptest` 并在 `--features proptest` 门控。另建议把 `tests/terrain_contract.rs` 的固定测试保留为回归，不替代属性测试。

### P2（记录 / 后续清理）

**P2-1　公开按 `local` 索引的方法缺 `# Panics` 文档/显式边界断言**
- 文件:行：`crates/wb_world/src/chunk.rs:341-535`（`set_biome/set_resource/set_elev/set_water/set_moist/set_temp/set_veg/set_tree/set_flags/set_flag/set_flow/set_fire/set_ice/set_stage/set_owner/write_cell` 直接索引 `[T;1024]`，`local>=1024` 在 release/debug 均 panic，但无 `# Panics`；`set_flags` 在 `:425` 先索引 `water[local]`，且部分 setter 无 `debug_assert`）、`eco.rs:82-138`（`grazed_at/recover_at/aux_at/set_grazed_at/set_recover_at/set_aux_at/clear_aux_at`）、`elem.rs:178-194, 228-231`（`kind_at/aux_at/temp_cx10_at/is_moved`）、`eco.rs:321-331`（私有 `ensure_block` 的 `unreachable!` 未写 `// invariant:`/`# Panics`）。
- 问题：DEV_STANDARDS §3.5 要求“# Panics（如有断言/索引）”，§6 要求 `panic!/unreachable!` 仅用于编程错误并写 `# Panics` 文档；`Chunk`/`EcoDynamic`/`ElemChunk` 均为 `pub` 再导出类型，误传 `local` 会 panic 而非 `Err`。
- 修法：为上述所有方法加 `debug_assert!(local < CELLS)` 与 `# Panics` 文档（说明“`local >= 1024/4096` 时 panic；调用方应使用 `WorldGrid` 坐标入口或先校验”）；或把 `Chunk` 这些 setter 改为返回 `Err(OutOfBounds)`（签名变更需评估调用方）。`ensure_block` 改为 `if let Some(b) = ... else { unreachable!() }` 并加 `// invariant: 上一分支保证 Some`。

**P2-2　`C-01/K-05` 唯一 owner 模块路径不一致（`wb_world::terrain` vs `wb_world::chunk`）**
- 文件:行：`crates/wb_world/src/terrain.rs:273-307, 536-657`（`TerrainBase`/`TERRAIN_FIELDS` 定义）、`crates/wb_world/src/chunk.rs:22-26`（仅 `use crate::terrain::...`，无 `pub use`）、`crates/wb_world/src/lib.rs:75-92`（从 `terrain` 再导出到根）；依据 `CONTRACTS-R0.md:21,32`（“权威范围：`wb_world::chunk` 的每格字段…”“热层字段只在 `wb_world::chunk` 定义一次”）。
- 问题：R0 把热层字段 owner 路径写为 `wb_world::chunk`，实现拆成 `wb_world::terrain`（定义）＋`wb_world::chunk`（存储）；下游按 R0 路径引用 `wb_world::chunk::TerrainBase` 会找不到（根再导出 `wb_world::TerrainBase` 可用）。
- 修法（择一）：在 `chunk.rs` 顶部 `pub use crate::terrain::{TerrainBase, TERRAIN_FIELDS, FieldDef, ...}` 使两路径均可用；或把定义迁移到 `chunk.rs`；或在报告 §8 与 R0 变更流程登记“owner 模块为 `wb_world::terrain`（crate 内唯一）”。建议前两者之一，成本极低。

**P2-3　主容器命名 `WorldGrid` 与 R0/ARCHITECTURE 的 `WorldMap` 不一致**
- 文件:行：`crates/wb_world/src/grid.rs:98-109`（`pub struct WorldGrid`）、`crates/wb_world/src/lib.rs:85`；依据 `CONTRACTS-R0.md:63,125,136,204,263,471`（`WorldMap::edit`、`WorldMap.river_flow`）、`game/docs/ARCHITECTURE.md:95`（`wb_world` 职责：`WorldMap`/`Chunk`）。
- 问题：R0 跨章契约与 ARCHITECTURE 均以 `WorldMap` 指代世界容器及 `WorldMap::edit`；实现引入新名 `WorldGrid` 且报告未说明；后续 `wb_sim`/`wb_save`（`C-03/CRATE-05/09/10`）若按契约写 `WorldMap` 将不匹配。
- 修法：在 I3/I4 依赖前统一——建议 `pub type WorldMap = WorldGrid;`（或直接改名 `WorldMap`）并在报告 §8 登记；若坚持 `WorldGrid`，需走 R0 变更流程或由主进程裁决后同步 ARCHITECTURE 与各章。

**P2-4　`EcoDynamic`/`EcoBlock` 尺寸断言过松，未钉死 8200/8208**
- 文件:行：`crates/wb_world/src/eco.rs:42-44`（`>=8192 && <=8208`）、`eco.rs:451-466`（测试 `<= size+16`）、`tests/terrain_contract.rs:175-176`；报告 `docs/I1_WBWORLD_REPORT.md:140` 写精确 8200/8208。
- 问题：布局若因字段增删变化到 8201–8208 仍通过测试，与报告精确值不符；`EcoBlock` 未公开/精确断言（本审校独立推算 8208，测试只保 ≤8216）。
- 修法：在测试/编译期断言 `size_of::<EcoDynamic>() == 2*4096 + size_of::<Option<Box<[u8;4096]>>>()`（64 位下 == 8200）与 `size_of::<EcoBlock>() == 8208`（可在 `eco.rs` 加 `const _: () = assert!(...)` 或 `#[cfg(target_pointer_width = "64")]` 精确断言）；同步报告措辞。

**P2-5　`MemoryStats` 漏计 `EcoLayer` 槽位 Vec 及结构开销，“total/actual” 口径不完整**
- 文件:行：`crates/wb_world/src/grid.rs:193-206`（`memory_bytes` 未含 `self.eco.blocks` 槽位数组 256×8 B@1024²、1024×8 B@2048²，以及 `WorldGrid`/`Vec` 头）、`grid.rs:740-751`（`actual_memory_matches_estimate` 只比 `MemoryStats` 字段）、`grid.rs:57-63`（`total_bytes` 命名）、`docs/I1_WBWORLD_REPORT.md:185`。
- 问题：`MemoryStats` 自称“当前实例的内存分项/合计”，实际漏 2 KiB@1024² / 8 KiB@2048²（另每块 `Option<Box>` 指针数组恒在）与少量结构开销；值小但口径不严谨，未来存档/内存门禁（GATE-10）按此统计会有偏差。
- 修法：在 `EcoLayer` 增加 `slot_bytes()`（`blocks.capacity()*size_of::<Option<Box<EcoBlock>>>()`）并计入 `MemoryStats.eco_index_bytes`（或并入 `eco_base_bytes`），在文档/报告注明是否含 `WorldGrid` 自身；相应更新 `memory_estimate`/测试与 Display。

**P2-6　基准采样口径与报告不一致；基准缺 checksum 断言**
- 文件:行：`crates/wb_world/examples/bench_terrain.rs:11-14`（固定 5/7/5/7 次采样，只打印中位数）、`:58-65`（checksum 仅 `black_box` 打印未断言）、`:50,122`（revision 打印）；`docs/I1_WBWORLD_REPORT.md:187-197`（“3 次运行中位数”＋ 3 个原始样本值）。
- 问题：按提交的 example 无法复现报告列出的 3 样本序列；基准没有正确性守卫，若未来优化把遍历/写入测错路径不会被发现（TESTING.md §基准“每个基准附正确性校验”）。
- 修法：用提交版 example 重跑 3 次（每次内部 5/7/5/7 采样），在报告中如实写“每次运行取中位数，3 次运行取中位”并更新数值/样本；在 example 中加 `assert_eq!(checksum, expected_checksum(size))`（如 `n*(n-1)/2`）与 `assert_eq!(active_full, chunk_count)`、`assert_eq!(chunk0_revision, WRITE_RUNS*1024)`，失败则非零退出。另可把基准迁至未来 `wb_headless bench`。

**P2-7　`ChunkMeta` 存在 2 B 隐式填充（偏移 22..24），未来序列化/哈希需显式化**
- 文件:行：`crates/wb_world/src/chunk.rs:213-227`（`active` 20、`dirty_any` 21、`dirty` 对齐到 24，中间 22..24 为编译器隐式 padding；`#[derive(Clone, Copy, PartialEq, Eq, Debug)]`）。
- 问题：`PartialEq`/`Debug` 不比较 padding，目前无影响；但 DEV_STANDARDS §4.5 禁止 memcpy 结构体，若未来有人对 `ChunkMeta` 按字节哈希/直接写段会包含未初始化字节，破坏 L1 确定性。
- 修法：显式加入 `_pad: [u8; 2]`（`ChunkMeta::new()` 置零）并断言 `offset_of!(dirty)==24` 不变；或在文档/存档任务强制逐字段（小端）序列化并加注释。加入显式字段后 `PartialEq` 也把 padding 纳入，更安全。

**P2-8　报告 §6 对 INV 覆盖的表述偏乐观 + §0 `SystemId` 行数笔误 + `world_hash` 全零块规范化未定**
- 文件:行：`docs/I1_WBWORLD_REPORT.md:152-162`（INV 表：INV-04 未提 `set_water` 旁路；INV-06/07/08 未标“部分”，元素层仅桩、存档/哈希未实现）、`:9`（“64 个十六进制编号” vs R0 `CONTRACTS-R0.md:269` 共 74 行：核心 73＋Mod 1）、`:212`（open #5 建议哈希“已分配 `EcoLayer` 块”）。
- 问题：① 报告作为验收证据应如实分级（PASS/PARTIAL/OPEN），当前容易让读者以为 INV-04/06/07/08 已全闭合；② `SystemId` 数量笔误；③ 与 INBOX 已登记问题（`perf-sync-v02` 条目：“稀疏暖层全零≡未分配与 world_hash 不等价”）一致：实现中 `EcoLayer` 存在“已分配但全零”状态（写 0 不释放，直到 `reclaim_zero_blocks`），若 `world_hash`/存档按“已分配块”覆盖，则与未分配（全零）不等价，违反 `C-01/INV-06`“未分配等价于全零”。
- 修法：报告 §6 逐行加“完整/部分/延后”与对应 open 编号；§0 改“74 行（R0 v0.2 §2.2）”；open #5 明确“`world_hash`/存档前必须先 `reclaim_zero_blocks()`，或哈希时统一跳过全零块并记录 allocated 位（须与 R0/12 章口径一致），并补 `allocated-zero ≡ unallocated` 的等价/往返测试”，与 INBOX 已有冲突条目合并跟踪。

**P2-9　`WorldGrid` 缺可写块入口（`set_last_tick` 不可达）与 `clear_dirty` 命名歧义**
- 文件:行：`crates/wb_world/src/grid.rs:240-257`（只有 `chunks()`/`chunk()`/`chunk_at()` 不可变访问，无 `chunk_mut`/`set_last_tick`）、`chunk.rs:579-583`（`set_last_tick` 仅能对独立 `Chunk` 调用）、`grid.rs:581-585`（`clear_dirty` 只清热层块）、`eco.rs:402-408`（`EcoLayer::clear_dirty` 独立）、报告 `I1_WBWORLD_REPORT.md:214`（open #7 仅提并行写口）。
- 问题：`last_tick` 是报告 §3.2 列出的元数据，但 `WorldGrid` 用户无法更新它；`WorldGrid::clear_dirty` 与 `EcoLayer::clear_dirty` 同名不同范围，易漏清生态 dirty。
- 修法：增加 `WorldGrid::set_chunk_last_tick(cx,cy,tick) -> Result<(), WorldError>`（或带校验的 `chunk_mut(cx,cy) -> Option<&mut Chunk>`，注意保持 revision/dirty 记账；并行写口随 I3 设计）；在 `WorldGrid::clear_dirty` 文档与报告明确“仅热层块；生态层需 `eco_mut().clear_dirty()`”，或提供 `clear_all_dirty()`。

**P2-10　提交信息不符合 Conventional Commits；`TERRAIN_FIELDS.writer` 文本与 `river_class` 偏差未登记**
- 文件:行：commit `9f9c76d` 标题 `impl(I1): ...`（`DEV_STANDARDS.md:239-240` 要求 `feat|fix|docs|test|refactor|perf|build|ci|chore|revert` 及中文正文“为什么/怎么做/验证证据”）；`crates/wb_world/src/terrain.rs:240-258`（`1u64` vs R0 `1u32` 字面）与 `terrain.rs:545-655`（`writer` 英文缩写与 R0 `:63-74` 原文不完全一致）。
- 问题：提交类型非规范（沿用 I0 `impl(I0)` 风格）；`writer` 列为元信息偏差；`river_class` 的 `u64` 是有益防溢出改进，但 R0 仍写 `1u32`，后续对拍/代码生成工具若照 R0 字面实现，在 `gen_t > 159,072,471` 时会出现 `u32` 溢出差异。
- 修法：后续提交按 Conventional Commits（如 `feat(wb_world): ...`）并在正文附测试/基准证据；本提交可由主进程合并时按需改写/记录；建议把 `river_class` 的 u64 口径回写 R0 `C-01/H-10A`（v0.3 变更）或由主进程在契约备注登记；`writer` 文本可对齐 R0 原文或把该列标注为“摘要”。

---

## 9. 复核命令与输出摘要

环境：`export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' CARGO_TARGET_DIR='E:\rust\target-review-wbworld'`；worktree `E:/新worldbox项目调查/game-worktrees/i1-wbworld`。全程只读，复核后 `git status --short` 为空。

1. `rustc --version && cargo --version` → `rustc 1.100.1 (20ddd0171 2026-11-25)` / `cargo 1.100.1 (3acc79c0f 2026-11-05)`。
2. `cargo fmt --all -- --check` → 退出码 0（无输出）。
3. `cargo clippy --workspace --all-targets -- -D warnings` → `Finished dev profile ... in 1.54s`，退出码 0，0 warning。
4. `cargo test --workspace` → 退出码 0；`wb_world`：47 passed（lib 单测）＋8 passed（`tests/terrain_contract.rs`）＋1 passed（doctest `lib.rs:47`）＝**56**，0 failed；`wb_core`：87 passed＋4 doctests passed；其余占位 crate 0。
5. `cargo test -p wb_core` → `87 passed`＋`4 passed`（与报告 §7.1 一致）。
6. `cargo tree -p wb_world` →
   ```
   wb_world v0.1.0 (.../crates/wb_world)
   └── wb_core v0.1.0 (.../crates/wb_core)
   ```
   （零第三方依赖；`Cargo.lock` 未改。）
7. `cargo build --release -p wb_world --example bench_terrain` → 2.21s；运行 3 次输出摘要：
   - RUN1：1024² `alloc=5.135 write=2.453 (2.34 ns/格) chunk_major=1.137 row_major=1.459 refresh_full=0.015 refresh_empty=0.001 checksum=549755289600 rev=5120`；2048² `alloc=20.787 write=6.801 chunk_major=3.107 row_major=6.189 refresh_full=0.048 refresh_empty=0.025 checksum=8796090925056 rev=5120`。
   - RUN2：1024² `alloc=5.517 write=1.697 chunk_major=0.798 row_major=2.550 refresh_full=0.012 refresh_empty=0.001`；2048² `alloc=21.356 write=7.002 chunk_major=3.356 row_major=6.682 refresh_full=0.049 refresh_empty=0.025`。
   - RUN3：1024² `alloc=5.837 write=1.967 chunk_major=1.373 row_major=2.721 refresh_full=0.013 refresh_empty=0.001`；2048² `alloc=20.233 write=6.903 chunk_major=2.863 row_major=6.519 refresh_full=0.049 refresh_empty=0.027`。
   - 内存打印（3 次一致）：1024² `chunks=1024 hot=16.00 MiB meta=152.0 KiB active=8.1 KiB eco_base=0 B eco_aux=0 B eco_blocks=0 total=16.15 MiB`；2048² `chunks=4096 hot=64.00 MiB meta=608.0 KiB active=32.5 KiB ... total=64.62 MiB`。
8. 独立尺寸/内存复核（临时程序 `E:/rust/tmp-review-wbworld/size_check.rs`，链接构建产物 `libwb_world-*.rlib`）：
   ```
   TerrainBase size=16 align=4
   ChunkHot size=16384 align=4
   ChunkMeta size=152 align=8
   Chunk size=16536 align=8
   EcoDynamic size=8200 align=8
   ElemChunk size=4096 align=2
   ElemMoved size=128 align=8
   grid mem: chunks=1024 hot=16.00 MiB meta=152.0 KiB active=8.1 KiB eco_base=0 B eco_aux=0 B eco_blocks=0 total=16.15 MiB
   MemoryStats { chunk_count: 1024, hot_bytes: 16777216, meta_bytes: 155648, active_bytes: 8320, eco_base_bytes: 0, eco_aux_bytes: 0, eco_allocated_blocks: 0 }
   hot=16777216 meta=155648 active=8320 total=16941184
   ```
   （`16,941,184 B` 与 16.15 MiB 打印吻合；`ChunkMeta` 152 B ≤ 156 B 预算；`EcoBlock` 布局推算 8208。）
9. 静态扫描（`crates/wb_world/src`）：`unsafe` 仅 `lib.rs:66 #![forbid(unsafe_code)]`；无 `HashMap/HashSet/f32/f64/Instant/SystemTime`；库路径无 `unwrap()/expect()/panic!`（仅 `Option::unwrap_or` 2 处与 `eco.rs:329 unreachable!`）；无 `#[allow(...)]`。
10. 分支/范围核对：`git show --stat 9f9c76d` → 10 文件（`crates/wb_world/{examples/bench_terrain.rs,src/{chunk,eco,elem,error,grid,lib,terrain}.rs,tests/terrain_contract.rs}`、`docs/I1_WBWORLD_REPORT.md`），+4786/−10；`git diff main..feat/i1-wbworld --name-only` 同上；`git branch -a`：`main 393da1a`，`feat/i1-wbworld 9f9c76d`，`fix/i0-contract`/`feat/i1-wbapi`/`feat/i2-wbdata`/`feat/i3-wbsim` 均在 `393da1a`（并行 worktree 有未提交改动，见 §7.2）。

---

## 10. 复验（d795002，父 9f9c76d）

> 复验对象：worktree `E:/新worldbox项目调查/game-worktrees/i1-wbworld` 分支 `feat/i1-wbworld`，commit `d795002`（`fix(wb_world): close I1 review P1s and P2 cleanups (FRESH sync, property tests, WorldMap naming)`）；`git show --stat d795002` / `git diff 9f9c76d..d795002`：10 文件 / +1495 −176，仅 `crates/wb_world/**`（src 6、tests 2、examples 1）＋ `docs/I1_WBWORLD_REPORT.md`；未改根 `Cargo.toml`/`Cargo.lock`/`wb_core`/`wb_api`/CI。只读复验，复核后 `git status --short` 为空，未改代码。

**复验结论：通过（Pass）**；原 P1×2 全部闭合，原 P2×10 均已处置（闭合或登记为 open），未发现新引入的回归、P0/P1；门禁全绿。注：修复方把原 P2-2（`C-01/K-05` owner 模块路径）与原 P2-3（`WorldMap` 命名）合并记作“P1-3”，编号口径差异，不影响闭合判定。

### 10.1 P1 闭合核验

| 原编号 | 修复声明 | 复核结果 | 证据（文件:行） |
|---|---|---|---|
| **P1-1** `set_water(0)` 绕过 `INV-04` | 同一次写入内自动清 `FLAG_FRESH`，`write_cell` 仍拒绝非法格 | **闭合**。`Chunk::set_water` 在 `water == 0 && (flags & FLAG_FRESH)!=0` 时清 `FLAG_FRESH`（保留 `SNOW`/`BRACKISH` 等、只 `touch` 一次、`water>0` 不自动置 `FRESH`）；`WorldMap::set_water` 透传；`write_cell(FRESH, water=0)` 仍 `Err(FreshWithoutWater)` 且不变更状态；新增 3 组固定测试＋属性测试随机序列全程 `validate_all()==Ok` | `chunk.rs:410-427`（doc `:410-417`，清位 `:421-423`）、`grid.rs:358-366`、`chunk.rs:1078`、`grid.rs:1069`、`tests/terrain_contract.rs:275`、`tests/property.rs:212` |
| **P1-2** 缺属性/随机种子测试 | 新增 `tests/property.rs` 5 项 `proptest_*`（std-only SplitMix64） | **闭合**。5 项测试实质有效：随机格 vs 独立 oracle 校验 `validate`/`write_cell`（20,000 格，含非法/保留码/边界）；30,000 随机编辑操作维护模型（逐格状态、dirty 位、`revision`、`min/max_elev`、`validate_all`、活跃集 3×3 膨胀与升序，覆盖 `set_water(0)` 清 `FRESH`、越界错误、`wake_chunk`、`clear_dirty`）；9,000 活跃集交错操作 vs 暴力膨胀；6,000 `river_class` 抽样＋单调性＋`gen_t=u32::MAX` 极端值；30,000 生态操作 vs 稠密 oracle（懒分配、`aux`、`reclaim_zero_blocks`、`base_bytes==8208×n`、`slot_bytes`）。失败信息带 `seed`/`op`；零新增依赖；运行 0.16 s | `tests/property.rs:153,212,556,644,714`（共 843 行） |
| （原 P2-2/P2-3，修复方记 P1-3）命名与模块路径 | `WorldGrid`→`WorldMap` 主名＋别名；`chunk` 再导出 | **闭合**。`pub struct WorldMap`＋`pub type WorldGrid = WorldMap;`，根同时导出两者；`wb_world::chunk` `pub use crate::terrain::{TerrainBase, TERRAIN_FIELDS, FireState, Flag, ...}`，契约路径 `wb_world::chunk::TerrainBase` 可用且与根/terrain 为同一类型；全 workspace 无其它 crate 引用受影响 | `grid.rs:107,121`、`chunk.rs:23-32`、`lib.rs:86`、`grid.rs:1101`、`tests/terrain_contract.rs:303` |

### 10.2 P2 处置抽核

- P2-1：`Chunk` 全部 `set_*`/`write_cell`/`is_cell_dirty`、`EcoDynamic::*_at`、`ElemChunk::*_at`、`ElemMoved::is_moved` 均补 `# Panics` 与 `debug_assert!`（如 `chunk.rs:357-359,421-427,479-481,520-522,561-563`；`eco.rs:87-91` 等；`elem.rs:177-181` 等）；`ensure_block` 补 `// invariant:`（`eco.rs:357-363`）。
- P2-2/P2-3：见 10.1 第三行。
- P2-4：`EcoDynamic` 编译期精确断言（`== 2×4096 + size_of::<Option<Box<[u8;4096]>>>()`，64 位 `== 8200`）与 `EcoBlock == 8208`（`eco.rs:42-50`）；单元/集成测试同步收紧。
- P2-5：新增 `EcoLayer::slot_bytes()`（`eco.rs:463-468`）与 `MemoryStats.eco_index_bytes`（`grid.rs:54`），计入 `total_bytes`/`Display`/`memory_estimate`/`memory_bytes`；1024² 2 KiB、2048² 8 KiB；`total_bytes` 文档注明不含 `WorldMap` 结构体与 `Vec` 头（`grid.rs:59-63`）；实测打印 `eco_index=2.0/8.0 KiB total=16.15/64.63 MiB`（精确和 16,943,232 / 67,772,928 B，与报告 §7.2 一致）。
- P2-6：`bench_terrain.rs` 增加 checksum（两种遍历）、`chunk0.revision==5×1024`、`active_full==chunk_count`、`active_empty==0`、`hot_bytes==cells×16`、`meta_bytes==chunks×152` 断言（`examples/bench_terrain.rs:102-132`）；报告 §7.3 重写为“每次运行内部 5/5/7/7 采样取中位、3 次独立运行取中位”并给出新数值，与复验一致（复验 1 次：1024² alloc 3.169 ms / write 1.780 ms / chunk_major 0.586 ms / row_major 2.401 ms / refresh 0.012 & 0.001 ms；2048² 12.287 / 6.956 / 2.960 / 7.037 / 0.048 & 0.023 ms；checksum 与 revision 断言全过，退出码 0）。
- P2-7：`ChunkMeta` 新增 `_pad: [u8; 2]`（偏移 22..24、零初始化），8 字段偏移编译期断言（`chunk.rs:222-243,254`），测试 `chunk_meta_has_explicit_zero_padding`（`chunk.rs:1116`）。
- P2-8：报告 §6 逐行标注“完整/部分/延后”及 open 编号（`I1_WBWORLD_REPORT.md:169-174`）；§0 改为“74 行（核心 73＋Mod 1）”（`:10`）；open #5 明确 `world_hash`/存档前 `reclaim_zero_blocks()` 或统一跳过全零块并补等价往返测试（`:257`）。
- P2-9：新增 `WorldMap::set_chunk_last_tick`（`grid.rs:524`，越界 `Err(OutOfBounds)`，测试 `grid.rs:1114`）与 `WorldMap::clear_all_dirty`（`grid.rs:627`），`clear_dirty` 文档注明仅热层（`grid.rs:614-626`）。
- P2-10：提交改用 `fix(wb_world): ...`＋中文正文（为什么/怎么做/验证）；`TERRAIN_FIELDS.writer` 对齐 R0 原文（`terrain.rs:551-670`）；`river_class` u64 偏差写入代码注释与报告 §2.3（`terrain.rs:244-250`、`I1_WBWORLD_REPORT.md:80`），R0 v0.3 回写仍为跟踪项。

### 10.3 门禁与回归检查（复验实测）

- `cargo fmt --all -- --check` → 退出码 0。
- `cargo clippy --workspace --all-targets -- -D warnings` → 退出码 0，0 warning（`Finished dev profile ... in 1.07s`）。
- `cargo test --workspace` → 退出码 0；`wb_world` **67 测试**：51 单测＋10 集成（`terrain_contract.rs`）＋5 属性（`property.rs`，0.16 s）＋1 doctest；`wb_core` 87＋4 doctest；其余占位 crate 0；0 failed。修复提交说明中的“67 测试（51+10+5+1）”属实。
- `cargo build --release -p wb_world --example bench_terrain` → 成功；运行退出码 0（内置断言全过，见 10.2 P2-6）。
- 回归检查：`WorldGrid` 别名仍在根导出；工作区其它 crate 无 `WorldGrid` 引用（grep 为空，工作区编译通过）；`ChunkMeta` 尺寸仍 152 B（断言通过）；`TerrainBase` 16 B、`ChunkHot` 16384 B 编译期断言未改；未新增依赖（`Cargo.lock` 未变）；`lib.rs:67 #![forbid(unsafe_code)]` 保留；库路径仍无 `unwrap/expect/panic`/浮点/`HashMap`/墙钟（新增代码仅测试与 example 用 `Instant`）。
- 残余项（均非阻断，已登记 open/跨契约跟踪）：① `fire==1 ⇔ Burns`、`ElemLayer`/元素物理、存档/`world_hash`（报告 §10 open #2/#3/#5，属后续里程碑）；② `world_hash` 对“已分配但全零”`EcoLayer` 块的规范化需 12 章/主进程裁决（与 INBOX `perf-sync-v02` 对齐）；③ `river_class` 的 u64 口径待 R0 v0.3 回写；④ `total_bytes` 不含 `WorldMap` 结构体/`Vec` 头（已文档注明）。无新增 P0/P1/P2。
