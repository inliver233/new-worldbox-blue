# multiscale-pyramid 多尺度摘要/缩放原型（I-04 / MS-01…37 最小验证；33 测试全过；纯 std；3 次中位）

> 原型：`prototype/multiscale-pyramid/`（纯 Rust、std-only 零外部依赖、`#![forbid(unsafe_code)]`、整数/定点、确定性；`README.md`、`src/{lib,rng,world,pyramid,zoom,minimap,detail,catchup,bench,main,tests}.rs`、`results/run{1,2,3}.txt`、`results/median.txt`、`results/tests.txt`）。
> 口径：`[原型实测·开发机]` `[原型未迁移]`。主机 i7-12700H（20 逻辑核）/ 15.8 GiB / Win11 10.0.26100 / rustc 1.100.1 release（opt3 / lto=thin / cgu=1）；**32 并发背景负载**；3 次完整运行取中位（性能项标 `[波动]` 者 3 次间差异 >10%）；固定 seed `0x5EED1234ABCD0001`；`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings` 通过；33 项单测 release/debug 均过（`results/tests.txt`）。数字不是验收阈值，整机验收只认 `wb_headless bench`（DR-06 / GAP-P18）。
> 本文件独立成文，`prototype-results.md` 末尾仅留链接，避免并发追加冲突。对应 `synthesis/ideas/I-04-multiscale-world-zoom/verdict.md`（部分采纳路线 D′）与 `synthesis/blueprint/ext-research-multiscale-world-zoom.md`（MS-01…37）。

## 0. 范围与交付对照

| 任务书要求 | 原型实现 |
|---|---|
| 基础世界 256²/512²/1024²；格字段（地形/biome/pop/food/biomass/owner）；确定性 PRNG；真值矩形聚合 | `world.rs`：`Cell` 16 B（`#[repr(C)]`：terrain u8/biome u8/owner u16/pop u32/food u32/biomass u32）；SplitMix64 行主序固定 6 次/格、零浮点；`truth_rect`/`truth_total` |
| `SummaryPyramid`（L0 格级、L1=32×32、L2=4×4 块、L3=16×16 块…→1 格）；守恒误差 0；只读派生；dirty 懒重算 vs 全量；测时 | `pyramid.rs`：`Summary` 40 B；层级 32→128→512→2048→…→1×1；`rebuild_full`（幂等）、`mark_chunk_dirty/mark_cell_dirty`、`rebuild_dirty(budget)`、`flush_dirty`、`verify_conservation`、`content_hash`；`rev` 仅内容变化递增 |
| `ZoomLadder`/概览采样：ppc 选级、屏幕→摘要格整数映射、锚点保持、最近邻、边界钳制、纯函数 | `zoom.rs`：`ZoomLadder{ppc_q16, cam_x_q16, cam_y_q16, view 640×360}`；`select_level`（ppc≥1→L0；ppc<1→对数最近摘要层，平局取更细）；`screen_to_world_q16`/`world_q16_to_screen_px`（i128 定点、像素中心）；`apply_zoom`；`sample_screen(_at_level)`；`band_for` |
| 小地图 128×72/320×180：金字塔采样 vs 直接扫全图 | `minimap.rs`：`render_minimap_pyramid`（O(mw·mh) 摘要点采样）与 `render_minimap_direct`（O(W·H) 面积平均、总量=真值） |
| `DetailProvider`/`ChunkDelta` 最小；同 seed 逐字节一致；delta 还原；三层契约 | `detail.rs`：`GenCtx{world_seed, gen_version, content_hash, world_size}`、`ChunkKey`、`DetailCell` 4 B、`ChunkView` 4,104 B、`HashDetailProvider`（`materialize_chunk/summarize_chunk/gen_hash`）、`ChunkDelta`（1024-bit 位图+全序 fields+`edit_range`，`CD1\0` 编码/解码校验） |
| `CatchUpBatcher`：L3 宏观态按 `budget_cells/tick` 分帧展开到 L1/L0；分帧==一次性；每 tick 成本；对照 lod | `catchup.rs`：L3=512×512 宏观区；`ExpansionPlan`（权重 `1+hash2%64`+前缀区间）；`expand_chunk_into`（望远镜整数分配，误差 0）；`CatchUpBatcher::step`；`macros_from_pyramid`；`verify_macro_totals` |
| 4096² 门控测算（只估算/外推） | `bench.rs::extrapolation_lines` + §5 |
| ≥22 测试；基准 3 次中位写 `results/run1..3.txt` | 33 项单测全过；`results/run1..3.txt` + `results/median.txt` + `results/tests.txt` |

## 1. 实测结果（3 次运行中位；`results/median.txt`）

### 1.1 摘要金字塔全量重建

| 规模 | 格数 | 块数 | 层/节点 | 摘要常驻 | 全量重建中位（3 run） | 单格成本 | 顶层 pop = 真值 | 守恒 | 内容哈希（3 run 同） |
|---|---:|---:|---|---:|---|---:|---|---|---|
| 256² | 65,536 | 64 | 3 层 / 69 | 2,829 B | **0.085 ms**（0.079 / 0.145 / 0.085）`[波动]` | 1.3–2.2 ns/格 | 384,834 | ok | `ff079a9a910cb054` |
| 512² | 262,144 | 256 | 3 层 / 273 | 11,193 B | **0.370 ms**（0.556 / 0.370 / 0.342）`[波动]` | 1.3–2.1 ns/格 | 1,535,003 | ok | `d94c5cdab8b1209e` |
| 1024² | 1,048,576 | 1,024 | 4 层 / 1,093 | 44,813 B（43.7 KiB 摘要 + 1,093 B dirty） | **1.542 ms**（2.154 / 1.496 / 1.542）`[波动]`；min 1.496 | ≈1.4–2.1 ns/格 | 6,144,258 | ok | `68d5a3927b7ae7fd` |

- 层级：256²/512² = 3 级（32/128/512 格，top 1×1）；1024² = 4 级（32/128/512/2048 格，top 1×1）。L1 网格 8²/16²/32²。
- 幂等：源不变二次全量重建 `changed=0`、`rev` 不变、哈希不变（测试 `pyramid_rebuild_idempotent_no_source_change`）。
- 守恒：L1 逐块对照格级真值、上级对照子级之和（pop/food/biomass/cell_count/max_pop），误差恒 0（测试 `pyramid_conservation_against_truth_all_levels`、`verify_conservation`）。
- 源修改 → dirty 重建与「同副本全量重建」逐字段相等（含 `rev`；测试 `pyramid_modify_source_then_rebuild_consistent`、`pyramid_dirty_matches_full_with_small_budget`）。

### 1.2 dirty 单块懒重算（1024²）

| 项 | 值 |
|---|---|
| 操作 | 改 1 格 → `mark_cell_dirty` → `rebuild_dirty(budget=16)`（L1→L2→L3→L4 = 4 节点） |
| 单轮（1,000 轮） | **2.700 µs**（2.8 / 2.7 / 2.7）；p95 3.3–3.6 µs；max 11.7–13.0 µs |
| 对拍 | `dirty==full true`（含 `rev`）；守恒 ok；终态哈希 `521a30aabd8748f0`（3 run 同） |
| 结论 | 单块比全量便宜 ≈570×；脏块 > ~N/2 时全量更划算（1024 块全脏 ≈2.8 ms vs 全量 1.5 ms） |

### 1.3 小地图重建（1024²；金字塔采样 vs 直接扫全图）

| 目标 | 选层 | 像素 | 金字塔采样 | 直接扫全图（1,048,576 格） | 加速比 | 像素哈希（3 run 同） |
|---|---|---:|---|---|---:|---|
| 128×72 | L1 | 9,216 | **28.2 µs**（28.7 / 28.0 / 28.2） | 2,915 µs（2498–3350）`[波动]` | **103.4×** | `cdef26e97c48850e` |
| 320×180 | L1 | 57,600 | **284.6 µs**（289.6 / 284.6 / 177.2）`[波动]`；安静 min **177.2 µs** | 4,772 µs（4610–5772）`[波动]` | **16.8×**（安静口径 **26.9×**） | `c06fbc1b08391f8b` |

- 金字塔采样 ≈ **3.0 ns/像素**（与地图格数解耦）；直接扫描 ≈ 4.5–5.5 ms。
- 语义：金字塔 = 摘要点采样（逐像素可核对 `summary_at(L, x/32, y/32)`）；直接扫描 = 精确面积平均（64×64/64×36 总量=真值，测试断言）。

### 1.4 ZoomLadder / 概览采样

| 项 | 结果 |
|---|---|
| 选级（1024²） | `1.0 → L0/Far`；`0.5 → L1/Overview`；`0.25 → L1/Overview`；`1/64 → L1/Overview`（32 与 128 对数平局→更细）；`1/128 → L2/Overview`；`0.01 → L2/Overview` |
| 20k 可见块采样/帧（每帧选级一次） | **Overview ppc=0.5（L1）162.1 µs**（8.1 ns/query）；**Far ppc=2.0（L0）113.3 µs**（5.7 ns/query）；**Near ppc=16.0（L0）114.8 µs**（min 113.2；run1 289.3 负载尖峰 `[波动]`） |
| 整帧 640×360 概览采样（230,400 px @ppc=0.5，L1） | **2,018.7 µs/frame**（≈8.8 ns/px；纯采样上界；生产走烘焙纹理 1 次 draw） |
| 锚点保持（多锚点 × 0.25×/0.5×/1×/2×/4×/16×/48×） | 漂移 **0 Q16 单位 = 0 虚拟像素**（门限 ≤1 虚拟像素/轴）；`apply_zoom` **3.0 ns/call** |
| 最近邻/半像素 | ppc=1、cam=(320,180) 格：640×360 全像素中心映射 `(sx,sy)` 精确、逆映射精确；ppc=2：`(0,0)→(0,0)`、`(639,359)→(319,179)`；边界钳制无 panic |

### 1.5 CatchUpBatcher 分帧展开（L3=512² 宏观态 → L1/L0）

| 场景 | 块/宏观区 | 预算（格/tick） | 块/tick | ticks | 每 tick 中位 | 总墙钟（run1） | 分帧==一次性 | 守恒 |
|---|---|---:|---:|---:|---|---:|---|---|
| 1024² | 1,024 / 4 宏观区 | 4,096 | 4 | 256 | **38.5 µs/tick**（40.7 / 38.5 / 37.3） | 8.1–14.0 ms | true | 误差 0 |
| 1024² | 1,024 / 4 宏观区 | 8,192 | 8 | 128 | **61.1 µs/tick**（59.4 / 61.4 / 61.1） | 8.0–8.8 ms | true | 误差 0 |
| 1024² | 1,024 / 4 宏观区 | 16,384 | 16 | 64 | **161.8 µs/tick**（174.7 / 161.8 / 141.6）`[波动]` | 8.1–10.9 ms | true | 误差 0 |
| 1024² 一次性 | 1,024 | — | — | 1 | **4.775 ms**（4.805 / 4.773 / 4.775）≈4.6 ns/格 | — | 基准 | 误差 0 |
| 256² | 64 / 1 宏观区 | 1,024 | 1 | 64 | **4.6 µs/tick**（4.6 / 4.6 / 4.6） | — | true | 误差 0 |

- `ExpansionPlan::new(1024²)` 构建 **4.166 ms**（4.18 / 3.59 / 4.17）`[波动]`（1M 权重哈希，一次性/可缓存）。
- 终态哈希：1024² `f7d4f4bc429eee7b`、256² `49822d9f797e4c7e`（3 run 同）；`batched==oneshot true`；`max_cells/tick ≤ budget`；`verify_macro_totals ok`。
- 多宏观区对拍（测试）：1024² 分帧展开 → 重建金字塔 → L3 4 个宏观区 pop/food/biomass 与原金字塔逐项相等。
- **对照 `lod-catchup-bench`**：Background 20k/200k 组 14.9/194.1 µs/tick（40 tick 错相）；`catch_up` 1000 组 0→400 tick 1.078 ms、折叠 period=40 0.230 ms；误差 ≤1.64% 单组 / ≤0.09% 聚合（`prototype-results-lod.md`）。本原型是**守恒账本展开（误差 0）**而非积分近似；每 tick 4.6–162 µs 同量级，同结论：**切回视野/概览返回必须按固定配额分帧**（`CatchingUp` 过渡态 + `pending_chunks`/`deferred_catchup`）。

### 1.6 DetailProvider / ChunkDelta（1024²，1,024 块）

| 项 | 值 |
|---|---|
| 物化 1,024 块 | **3.841 ms** 中位（3.955 / 3.841 / 2.139）`[波动]`；安静 ≈2.1 ms → **≈2.1–3.9 µs/块**（1,024 次 `hash2`/块） |
| `gen_hash` | == `view_hash(基线)`（测试断言）；`detail_hash=4b98b771ce883002`（3 run 同） |
| `ChunkDelta` 往返 | 134 fields → 830 B（`CD1\0` 规范化）；`decode(encode)==delta`；`materialize(Some(delta)) == 手工编辑视图`；未改块不变；错块 `BadDelta`；截断/坏 magic/非升序/mask 不一致 → `None` |
| 纯函数性 | 同 `(seed, gen_version, content_hash, world_size, key)` 双实例逐字节一致；换 seed/gen_version/content_hash 均改变 `gen_hash` |

### 1.7 确定性 / 结构尺寸 / 内存

- `pipeline_hash(256²)`（世界+金字塔+小地图+64 块 detail+补结）= `d3f6311fd32de10b`（run1==run2，3 run 相同）；`world1024` 双实例 `aa40b33e0c6f82a6`（equal）。
- 尺寸：`Cell` 16 B、`Summary` 40 B、`MinimapPixel` 16 B、`DetailCell` 4 B、`ChunkView` 4,104 B、`MacroSummary` 24 B。
- 摘要金字塔常驻（含 dirty）：1024² **44,813 B**（43.7 KiB 摘要 + 1,093 B dirty）；节点 1,093（L1 1,024 + L2 64 + L3 4 + L4 1）。

## 2. 4096² 门控测算（`[推算]`：按格数线性外推；未实际分配 4096²；非承诺）

| 项 | 1024²（实测） | 2048² `[推算]` | 4096² `[推算]` |
|---|---:|---:|---:|
| 热层 16 B/格 | 16.0 MiB | 64.0 MiB | **256.0 MiB** |
| 暖层 2 B/格 | 2.0 MiB | 8.0 MiB | **32.0 MiB** |
| 摘要金字塔（L1+，40 B/节点 + dirty） | 43.7 KiB | 170.7 KiB | **682.7 KiB**（17,477 节点） |
| 全量重建（中位 1.542 ms ×4/×16） | 1.54 ms | ≈6.2 ms | **≈24.7 ms** |
| 单块 dirty 重算 | 2.7 µs | 2.7 µs | **2.7 µs**（常数） |
| 小地图 320×180 / 128×72 | 177–285 / 28.2 µs | 同左 | **同左**（采样数固定） |
| ZoomLadder 20k 采样/帧 | 113–162 µs | 同左 | 同左（与格数无关） |
| `ExpansionPlan` 构建 | 4.17 ms | ≈16.7 ms | **≈66.7 ms**（一次性，可缓存/懒建） |
| catch-up 一次性展开 | 4.78 ms | ≈19.1 ms | **≈76.4 ms**（**不可单帧**） |
| catch-up 分帧 budget=8192 格/tick | 61.1 µs/tick × 128 tick | 同左 | **61.1 µs/tick × 2,048 tick**（≈125 ms 总墙钟，分片） |
| Detail 全块物化 | 3.84 ms | ≈15.4 ms | **≈61.5 ms**（按需 LRU） |
| 全图 `world_hash`（引 save-bench 22.2 ns/格） | 23.2 ms | 93.7 ms | ≈0.37 s（400 tick/存档/分片） |
| 8T 世界生成（引 worldgen-bench） | 234 ms | 941 ms | ≈3.8 s |

**建议 go/no-go 阈值（13 章 / `PERF_BUDGET` / I-04 4096² 实测门控；待 `wb_headless bench` 3 次中位，任一不过只保留 2048²）**：① 8T 生成 ≤5 s（外推 ≈3.8 s）；② 全图 `world_hash` ≤0.5 s 且 400 tick 一次/存档/检查点（≈0.37 s）；③ 稳态 RSS ≤1.5 GiB（热 256 + 暖 32 + 生成期临时 320 + 摘要 <1 + 引擎/渲染；若保留 S0 缩略图 1 B/格 再 +16–21 MiB）；④ 摘要全量重建 ≤50 ms（≈25 ms）或只用 dirty（2.7 µs/块）；⑤ catch-up 禁一次性（≈76 ms），按 `budget_cells` 分帧（8192 格/tick ≈61 µs/tick，全图 2,048 tick 分片）；⑥ 单步 P95 ≤8 ms；⑦ `ExpansionPlan` 构建 ≈67 ms 放加载/进入概览异步阶段或改按需 hash（省 2 B/格权重）。

## 3. 测试（33 项全过；`results/tests.txt`）

- 世界/金字塔（11）：`layout_sizes_match_contract`、`world_generation_deterministic_and_seed_sensitive`、`truth_rect_matches_full_and_subrects`、`pyramid_level_structure_for_all_sizes`、`pyramid_conservation_against_truth_all_levels`、`pyramid_rebuild_idempotent_no_source_change`、`pyramid_modify_source_then_rebuild_consistent`、`pyramid_dirty_matches_full_with_small_budget`、`pyramid_dirty_single_chunk_propagates_to_root`、`pyramid_rev_monotonic_and_content_change_only`、`pyramid_hash_changes_on_edit_and_dirty_rebuild_matches_full_hash`。
- ZoomLadder（7）：`zoom_level_boundaries`（ppc=1/0.999/0.5/0.25/1÷64 平局/1÷128/1÷512/1÷2048）、`zoom_band_thresholds`、`zoom_screen_to_world_exact_at_ppc1_no_half_pixel_drift`、`zoom_nearest_sampling_pixel_centers_and_summary_mapping`、`zoom_anchor_hold_zoom_in_and_out`、`zoom_world_to_screen_inverse_across_ppc`、`zoom_boundary_clamp_no_panic`。
- 小地图（3）：`minimap_level_choice`、`minimap_pyramid_pixels_match_summary`、`minimap_direct_totals_match_world_and_area_average`。
- Detail/Delta（7）：`detail_materialize_deterministic_two_instances`、`detail_gen_hash_sensitive_to_seed_version_content`、`detail_summarize_matches_materialize`、`detail_out_of_bounds_rejected`、`chunk_delta_roundtrip_encode_decode`、`chunk_delta_apply_restores_edited_view`、`chunk_delta_decode_rejects_corruption`。
- CatchUp（4）：`catchup_oneshot_equals_framed_256`、`catchup_budget_variants_all_equal`、`catchup_pending_and_ticks_remaining`、`catchup_conservation_and_pyramid_consistent_multi_macro`。
- 确定性（1）：`deterministic_pipeline_two_instances_hash_equal`。

## 4. 对 10/11/13/26 章与 I-04 后续的建议（供主进程裁决）

1. **10 章（ZoomLadder / 概览带）**：`ppc≥1` 格级、`ppc<1` 摘要层选级与锚点保持可行且零浮点；`ppc=1/0.5/0.25` 边界与平局规则（`1/ppc=64` 取更细 L1）可直接写入 10 §4 `select_level` 伪代码；锚点漂移门限 ≤1 虚拟像素/轴，实测 0（同一整数偏移函数反解相机）；`band_for` 阈值（1/4/16）与 10 章一致，滞回状态机待生产。
2. **10/11 章（摘要金字塔 / 小地图）**：L1=32×32、L2=4×4 块（128 格）、L3=512 格…top=1×1 层级与 40 B `Summary`（`sum_pop/sum_food/sum_biomass/cell_count/max_pop/rev/mode_owner/mode_biome`）已验证；1024² 仅 43.7 KiB、全量 1.5 ms、单块 dirty 2.7 µs；小地图 128×72 28 µs / 320×180 177–285 µs（vs 直接扫全图 2.9/4.8 ms，17–103×）。建议 11 章消费 `SummaryPyramid` 并区分「摘要点采样」与「面积平均」语义。
3. **13 章（`CatchUpBatcher`）**：L3=512×512 宏观态按 `budget_cells/tick` 展开可行：8192 格/tick ≈ **61 µs/tick**（1024²）、256² 1 块/tick 4.6 µs/tick；分帧==一次性逐位相同、守恒误差 0；与 `lod-catchup-bench`（14.9/194.1 µs/tick、误差 ≤1.64%）结论一致 → 支持 `CatchingUp` 过渡态、`deferred_catchup` 计数、固定配额与 40 tick 折叠并行。
4. **12 章（`DetailProvider`/`ChunkDelta`）**：`hash2(seed, gen_version, content_hash, x, y)` 占位 + `CD1\0` 稀疏 delta 往返通过；全物化 ≈2–4 µs/块（LRU 按需）；`gen_hash` 只覆盖纯生成基线（不含 delta），delta 单独落盘。
5. **14/26 章（测试族）**：33 项测试可映射为最小清单：`summary_conservation`、`overview_pyramid_dirty_rebuild`、`zoom_anchor_hold`、`zoom_band_hysteresis`（仅阈值已测）、`detail_provider_deterministic/idempotent`、`sparse_save_roundtrip`、`gen_hash_sample_verify`、`catchup_batch_order_invariance`、`observer_zoom_invariance`（缩放/采样只读；`world_hash` 不变性待接 `wb_sim`）。
6. **I-04 后续**：本原型支持「部分采纳路线 D′」的三项已采纳子项（连续缩放+概览、派生摘要金字塔、观察一致性测试族扩展）；4096² 仍按 §2 门控，不提前承诺。

## 5. 未覆盖 / `[待验证]`

- 未接入真实 `wb_world`（`TerrainBase`/`ChunkHot`/`world_hash`/`StateHash@50`/`world_hash@400`）、`wb_render`（Bevy/wgpu/烘焙页/48 B 实例/纹理上传）与 `wb_sim`（`SimMode`/`F_n`/`catch_up` 积分/迟滞状态机/`T-PF-04` 相机无关）；摘要/小地图/缩放未与生产类型对拍。
- `CatchUpBatcher` 只验证守恒展开与分帧，不含积分误差与 `CatchingUp` 状态机；`pending_chunks` 为占位。
- 未实现 log2 指数平滑输入（80–120 ms）、Linear 过渡/150 ms 回落、近景吸附 `{16,32,48}`、滞回带。
- `mode_biome/mode_owner` 为「子摘要众数的 cell_count 加权众数」，非全局精确众数；精确众数需保留直方图。
- 非整除/非方形地图代码按 `ceil_div`/边界编写但测试仅覆盖 256²/512²/1024² 方形。
- 4096² 全部为 `[推算]`，未计缓存局部性/串行段/分配器峰值；须 `wb_headless bench` 实测。
- 空闲机复测（本轮 32 并发负载，部分 run 约 1.5–2× 波动，已标 `[波动]` 并列 min）。
