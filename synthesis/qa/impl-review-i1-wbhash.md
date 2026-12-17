# I1 实现审校报告：`wb_world::hash`（task `i1-wbhash`，commit `c063d99`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i1-wbhash`，分支 `feat/i1-wbhash`，commit `c063d99`（`impl(I1): wb_world::hash canonical world_hash, incremental StateHash, HashCadence + benches`，基线 `main b210788`）；`git diff b210788..HEAD --stat`：15 文件 / +3908 −2（`crates/wb_world/src/hash/**`、`examples/bench_hash.rs`、`results/hash_run{1,2,3}.txt`、`docs/I1_WBHASH_REPORT.md`、`eco.rs`/`elem.rs` 追加访问器、`lib.rs` 最小导出）。审校时 `main` 已推进到 `1736fc8`（含 `410b7f1` wb_world::elem 落地、`a7c7d46` wb_path、`1736fc8` wb_save）。
> 权威依据：`synthesis/blueprint/CONTRACTS-R0.md`（下称 R0）v0.3.1 §1.2–1.5（`:36-129`）、§1.7 `C-01/INV-09`（`:147-161`）、§2.2 `SYS-0086 HASH`（`:253`）、§2.4 `C-02/HASH-01`（`:436-456`）、§3.4 `C-03/SAVE-10/16/18/FOOTER`（`:606,612-619`）、`C-03/TYPE-17`（`:545`）、`C-03/CRATE-01/10`（`:470,479`）、§4.4 `GATE-03/05/06`（`:747-750`）；草案 `从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md` §8（`:463-503`）；`synthesis/blueprint/SHARED_CONTEXT.md` §11 M-08-2；`synthesis/blueprint/prototype-results-save.md`（基线数字 `:22-24`）。
> 审校方式：只读审查全部源码/测试/基准/报告；worktree 内独立运行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`、`cargo run --release -p wb_world --example bench_hash`（`CARGO_TARGET_DIR=E:\rust\target-review-wbhash`，未写 C 盘）；仓库**外**临时工程（`/tmp/blake3_verify`、`/tmp/wbhash_verify`、`/tmp/wbhash_merge_sim`、`E:\rust\target-review-*`）复核：① 用官方 `blake3 =1.8.9` crate 核对官方测试向量；② 用官方 crate 独立重编码并逐字节比对 `world_hash`/`world_hash_with_extras`/`chunk_world_hash`/`world_hash_chunked`/`hash_elem_layer` 五条流；③ 探针验证 `StateHashCache` 跨地图实例复用；④ 模拟与 `main 1736fc8` 的三方合并（`git merge-file`）及合并后 `wb_world` 编译/测试。**未修改 game 仓库任何文件、未做 git 写操作、未访问 `repos/`**（复核后 worktree `git status --short` 为空）。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass）。P0×0 / P1×5 / P2×12，总评 7.8/10。**

实现本身质量高、范围克制：规范化口径（逐字段 16 B、不读原始字节、`flags` 掩 `SPARE4|SPARE7`、暖层/元素层 allocated-zero ≡ 未分配、`aux` 全零 ≡ 未分配）与 R0 §1.2–1.5/`INV-09` 逐项吻合；`HashPart` 组合、`StateHash` 增量=全量（160 步随机编辑）、`HashCadence` 50/400/命令/存档/检查点与 `world_hash_period=0` 禁用、`FirstDivergence` 均有测试锁定；零外部依赖、`#![forbid(unsafe_code)]`、库代码无 `unwrap/expect/panic!/HashMap/f32/墙钟`；26 项测试实测存在且全过；报告 §8 基准表全部中位数与 3 份原始输出逐一吻合，无造假；自写 BLAKE3 经官方 `blake3 1.8.9` crate 复核与官方向量及独立字节流逐字节一致；门禁 `fmt`/`clippy -D warnings`/`cargo test --workspace` 全绿。

但作为**合入 main 的实现**有 5 条 P1 必须先处理/裁决：

1. **合并 `main 1736fc8` 不能直接 merge**：`crates/wb_world/src/lib.rs` 有 2 处冲突；`crates/wb_world/src/elem.rs` 会“无冲突标记地自动合并”出 **5 个重复定义**（`E0592` 编译失败），且 `hash/world.rs:310` 调用的 `temp_cx10_slice()` 在 main 的 `ElemChunk` 上不存在（main 叫 `temp_slice()`）。已在临时副本按建议解决并验证：`wb_world` 160 lib + 5 property + 10 terrain_contract + 4 doctest 全过、fmt/clippy 干净。
2. **`StateHashCache` 跨地图实例复用返回陈旧摘要**（探针证实：新地图同尺寸同 revision 计数但内容不同 → `cached == full` 为 `false`、`recomputed chunks = 0`），文档只写“尺寸变化自动重建”，未声明“缓存绑定单一 `WorldMap` 实例，读档/换图必须 `reset()`/重建”；对 50 tick 锁步检测是真实正确性隐患。
3. **与 main 已合并的 `wb_save` hash 子系统双口径冲突**：`wb_save::world_hash`（`crates/wb_save/src/world_hash.rs:457-476`，前缀 `WBH1‖domain‖clock‖ids‖T‖W‖R‖F`）、`state_hash_light`（`:663-683`，采样）、`HashCadence` 枚举（`:133`）、`FirstDivergence`（`:349`）、自写 `blake3`（`crates/wb_save/src/blake3.rs`，469 行）与 `wb_world::hash` 的字节流/覆盖/类型形状/域标签**全部不同**；而 `wb_world` 新增根导出 `world_hash`/`StateHash`/`HashCadence`/`FirstDivergence` 与 wb_save/wb_api 同名不同物。报告 open #3 “`wb_save` 仍为占位（I4）”（`docs/I1_WBHASH_REPORT.md:228`）在 main 上已过期。
4. **覆盖缺口（对照 R0 §1.7 / `SAVE-10` / 12 章 §8）**：`world_hash(&WorldMap)` 的 base **不含 `ElemChunk` 持久部分**（仅经 `ElemLayerPart` extras，R0 §1.7 明列 `ElemChunk` 入 `world_hash`）；`chunks_state`（`ChunkMeta.last_tick`/`SimMode`，R0 `C-03/SAVE-10` 与 12 章 §8 `:200` 明列入 `world_hash`）在 base 与 extras 约定中均未落地（只被 `HashPart` 机制理论覆盖）；`StateHash` 只覆盖热层+暖层+骨架，**不含实体/事件/元素层**（50 tick 锁步检测对这三类失步不敏感）。报告 open #2/#4 已诚实列出前两项。
5. **自写 BLAKE3 落点与验证门禁**：R0 `C-03/CRATE-01` 规定 `wb_core` 提供 `blake3` 包装，当前工作区存在两份自写标量副本（`wb_world/src/hash/blake3.rs` 404 行、`wb_save/src/blake3.rs` 469 行），均未进 `wb_core`；官方测试向量只覆盖到 4096 B（4 chunk、栈深 2），未覆盖长输入多级 Merkle，也未锁定“切换官方 crate 后摘要逐字节不变”的金值。open #1 作为过渡说明诚实，但落点偏差与双副本需登记修复（首选把零依赖标量实现上移到 `wb_core::hash` 并让两处复用，或经依赖评审后统一换官方 crate）。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 规范化与 hash 口径（R0 §1.2–1.5/INV-09/§2.4/M-08-2/12 章） | 8.0 | 编码/规范化/排除项/增量/节拍/分歧记录正确；覆盖缺口见 P1-4；`HashCadence` 形状与 12 章 §8 枚举不一致 |
| 2. BLAKE3 实现与性能 | 8.5 | 与官方 `blake3 1.8.9` 向量/独立字节流一致；基准表与原始输出吻合、结构可复现；绝对值在共享机负载下未复现（P2-8）；落点/双副本见 P1-5 |
| 3. 26 项测试质量 / 安全 / 报告诚实性 | 8.5 | 规范化、全零块、aux、派生不影响、增量=全量、分段组合、边界、节拍、分歧覆盖扎实；少量测试缺口与报告小误差见 P2 |
| 4. 与 `wb_save` 接口一致性 | 5.5 | 两套 `world_hash`/`StateHash`/`HashCadence`/`FirstDivergence`/`blake3` 均不同口径，必须主进程裁决统一（P1-3） |
| 5. 可合并性 | 6.5 | `elem.rs` 静默合出 `E0592`×5、`lib.rs` 2 冲突；按建议手工解决后验证通过；`Cargo.lock` 无冲突 |
| **总评** | **7.8 / 10** | 无 P0；解决 P1-1/P1-2 + 主进程裁决 P1-3/4/5 后可合入 |

### 问题清单（汇总）

| ID | 级别 | 项 | 位置 | 状态/建议 |
|---|---|---|---|---|
| P1-1 | P1 | 合并 main 时 `elem.rs` 自动合出 5 个重复定义（E0592）、`lib.rs` 2 处冲突、`temp_cx10_slice` 在 main 不存在 | `elem.rs:216-263`（分支） vs main `elem.rs:341-390`；`lib.rs:11-33`（`changed in both`）；`hash/world.rs:310` | 合入前先 merge main 并手工解决：保留 main 的 `ElemChunk` 方法（删除分支重复的 `kind_slice/aux_slice/set_kind_at/set_aux_at/set_temp_cx10_at`），`world.rs:310` 改 `temp_slice()`（或加 alias）；`lib.rs` 合并两处文档/模块表 |
| P1-2 | P1 | `StateHashCache` 跨 `WorldMap` 实例复用返回陈旧摘要（探针：`cached==full` = false，`recomputed=0`） | `state.rs:254-276, 347-437`（无实例身份/绑定校验）；文档 `:23-24` 仅提尺寸变化 | 明确“缓存绑定单一 `WorldMap` 实例；读档/换世界必须 `reset()` 或新建”；建议 API 提供 `rebind(&map)`（首算全量）或文档 + 集成强制约定，并补测试 |
| P1-3 | P1 | 与 main `wb_save` 的 `world_hash`/`StateHash`/`HashCadence`/`FirstDivergence`/`blake3` 双口径/同名冲突 | `wb_world/src/hash/world.rs:79-102`、`state.rs:204-233`、`cadence.rs:28-40,263-272`、`blake3.rs:284`；main `wb_save/src/world_hash.rs:457-476,492-545,663-683,133,349`、`wb_save/src/blake3.rs:253`；报告 `docs/I1_WBHASH_REPORT.md:228`（open #3 已过期） | 主进程裁决唯一口径/落点；合并顺序见 §5.4；在裁决前只把 `wb_world::hash` 当世界层原语，不改 `wb_save` 行为；更新报告 open #3 |
| P1-4 | P1 | `world_hash` base 不含 elements 与 `chunks_state`；`StateHash` 不含实体/事件/元素层 | `world.rs:72-102,121-141`（base=hot+eco）；`world.rs:232-317`（ElemLayerPart 仅 extras）；`state.rs:133-197`（叶=TerrainBase/暖层）；R0 `:161,606,545`、12 章 `:200,468-502` | R0 裁决：elements 固定段（schema v2）或固定 extras 槽（tag/序固定）；`chunks_state` `last_tick/SimMode` 以固定 `HashPart` 接入并写入契约；StateHash 扩展 parts 或明确其仅热/暖+骨架的定位并登记 |
| P1-5 | P1 | 自写 BLAKE3 有两份副本且不在 `wb_core`（R0 CRATE-01）；验证门禁不含长向量/跨实现/金值锁定 | `wb_world/src/hash/blake3.rs:1-24,284-404`；`wb_save/src/blake3.rs:1-17,253-371`；`tests.rs:229-271`（仅到 4096） | 把标量 BLAKE3 上移 `wb_core::hash`（一份实现，`wb_world`/`wb_save` 复用），或经依赖评审统一 `blake3 =1.8.9`；切换前后用官方 `test_vectors.json`（含 ≥65536 B 多级栈、任意切分增量）与金值（如 32×32/64×64 空图 `world_hash` 常量）锁定一致性 |
| P2-1 | P2 | `state.rs` 模块文档句子残破、自相矛盾 | `state.rs:27-30` | 改写为“覆盖热层每块 12 列 + 暖层每块（块内位序折叠 + 位置键）；不承诺与 `world_hash` 逐字节对应” |
| P2-2 | P2 | “32 B 摘要口径对齐 `C-03/TYPE-17`”易被误读（TYPE-17 的 `StateHash` 是三字段 `{tick, world_hash, parts}`） | 报告 `:228`；`state.rs:199-203` 已注明 | 在报告与文档统一写“32 B 摘要口径对齐 `C-03/TYPE-17` 的 `world_hash: [u8;32]`；本 `StateHash` 是内核轻量口径，不是 `wb_api::StateHash`” |
| P2-3 | P2 | 根级导出 `world_hash`/`StateHash`/`HashCadence`/`FirstDivergence` 与 `wb_save`/`wb_api` 同名，未来 glob 导入易歧义 | `lib.rs:90-96`（worktree） | 裁决前可考虑在 `wb_world` 根只导出 `world_hash_core`/`WorldStateHash` 等避免同名（或明确由 `wb_save` 独占对外名） |
| P2-4 | P2 | `by * blocks_x + bx` 在 `u32` 上计算（overflow-checks=true 的 release 极端维度理论 panic） | `world.rs:159`；对照 `eco.rs:306,325` 用 `usize` | 改成 `usize` 乘法（低成本一致性清理）；实际维度不可达，仅卫生 |
| P2-5 | P2 | `HashPart` extras 的顺序/标签由调用方决定，无规范段序表/重复 tag 检查；不同调用端可能算出不同 `world_hash` | `world.rs:64-102`；报告 `:83` | 固定 canonical 段序（常量表或 `WorldParts` 结构固定顺序）；文档写明 tag 唯一性与禁止重复；集成时只允许一个组装入口 |
| P2-6 | P2 | 测试缺口：非方形世界（64×32 vs 32×64）；BLAKE3 向量仅到 4096；12 字段敏感性测试对 `validate` 失败静默 `continue` 未断言实际执行数；缓存跨实例复用 | `tests.rs:455-459,230-271,781-818` | 各补 1 条测试（`flow` 等已由 fallback 补测，但应统计 exercised 数） |
| P2-7 | P2 | 报告/文档小误差：`hash/mod.rs` 写“94 ms@2048²”而中位 95.027；报告“持平/略优”与“+1.4%”并提；`chunk_world_hash_collect`/`world_hash_with_8_extras` 为单次计时却被并入“3 次中位”表 | `hash/mod.rs:7`；报告 `:30,188-193,211`；`bench_hash.rs:147-158,375-385` | 改为 95/注明单次或改 7 次中位 |
| P2-8 | P2 | 基准绝对耗时在共享机负载下未复现（见 §2.4 复跑表：1024² 43.5 ms、2048² 314 ms，摘要前缀全部一致；cadence 0.63 ns 一致） | 报告 `:179-214`；`results/hash_run*.txt` | 独占机复测；报告补“与 save-bench 同负载对照”说明；不必阻断合并（相对结构与基线同实现） |
| P2-9 | P2 | 自写 BLAKE3 的无显式越界保护依赖：`cv_stack: [[u32;8];54]`、`cv_stack_len: u8`、`push_stack` 直接索引 | `blake3.rs:287,310-318,320-327` | 与官方参考实现同界（输入 <2^64 B 深度 ≤54）；建议加注释/`debug_assert!(cv_stack_len < 54)` 防未来改动，并补长向量测试（并入 P1-5） |
| P2-10 | P2 | `hash_elem_layer` 忽略 `blocks` 超出 `blocks_x*blocks_y` 的尾部（已文档）；`ElemLayerPart::new` 的 `checked_mul` 在 usize 但 `index as u32` 极端 >2^32 块截断 | `world.rs:241-254,292-303` | 文档已写；极端维度不可达，可加 `debug_assert!(count <= u32::MAX as usize)` |
| P2-11 | P2 | `StateHash` 叶用私有 `Fold4`（wyhash 风格）而非 `wb_core::hash::wyhash_light`，`StateHash` 对“失步定位”仅到整图摘要（无 parts/位置二分） | `state.rs:54-117`；`cadence.rs:257-320` | 文档已声明不承诺逐位一致；若锁步以 `StateHash` 为首检，需扩展 per-part 叶（与 P1-4 一并） |
| P2-12 | P2 | `TickHashScheduler` 不强制/不记录“禁止每 50 tick 全图”；调用方仍可误用 | `cadence.rs:143-210`；报告 open #6/#7 | 集成约定写入 `SHARED_CONTEXT`/INBOX（`HASH` 系统持有 `StateHashCache`、`world_hash` 只在 400/命令/存档/检查点；eco dirty 位单一消费者约定） |

---

## 1. 规范化与 hash 口径（检查项 1）— **PARTIAL**

### 1.1 热层 16 B 规范化 — **PASS**

- `cell_record`（`crates/wb_world/src/hash/canonical.rs:66-81`）按 `C-01/H-01..H-12` 顺序字段写出 16 B：`biome[0] resource[1] elev[2..4] LE water[4] moist[5] temp i8→u8[6] veg[7] tree[8] flags&!FLAGS_RESERVED_MASK[9] flow_dir[10] state[11] owner[12..16] LE`；`FLAGS_RESERVED_MASK = FLAG_SPARE4|FLAG_SPARE7`（`terrain.rs:90`）。不读结构体原始字节/不依赖 padding；`TerrainBase` 本身无填充（断言在 `terrain.rs`）。
- `encode_chunk_row`（`canonical.rs:92-128`）只经 `ChunkHot` 12 列访问器读取（`biome_col()`…`owner_col()`），每行 512 B，`debug_assert!(ly < 32)`；`world.rs:121-141` 全局行主序（`y` 外层、`x` 内层）逐 512 B 行喂入，不触碰 `ChunkMeta`（`revision/dirty/active/last_tick/_pad/min_elev/max_elev` 全部排除），测试 `world_hash_ignores_chunk_meta_dirty_revision_and_tick`（`tests.rs:514-536`）覆盖写同值、`wake_all`、`refresh_active`、`set_chunk_last_tick`、`clear_all_dirty` 均不改哈希。
- 独立复核：临时工程用官方 `blake3 1.8.9` 按同字节流重编码 128×128 随机世界（含跨块行/边界格/flags/负 elev/负 temp），`world_hash` 逐字节一致（§8.3）。
- 与 R0 §1.2 逐字段一致；与 R0 §2.4 ⑤“只吃热层、已分配暖层、稳定 ID 与定点化字段”一致（热层部分）。

### 1.2 暖层 `EcoDynamic`/`EcoLayer` 规范化 — **PASS**

- `update_eco_section`（`world.rs:144-172`）：`DOMAIN_ECO_SECTION("wb_world.eco.v1") ‖ u32(blocks_x) ‖ u32(blocks_y)`，块行主序 `by*blocks_x+bx`；未分配跳过；已分配但 `is_zero()`（`eco.rs:78-84`，含 `aux` 未分配或全零）整块跳过；非零块写 `0x01 ‖ u32(block_index) ‖ grazed[4096] ‖ recover[4096] ‖ (aux 非全零 ? 0x01‖aux : 0x00)`。
- 分配位图、`dirty` 位不入哈希（`C-01/W-06`）；`aux` 未分配 ≡ 全零（`C-01/INV-06`）。测试 `world_hash_eco_canonicalizes_allocated_zero_and_aux_zero`（`tests.rs:538-569`）、`world_hash_eco_content_position_and_reclaim_realloc_equiv`（`:571-612`）覆盖：allocated-zero ≡ unallocated、回收/重写等价、`aux` 全零 ≡ 无 aux、非零 aux 改变哈希、grazed/recover/位置敏感。独立字节流复核通过（含 allocated-zero 块与 aux 块）。

### 1.3 元素层 `ElemChunk` 规范化 — **PASS（经 extras）/ PARTIAL（base 覆盖）**

- `hash_elem_layer`（`world.rs:286-317`）：`DOMAIN_ELEM_LAYER("wb_world.elem_layer.v1") ‖ u32(1) ‖ u32(blocks_x) ‖ u32(blocks_y)`，仅 `Some` 且 `!is_empty()`（`kind` 全 0 ≡ 未分配，`C-01/INV-09`）的块写 `0x01 ‖ u32(index) ‖ kind[1024] ‖ aux[1024] ‖ temp_cx10[1024] LE`；`ElemLayerPart::new`（`world.rs:241-254`）校验 `blocks_x/y != 0` 与 `blocks.len() == blocks_x*blocks_y`（`checked_mul`），tag = `b"elem"`。
- 测试 `world_hash_elem_layer_canonicalization`（`tests.rs:614-663`）覆盖空块 ≡ 未分配、kind/aux/temp/位置/尺寸敏感、kind 回 0（即使 aux/temp 非零）≡ 未分配；`elem_layer_part_validation_and_hash_part`（`:665-678`）覆盖校验与 `HashPart`。独立字节流复核通过（含空分配块与 6 块中的 4 号块）。
- 偏差：`world_hash(map)` base 不含元素层，需调用方显式以 extras 接入；R0 §1.7 `:161` 写“`world_hash` 覆盖 … ＋`ElemChunk` 持久部分”。主仓此时已有 `wb_world::elem::ElemLayer`（main `elem/layer.rs`）但 `WorldMap` 不持有（`C-01/W-02` 独立子区）；报告 open #4 已如实说明。见 P1-4。

### 1.4 `HashPart` 组合 — **PASS（接口）/ 设计风险 P2-5**

- `world_hash_with_extras`（`world.rs:88-102`）：base 流之后追加 `DOMAIN_EXTRAS("wb_world.extras.v1") ‖ u32(n) ‖ n×(u32(tag_len) ‖ tag ‖ 32 B part.hash())`；`extras=&[]` 与 `world_hash` 逐字节相等（`:91-92` 与测试 `:698`）；顺序/tag/摘要敏感、重复调用确定（测试 `world_hash_with_extras_composition_and_order`，`tests.rs:680-741`）。独立字节流复核通过。
- 风险：extras 的顺序与 tag 由调用方决定，没有全局规范段序/去重；不同调用端（wb_save/wb_sim）若顺序或 tag 不一致会算出不同 `world_hash`。见 P2-5。

### 1.5 `StateHash` 轻量增量 — **PASS（核心语义）/ P1-2（实例绑定）**

- 叶：`chunk_state_hash`（`state.rs:133-164`）按 `TerrainBase` 字段序逐列折叠 12 列（`elev` 两两拼 16+16 bit、`owner` 两两拼 32+32 bit、`temp` 二补码、`flags` 掩保留位——与 `world_hash` 同口径），不读 `ChunkMeta`；4 路 `Fold4`（`state.rs:69-117`）确定性、非密码学。位置叶 `mix64(leaf ^ pos_key(index, domain))`（`:121-123,185-187`）避免同内容块互换/抵消。暖层叶（`:167-197`）：`is_zero()` → 0；否则 `mix64(eco_block_state_hash ^ pos_key(ECO_POS_DOMAIN))`；`aux None` 折叠 512 个零词 ≡ `Some(全零)`（`:171-179`）。
- 失效：热层按 `Chunk::revision()`（完整 `u64`，`C-01/INV-05`）比较，首次全量、此后仅变更块重算；根用 XOR + wrapping-add 双累加器 O(1) 更新（`state.rs:381-401`）。暖层按 `present != was_present || dirty` 重算（`:403-425`），全零块叶 0。`compute` 纯读不清理 dirty；`compute_clearing_eco_dirty(&mut map)` 计算后 `clear_dirty()`（`:440-444`）。骨架 `width/height/chunks_x/chunks_y/seed/tick` 入 `finalize_digest`（`:446-461`），域 `"wb_world.state_hash.v1"` 与 `world_hash` 域不同、测试 `state_hash_and_world_hash_are_distinct_calibers`（`tests.rs:1048-1081`）锁定。
- 增量=全量：`state_hash_incremental_equals_full_after_random_edits`（`tests.rs:863-939`）160 步随机热层+生态编辑（含回收/aux），每步对照 `StateHash::compute_seeded` 全量，通过；`state_hash_changes_one_cell_and_recomputes_one_chunk`（`:824-861`）验证改 1 格仅 1 块重算、tick 变 0 块重算、写同值重算但摘要不变；`state_hash_eco_incremental_and_clear_dirty`（`:941-984`）覆盖暖层 dirty/清除/全零/回收。
- **缺陷（P1-2，探针证实）**：`StateHashCache` 只按 `width/height/chunks_x/chunks_y/eco blocks` 判尺寸（`state.rs:347-357`），并用 `chunk_rev[index] != chunk.revision()` 判断脏块（`:384-400`）。各 `WorldMap` 实例的 `revision` 是各块独立计数器（`Chunk::new` 为 0，每次写 +1，见 `chunk.rs:246-254,309-313`），不同实例完全可能同尺寸且同 revision 计数而内容不同（例如两张各编辑过 1 次 64×64 地图、或读档重建后 revision 恰好与缓存记录相同）。此时 `compute` 判定“无变化”，返回陈旧叶/摘要。探针：地图 A `set_elev(1,1,100)`、缓存计算；地图 B 同尺寸 `set_elev(1,1,999)`；`cache.compute(&b)` 与 `StateHash::compute(&b)` 不相等且 `last_recomputed_chunks()==0`。文档（`state.rs:23-24,279-280`）未声明缓存绑定地图实例，也没有 `rebind`/instance-id。建议：文档明确“一缓存配一 `WorldMap` 实例；换图/读档必须 `reset()` 或新建”，或提供 `rebind(map)`（强制全量）并补测试；集成时 `wb_sim`/`wb_save` 在读档/新游戏路径上强制 `reset()`。
- 次要：`state.rs:27-30` 文档句子残破（P2-1）；`StateHash` 不含实体/事件/元素（P1-4）。

### 1.6 `HashCadence` / `TickHashScheduler` — **PASS（行为）/ PARTIAL（类型形状与落点）**

- 默认 `state_hash_period=50`、`world_hash_period=400`、`on_command/on_save/on_checkpoint=true`（`cadence.rs:29-46,90-94`）；`state_due`/`world_period_due` 为 `period != 0 && tick % period == 0`（`:80-87`，含 tick 0，与 `wb_core::sys::due` 的 `tick.0 % p == off`（`sys.rs:213-226`）一致）；`world_hash_period=0` 关闭周期（`:85-87`）；`should_world(tick, dirty_flag)` = 挂起请求 ∨ `dirty_flag && on_command` ∨ 周期到期（`:143-151`）；`on_command/on_save/on_checkpoint/request_world` 门控正确（`:154-180`）；`consume_state/consume_world` 到期记录 last tick/计数/清挂起（`:188-210`）。测试 `hash_cadence_defaults_periods_and_boundaries`（`:1134-1167`）、`hash_cadence_disabled_world_hash_period_zero`（`:1169-1202`）、`tick_hash_scheduler_consumes_requests_and_counts`（`:1204-1256`，0..=1200 共 25 次 StateHash、4 次全图 0/400/800/1200、请求合并/替换 cadence）均通过。
- 偏差（对齐 12 章 §8 `:503`）：12 章规定 `HashCadence::{Every(400), OnSave, OnCommand, OnCheckpoint}` 为**枚举**且“配置入 `wb_core` 常量与回放头”；本实现是 `wb_world` 中的**结构体** `{state_hash_period, world_hash_period, on_command, on_save, on_checkpoint}`，而 main 的 `wb_save::HashCadence`（`world_hash.rs:133`）已经是 12 章命名的枚举 → 同名两种形状 + 落点不在 `wb_core`。行为口径一致（400/50/触发开关/0 禁用），但类型形状与 12 章不一致且与 wb_save 撞名，计入 P1-3（建议统一：以 `wb_save::HashCadence` 枚举为准并上移 `wb_core`，`wb_world` 的周期字段可保留为内部配置或改用该枚举）。
- `TickHashScheduler` 不阻止调用方每 50 tick 调 `world_hash`（只是不调度），属集成约定（P2-12）。

### 1.7 `FirstDivergence` — **PASS（最小记录）**

- `FirstDivergence { tick, kind: HashKind::{StateHash, WorldHash}, expected: [u8;32], actual: [u8;32] }`；`detect` 相等→`None`；`from_state` tick 不同也视为分歧（`:292-303`）；`from_world`（`:307-309`）；`is_state/is_world`、`HashKind::as_str`（`:238-255`）。测试 `first_divergence_detect_state_and_world`（`tests.rs:1258-1297`）通过。
- 对齐 12 章 §8 `:502,:585` 的“首个分歧 tick/部件/实体”只提供最小单元，更细部件/实体定位留给 wb_save/wb_sim（文档 `:257-261` 已声明）；main `wb_save::FirstDivergence` 另有 `part/detail`（`world_hash.rs:349-415`）→ 同名两份，计入 P1-3（建议保留一份，或 `wb_world` 改名 `HashMismatch`）。

### 1.8 排除项 — **PASS**

- 派生层（`shadow`/`dist`/`corner_*`/NPP/流场）、`ChunkMeta` 全部字段、暖层 `dirty`/分配位图、叙事/诊断/UI/镜头/速度档均不入 `world_hash`/`StateHash`（`world.rs:5-13,72-81`、`canonical.rs:22-27`；测试 `tests.rs:514-536,1048-1081`）；`C-04/GATE-06` 对已覆盖范围满足。`ChunkMeta.last_tick/SimMode` 的排除与 R0 `C-03/SAVE-10` 要求入 `world_hash` 冲突，计入 P1-4（报告 open #2 已登记）。

### 1.9 对照 R0/12 章的覆盖缺口 — **PARTIAL（P1-4）**

| R0/12 章要求 | 实现现状 |
|---|---|
| 12 热层字段入 `world_hash`（R0 §1.2、§1.7） | ✓（base） |
| 已分配暖层数组规范化入 `world_hash`（R0 §1.4/§1.7/INV-09） | ✓（base） |
| `ElemChunk` 持久部分入 `world_hash`（R0 §1.7 `:161`） | △ 仅 `ElemLayerPart` extras / `hash_elem_layer`；`world_hash(&map)` base 不含，`WorldMap` 不持有元素层 |
| `chunks_state`（`SimMode`/`last_tick`）入 `world_hash`（R0 `C-03/SAVE-10` `:606`、12 章 `:200`） | ✗ base 排除全部 `ChunkMeta`（含 `last_tick`）；无内置/示例 `HashPart`；`SimMode` 类型尚未落地 |
| 实体/事件/稳定 ID 事实入 `world_hash`（R0 `GATE-06`、12 章 §8 `:483-495`） | △ 由 `HashPart` 提供接口，本任务未实现具体段（测试替身） |
| `StateHash` 每 50 tick 轻量增量（M-08-2、`GATE-03`） | ✓ 增量核心；△ 只覆盖热层+暖层+骨架，不含实体/事件/元素/时钟 |
| `HashCadence` 默认 400/50/命令/存档/检查点，禁每 50 tick 全图（M-08-2、`SYS-0086`） | ✓ 行为；△ 类型形状/落点与 12 章 §8 枚举不一致，与 wb_save 撞名 |

这些缺口报告 open #2/#3/#4 大部分已诚实说明，故不构成“隐瞒”，但合入前需主进程裁决并登记（P1-3/P1-4）。

---

## 2. BLAKE3 实现与性能（检查项 2）— **PASS（正确性/性能结构）/ P1-5（落点与门禁）**

### 2.1 实现审查（`crates/wb_world/src/hash/blake3.rs`）

- 自写纯 Rust 标量实现：IV、7 轮 `round` + `MSG_PERMUTATION`、`g` 的 16/12/8/7 旋转、chunk 1024 B/块 64 B、`CHUNK_START/END/PARENT/ROOT`、二叉 Merkle、`cv_stack: [[u32;8];54]`（`blake3.rs:37-120,287`）、增量 `update`/纯函数 `finalize`（`:331-386`）、整块直压快速路径（`:222-240`，仅 `input.len() > BLOCK_LEN` 压缩，保留末块作 `CHUNK_END`，逻辑正确）、`root_output_bytes` 取压缩输出前 8 word LE（`:158-169`）。实现 `wb_core::hash::Digest32`（`:389-397`），`Box<dyn Digest32>` 可用（测试 `tests.rs:299-304`）。
- 无 `unsafe`；无 `unwrap/expect/panic!/unreachable!`；`cv_stack_len` 最大 54（u8，够用）、`blocks_compressed` 最大 15（u8）、`block_len` 最大 64（u8），release `overflow-checks=true` 下无溢出风险；`push_stack` 无显式界检查但依赖 `<2^64 B` 输入下栈深 ≤54 的官方参考实现界（P2-9 建议加注释/debug_assert）。
- 无外部依赖：`crates/wb_world/Cargo.toml` 仅 `wb_core`；分支未改 `Cargo.lock`。`#![forbid(unsafe_code)]` 在 `lib.rs:70`（worktree 未改动）。

### 2.2 独立正确性复核（官方 `blake3 =1.8.9` crate）

- **官方测试向量**：临时工程用官方 `blake3 1.8.9`（cargo 缓存已有）计算 `bytes[i]=i%251`、长度 0/1/2/3/4/1024/1025/2048/3072/4096 的 32 B 摘要，**10/10 与 `tests.rs:230-271` 中的期望常量逐字符一致**（如 len 0 `af1349b9…3262`、1024 `42214739…5af7`、4096 `01509401…e969`）。
- **独立字节流复核**：在仓库外临时工程中仅依赖官方 `blake3 1.8.9` 与 worktree 的 `wb_world` 路径，独立重写编码器（16 B `cell_record` 逐字段 LE/二补码/`flags & !(SPARE4|SPARE7)`；全局行主序；暖层段含 allocated-zero 块、aux 块、多 eco 块；extras 两段；元素层含空分配块与非零块）并比对：
  - `world_hash(&map)`（128×128，16 块、2×2 暖层块、≥3 个暖层块含 aux/zero）== 独立流官方 blake3：**true**；
  - `world_hash_with_extras(&map, &[roster, elem])`：**true**；
  - `chunk_world_hash(chunk 3)`：**true**；
  - `world_hash_chunked(&map)`：**true**；
  - `hash_elem_layer(3, 2, &blocks)`（含 `kind=Water/aux=9/temp=-250/32767` 与空分配块）：**true**；
  - 该流长度为 128×128×16 B + 暖层 ≈ 256 KiB+，覆盖多级 Merkle 折叠与分块边界，与官方实现一致。
- 结论：自写 BLAKE3 与官方算法一致（在本审覆盖的向量与流长度内），可作为过渡实现；但**门禁要求**（P1-5）：① 保留/扩充官方 `test_vectors.json` 向量（建议加 65536/1 MiB 以覆盖栈深 ≥6）；② 保留任意切分增量=一次性的等价测试（现有 `tests.rs:274-305`，10 000 B 按 37 B 切分、2500 B 逐字节）；③ 切换 `blake3 =1.8.9` 时新增“金值锁定”测试（例如对固定 32×32/64×64 地图断言 `world_hash` 摘要常量、官方向量常量），确保 SIMD 包装后摘要逐字节不变；④ 不可只凭“通过官方向量”就用于存档哈希——两处自写副本（`wb_world/src/hash/blake3.rs` 与 `wb_save/src/blake3.rs`）应合并为一份或统一到官方 crate + 同一金值测试。

### 2.3 open #1 诚实性评估

- 报告 open #1（`docs/I1_WBHASH_REPORT.md:226`）明确标注：`wb_core` 只有 `Digest32` 占位、本实现为从 `prototype/save-bench` 迁移的单线程标量参考实现、吞吐 819 MiB/s、非性能验收口径、待依赖评审引入 `blake3=1.8.9` 后替换内部为 SIMD。**对“过渡实现与非性能口径”的说明是诚实的**；基准表也明确写“标量实现是零依赖过渡；换 SIMD 预计 3–5× 更快 `[推断]`”。
- 不诚实/过期之处：① 未提及与 `wb_save/src/blake3.rs` 的重复（当时基于 b210788 尚不可见，但合入时需补）；② 落点永久留在 `wb_world` 而非 R0 `CRATE-01` 的 `wb_core`，open 只写“替换内部”，未登记落点偏差；③ open #3 “`wb_save` 仍为占位（I4）”在 main `1736fc8` 已不成立，需更新。
- 切换收益核实：同进程同负载下临时工程测得自写标量 16 MiB 中位 **20.82 ms（768 MiB/s）**，官方 `blake3 1.8.9`（默认 SIMD）**4.29 ms（3729 MiB/s）**，**4.85×**，支持“3–5×”推断；据此 `world_hash` 从 23.1 ms 降至约 8 ms 量级（[推断]）合理。

### 2.4 性能数字复核（报告 §8 vs 本审复跑）

- 报告表全部中位数已与 `results/hash_run{1,2,3}.txt` 逐项核对**完全一致**（如 `world_hash` 1024² 22.405/23.107/26.800→23.107；2048² 94.055/95.027/105.860→95.027；StateHash 全量 2.753/2.706/4.125→2.753、11.223/14.110/12.773→12.773；脏 1/16/256 块 1024² 4.1 µs/45.8 µs/610 µs；`chunk_state_hash` 262.918 ms/100k→2629 ns；cadence 0.925/0.685 ns；调度器 1500 ns；blake3 19.532 ms/819 MiB/s）。基线引用 23.22/93.70 ms、18.79 ms（851.7 MiB/s）与 `prototype-results-save.md:22-24` 一致。摘要前缀 3 次一致（`6b758a27`/`792139d3`/`0a0ac4dd`/`89c7585c`/`7280` 等）。
- 本审复跑（同 worktree，release，`CARGO_TARGET_DIR=E:\rust\target-review-wbhash`，共享开发机存在并行负载）：`blake3_scalar_16mib` **42.536 ms**、`world_hash` 1024² **43.455 ms**、2048² **314.012 ms**、`state_hash_full` 1024² **5.045 ms** / 2048² **22.232 ms**、脏 1 块 1024² **7.1 µs**、`chunk_state_hash` **3955 ns/次**、cadence **0.628/1.457 ns**、调度器 2700 ns；**所有摘要前缀逐项一致**，`recomputed` 断言全过（1/16/256）。绝对值慢 1.7–3.3×（内存/大块受负载影响最大，纯整数 cadence 基本不变），无法在共享机上复现 23.1/95.0 ms 绝对值；但相对结构（`world_hash` ≈ 16 MiB 标量 BLAKE3 ×1.0–1.2；StateHash 全量 ≈ 块数×2.5–3.9 µs；脏块线性；cadence <1 ns）成立。结论：数字**可复现性有限但报告如实标注“3 次运行间波动 ±15%”**；建议独占机复测并在报告中补与 save-bench 同机同负载对照（P2-8），不阻断合并。
- 方法学小瑕：`chunk_world_hash_collect_*` 与 `world_hash_with_8_extras_ms` 为单次 `Instant` 测量（`bench_hash.rs:147-158,375-385`），与中位表并列时未注明（P2-7）；`bench_dirty_cases` 用 `set_elev` 改不同块并 `assert_eq!(last_recomputed_chunks, k)`，方法正确；`state_hash_full` 计时含 `StateHashCache::new` 分配与全量叶折叠，口径合理；`bench_extras` 的 `extras_overhead_ms` 变量名实为整次 `world_hash_with_extras` 时间，非开销差值（命名 nit，输出亦同）。

---

## 3. 26 项测试质量、安全与报告诚实性（检查项 3）— **PASS（主体）/ P2-6**

- 测试数核对：`grep -c '#\[test\]' crates/wb_world/src/hash/tests.rs` = **26**；`wb_world` lib 测试 77（既有 51 + hash 26）、`tests/property.rs` 5、`tests/terrain_contract.rs` 10、doctests 3（含 `hash/mod.rs` 1 项与 `state.rs` 1 项），与报告 §7 `:177` 一致。
- 质量评估：
  - 规范化：`cell_record_is_canonical_le_and_masks_reserved_flags`（`:311-346`）逐字节校验偏移、LE、二补码、`SPARE4|SPARE7` 掩码；`world_hash_matches_reference_row_major_stream`（`:348-357`）用独立参考编码器（经 `map.cell(x,y)` 逐格）比对整图流；`world_hash_is_deterministic_and_sensitive_to_each_field`（`:359-492`）12 字段逐项敏感——**缺点**：`validate` 失败的变体 `continue`（`:455-459`）未断言实际执行数，flow 等可能被跳过（虽有显式 fallback 覆盖 flags/flow/state，逻辑仍正确）；`world_hash_row_major_order_is_fixed`（`:494-512`）验证位置/顺序。
  - 全零块/aux/元素：`world_hash_eco_canonicalizes_allocated_zero_and_aux_zero`（`:538-569`）、`world_hash_eco_content_position_and_reclaim_realloc_equiv`（`:571-612`）、`world_hash_elem_layer_canonicalization`（`:614-663`）、`elem_layer_part_validation_and_hash_part`（`:665-678`）——覆盖 allocated-zero ≡ unallocated、回收/重写、aux 全零/非零、kind 回 0（即使 aux/temp 非零）、位置敏感、尺寸入域、空分配元素块、校验拒绝。
  - 派生/元数据不影响：`world_hash_ignores_chunk_meta_dirty_revision_and_tick`（`:514-536`）、`chunk_state_hash_is_sensitive_and_meta_independent`（`:1083-1128`）、`state_hash_and_world_hash_are_distinct_calibers`（`:1048-1081`）——覆盖写同值（revision↑/dirty/active）、`wake_all`/`refresh_active`/`set_chunk_last_tick`/`clear_all_dirty` 均不影响两者。
  - 增量=全量/边界/节拍/分歧：`state_hash_changes_one_cell_and_recomputes_one_chunk`（`:824-861`）、`state_hash_incremental_equals_full_after_random_edits`（`:863-939`，160 步随机热层+生态）、`state_hash_eco_incremental_and_clear_dirty`（`:941-984`）、`state_hash_skeleton_seed_tick_and_dims`（`:986-1019`）、`state_hash_cache_reset_and_dim_change`（`:1021-1046`）、`hash_cadence_*` 3 项（`:1134-1256`）、`first_divergence_*`（`:1258-1297`）、`mix64_and_fold_sanity`（`:1299-1328`）、`world_hash_sizes_and_boundaries`（`:780-818`，1×1/0×0 拒绝、32×32 最小、512/1024/2048 确定性+单格敏感）。边界 `1×1` 因 `WorldMap::new` 要求 CHUNK 整数倍（`grid.rs:137-152`）被拒绝，报告 open #5 已诚实说明，并用 `Chunk::new()` 级 `chunk_world_hash`/`chunk_state_hash` 覆盖单块单格。
  - 缺口（P2-6）：非方形世界（64×32 vs 32×64）未测（虽 width/height 显式入流，流安全性由构造保证）；BLAKE3 向量仅到 4096（栈深 2），未测长输入多级树（本审已用官方 crate 在 256 KiB 流上补证）；无 `StateHashCache` 跨地图/读档复用测试（对应 P1-2）；无 extras 重复 tag 测试。
- 安全/确定性约束：`#![forbid(unsafe_code)]`（`lib.rs:70`）；库代码无 `unwrap/expect/panic!/unreachable!/todo!`（grep 仅 `world.rs:320` 的 `const assert!(ECO_BLOCK_CELLS == 4096)`）；无 `HashMap`、无 `f32/f64`、无墙钟/随机（`tests.rs` 亦用确定性 `SplitMix64`）；零外部依赖；`canonical.rs:92-94` 的 `debug_assert` 越界在 release 由切片索引兜底（仅 `pub(crate)` 且调用方固定 32 行）。
- 报告诚实性：§2/§3/§4/§5/§6/§7/§8/§9 与代码/输出基本逐项对得上；§8 中位数与原始文件完全匹配；§10 open 列表相当坦诚（blake3 落点、chunks_state 未纳入、wb_save 占位、元素容器、1×1 拒绝、seed 来源、eco dirty 共享、口径差异、性能波动）。不实/过期点：`:228` “`wb_save` 仍为占位（I4）”在 main 已过期；“32 B 摘要口径对齐 TYPE-17”表述易误读（P2-2）；`hash/mod.rs:7` “94 ms@2048²”与实测中位 95.0 ms 不一致（P2-7）；报告 §7 “26 项”与实测一致。

---

## 4. 与 `wb_save`（main `1736fc8`）接口差异（检查项 4）— **需统一（P1-3）**

main 上 `wb_save` 已实现一套独立的 `world_hash`/`StateHash`/`PartsHash`/`HashCadence`/`FirstDivergence`/自写 `blake3`（`crates/wb_save/src/world_hash.rs`、`blake3.rs`、`terrain.rs:707-755`）。与 `wb_world::hash` 的差异如下：

| 维度 | `wb_world::hash`（`c063d99`） | `wb_save`（main `1736fc8`） |
|---|---|---|
| 入口/签名 | `world_hash(&WorldMap) -> [u8;32]`；`world_hash_with_extras(&WorldMap, &[&dyn HashPart])`（`hash/world.rs:79,88`） | `world_hash(&WorldMeta, &WorldMap, &[TestEntity], &[EventRecord], domain: &[u8]) -> [u8;32]`（`wb_save/src/world_hash.rs:457-461`） |
| 域标签/前缀 | `"wb_world.world_hash.v1" ‖ u32(1) ‖ u32(width) ‖ u32(height)`（`canonical.rs:45`、`world.rs:121-125`） | `b"WBH1" ‖ domain(b"sim"/b"save") ‖ …`（`world_hash.rs:56-63,464-466`） |
| 热层编码 | 全局行主序每格 16 B AoS（`cell_record`），`flags` 掩 `SPARE4|SPARE7`（`canonical.rs:66-81,92-128`） | 逐块（块行主序）16 个字节平面×1024 B（`terrain.rs:178-207`、`world_hash.rs:418-426`），`flags` 原样未掩；**不含 width/height**（64×32 与 32×64 同块序列可撞哈希） |
| 暖层 | `DOMAIN_ECO_SECTION ‖ u32(blocks_x) ‖ u32(blocks_y) ‖ 块行主序 {0x01‖u32(index)‖grazed[4096]‖recover[4096]‖aux_flag(+aux)}`（`world.rs:144-172`） | `b"W" ‖ {u32(index)‖grazed[4096]‖recover[4096]‖aux_flag(+aux)}`（无域标签/blocks_x/y/0x01；`terrain.rs:710-755`）；语义（跳过 allocated-zero、aux 全零≡未分配）等价，帧格式不同 |
| 元素层 | `ElemLayerPart`（tag `b"elem"`，`hash_elem_layer`：`DOMAIN_ELEM_LAYER‖ver‖bx‖by‖非空块 kind/aux/temp LE`，`world.rs:286-317`），仅经 extras，不入 base | 无（`PartsHash.elements` 临时承载 18B 暖层，`world_hash.rs:483-489,528`；18C 元素层未接） |
| 实体/事件 | 无内置编码，经 `HashPart` extras（调用方负责 tag/摘要） | 内置 `b"R" ‖ u32(n) ‖ TestEntity.encode()*`、`b"F" ‖ u32(n) ‖ EventRecord.encode()*`（`world_hash.rs:439-454,468-474`） |
| 时钟/ID/高水位 | 不在 `world_hash`（`tick`/`seed` 只在 `StateHash` 骨架） | 入 `world_hash`：`tick/epoch/seq/world_seed/world_id/highwater[13]`（`world_hash.rs:428-437,468`） |
| `PartsHash` | 无（`HashPart` 32 B 部件 + 序敏感 extras） | `wb_api::PartsHash` 8×32 B（`part_digest` 前缀 `b"WBP1"`+tag，`world_hash.rs:478-545`）；12 章 §8 `:502` 要求 16 B 截断、10 部件（`roster/fauna/custody/jobs/realms/terrain/weather/elem/facts/rng`），wb_save 也尚未对齐 |
| `StateHash` | `{tick, digest:[u8;32]}`；增量全量覆盖（per-chunk revision 缓存 + 全部暖层块 + seed/tick 骨架；`state.rs:204-233,381-461`，域 `wb_world.state_hash.v1`） | `wb_api::StateHash {tick, world_hash:[u8;32], parts}`；`state_hash_light` 采样 64 地形格+锚点+32 实体+4 事件+8 暖层块+时钟（域 `WBL1`+`b"sim"`，`world_hash.rs:663-683`）；全量=`compute_full_state_hash`（`:517-530`） |
| `HashCadence` | 结构体 `{state_hash_period, world_hash_period, on_command, on_save, on_checkpoint}` + `TickHashScheduler`（`cadence.rs:28-236`） | 枚举 `{Every(u64), OnSave, OnCommand, OnCheckpoint}`（`world_hash.rs:133-160`）+ `STATE_HASH_INTERVAL=50`/`DEFAULT_WORLD_HASH_INTERVAL=400`（`:110-112`） |
| `FirstDivergence` | 最小 `{tick, kind, expected, actual}`（`cadence.rs:263-320`） | `{? tick, part, expected, actual, detail:String}`（`world_hash.rs:349-415`） |
| BLAKE3 | `Blake3Hasher`（标量，404 行，`blake3.rs`，`impl Digest32`） | `Hasher`（标量，469 行，`wb_save/src/blake3.rs`，`impl Digest32`，自带官方向量测试 `:404`） |
| 落点 vs R0 | `world_hash` 在 `wb_world`（R0 `CRATE-10` `:479` 写 `wb_save` 提供 `world_hash`/`PartsHash`/`StateHash` 实现；12 章 §8 `:468` `// 放 wb_save`） | 与 R0 落点一致，但不含 elements、无 width/height、采样 StateHash 漏检强 |

**结论**：两者**口径不一致，不能同时作为“权威 world_hash”**；`wb_world::world_hash` 与 `wb_save::world_hash` 对同一世界给出的 32 B 摘要必然不同（热层编码顺序、域标签、时钟是否入哈希均不同），`wb_save` 已合并的存档往返/回放测试依赖其自身口径。需主进程裁决并统一，建议方案：
- **A（推荐，贴合 R0 `CRATE-10`/12 章 §8）**：`wb_world::hash` 作为世界层规范化原语（`cell_record`/`encode_chunk_row`/`update_eco_section`/`hash_elem_layer`/`chunk_world_hash`/`StateHashCache` + `HashPart`），`wb_save::world_hash` 作为唯一对外组装入口：用 `WBH2`（或保留 `WBH1` 并升 schema）明确固定段序：`tag‖domain‖clock/ids‖"T"‖wb_world 热层规范流（全局行主序或块平面，二选一并写死）‖"W"‖wb_world 暖层规范流‖"E"‖元素层流‖"R"‖实体‖"F"‖事件‖extras`；`wb_save` 直接调用 `wb_world::hash` 的编码/叶函数，消除重复；`StateHash` 50 tick 用 `wb_world::StateHashCache`（全量覆盖、微秒级）为内核并把实体/事件/元素折成 per-part 叶；`wb_save` 的采样 `state_hash_light` 降级为 `WBL1` 诊断/无缓存回放校验或删除。
- **B（若坚持 `wb_world::world_hash` 为权威）**：`wb_save::world_hash` 改为 `wb_world::world_hash_with_extras(map, &fixed_parts)` 的薄封装，`WorldMeta`（clock/world_id/highwater）与 entities/events 作为固定顺序的 `HashPart` 段；`wb_save` 现有存档测试/金值全部需重算迁移（成本高，且改 wb_save 已合并语义，风险更大）。
- `HashCadence` 统一用 12 章 §8 枚举形状（`Every(400)`/`OnSave`/`OnCommand`/`OnCheckpoint`，必要时加 `state_hash_period` 常量 50）并上移 `wb_core`；`wb_world::HashCadence` 结构体/`TickHashScheduler` 可保留为 wb_sim 内部调度器或改名避免同名；`FirstDivergence` 保留 `wb_save` 带 `part/detail` 版本或二者统一。
- `blake3` 上移 `wb_core::hash`（零依赖标量或经评审用官方 crate），`wb_world`/`wb_save` 共用一份并共享金值测试。

---

## 5. 可合并性（检查项 5）— **P1-1；按建议可合**

### 5.1 main 与分支重叠

- main 在 `b210788` 之后新增：`410b7f1`（wb_world::elem 落地：`elem.rs` +291/−? 并新增 `src/elem/{bridge,field,layer,step,table,tests}.rs`；`lib.rs` 改导出/模块表）、`a7c7d46`（wb_path）、`1736fc8`（wb_save）。`wb_world` 被改文件：`elem.rs`、`lib.rs`、新增 `elem/*`、`examples/bench_elem.rs`、`results/elem_run1.txt`；`eco.rs`、`grid.rs`、`chunk.rs`、`terrain.rs` **未改**。
- 分支 `c063d99` 改：`hash/*`（新增）、`lib.rs`、`eco.rs`、`elem.rs`、`examples/bench_hash.rs`、`results/hash_run*.txt`、`docs/I1_WBHASH_REPORT.md`；未改 `Cargo.toml`/`Cargo.lock`。

### 5.2 合并模拟结果（`git merge-tree b210788 main c063d99` + `git merge-file --diff3` 对 3 文件）

| 文件 | 结果 |
|---|---|
| `crates/wb_world/src/eco.rs` | 干净（main 未改） |
| `crates/wb_world/src/elem.rs` | **无冲突标记但错误**：双方在 `impl ElemChunk` 末尾添加同名方法，自动合并后 `kind_slice`/`aux_slice`/`set_kind_at`/`set_aux_at`/`set_temp_cx10_at` 各出现两次 → `cargo check -p wb_world` 报 **E0592×5** 编译失败（本审已复现）；且分支的 `temp_cx10_slice()`（`elem.rs:228`，`hash/world.rs:310` 调用）在 main 的 `ElemChunk` 不存在（main 为 `temp_slice()`，main `elem.rs:385`） |
| `crates/wb_world/src/lib.rs` | **2 处冲突**（`<<<<<<<`）：① 顶部 crate 文档段（main 补元素层“最小版”描述 vs 分支改 v0.3.1 哈希描述）；② 模块表 `elem` 行（main 扩写 vs 分支把 elem 退回桩描述并加 `hash` 行）。其余自动合入：`pub mod hash;`、`pub use hash::{…}` 与 main 的 elem 导出一致、无导出重名（`ElemLayer` vs `ElemLayerPart` 等） |
| `Cargo.lock` | 干净（分支无依赖变更） |
| `docs/`、`examples/`、`results/` | 干净（新文件） |

### 5.3 冲突解决验证（在仓库外临时副本 `/tmp/wbhash_merge_sim` 中执行，未触碰 game 仓库）

- 解决方式：`elem.rs` 采用 main 版（保留 `kind_slice/aux_slice/temp_slice/set_kind_at/set_aux_at/set_temp_cx10_at`；main 的 `set_kind_at` 多了 `debug_assert!(kind < ELEM_KIND_COUNT)`，分支测试用 `ElemKind::Water=13`/`Lava=14` <24 满足）；`hash/world.rs:310` 改 `temp_slice()`；`lib.rs` 合并文档与模块表并保留 `pub mod hash;`+`pub use hash::{…}`。
- 验证：`cargo fmt --all -- --check` 通过；`cargo clippy -p wb_world --all-targets -- -D warnings` 通过；`cargo test -p wb_world`：lib **160 passed**（main 既有 134 + hash 26）、property 5、terrain_contract 10、doctests 4（含 hash 2 项）全过。→ 冲突是**机械可解**的，但必须手工处理，不能让 git 自动合并。

### 5.4 合并顺序建议

1. `git merge main`（或 rebase 到 `1736fc8`）进 `feat/i1-wbhash`；按 §5.3 解决 `lib.rs` 2 冲突与 `elem.rs` 重复定义（不要 `--continue` 接受自动合并的 `elem.rs`）；跑 `fmt`/`clippy --workspace`/`test --workspace`。
2. 合入前修 P1-2（缓存绑定文档/`rebind`+测试）并更新报告 open #3（wb_save 已非占位）与 §10 补 P1-3/4/5 登记。
3. 主进程就 P1-3（唯一 `world_hash`/`StateHash`/`HashCadence`/`FirstDivergence`/`blake3` 口径与落点）与 P1-4（elements/`chunks_state`/实体事件段接入）给出裁决；建议本轮**先合 `wb_world::hash` 作为世界层库**，不修改 `wb_save` 已合并实现（避免双重迁移），另开 `i4/wbhash-unify`（或 R0 勘误 + schema v2）任务执行 §4 方案 A。
4. 合并后把 open #2/#4/#6/#7 的约定写入 `SHARED_CONTEXT`/INBOX（`HASH` 系统持有 `StateHashCache` 每 50 tick `set_tick`+`compute_clearing_eco_dirty`；`world_hash` 仅 400 tick/命令/存档/检查点；eco dirty 位单一消费者；读档后 `reset()` 缓存）。
5. 合并后全量复测 + 独占机复跑 bench；更新 `IMPLEMENTATION_PHASE_PLAN`/tasks 并提交推送。

---

## 6. 门禁复核（本审实跑）

环境：`rustc 1.100.1` / `cargo 1.100.1`；`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-review-wbhash`（未写 C 盘）。

| 门禁 | 命令 | 结果 |
|---|---|---|
| 格式 | `cargo fmt --all -- --check` | 通过（rc=0） |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings` | 通过（0 warning，rc=0；全 13 crate Checking 完成） |
| 测试 | `cargo test --workspace` | 全部通过（rc=0）：wb_world lib 77（51+26）、property 5、terrain_contract 10、doctests 3；wb_core 120+4+3+2+5+doctest 6；wb_api 12+1；wb_sim 70+1；其余 0；无失败/忽略 |
| 基准 | `cargo run --release -p wb_world --example bench_hash` | 运行完成、内部断言全过；摘要前缀与 `results/hash_run*.txt` 一致；绝对耗时受共享负载影响（§2.4） |
| 分支清洁 | `git status --short`（worktree） | 空 |

---

## 7. 问题详情与修改建议

（汇总见 §0 表；以下补充定位与建议）

- **P1-1 合并**：见 §5.2/§5.3。注意 `elem.rs` 合并后必须删除分支的 `kind_slice`（`:216`）、`aux_slice`（`:222`）、`set_kind_at`（`:238`）、`set_aux_at`（`:249`）、`set_temp_cx10_at`（`:260`）及 `temp_cx10_slice`（`:228`），改用 main `elem.rs:341-396`；`hash/world.rs:310` 改 `temp_slice()`。若希望保留 `temp_cx10_slice` 名称供外部，可在 main 的 `temp_slice` 旁加一行 `#[inline] pub fn temp_cx10_slice(&self)->&[i16;1024]{ self.temp_slice() }` 别名（但避免重复实现）。`lib.rs` 冲突：文档段合并为“v0.3.1 + 元素层最小版 + 哈希口径见 `hash`（M-08-2）”；模块表 `elem` 取 main 描述并追加 `hash` 行。
- **P1-2 缓存绑定**：`state.rs` `StateHashCache` 增文档“绑定单一 `WorldMap` 实例”；建议新增 `pub fn rebind(&mut self, map: &WorldMap)`（等价 `reset()` 后置 no map）或 `ensure_dims` 之外显式 `reset()` 指引；`wb_sim`/`wb_save` 集成时在读档/新世界路径强制 `reset()`。补测试：两张同尺寸同 revision 数不同内容地图用同一 cache，先 `reset()` 后 `compute == StateHash::compute`；不 `reset()` 文档化不保证。也可在 `StateHashCache` 保存地图的 `seed`/实例指纹（如 `WorldMap` 提供构造序号）做自动失效，但需确定性且不改 `WorldMap` 契约，优先文档+`reset`约定。
- **P1-3 口径统一**：见 §4。最小行动：在主进程裁决前不接线 wb_sim/wb_save 到 `wb_world::StateHash`；报告 open #3 改为“main 已实现 wb_save::world_hash 等；需统一口径/落点”；更新 `docs/I1_WBHASH_REPORT.md` 与 `SHARED_CONTEXT`/INBOX。
- **P1-4 覆盖**：① elements：`hash_elem_layer` 已就绪；在 `WorldMap` 持有 `ElemLayer`（19 章接入）后把 elements 段写进 `world_hash` schema v2（固定段序，不再靠调用方 extras 顺序），或在 R0 明确“经固定 extras 槽 `b"elem"` 顺序固定”并在 `world_hash_with_extras` 提供 canonical 组装 helper（固定 tag 列表+顺序）；② `chunks_state`：在 `wb_sim`/`wb_save` 以固定 `HashPart`（tag `b"chunks_state"`）覆盖 `SimMode`/`last_tick`/`active`/`elem_active`（不含 dirty），并写入契约；③ `StateHash`：在 `StateHashCache` 增 per-part（roster/events/elem）增量叶或明确其只覆盖热/暖层并在锁步检查叠加 parts 检查；若沿用 wb_save 采样 StateHash，注意其 64 格采样对单格失步的漏检风险（建议改全量增量）。
- **P1-5 blake3**：将 `hash/blake3.rs`（去 wb_world 路径依赖）迁入 `wb_core::hash`（零第三方依赖、`impl Digest32`，导出 `Blake3Hasher`/`blake3_hash`），`wb_world`/`wb_save` 重导出复用；若随后引入 `blake3 =1.8.9`，保持对外类型/API 与摘要不变，并新增金值测试（官方向量 10 项 + 65536/1 MiB 长向量 + 固定地图 `world_hash` 常量），使“切换前后逐字节一致”可 CI 验证。
- **P2 项**：见 §0 表，逐条为文档/测试/卫生改进，可合并后批次处理。

---

## 8. 独立验证附录（仓库外临时工程，均未触碰 game 仓库）

### 8.1 官方 BLAKE3 向量核对（`/tmp/blake3_verify`，依赖 `blake3 =1.8.9`）

```
len 0    af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262
len 1    2d3adedff11b61f14c886e35afa036736dcd87a74d27b5c1510225d0f592e213
len 2    7b7015bb92cf0b318037702a6cdd81dee41224f734684c2c122cd6359cb1ee63
len 3    e1be4d7a8ab5560aa4199eea339849ba8e293d55ca0a81006726d184519e647f
len 4    f30f5ab28fe047904037f77b6da4fea1e27241c5d132638d8bedce9d40494f32
len 1024 42214739f095a406f3fc83deb889744ac00df831c10daa55189b5d121c855af7
len 1025 d00278ae47eb27b34faecf67b4fe263f82d5412916c1ffd97c8cb7fb814b8444
len 2048 e776b6028c7cd22a4d0ba182a8bf62205d2ef576467e838ed6f2529b85fba24a
len 3072 b98cb0ff3623be03326b373de6b9095218513e64f1ee2edd2525c7ad1e5cffd2
len 4096 015094013f57a5277b59d8475c0501042c0b642e531b0a1c8f58d2163229e969
```

与 `crates/wb_world/src/hash/tests.rs:230-271` 常量 10/10 相同。

### 8.2 官方 crate vs 自写标量吞吐（同进程、16 MiB、7 次中位）

```
wb_world scalar 16MiB:       20.822 ms ( 768.4 MiB/s)
official blake3 1.8.9 16MiB:  4.291 ms (3729.0 MiB/s)
speedup: 4.85x
```

### 8.3 独立字节流复核（`/tmp/wbhash_verify`，依赖官方 `blake3 1.8.9` + worktree `wb_world` 路径）

```
world_hash match official blake3: true
world_hash_with_extras match: true
chunk_world_hash match: true
world_hash_chunked match: true
hash_elem_layer match: true
state_hash != world_hash: true
```

（地图 128×128、9 个写入格跨块/边界、2×2 暖层块含 grazed/recover/aux 与非零块 + allocated-zero 块；元素层 3×2 块含空分配块与 Water/aux=9/temp=-250/32767 块。）

### 8.4 `StateHashCache` 跨实例陈旧探针（`/tmp/wbhash_verify/src/bin/stale.rs`）

```
A cache==full: true
B cached==full: false (stale if false)
recomputed chunks on B: 0
```

（A、B 均为 64×64，各 `set_elev(1,1, 100/999)` 一次 → 块 0 revision 同为 1；同一 `StateHashCache::new(0)` 先算 A 再算 B → 返回陈旧摘要、0 块重算。）

### 8.5 合并模拟（`/tmp/wbhash_merge_sim`）

- `git merge-file --diff3`：`eco.rs` 0 冲突；`lib.rs` 2 冲突；`elem.rs` 0 冲突标记但 `cargo check -p wb_world` 报 `E0592`×5（`kind_slice`/`aux_slice`/`set_kind_at`/`set_aux_at`/`set_temp_cx10_at` duplicate definitions）。
- 按 §5.3 手工解决后：`cargo fmt --check` 0；`cargo clippy -p wb_world --all-targets -- -D warnings` 0；`cargo test -p wb_world`：lib 160 passed / property 5 / terrain_contract 10 / doctests 4 全过。
