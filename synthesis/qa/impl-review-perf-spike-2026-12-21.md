# perf-spike 审校报告（`review-fixes-a`，2026-12-21）

- 被审：`fix/perf-spike @ b8005e5250b4e73192327c25626837480a4de69f`（审校期间 tip 多次演进，见 §1）；审校收尾 main `ecfd0ba`。
- 审校者：独立子进程 review-fixes-a（只读分支；临时 worktree 与 target 已清理）。
- 结论：**可合（Pass），8.6/10，P0×0 / P1×0 / P2×5**。合并前必改项：无。

## 1. 分支演进（审校期间观察）

```
开工：bbc5347 (merge main e8ee520) → 2b9dbc0
后：920df95 perf(ai) MacroLife 缓存 → e05830e test → 37ce2eb merge main(01bda43) → 3152c16 light StateHash@50
→ 546ed63/843de17 merge main（16E decode arms / CI / art R2）→ a287336 fix light digest 只折 PartsHash 槽位系统
→ 0ea1362 docs → b8005e5 clippy needless_range_loop
```

`git -C game log --oneline main..fix/perf-spike`（最终）：`b8005e5 0ea1362 a287336 843de17 546ed63 3152c16 37ce2eb e05830e 920df95 2b9dbc0 bbc5347 6b1182a`。
`git merge-tree --write-tree main b8005e5` → exit 0，tree `4aaf460`（对 `ecfd0ba`），**0 冲突**。
`git diff --stat main b8005e5`（相对最新 main 的净变化）：`crates/wb_core/src/blake3.rs` +165、`crates/wb_sim/src/session/host.rs` +548/−56、`crates/wb_sim/src/ai/life.rs` +51/−7、笔记 1（其余为 main 领先 B 的提交）。

## 2. 审校期间发现并已被作者后续 tip 修复（记录）

| 观察 tip | 问题 | 修复提交 | 核实 |
|---|---|---|---|
| `37ce2eb` | 不编译：`impl Dec for MacroLife` 漏 `cached_hash`（E0063 `ai/life.rs:908`） | `3152c16` | `wt-BM3` 编译通过 |
| `3152c16` | 轻量摘要折入 `powers` 指纹与 `self.revision` → `save_v0_roundtrip::save_load_continue_matches_continuous_run_with_commands` 失败（tick 100/140 `state_hash` 不等；T2 恢复重建空 `PowerSystem`、revision 不还原） | `a287336` | `wt-BM3` 该测试 12/12 passed |
| `843de17` | `compute_light_state_hash` 的 `revision`/`powers` 同上；`a287336` 后仅 7 个有槽位系统 | 同上 | 同上 |

（注：在 `wt-BM2` 首次跑 `save_v0_roundtrip` 失败后，我用 `wt-MAIN3`（main）复跑 12/12 passed 确认是 B 引入；随后发现作者已发 `a287336` 修复并在 `wt-BM3` 复跑全绿。）

## 3. 修复内容审阅（最终 tip）

### 3.1 字节一致的增量地形摘要（`crates/wb_core/src/blake3.rs`、`host.rs::TerrainDigestCache`）

- `wb_core::blake3` 新增：`ChainingValue([u32;8])`（`ZERO`）、`leaf_chaining_value(chunk_index, &[u8;1024])`（`ChunkState::new(IV, idx, 0)` + `update` + `output().chaining_value()`）、`parent_chaining_value`（`parent_cv(&l,&r,&IV,0)`）、`hash_from_leaves(leaves,last_chunk)`（`add_chunk_chaining_value(cv, i+1)` 重放 + 末块 `ChunkState::new(key, leaves.len(), flags)`）、`hash_from_block_cvs(blocks,total_chunks,last_chunk)`（直接写 `cv_stack`/`cv_stack_len`/`chunk_state` 后 `finalize`）。与流式 `Hasher::update/finalize` 等价由 `incremental_leaf_merkle_matches_streaming_hash`（长度 1..10000 与 25+16×4096，单叶翻转）及 35 组官方向量覆盖。
- `TerrainDigestCache`：字段 `width/height/revisions/leaf_cvs/base/tree/tail/digest/dirty_flags/dirty_leaves/level/next_level`。`sync`：尺寸或块数变化或 `base==0` → `rebuild`；逐块比 `revision`，变化块按行计算覆盖的字节区间 `[HEADER+16*first, HEADER+16*last)` → 叶区间 `l0..=l1` 置脏；无变化直接返回；对每个脏满叶 `fill_terrain_stream` 重算 `leaf_chaining_value`，与旧 CV 比较，不同才更新 `tree[base+leaf]` 并记 `dirty_leaves`（升序唯一）；末块（`leaf == leaf_cvs.len()`）重填 `tail`；`dirty_leaves` 逐层去重上推父节点；`combine_root` 按 `n_full` 二进制分解从树取块 CV + `hash_from_block_cvs`。
- `fill_terrain_stream(world,width,height,start,end,out)`：头部 17 B 标签 + w/h u32 LE；`cell_idx = (start-HEADER)/16`，`y=cell_idx/w, x=cell_idx%w`；每段到「块右边界 `(((x>>5)+1)<<5).min(w)`」或「`last_cell`」；`hot.get(((y&31)<<5) | (xx&31))`；`encode_terrain_cell` 字段序 `biome,resource,elev as u16 LE,water,moist,temp as u8,veg,tree,flags,flow_dir,state,owner LE` 与旧 `hash_terrain_cell` 逐字节一致（`update_u16/u32` 为 LE）。`debug_assert_eq!(out.len(), end-start)` 仅在 debug。
- 关键正确性前提核实：`ChunkHot` 为 SoA，`Chunk::cell(x,y)` 用 `(y<<5)|x`；`WorldMap::cell` 用 `cy*chunks_x+cx`；热层无 `hot_mut`；全部写经 `Chunk::touch` bump revision（`clear_dirty`/`wake` 不改数据不 bump）；`world.cell()` 有越界断言但 `fill_terrain_stream` 只在 `cell_idx<=last_cell<n_cells` 时调用。
- 测试 `incremental_terrain_digest_matches_full_recompute`：64×64/96×64/128×128，初建、命中、多位置 `set_moist`（含块边界）、`write_cell`（负 elev/temp、owner）、同尺寸重建、尺寸变化（→ 64×96）与 `terrain_digest` 参照逐字节比对；`session_terrain_cache_matches_reference_after_steps` 120 tick 真实会话 `snapshot_state_hash().parts.terrain` 与现算参照一致。

### 3.2 `@50` 轻量 / `@400` 全量（`host.rs::refresh_cadence`、`compute_light_state_hash`）

- `refresh_cadence`：`world_due`（tick%400==0）→ `compute_state_hash()` 并写 `last_state_hash`/`state_tick`/`last_world_hash`/`world_tick`；否则 `state_due`（tick%50==0）→ `compute_light_state_hash()` 仅写 `last_state_hash`/`state_tick`。
- `compute_light_state_hash`：域标签 `WB-SIM-STATE-v1` + `seed,tick,epoch,world_id,content_hash,rule_hash,terrain` + 仅 `PartsHash` 槽位系统（econ/life/poli/ai/story/weather/fauna）的 `name‖state_hash` + 7 个 part 摘要；`parts.terrain` 来自增量缓存；不调 `canon_world_hash()`、不覆盖 `last_world_hash`。
- 与 `wb_api::GameSession` 契约一致（`state_hash` 轻量 @50、`world_hash` @400、检查点处 `state_hash().world_hash == world_hash()`）；`snapshot_state_hash()`/`compute_world_hash()`/存档/`rehash_now()` 仍全量 WBH2。
- 测试 `cadence_light_state_hash_at_50_and_full_wbh2_at_400`：450 tick，每个 @400 断言 `state_hash()==snapshot_state_hash()` 且 `.world_hash==world_hash()`；每个非 @400 的 @50 断言 `world_hash != sim.world_hash()`、`parts.terrain == terrain_digest` 参照、`state_hash() != snapshot_state_hash()`；450 后 `world_hash()` 仍等于上个 @400。

### 3.3 `MacroLife` 哈希缓存（`ai/life.rs`）

- `cached_hash: u64` 新字段；`new()`/`Dec::dec()` 末尾 `this.cached_hash = this.compute_state_hash()`；`step()` 末尾（`n==0` 早退之后）同；`state_hash()` 返回缓存；`compute_state_hash()` 为逐字段重算（原实现）。`groups` 私有，`MacroLife` 唯一 `&mut self` 方法是 `step`；`Fenwick::add` 是 `Fenwick` 的公开方法，外部无法经 `MacroLife` 拿到可变 `Fenwick`。
- `PartialEq` derive 现包含 `cached_hash`（两实例同状态必同缓存，构造/Dec/step 均同步，等价性不变）。
- 测试 `t0_life_macro_state_hash_cache_matches_recompute_after_every_step`（构造与 50 步后缓存==重算，同种子同步一致、多步不同）。

### 3.4 性能数字（来自 `tmp/recovery/*.stdout.json`，本次未重跑 longrun）

| 运行 | p99 | max | verdict | final_state_hash |
|---|---|---|---|---|
| 512² 基线 `perf-512` | 33.01 ms | 51.33 | FAIL | `0x316dfc120085e488` |
| 512² fix `perf-512-fix` | 2.34 ms | 21.50 | WARN（>regular 2，≤peak 4） | `0x316dfc120085e488` |
| 512² fix1/2/3 | 1.32 / 1.07 / 1.11 ms | 2.76 / 2.10 / 2.48 | PASS | `0xb4285aff6a065236`（9dc0e00 基线 hash） |
| 1024² 基线 `perf-1024` | 137.11 ms | 222.76 | FAIL | `0x9701315f5e314059` |
| 1024² fix1/2 | 1.29 / 1.13 ms | 21.67 / 2.98 | PASS | `0xfae312449ea96266` |

前后同基线 `final_state_hash` 逐字节一致，验证「不改 WBH2 金值」。未改 `PERF_BUDGET`/`thresholds.json`/预算常量。

## 4. 实跑证据（`wt-BM3` = main@`ecfd0ba` × `b8005e5`，独立 target）

`wb_core --lib blake3` 13 passed/1 ignored；`wb_sim --lib terrain_cache_tests` 3 passed；`wb_sim --lib ai::life` 13 passed；`wb_sim --test session_root` 47 passed；`wb_sim --test save_v0_roundtrip` 12 passed；`wb_headless --test session_codec_roundtrip` 3 passed。全 0 failed。

## 5. 问题清单

| # | 级别 | 项 | 证据/建议 |
|---|---|---|---|
| P2-1 | P2 | `MacroLife::step` 的 `n==0` 早退不更新 `cached_hash` | `ai/life.rs` `if n == 0 { self.ticks += 1; return st; }` 在 `cached_hash = compute_state_hash()` 之前；空群体实例 step 后 `state_hash()` 陈旧。生产默认 20,000 组不触发，但 `Dec` 可解出 0 组；建议早退前重算或把赋值提到 `return` 前 |
| P2-2 | P2 | 轻量摘要 rustdoc 陈旧 | `host.rs:1504` 仍写「`weather`/`ai`/`econ`/`life`/`poli`/`powers`/`story` 的 `state_hash`」，实现已不含 `powers`；建议同步 |
| P2-3 | P2 | `@50` `state_hash().world_hash` 语义变更 | 非 @400 为 `WB-SIM-STATE-v1` 轻量摘要、不含 `powers`/`revision`；powers 状态单独变化时 @50 摘要不变。消费方须用 @400/`snapshot_state_hash()`/`compute_world_hash()`（笔记已披露） |
| P2-4 | P2 | `blake3` 新公开函数用 `assert!` | `hash_from_leaves`/`hash_from_block_cvs` 对 `last_chunk` 长度、`blocks.len()>54` panic（`# Panics` 已文档化）；内部输入恒合法，但公开 API 属 panic 面，可改 `debug_assert!`+前置条件或返回 `Option` |
| P2-5 | P2 | 文档基线 hash 两套数字 + 本次未复跑 longrun | `PERF-spike.md` 基线表列 `0x316dfc…`（f67303a 构建）而笔记 Consequences 写「T2 前 `0xb4285aff6a065236`」（9dc0e00）；建议注明对应基线 commit。longrun 未在本次重跑（沿用 recovery JSON） |

## 6. 结论

**可合（Pass），8.6/10，P0=0、P1=0、P2=5。** 合并前必改项：无（建议合并时顺手修 P2-1、P2-2）。
