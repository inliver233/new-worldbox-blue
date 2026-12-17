# I1 `wb_world::hash` 实现审校摘要（task `i1-wbhash`，commit `c063d99`）

**结论：有条件通过（Conditional Pass），总评 7.8/10；P0×0 / P1×5 / P2×12。** 门禁全绿：`cargo fmt --check` 0、`clippy --workspace --all-targets -- -D warnings` 0、`cargo test --workspace` 全过（wb_world 77 lib＝51+26、property 5、terrain_contract 10、doctests 3；wb_core 120+4+3+2+5+6；wb_api 12+1；wb_sim 70+1）；`#![forbid(unsafe_code)]`、仅依赖 wb_core、零第三方依赖、库代码无 `unwrap/expect/panic!/HashMap/f32`；worktree `git status` 空；未改 game 仓库/未操作 git 写/未读 `repos/`。

**通过项**：逐字段 16 B `cell_record`（不读原始字节、`flags & !(SPARE4|SPARE7)`）、全局行主序、暖层 `allocated-zero ≡ unallocated` 与 `aux` 全零 ≡ 未分配、元素层 `kind` 全 0 ≡ 未分配、派生/`ChunkMeta`/叙事/诊断排除，均与 R0 §1.2–1.5/INV-09 一致；`HashPart` extras、`StateHash` 增量=全量（160 步随机编辑）、`HashCadence` 50/400/命令/存档/检查点与 `world_hash_period=0` 禁用、`FirstDivergence` 行为与测试正确；26 项测试实测存在且全过。**BLAKE3 独立复核**：用官方 `blake3 =1.8.9` crate 核对官方 10 项向量 10/10 一致；官方 crate 独立重编码 `world_hash`/`world_hash_with_extras`/`chunk_world_hash`/`world_hash_chunked`/`hash_elem_layer` 五条流（128×128，含多级 Merkle/暖层 aux/零块/元素层）全部 `true`；同进程 16 MiB 官方 4.29 ms vs 自写标量 20.82 ms（4.85×），支持 open #1 “换 SIMD 快 3–5×”推断。报告 §8 全部中位数与 `results/hash_run{1,2,3}.txt` 逐一吻合、摘要前缀 3 次一致；本审复跑绝对耗时受共享负载慢 1.7–3.3×（1024² 43.5 ms、2048² 314 ms）但摘要前缀/recomputed 断言一致、cadence 0.63 ns 一致。

**P1（需修或裁决后合入）**：
1. **合并 main `1736fc8` 不能直接 merge**：`elem.rs` 无冲突标记地自动合出 5 个重复定义（`E0592`×5：`kind_slice/aux_slice/set_kind_at/set_aux_at/set_temp_cx10_at`），`lib.rs` 2 处冲突；分支 `hash/world.rs:310` 的 `temp_cx10_slice()` 在 main `ElemChunk` 不存在（main 为 `temp_slice()`）。在仓库外临时副本按建议解决（取 main `elem.rs` + `world.rs:310` 改 `temp_slice()` + 合并 `lib.rs`）后验证：wb_world 160 lib＋5＋10＋4 doctests 全过、fmt/clippy 干净。
2. **`StateHashCache` 跨 `WorldMap` 实例返回陈旧摘要**（探针证实：两张同尺寸同 revision 计数不同内容地图复用同一 cache → `cached==full` 为 `false`、`recomputed=0`）；文档只提尺寸变化自动重建，未声明缓存绑定单一地图实例。需文档/`rebind`/`reset` 强制约定＋测试。
3. **与 main `wb_save` 双口径/同名冲突**：`wb_save::world_hash`（`WBH1‖domain‖clock/ids‖T‖W‖R‖F`，块平面热层、含时钟/实体/事件）、`state_hash_light`（采样）、`HashCadence` 枚举、`FirstDivergence`（带 detail）、自写 `blake3`（469 行）与 `wb_world::hash` 的字节流/覆盖/形状/落点全部不同；12 章 §8 规定 `HashCadence::{Every(400),…}` 枚举入 `wb_core`、`world_hash` 放 `wb_save`、`wb_core` 提供 blake3（R0 CRATE-01/10）。报告 open #3 “wb_save 仍为占位（I4）”在 main 已过期。需主进程裁决唯一口径与合并顺序（建议先合 wb_world::hash 作世界层库，另开 unify 任务，不动已合并 wb_save 行为）。
4. **覆盖缺口**：`world_hash(&map)` base 不含 `ElemChunk`（仅 `ElemLayerPart` extras；R0 §1.7 明列）、不含 `chunks_state`（`SimMode`/`last_tick`，R0 SAVE-10/12 章 §8 明列入）、实体/事件仅经 extras；`StateHash` 只覆盖热层+暖层+骨架，不含实体/事件/元素层（报告 open #2/#4 已诚实登记）。
5. **自写 BLAKE3 双副本且不在 `wb_core`**（`wb_world/hash/blake3.rs` 404 行、`wb_save/blake3.rs` 469 行）；向量仅到 4096 B（4 chunk、栈深 2），缺长向量/跨实现对照/切换 crate 后金值锁定。建议上移 `wb_core::hash` 一份实现或统一官方 crate，并用官方 `test_vectors.json`（含 ≥65536 B）＋固定地图摘要金值做门禁。

**P2（12 条，主要）**：`state.rs:27-30` 文档句子残破；“32 B 对齐 TYPE-17”易误读；根级导出 `world_hash/StateHash/HashCadence/FirstDivergence` 与 wb_save/wb_api 同名；`by*blocks_x+bx` u32 溢出卫生；`HashPart` extras 无规范段序/tag 唯一性；测试缺非方形世界、长向量、字段敏感性静默 skip 计数、缓存跨实例；`hash/mod.rs` “94 ms” 与中位 95.0、单次计时并入中位表；共享机未复现绝对值；`cv_stack` 注释/`debug_assert`；`hash_elem_layer` 尾部/`index as u32`；StateHash 无 parts 定位；`HASH` 调度约定待写 `SHARED_CONTEXT`。

**合并建议**：`git merge main` 进分支 → 手工解 `lib.rs` 2 处与 `elem.rs` 重复定义（勿接受自动合并）→ 修 P1-2 + 更新报告 open #3 → 主进程裁决 P1-3/4/5 → 合入后全量门禁 + 独占机复跑 bench + 更新 `SHARED_CONTEXT`/INBOX（`StateHashCache` 绑实例/读档 `reset()`、`HASH` 每 50 tick 用增量 StateHash、`world_hash` 仅 400/命令/存档/检查点、eco dirty 单一消费者）。

详版：`synthesis/qa/impl-review-i1-wbhash.md`（含独立验证附录 §8）。
