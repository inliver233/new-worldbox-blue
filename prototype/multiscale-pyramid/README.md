# multiscale-pyramid — 多尺度摘要金字塔 / 连续缩放 / 按需细节 / 批量补结原型

> 纯 Rust、**std-only 零外部依赖**、`#![forbid(unsafe_code)]`、整数/定点（模拟与采样路径零浮点）、确定性。
> 目标：验证 **I-04 裁决**（部分采纳路线 D′：连续缩放 + 全景概览、派生摘要金字塔、观察一致性测试族；4096² 延后附实测门控）与 `ext-research-multiscale-world-zoom.md`（MS-01…37：显示/模拟/持久化三轴解耦、事实/派生/可重建三层真实性契约、`ZoomLadder` / `SummaryPyramid` / `DetailProvider` / `CatchUpBatcher`）的**最小可跑原型**。
> 口径：`[原型实测·开发机]` `[原型未迁移]`；主机 i7-12700H（20 逻辑核）/ 15.8 GiB / Win11 10.0.26100 / rustc 1.100.1 release（opt3 / lto=thin / cgu=1）；**32 并发背景负载环境**；3 次完整运行取中位（`results/run{1,2,3}.txt`、`results/median.txt`）；固定 seed `0x5EED1234ABCD0001`。数字为原型量级，**不是验收阈值**（验收只认 `wb_headless bench` 3 次中位）。

---

## 0. 范围与交付对照

| 任务书要求 | 原型实现 |
|---|---|
| 基础世界 256²/512²/1024²；每格少量字段（地形/biome/pop/food/biomass/owner）；确定性 PRNG 生成；真值矩形聚合 | `world.rs`：`Cell` 16 B（`terrain u8, biome u8, owner u16, pop u32, food u32, biomass u32`，对齐 16 B/格热层）；`World::generate`（SplitMix64，行主序固定 6 次/格，无浮点）；`truth_rect(x0,y0,x1,y1)` / `truth_total` |
| `SummaryPyramid`：L0 格级、L1=32×32 块、L2=4×4 块、L3=16×16 块…直到 1 格覆盖全图；可加性+众数；守恒误差 0；只读派生；dirty 懒重算 vs 全量重建；测时 | `pyramid.rs`：`Summary` 40 B（`sum_pop/sum_food/sum_biomass/cell_count/max_pop/rev/mode_owner/mode_biome`）；层级 32→128→512→2048→…→1×1；`rebuild_full`（幂等）、`mark_chunk_dirty/mark_cell_dirty`、`rebuild_dirty(world, budget)`、`flush_dirty`、`verify_conservation`、`content_hash` |
| `ZoomLadder` / 概览采样：ppc 选级、屏幕→摘要格整数映射、锚点保持、最近邻、边界钳制、纯函数可测 | `zoom.rs`：`ZoomLadder{ppc_q16, cam_x_q16, cam_y_q16, view 640×360}`；`select_level`（ppc≥1 → L0；ppc<1 → 摘要层对数最近，平局取更细）；`screen_to_world_q16` / `world_q16_to_screen_px`（i128 定点）；`apply_zoom` 锚点保持；`sample_screen` / `sample_screen_at_level`；`band_for`（Overview/Far/Mid/Near） |
| 概览/小地图重建成本：128×72、320×180 从金字塔取摘要 vs 直接扫全图 | `minimap.rs`：`render_minimap_pyramid`（O(mw·mh) 摘要点采样，可核对到摘要格）与 `render_minimap_direct`（O(W·H) 面积平均，总量=真值） |
| `DetailProvider`/`ChunkDelta` 最小：`hash(seed, chunk_id, x, y)` 占位；同 seed 逐字节一致；delta 偏离还原；三层契约 | `detail.rs`：`GenCtx{world_seed, gen_version, content_hash, world_size}`、`ChunkKey`、`DetailCell` 4 B、`ChunkView` 4 KiB、`HashDetailProvider`（`materialize_chunk/summarize_chunk/gen_hash`）、`ChunkDelta`（1024-bit 位图 + 全序 fields + `edit_range`，`CD1\0` 规范化编码/解码校验） |
| `CatchUpBatcher` 最小：L3 宏观态按 `budget_cells/tick` 分帧展开到 L1/L0；分帧==一次性；每 tick 成本；对照 lod-catchup-bench | `catchup.rs`：L3=512×512 宏观区（`MacroSummary{pop,food,biomass}`）；`ExpansionPlan`（权重 `1+hash2%64` + 每块前缀区间）；`expand_chunk_into`（望远镜式整数分配，守恒误差 0）；`CatchUpBatcher::step`；`macros_from_pyramid`；`verify_macro_totals` |
| 4096² 门控测算（只估算/外推，不实际分配） | `bench.rs::extrapolation_lines` + 本 README §6（`[推算]`） |
| ≥22 测试；基准 3 次中位写 `results/run1..3.txt` | **33 项单测全过**（release 与 debug 均过，`results/tests.txt`）；`results/run1..3.txt` + `results/median.txt`；`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings` 通过 |

---

## 1. 三层真实性契约（与 `ext-research-multiscale-world-zoom.md` §5.2 对齐）

| 层 | 本原型对象 | 契约 | 是否入档/入 `world_hash` |
|---|---|---|---|
| **事实层** | `world::World` 格字段（`Cell` 16 B） | 真值源；摘要/小地图/补结都必须是它的函数；本原型不写回、不丢字段 | 是（模拟侧事实） |
| **派生层** | `pyramid::SummaryPyramid`、`minimap` 像素、`zoom` 的选级/采样结果 | 只读派生、可全量重建（幂等）或 dirty 懒重算；守恒误差 0；**不写回事实层** | **否**（不入档、不入 `world_hash`） |
| **可重建层** | `detail::HashDetailProvider` 生成的 `ChunkView`（`hash2(seed, TAG, x, y)`）+ 稀疏 `ChunkDelta` | 纯函数（只依赖 `GenCtx/key/delta`，不读相机/墙钟/线程数/Map 序）；同输入逐字节一致；`gen_hash` 可抽样校验；只持久化偏离基线的 delta | 缓存否；`ChunkDelta` 是（稀疏存档） |

三轴解耦在本原型的落点：**显示尺度**（`ZoomLadder.ppc_q16`，只读渲染侧，不写 `World`）≠ **模拟尺度**（本原型不建模；`CatchUpBatcher` 只按预算展开，不看相机）≠ **持久化/生成尺度**（`DetailProvider` 由 `GenCtx` 决定，与相机/缩放无关）。

---

## 2. 关键实现要点（可迁移到 `wb_world`/`wb_render`/`wb_sim`）

1. **金字塔层级**：`L1 = 32×32 格`，此后每级 `4×4` 合并（`cell_size = 32, 128, 512, 2048, …`），直到 `gw==1 && gh==1`。256²/512² 各 3 级；1024² 4 级（L4 = 2048 格覆盖全图，1×1）。L0 不复制（直接读 `World`）。
2. **可加性守恒**：`sum_pop/sum_food/sum_biomass/cell_count/max_pop` 上级=子级之和；`mode_biome/mode_owner` 为下级按 `cell_count` 加权众数（平局取最小 id）。`verify_conservation` 对 L1 逐块对照格级真值、对上级逐块对照子级之和，**误差恒 0**。
3. **`rev` 语义**：内容变化才 `rev = old.rev + 1`；内容不变保持。因此「不改源重建」幂等（含 `rev`），「dirty 路径」与「同副本全量重建」逐字段相等（测试断言 `pyr == full`）。
4. **dirty 传播**：`mark_*_dirty` 只标 L1；`rebuild_dirty(budget)` 按层号升序、同层索引升序重算；子节点内容变化才把父节点标脏（内容不变不向上传播）。1024² 单块改 1 格 → 4 个节点（L1→L2→L3→L4）；256² → 3 个节点。
5. **ZoomLadder 定点**：`ppc_q16`（Q16.16 px/格）、相机中心 Q16.16 格；像素 `(sx,sy)` 取**像素中心** `(sx+0.5, sy+0.5)`；`w = cam + (sx+0.5 − view/2)/ppc`，全部 `i128` 整数 + 四舍五入除法，零浮点。
6. **选级规则**：`ppc ≥ 1` → L0；`ppc < 1` → 目标每像素格数 `1/ppc`，在摘要层中取**对数距离最近**者（比较 `max(cell,target)/min(cell,target)` 交叉相乘，平局取更细层）。例：`1/ppc=64` 是 L1(32) 与 L2(128) 的对数平局点 → 取 L1；略过即 L2。
7. **锚点保持**：`apply_zoom` 先算锚点世界点 `w0`，再令 `cam' = w0 − offset(new_ppc, anchor)`；因为 `offset` 用同一整数函数，锚点漂移实测 **0 Q16 单位**（≤1 虚拟像素门限远满足）。`world_to_screen_px` 用四舍五入，`screen→world→screen` 全档精确往返。
8. **小地图**：`choose_minimap_level` 取 `max(W/mw, H/mh)` 的对数最近摘要层；金字塔小地图每像素 = 映射世界格所在摘要格（L1 为主），O(mw·mh)；直接扫描按面积平均、总量严格等于真值（对照基线）。
9. **`DetailProvider`**：`hash2(world_seed ^ gen_version·C ^ content_hash.rotate_left(23), TAG_DETAIL, x, y, 0)` 派生 `variant/decor`；`gen_hash == view_hash(基线)`；`ChunkDelta` 按 `(cell, field)` 严格升序规范化，编码 `CD1\0` + key + edit_range + 16×u64 mask + count + fields；解码校验 magic/长度/排序/重复/mask 一致，损坏返回 `None`。
10. **`CatchUpBatcher`**：宏观区 L3=512×512 格（16×16 块）；每格权重 `1 + hash2(seed, EXPAND, x, y) % 64`；块分配 `floor(total·w_end/W) − floor(total·w_start/W)`，块内按格前缀同样望远镜式分配 → **每宏观区总和精确等于宏观总量**；每块分配只依赖 `(plan, macros, chunk_idx)`，**任意预算/任意分帧顺序终态逐位相同**；`budget_cells` 向下取整到整块（至少 1 块/tick），未完成块保留 `pending_chunks`/`ticks_remaining`（对应 `CatchingUp` 过渡态与 `deferred_catchup` 计数）。

---

## 3. 实测结果（3 次完整运行中位；`results/median.txt`；`[原型实测·开发机]` `[原型未迁移]`）

### 3.1 摘要金字塔（`SummaryPyramid`）

| 规模 | 格数 | 块数 | 层数/节点 | 摘要常驻 | 全量重建中位（3 run） | 单格成本 | 顶层 pop = 真值 | 守恒 |
|---|---:|---:|---|---:|---|---:|---|---|
| 256² | 65,536 | 64 | 3 层 / 69 节点 | 2,829 B | **0.085 ms**（0.079 / 0.145 / 0.085）`[波动]` | 1.3–2.2 ns/格 | 384,834 = 384,834 | ok |
| 512² | 262,144 | 256 | 3 层 / 273 节点 | 11,193 B | **0.370 ms**（0.556 / 0.370 / 0.342）`[波动]` | 1.3–2.1 ns/格 | 1,535,003 = 1,535,003 | ok |
| 1024² | 1,048,576 | 1,024 | 4 层 / 1,093 节点 | 44,813 B（43.7 KiB 摘要 + 1,093 B dirty） | **1.542 ms**（2.154 / 1.496 / 1.542）`[波动]`；min 1.496 | ≈1.4–2.1 ns/格 | 6,144,258 = 6,144,258 | ok |

- 内容指纹三次运行一致：256² `ff079a9a910cb054`、512² `d94c5cdab8b1209e`、1024² `68d5a3927b7ae7fd`。
- 1024² 摘要常驻仅 **43.7 KiB**（≈热层 16 MiB 的 0.27%；`Summary` 40 B/节点；L1 1,024 + L2 64 + L3 4 + L4 1 = 1,093）。
- 幂等：源不变二次全量重建 `changed=0`、`rev` 不变、哈希不变（测试 `pyramid_rebuild_idempotent_no_source_change`）。

### 3.2 dirty 单块懒重算（1024²）

| 项 | 值 |
|---|---|
| 操作 | 改 1 格 → `mark_cell_dirty` → `rebuild_dirty(budget=16)`（重算 L1+L2+L3+L4 = 4 节点） |
| 单轮耗时（1,000 轮） | **2.700 µs**（2.8 / 2.7 / 2.7）；p95 3.3–3.6 µs；max 11.7–13.0 µs |
| 对拍 | dirty 终态 == 同副本全量重建（含 `rev`，`dirty==full true`）；守恒 ok |
| 终态哈希 | `521a30aabd8748f0`（三次运行一致） |

→ 全量重建 1.542 ms vs 单块 2.7 µs：单块懒重算比「每次全量」便宜约 **570×**（1024 块全脏时全量仍更划算：dirty 全量 ≈ 1024×2.7 µs ≈ 2.8 ms vs 全量 1.5 ms；建议按「脏块数 > ~N/2 走全量，否则 dirty」）。

### 3.3 小地图重建（1024²；金字塔采样 vs 直接扫全图）

| 目标 | 选层 | 像素 | 金字塔采样 | 直接扫全图（1,048,576 格） | 加速比 | 像素哈希（3 run 一致） |
|---|---|---:|---|---|---:|---|
| 128×72 | L1 | 9,216 | **28.2 µs**（28.7 / 28.0 / 28.2） | 2,915 µs（2498–3350）`[波动]` | **103.4×** | `cdef26e97c48850e` |
| 320×180 | L1 | 57,600 | **284.6 µs**（289.6 / 284.6 / 177.2）`[波动]`；安静 min **177.2 µs** | 4,772 µs（4610–5772）`[波动]` | **16.8×**（安静口径 **26.9×**） | `c06fbc1b08391f8b` |

- 金字塔采样成本 ≈ **3.0 ns/像素**（9,216→28 µs、57,600→173–177 µs 安静口径），与地图格数解耦；直接扫描 ≈ 4.5–5.5 ms（≈4.5–5.5 ns/格）。
- 语义区分：金字塔小地图为**摘要点采样**（每像素可核对到 `summary_at(level, x/32, y/32)`，测试逐像素断言）；直接扫描为**精确面积平均**（总量=真值，测试断言 64×64 与 64×36 均不丢总量）。二者不可直接比“数值相等”。

### 3.4 ZoomLadder / 概览采样

| 项 | 结果 |
|---|---|
| 选级（1024² 金字塔） | `ppc=1.0 → L0/Far`；`0.5 → L1/Overview`；`0.25 → L1/Overview`；`1/64 → L1/Overview`（32 与 128 对数平局 → 更细）；`1/128 → L2/Overview`；`0.01 → L2/Overview` |
| 每帧 20k 可见块采样（每帧选级一次后复用） | **Overview ppc=0.5（L1）：162.1 µs/frame**（8.1 ns/query）；**Far ppc=2.0（L0）：113.3 µs/frame**（5.7 ns/query）；**Near ppc=16.0（L0）：114.8 µs/frame**（min 113.2；run1 289.3 为负载尖峰 `[波动]`） |
| 整帧 640×360 概览采样（230,400 px，@ppc=0.5，L1） | **2,018.7 µs/frame**（≈8.8 ns/px；逐像素读摘要；生产走烘焙纹理可 1 次 draw，此为纯采样上界） |
| 锚点保持（1×→0.25×/0.5×/2×/16×/48×，多锚点） | 漂移 **0 Q16 单位 = 0 虚拟像素**（门限 ≤1 虚拟像素/轴）；`apply_zoom` **3.0 ns/call** |
| 最近邻/半像素 | ppc=1、相机 `(320,180)` 格：640×360 全部像素中心映射 `(sx,sy)` 精确、逆映射精确；ppc=2：`(0,0)→(0,0)`、`(639,359)→(319,179)`；边界钳制无 panic |

### 3.5 CatchUpBatcher 分帧展开（L3=512² 宏观态 → L1/L0）

| 场景 | 块数/宏观区 | 预算（格/tick） | 块/tick | ticks | 每 tick 中位 | 总墙钟（run1） | 分帧==一次性 | 守恒 |
|---|---|---:|---:|---:|---|---:|---|---|
| 1024² | 1,024 / 4 宏观区 | 4,096 | 4 | 256 | **38.5 µs/tick**（40.7 / 38.5 / 37.3） | 8.1–14.0 ms | true | 误差 0 |
| 1024² | 1,024 / 4 宏观区 | 8,192 | 8 | 128 | **61.1 µs/tick**（59.4 / 61.4 / 61.1） | 8.0–8.8 ms | true | 误差 0 |
| 1024² | 1,024 / 4 宏观区 | 16,384 | 16 | 64 | **161.8 µs/tick**（174.7 / 161.8 / 141.6）`[波动]` | 8.1–10.9 ms | true | 误差 0 |
| 1024² 一次性 | 1,024 | — | — | 1 | **4.775 ms**（4.805 / 4.773 / 4.775）≈4.6 ns/格 | — | 基准 | 误差 0 |
| 256² | 64 / 1 宏观区 | 1,024 | 1 | 64 | **4.6 µs/tick**（4.6 / 4.6 / 4.6） | — | true | 误差 0 |

- `ExpansionPlan::new(1024,1024)` 构建（1M 权重哈希）**4.166 ms**（4.18 / 3.59 / 4.17）；属“进入概览/宏观模拟”一次性成本，可缓存。
- 分帧与一次性终态哈希全同（1024² `f7d4f4bc429eee7b`；256² `49822d9f797e4c7e`，三次运行一致）；`batched==oneshot true`、`verify_macro_totals ok`；`max_cells/tick` 严格 ≤ 预算。
- 与 `lod-catchup-bench` 对照：那里补结闭式积分 `F_n`（Background 20k/200k 组 **14.9 / 194.1 µs/tick** @40 tick 错相；`catch_up` 1000 组 0→400 tick 1.078 ms、折叠 period=40 0.230 ms；误差 ≤1.64% 单组 / ≤0.09% 聚合）；本原型展开守恒账本（**误差 0**），每 tick 成本 4.6–162 µs 量级，同结论：**切回视野/概览返回不得一次性结算，必须按预算分帧 + 固定工作量配额**（`CatchingUp` 过渡态/`pending_chunks`）。

### 3.6 DetailProvider / ChunkDelta（1024²，1,024 块）

| 项 | 值 |
|---|---|
| 物化 1,024 块 | **3.841 ms** 中位（3.955 / 3.841 / 2.139）`[波动]`；安静口径 ≈2.1 ms → **≈2.1–3.9 µs/块**（每块 1,024 次 `hash2`） |
| `gen_hash` | 与 `view_hash` 一致（测试断言）；`detail_hash=4b98b771ce883002`（3 run 一致） |
| `ChunkDelta` 往返 | 134 fields → 830 B（`CD1\0` 规范化）；`decode(encode)==delta`；应用后 `materialize(Some(delta)) == 手工编辑视图`；未改块不变；`BadDelta` 拒绝错块；截断/坏 magic/非升序/mask 不一致均返回 `None` |
| 纯函数性 | 同 `(seed, gen_version, content_hash, world_size, key)` 双实例逐字节一致；换 seed/gen_version/content_hash 均改变 `gen_hash` |

### 3.7 确定性（双实例指纹）

| 项 | 值（3 run 相同） |
|---|---|
| `pipeline_hash(256²)`（世界+金字塔+小地图+64 块 detail+补结） | `d3f6311fd32de10b`（run1 == run2） |
| `world1024` 双实例 | `aa40b33e0c6f82a6`（equal=true） |
| 金字塔/小地图/detail/补结终态 | 见 §3.1/§3.3/§3.6/§3.5，均跨运行一致 |

---

## 4. 内存与结构尺寸

| 类型 | 字节 | 说明 |
|---|---:|---|
| `Cell` | **16 B** | 对齐 16 B/格热层（`#[repr(C)]`） |
| `Summary` | **40 B** | 3×u64 + 3×u32 + u16 + u8 + u8（`#[repr(C)]`；原设计 24 B 上限的放宽版，含 `rev/max_pop/cell_count`） |
| `MinimapPixel` | 16 B | u8 + u16 + 3×u32 |
| `DetailCell` | 4 B | u16 variant + u16 decor |
| `ChunkView` | 4,104 B | key 8 B + 1,024×4 B |
| `MacroSummary` | 24 B | 3×u64 |

摘要金字塔常驻（`Summary` 节点 + dirty 标记）：1024² **44,813 B**；2048² ≈ 174.8 KiB；4096² ≈ 699.1 KiB（节点数 1,093 / 4,369 / 17,477）。`ExpansionPlan` 权重 2 B/格（1024² 2 MiB）；`DetailProvider` 无缓存（按需物化）。

---

## 5. 测试（33 项全过；`results/tests.txt`）

金字塔/世界：`layout_sizes_match_contract`、`world_generation_deterministic_and_seed_sensitive`、`truth_rect_matches_full_and_subrects`、`pyramid_level_structure_for_all_sizes`、`pyramid_conservation_against_truth_all_levels`、`pyramid_rebuild_idempotent_no_source_change`、`pyramid_modify_source_then_rebuild_consistent`、`pyramid_dirty_matches_full_with_small_budget`、`pyramid_dirty_single_chunk_propagates_to_root`、`pyramid_rev_monotonic_and_content_change_only`、`pyramid_hash_changes_on_edit_and_dirty_rebuild_matches_full_hash`。

ZoomLadder：`zoom_level_boundaries`（ppc=1/0.999/0.5/0.25/1÷64 平局/1÷128/1÷512/1÷2048）、`zoom_band_thresholds`、`zoom_screen_to_world_exact_at_ppc1_no_half_pixel_drift`、`zoom_nearest_sampling_pixel_centers_and_summary_mapping`、`zoom_anchor_hold_zoom_in_and_out`、`zoom_world_to_screen_inverse_across_ppc`、`zoom_boundary_clamp_no_panic`。

小地图：`minimap_level_choice`、`minimap_pyramid_pixels_match_summary`、`minimap_direct_totals_match_world_and_area_average`。

Detail/Delta：`detail_materialize_deterministic_two_instances`、`detail_gen_hash_sensitive_to_seed_version_content`、`detail_summarize_matches_materialize`、`detail_out_of_bounds_rejected`、`chunk_delta_roundtrip_encode_decode`、`chunk_delta_apply_restores_edited_view`、`chunk_delta_decode_rejects_corruption`。

CatchUp：`catchup_oneshot_equals_framed_256`、`catchup_budget_variants_all_equal`、`catchup_pending_and_ticks_remaining`、`catchup_conservation_and_pyramid_consistent_multi_macro`（1024² 4 宏观区，分帧展开→重建金字塔→L3 各宏观区总量与原金字塔一致）。

确定性：`deterministic_pipeline_two_instances_hash_equal`。

---

## 6. 4096² 门控测算（`[推算]`：按格数线性外推；**未实际分配 4096²**；非承诺）

| 项 | 1024²（实测） | 2048² `[推算]` | 4096² `[推算]` |
|---|---:|---:|---:|
| 热层 16 B/格 | 16.0 MiB | 64.0 MiB | **256.0 MiB** |
| 暖层 2 B/格 | 2.0 MiB | 8.0 MiB | **32.0 MiB** |
| 摘要金字塔（L1+，40 B/节点 + dirty） | 43.7 KiB（44,813 B） | 170.7 KiB | **682.7 KiB**（17,477 节点） |
| 全量重建（实测 1.542 ms ×4 / ×16） | 1.54 ms | ≈6.2 ms | **≈24.7 ms**（min 口径 ≈24 ms） |
| 单块 dirty 重算 | 2.7 µs | 2.7 µs | **2.7 µs**（常数） |
| 小地图 320×180（采样数固定） | 177–285 µs | 同左 | **同左**（常数；摘要已含） |
| 小地图 128×72 | 28.2 µs | 同左 | 同左 |
| ZoomLadder 20k 采样/帧 | 113–162 µs | 同左 | 同左（选级/采样与格数无关；L1 摘要 128² 仍 44 KiB 级） |
| `ExpansionPlan` 构建（≈4.17 ms ×4 / ×16） | 4.17 ms | ≈16.7 ms | **≈66.7 ms**（一次性，可缓存/懒建） |
| catch-up 一次性展开（4.775 ms ×4 / ×16） | 4.78 ms | ≈19.1 ms | **≈76.4 ms**（**不可单帧**） |
| catch-up 分帧 budget=8192 格/tick | 61.1 µs/tick（128 tick） | 同左 | **61.1 µs/tick × 2,048 tick**（总墙钟 ≈125 ms，按帧配额分片） |
| Detail 全块物化（3.84 ms ×4 / ×16） | 3.84 ms | ≈15.4 ms | **≈61.5 ms**（按需 LRU，不一次全做） |
| 全图 `world_hash`（引 save-bench 实测 22.2 ns/格） | 23.2 ms | 93.7 ms | ≈0.37 s（**不得每 50 tick 全图**，400 tick/存档/分片） |
| 8T 世界生成（引 worldgen-bench 外推） | 234 ms | 941 ms | ≈3.8 s |

**建议 go/no-go 阈值（供 13 章 / `PERF_BUDGET` / I-04 后续 4096² 实测门控；待 `wb_headless bench` 3 次中位，任一不过则只保留 2048²）**：
1. 8T 生成 **≤5 s**（worldgen 外推 ≈3.8 s）；2. 全图 `world_hash` **≤0.5 s** 且 400 tick 一次/存档/检查点（外推 ≈0.37 s）；3. 稳态 RSS **≤1.5 GiB**（热 256 + 暖 32 + 生成期临时 320 + 摘要 <1 + 引擎/渲染开销；若同时保留 S0 缩略图 1 B/格 再 +16–21 MiB）；4. 摘要全量重建 **≤50 ms**（外推 ≈25 ms）或只用 dirty（≈2.7 µs/块）；5. **catch-up 禁止一次性展开**（外推 ≈76 ms）：按 `budget_cells` 分帧，budget=8192 格/tick ≈61 µs/tick（4096² 全图需 2,048 tick ≈125 ms 总墙钟，分片执行，UI 期间显示摘要/占位）；6. 单步 P95 **≤8 ms**；7. 额外：`ExpansionPlan` 构建 ≈67 ms 应放加载/进入概览的异步阶段或改为按需 hash（省 2 B/格权重数组）。

---

## 7. 对蓝图与 I-04 后续的建议（供主进程裁决/转交）

1. **10 章（ZoomLadder / 概览带）**：原型验证 `ppc≥1` 格级、`ppc<1` 摘要层的选级与锚点保持可行且零浮点；`ppc=1/0.5/0.25` 边界与平局规则（`1/ppc = √(32·128) = 64` 取更细层）可直接写入 10 §4 作为 `select_level` 伪代码；锚点漂移门限 `≤1 虚拟像素/轴` 实测可做到 **0**（同一整数偏移函数反解相机）。
2. **10/11 章（摘要金字塔 / 小地图）**：L1=32×32 块、L2=4×4 块（128 格）、L3=512 格、…、top=1×1 的层级与 40 B `Summary`（含 `rev/max_pop/cell_count/mode_*`）已验证；1024² 仅 43.7 KiB、全量重建 1.5 ms、单块 dirty 2.7 µs；小地图 128×72 **28 µs** / 320×180 **177–285 µs**（vs 直接扫全图 2.9/4.8 ms，**17–103×**）。建议 11 章小地图/图层直接消费 `SummaryPyramid`，并明确「摘要点采样」与「面积平均」两种语义不要混用。
3. **13 章（`CatchUpBatcher`）**：把 L3=512×512 宏观态按 `budget_cells/tick` 展开到 L1/L0 的分帧方案可行：`budget=8192 格/tick` ≈ **61 µs/tick**（1024²），256² 1 块/tick ≈ 4.6 µs/tick；分帧与一次性**逐位相同**、守恒误差 **0**；与 `lod-catchup-bench` 的 14.9/194.1 µs/tick、误差 ≤1.64% 结论一致（那是有误差的积分，这是零误差账本展开），支持 `CatchingUp` 过渡态 + `deferred_catchup` 计数 + 固定配额。
4. **12 章（`DetailProvider`/`ChunkDelta`）**：`hash2(seed, gen_version, content_hash, x, y)` 占位 + `CD1\0` 稀疏 delta 往返验证通过；1024 块全物化 ≈2.1–3.9 ms（≈2–4 µs/块，按需 LRU 不会成为瓶颈）；`gen_hash == view_hash(基线)` 可作抽样校验口径。建议 12 章明确 `gen_hash` 只覆盖纯生成基线（不含 delta），delta 单独落盘。
5. **14/26 章（测试族）**：本原型 33 项测试可映射为 14 章新增测试族的最小清单：`summary_conservation`、`overview_pyramid_dirty_rebuild`、`zoom_anchor_hold`、`zoom_band_hysteresis`（本原型仅测 `band_for` 阈值，滞回状态机待生产实现）、`detail_provider_deterministic/idempotent`、`sparse_save_roundtrip`、`gen_hash_sample_verify`、`catchup_batch_order_invariance`、`observer_zoom_invariance`（本原型证明缩放/采样只读、不触碰世界哈希；`world_hash` 不变性待接入 `wb_sim`）。
6. **4096² 门控**：见 §6；摘要金字塔内存可忽略（<1 MiB），真正的 4096² 成本在热层 256 MiB、生成 ≈3.8 s、全图哈希 ≈0.37 s、catch-up 一次性 ≈76 ms 与 Detail 全物化 ≈62 ms（必须按需/分帧）。

---

## 8. 未覆盖 / `[待验证]`

- **真实 `wb_world`/`wb_render`/`wb_sim` 集成**：未接入 16 B `TerrainBase`/`ChunkHot` 布局、`world_hash`（`StateHash@50`/`world_hash@400`）、Bevy/wgpu 渲染、相机无关性 `T-PF-04`；摘要/小地图/缩放结果均未与生产类型对拍。
- **模拟侧 LOD 与观察一致性**：本原型不实现 `SimMode`/`F_n`/`catch_up` 积分（引用 `prototype-results-lod.md`）；`CatchUpBatcher` 只验证“宏观态→格级”守恒展开与分帧，不含积分误差/迟滞状态机；`CatchingUp` 过渡态与 `deferred_catchup` 仅以 `pending_chunks` 占位。
- **渲染带宽/GPU**：未测纹理上传、烘焙页（SVT 式）、48 B 实例批次；ZoomLadder 20k 采样为纯 CPU 查询，未含精灵构建；640×360 概览逐像素采样 2.0 ms 是上界（生产应 1 次烘焙纹理 draw）。
- **滞回与输入平滑**：`band_for` 为纯阈值函数；10 章 Z-5 的 log2 指数平滑（80–120 ms）、Z-3 的 Linear 过渡/150 ms 回落、近景整数吸附 `{16,32,48}` 未实现。
- **金字塔精度**：`mode_biome/mode_owner` 是「子摘要众数的 cell_count 加权众数」（非全局精确众数），用于着色/图层足够；若需精确全局众数需在摘要中保留直方图（成本上升）。
- **非整除尺寸 / 非方形地图**：`World`/金字塔/小地图/补结代码按 `ceil_div`/边界处理编写，但测试只覆盖 256²/512²/1024² 方形；2048×1024 等需补测。
- **4096² 全部数字为 `[推算]`**：线性外推未计缓存局部性/串行段/分配器峰值；必须由 `wb_headless bench` 实测确认。
- **空闲机复测**：本轮在 32 并发背景负载下测得，run1/部分 run 出现约 1.5–2× 波动（已标 `[波动]`）；`min` 与中位并列给出。

---

## 9. 复现

```bash
export PATH="/e/rust/cargo/bin:$PATH"
export CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' CARGO_TARGET_DIR='E:\rust\target-pyramid'
cd prototype/multiscale-pyramid
cargo test --release                 # 33 passed
cargo clippy --release --all-targets -- -D warnings
cargo build --release
E:/rust/target-pyramid/release/multiscale-pyramid.exe > results/run1.txt   # 重复 3 次 → run1..3.txt
```
