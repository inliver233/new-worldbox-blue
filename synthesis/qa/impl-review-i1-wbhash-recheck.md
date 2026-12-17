# I1 `wb_world::hash` 修复复验报告（任务 `review-i1-wbhash-recheck`）

> 复验对象：worktree `E:/新worldbox项目调查/game-worktrees/i1-wbhash`，分支 `feat/i1-wbhash`，HEAD `5285b25`（修复 `cbce11c`、`749a285`；合并 main `25eafe6`（e557e4f）、`8687e74`（8c0b857）、`5285b25`（d422a0c））。当前 main `3442e42`（仅 `Cargo.toml` repository URL chore，父提交 `d422a0c`），merge-base(main, HEAD)=`d422a0c`。
> 原审校：`synthesis/qa/impl-review-i1-wbhash.md`（c063d99；有条件通过 7.8/10，P0×0 / P1×5 / P2×12）、`impl-review-i1-wbhash-SUMMARY.md`；修复记录：`docs/I1_WBHASH_REPORT.md` §10A（另见 `docs/I4_WBSAVE_REPORT.md`）。
> 环境：`rustc/cargo 1.100.1`；`CARGO_TARGET_DIR=E:\rust\target-recheck-hash`（日志 `E:\rust\recheck-hash-logs\`）；只读复验：未合并、未改分支源码、未 push、未写 `.agents/notes/`；结束时 worktree `git status --short` 为空。
> 方法：`git show`/`git diff d422a0c..HEAD`/`git merge-tree` 核对提交与合并树；逐文件读关键实现；worktree 内独立运行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked`、`cargo run --release -p wb_world --example bench_hash --locked`、`cargo tree -i blake3`。

## 0. 复验结论

**结论：有条件通过（Conditional Pass）；代码可合并（无代码级阻断项）。**

- **P1 闭合 5/5**（P1-1…P1-5 均实质闭合）；**残留 P1 = 0**。
- **P2 处置**：12 项主体均已处理（逐项见 §2）；残留 P2/文档/口径项 6 条（§6，均不阻塞合并，但其中 HashCadence 归属口径需主进程书面确认/修订契约）。
- **门禁**：`cargo fmt --all -- --check` 0；`cargo clippy --workspace --all-targets --locked -- -D warnings` 0 warning（exit 0）；`cargo test --workspace --locked` **1190 passed / 0 failed / 5 ignored**（5 ignored 全为既有性能 bench：`wb_core::blake3::bench_blake3_throughput`、`wb_render::audio::bench`、`wb_sim::econ/story` bench、`wb_world::edit::bench`）。
  - 分 crate：`wb_world` **232**（lib 212 + property 5 + terrain_contract 10 + doctests 5）、`wb_save` **65**（lib 53 + save_contract 10 + doctests 2）、`wb_core` **156**（lib 134 + property 14 + doctests 8）；其余 crate（wb_api 13、wb_app 6、wb_data 65、wb_headless 81、wb_narrative 89、wb_path 64、wb_render 134、wb_sim 285）全过。
  - 与任务书门禁数字（1190 / wb_world 232 / wb_save 65 / wb_core 156）**逐项吻合**。
- **基准复核**：独立 release 复跑 `bench_hash`（本机当时负载较低）：摘要前缀与报告完全一致（`6b758a27`/`792139d3`/`0a0ac4dd`/`89c7585c`）；`world_layer_hash` 1024² **22.463 ms**、2048² **108.980 ms**、`LightStateHash` 全量 1024² **2.794 ms**/2048² **15.425 ms**、改 1 块 **3.8 µs**、`chunk_state_hash` **2573.5 ns/块**、`should_state` **0.635 ns**/`should_world` **0.715 ns**、1200 tick 调度循环 **1500 ns**；与报告 §8 中位（23.107/95.027 ms、2.753/12.773 ms、4.1 µs、2629 ns、0.925/0.685 ns、1500 ns）同量级，负载敏感项在噪声内。仓库内新 `results/hash_run{1,2,3}.txt` 因重跑时共享机负载高（blake3 473–761 MiB/s）数值为 36–45 ms / 115–145 ms，报告 §10A 已注“受共享机负载波动”，但与 §8 旧表绝对值并存造成文档不一致（见 §6-5）。
- **合并兼容**：`git diff main..HEAD --stat` 仅 23 个 hash 相关文件（无 `elem.rs`/其他 crate 源码改动；无冲突标记）；`git merge-tree --write-tree main HEAD` exit 0 无冲突，合并树 `Cargo.toml repository` 正确保留 main 的 `new-worldbox-game`（分支未改相对 merge-base 的 `Cargo.toml`，自动合并取 main 侧）；worktree 全 workspace（含 wb_render/wb_audio/wb_story/wb_ai/wb_edit/wb_app）编译与 1190 测试全过。
- **关键风险**：
  1. **HashCadence 归属口径**：实际落在 `wb_core::hash`（`wb_save` 重导出），与 `SHARED_CONTEXT.md` §15 M-14 ②、12 章 §8（`:4/:503/:506/:602`“`HashCadence` 纯类型归 `wb_api`”）不一致；报告 §10A 称“12 章 §8 落点”不准确，且未在契约/SHARED_CONTEXT 中登记该偏离（见 §3.1）。
  2. **WBH2 回放兼容**：`wb_save::world_hash` 由 WBH1→WBH2 无版本字段/迁移路径；WBSV 存档不存 `world_hash`（容器字节/`file_hash` 金样不变，旧存档可读），但旧 NWRP v1 回放（记录 WBH1 `world_hash`/`parts`）在新构建上验证会以 `ReplayError::Diverge` 失败而非显式“旧哈希版本”拒绝（`NWRP_VERSION` 仍 1，头部无 hash 算法标签）（见 §3.2）。

## 1. P1 逐项核对（5/5 闭合）

### P1-1 合并冲突（`elem.rs` 去重、`lib.rs` 冲突）— **已闭合**

- 合并链：`25eafe6`（main e557e4f：取 main `elem.rs`、解 `lib.rs`）→ `8687e74`（main 8c0b857：解 `wb_core/src/hash.rs`/`lib.rs`）→ `5285b25`（main d422a0c：`wb_world::edit` 并入，解 `lib.rs` 模块表/文档）。
- `git diff main..HEAD --stat` 不含 `crates/wb_world/src/elem.rs`（分支不再追加重复的 `kind_slice/aux_slice/temp_cx10_slice/set_kind_at/set_aux_at/set_temp_cx10_at`，完全采用 main 版本）；`world.rs:394` 调用 `chunk.temp_slice()`（main API）；全仓 `grep -rn "<<<<<<<\|>>>>>>>" crates --include=*.rs` 无命中。
- `crates/wb_world/src/lib.rs`（HEAD）同时含 `pub mod hash;`、`pub mod r#gen;`、`pub mod edit;` 及各自 `pub use`；`wb_world::edit` 与 `hash` 测试同套件通过（lib 212）。
- 结论：冲突已真正解决，无 `E0592` 重复定义。

### P1-2 `StateHashCache` 跨 `WorldMap` 实例陈旧 — **已闭合**

- 实现：`crates/wb_world/src/grid.rs:112-123,184,234-240` 新增 `WorldMap::instance_id: u64`（`NEXT_MAP_INSTANCE_ID: AtomicU64` 从 1 起、`Ordering::Relaxed`，仅 `WorldMap::new` 赋值）；文档明确“不入 `world_layer_hash`/`LightStateHash`/存档/裁决/L1 确定性”。`grid.rs` 中无 `WorldMap` 的 `Clone` 派生或其他构造器，无实例 id 复用/拷贝路径。
- `crates/wb_world/src/hash/state.rs:285-309,361-417`：`StateHashCache.map_id` 绑定；`ensure_dims` 在 `map_id/宽高/chunks_*/eco 维` 任一变化时整体重建（`map_id == 0` 为未绑定/`reset()` 后状态）；文档明确“一缓存配一实例，读档/换图自动重绑定”。
- 测试有效性：`state_hash_cache_rebinds_when_map_instance_changes`（`hash/tests.rs:1544-1579`）构造两张 64×64、块 0 `revision` 同为 1 但内容不同的地图，断言 `a.instance_id() != b.instance_id()`、换 B 后 `cache.compute(&b) == LightStateHash::compute(&b)`、`bound_map_id == b.instance_id()`、`last_recomputed_chunks == chunk_count`、同实例再算 0 块重算、`reset()` 后全量重算；实测通过。原审校探针场景被直接覆盖，非空转。

### P1-3 与 `wb_save` 双口径/同名冲突 — **已闭合（功能/代码层）；口径记录见 §3.1**

- 重命名消除同名：`wb_world::hash::{world_layer_hash, LightStateHash, HashSchedule, HashDivergence}`；`wb_world` 根级导出仅新名（无 `world_hash/StateHash/HashCadence/FirstDivergence`）；全仓 crates 内无旧名引用（`grep` 0 命中），workspace 编译/测试通过，未破坏外部引用。
- `wb_save::world_hash` 升 `WBH2`（`crates/wb_save/src/world_hash.rs:65-67,366-391`）：流为 `"WBH2"‖domain‖clock/ids(tick,epoch,seq,world_seed,world_id,highwater[13])‖"L"‖wb_world::hash::world_layer_hash(grid)‖"R"‖实体‖"F"‖事件`；删除 `wb_save` 自带热层平面/暖层编码（`terrain.rs` 删 `hash_warm_layer`，改测 `world_layer_hash` 规范化等价）；`parts_hash` 的 `terrain = part_digest("terrain", world_layer_hash)`、`elements` 改为空域固定摘要（测试 `world_hash.rs:858-892` 断言暖层变化归 `terrain` 而非 `elements`）。
- `HashCadence` 枚举 + `STATE_HASH_INTERVAL=50`/`DEFAULT_WORLD_HASH_INTERVAL=400` 移至 `wb_core::hash`（`crates/wb_core/src/hash.rs:134-229`），`wb_save::world_hash` 重导出（`world_hash.rs:120`，`wb_save` 根再导出 `HashCadence`），`HashCadence` 测试在 `wb_core` 与 `wb_save` 双套通过；`wb_world::hash::HashSchedule` 文档说明其为调度器扩展配置、非 `HashCadence` 替代（`cadence.rs:28-39`）。
- 金样：`save_contract.rs::t0_golden_world_hash_and_container_bytes` 更新 `world_hash=badb0a67…8a61`、`light.world_hash=778b52dc…bda8`、`file_hash=c392dd61…2174` 不变、`bytes.len()==34265`、重编码逐字节一致；全仓无旧 WBH1 金样残留（grep 0）；golden 实测通过。
- `state_hash_light`（WBL1）文档降级为无状态采样诊断；`wb_api::StateHash`/`PartsHash` 仍由 `wb_save` 重导出（与 M-14 部分一致）。

### P1-4 覆盖缺口（`ChunksStatePart`、规范 `HashPart`、`compute_with_parts`、缺口声明）— **已闭合（接口+诚实登记）；R0 契约收口待后续**

- `crates/wb_world/src/hash/world.rs:403-460`：新增 `ChunksStatePart`（tag `b"chunks_state"`、域 `DOMAIN_CHUNKS_STATE="wb_world.chunks_state.v1"`、覆盖 `ChunkMeta.last_tick != 0` 按块索引升序，排除 `revision/dirty/active/_pad`）；`ChunkMeta` 当前仅有 `last_tick`（`chunk.rs:222-231`），无 `SimMode` 字段，文档显式写“SimMode 待其类型落地后以 schema v2 增补”。
- 规范组装：`canonical_parts` 校验空 tag/重复 tag 并按 tag 升序排序；`world_layer_hash_with_parts` 顺序无关（测试 `canonical_parts_sorted_and_duplicate_rejected`、`chunks_state_part_covers_last_tick_and_ignores_meta` 实测通过，且后者验证 `last_tick` 改变不影响 base `world_layer_hash`、经 parts 才改变整体摘要）。
- `LightStateHash::compute_seeded_with_parts` / `StateHashCache::compute_with_parts`（`state.rs:248-257,435-442,523-533`）：parts 按 tag 规范排序折入骨架+双根之后，空 parts == `compute`、parts 变化不触发热层重算；测试 `state_hash_with_parts_covers_extra_segments` 实测通过。
- 覆盖缺口诚实标注：`wb_world/src/hash/state.rs:20-31`（`compute` 不含实体/事件/元素/时钟/ID 高水位；`compute_with_parts` 需调用方传 parts）；`world.rs:10-14`、`mod.rs:8-17`、`wb_save/src/world_hash.rs:15-19,32-40` 明确 `WBH2` 当前只嵌入 `world_layer_hash`（热层+暖层）+ 实体/事件/时钟，**未**折入 elements/`chunks_state`/其他权威段（标注“已知缺口，待 wb_sim/元素层接入按固定槽追加并升 tag”）。`ElemLayerPart`/`hash_elem_layer` 与 `debug_assert!(count <= u32::MAX)` 保留（`world.rs:369-401`）。
- 结论：P1-4 的“接口补齐 + 缺口登记”闭合；`WBH2` 实际覆盖范围仍小于 R0 `SAVE-10` 全量清单（已明示，非隐瞒）。

### P1-5 自写 BLAKE3 双副本/落点/长向量门禁 — **已闭合（hash 子系统单源）；`wb_data`/`gen` 另见 §3.3**

- `crates/wb_world/src/hash/blake3.rs` 已由 400+ 行自写实现改为 48 行薄重导出：`Blake3Hasher = wb_core::blake3::Hasher`、`blake3_hash → wb_core::blake3::hash`、`blake3_hex`、`BLAKE3_OUT_LEN=32` + 编译期 `Digest32` 断言；`wb_save/src/blake3.rs` 重导出 `wb_world::hash::{BLAKE3_OUT_LEN as OUT_LEN, Blake3Hasher as Hasher, blake3_hash as hash, blake3_hex as hex}`；保留 `wb_save::blake3::*` 路径（`wb_narrative` 经此间接走 `wb_core::blake3`，测试 61 过）。
- 单源核验：`grep "pub struct Hasher"` 工作区仅 `wb_core/src/blake3.rs:368`；`cargo tree -i blake3` 仅 `wb_data → blake3 v1.8.9`（见 §3.3）；`wb_world`/`wb_save` 源码无 crates.io `blake3` 直依赖（`Cargo.toml` 仅 `wb_core`/path 依赖；`wb_save` 仅经 `wb_data` 传递获得该 crate，但不直接调用）。
- 长向量：`hash/tests.rs:1397-1421` `blake3_long_official_vectors` 覆盖 65536/65537/131072/1048576（`bytes[i]=i%251`，官方 `blake3=1.8.9` 金值）+ `blake3_hex(b"abc")`；`wb_save/src/blake3.rs:30-57` `t0_official_vectors` 覆盖 0/1/1024/4096/65536/131072（守重导出路径）；`t0_incremental_and_digest32_bridge` 验证分块、`update_u8/u16/u32/u64` 与 `Box<dyn Digest32>`。两处测试实测通过。
- 输出与官方一致由上述向量/金样（`badb0a67…`/`778b52dc…`/`c392dd61…`）锁定；`wb_core::blake3` 自身已有官方 test_vectors（35 组）+ 长向量。

## 2. P2 处置逐项核对（12 项）

| 编号 | 核对结果 | 证据 |
|---|---|---|
| P2-1 `state.rs` 残破文档 | 已修：重写为覆盖范围/缓存绑定/骨架/与 world_hash 关系/增量一致性的完整模块文档 | `state.rs:1-50` |
| P2-2 “32 B 对齐 TYPE-17”口径 | 部分：`state.rs:218-229`、`mod.rs:14-16`、`world_hash.rs:20-30` 已写清 `LightStateHash` 非 `wb_api::StateHash`、32 B 摘要对齐 `world_hash: [u8;32]`；但 `I1_WBHASH_REPORT.md:244` open #3 仍写“`world_hash` 与 `StateHash` 的 32 B 摘要口径对齐 `C-03/TYPE-17`”，未完全按原建议改述 | `state.rs:218-229`；`docs/I1_WBHASH_REPORT.md:244` |
| P2-3 根级同名导出 | 已修：`wb_world` 根导出仅 `world_layer_hash/LightStateHash/HashSchedule/HashDivergence`；无 `world_hash/StateHash/HashCadence/FirstDivergence` | `wb_world/src/lib.rs:104-113`；grep 旧名 0 |
| P2-4 `by*blocks_x+bx` u32 溢出卫生 | 部分：`world.rs:238` 已改 `usize` 乘法；`state.rs:471` 仍 `(by * blocks_x + bx) as usize`（u32 乘，极端维度理论溢出，实际不可达） | `world.rs:238`；`state.rs:471` |
| P2-5 `HashPart` 规范段序/tag 唯一 | 已修：`canonical_parts`（空/重复拒绝+tag 升序）+ `world_layer_hash_with_parts`；`world.rs:75-135,171-181` 文档固定规范组装；低层保序入口保留并标注 | `world.rs:75-181`；两条新测试通过 |
| P2-6 测试缺口（非方形/长向量/skip 统计/跨实例） | 已修：`world_layer_hash_non_square_dimensions`（64×32 vs 32×64）、`blake3_long_official_vectors`、字段敏感性测试 `exercised` 断言 12/12（`tests.rs:455-516`）、`state_hash_cache_rebinds_when_map_instance_changes` | `hash/tests.rs:1397-1469,1544-1579`；全部通过 |
| P2-7 文档小误差 | 部分：`hash/mod.rs:22` 已写 “95 ms@2048²”；但报告 §8 基准表仍为旧一轮 run 数值，与新 `results/hash_run*.txt` 不一致（见 §6-5）；报告正文仍含旧名/旧 `HashCadence` 结构（§6-4） | `hash/mod.rs:22`；`docs/I1_WBHASH_REPORT.md:179-213` |
| P2-8 基准绝对耗时未复现 | 已注：报告 §10A 说明“数值受共享机负载波动”；本次独立复跑复现报告 §8 绝对数量级（22.5/109 ms）与全部摘要前缀 | `docs/I1_WBHASH_REPORT.md:236`；§4 本报告 |
| P2-9 自写 BLAKE3 `cv_stack` 边界 | 原自写实现已删除，改为 `wb_core::blake3`（main 已有其自身长向量/边界测试）；本条在分支 hash 子系统中不再存在 | `wb_world/src/hash/blake3.rs`；`wb_core/src/blake3.rs` |
| P2-10 `hash_elem_layer` 尾部/索引 | 已修：文档写明只处理前 `blocks_x*blocks_y` 槽位；加 `debug_assert!(count <= u32::MAX as usize)` | `world.rs:365-377` |
| P2-11 `StateHash` parts/分层定位 | 已修：`compute_with_parts` / `compute_seeded_with_parts` 折入规范 parts；文档明确全量 vs 采样诊断（WBL1）分工；`HashDivergence` 仍仅整图 32 B（部件定位由 `wb_save::FirstDivergence`/`PartsHash::first_diff` 提供，已文档化） | `state.rs:430-442`；`cadence.rs:269-285`；`world_hash.rs:20-30` |
| P2-12 `HASH`/eco dirty 约定入 SHARED_CONTEXT | 未闭环（分支外）：`docs/I1_WBHASH_REPORT.md:248` open #7 仍写“在 `SHARED_CONTEXT` 记录该约定”；参考项目 `SHARED_CONTEXT.md` 尚无 eco dirty 单一消费者/HASH 持有 `StateHashCache` 的条目 | grep SHARED_CONTEXT 0 命中；`docs/I1_WBHASH_REPORT.md:248` |

## 3. 重点复验专项

### 3.1 `HashCadence` 上移 `wb_core::hash` 与 M-14 口径（“类型归 wb_api、实现在 wb_world::hash”）

- **事实**：`HashCadence` 定义在 `crates/wb_core/src/hash.rs:153-229`，`wb_core` 根导出；`wb_save::world_hash.rs:120` 重导出为 `wb_save::HashCadence`；`wb_api` 内**没有** `HashCadence`（`crates/wb_api/src` grep 无）；`wb_world` 只依赖 `wb_core`（`crates/wb_world/Cargo.toml`），其 `HashSchedule` 为独立扩展结构、文档明确不替代 `HashCadence`。
- **与契约对照**：`SHARED_CONTEXT.md` §15 M-14 ②（`:171`）写“哈希纯类型单源 = `wb_api`（`StateHash`/`PartsHash`/`HashCadence`/`FirstDivergence` 等）；实现单源 = `wb_world::hash`”；12 章 §8（`从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:4,503,506,519,602`）明确“`HashCadence` 纯类型归 `wb_api`（纯类型单源），调度逻辑归 `wb_world::hash`”。`StateHash`/`PartsHash` 类型确在 `wb_api`（`wb_api/src/command.rs:282,341`，`wb_save` 重导出），符合 M-14；`FirstDivergence` 仍在 `wb_save`（原状，未迁 wb_api）；`HashCadence` 落在 `wb_core` **不符合** M-14/12 章字面。
- **是否在报告/契约注明**：`docs/I1_WBHASH_REPORT.md:230`（§10A P1-3④）写“`HashCadence` 枚举 + … 上移 `wb_core::hash`（12 章 §8 落点）”——**“12 章 §8 落点”与 12 章现文（归 `wb_api`）不符**；`wb_core/src/hash.rs:143-145` 仅称“工作区唯一 HashCadence（审校 P1-3 裁决统一）”，未提 M-14/wb_api；`crates/wb_world/src/hash/cadence.rs:28-39` 也称其与 `HashCadence` 分工但未说明归属偏离；参考项目 `SHARED_CONTEXT.md`/`CONTRACTS-R0.md`/12 章**未**因本分支更新。
- **评价**：把 `HashCadence` 放 `wb_core` 有工程合理性（纯 L0 整数枚举；避免 `wb_world` 依赖 `wb_api`，且与 `STATE_HASH_INTERVAL` 常量同处），原审校报告 `:191` 亦建议上移 `wb_core`；但主进程后续 M-14 裁决与 12 章 R2 写的是 `wb_api`。属**口径/契约未对账**（文档级），不是功能缺陷；修复方向二选一并由主进程书面落账：① 修订 M-14/12 章为“`HashCadence` 归 `wb_core::hash`（可选 `wb_api` 重导出）”；或 ② 迁至 `wb_api`（需处理 `wb_world` 依赖/或 `wb_world` 仅留 `HashSchedule` 与纯转换函数）。

### 3.2 `wb_save::world_hash` → `WBH2` 对既有存档/回放 hash 兼容的影响

- **存档（WBSV）**：`SaveHeader`/段表/容器布局只存 `section_hash` 与 `file_hash`（`container.rs:1-33`），**不存 `world_hash`/`StateHash`**；本次 `WBH2` 不改变容器字节（金样 `bytes.len()==34265`、`file_hash=c392dd61…2174` 不变、重编码逐字节一致）。旧 WBSV 存档可正常读取/迁移（`migrate.rs` 测试、`save_contract` 10 项与 `wb_save` 53 lib 全过）。**无存档迁移/拒绝逻辑需求**。
- **回放（NWRP v1）**：头部字段 `magic/ver=1/flags/build_hash/content_hash/rule_hash/generator_fp/timebase/seed/start_tick/world_id/hash_cadence/snap_len/header_hash`（`replay.rs:9-20,160-215`），无 `world_hash` 算法版本/tag；记录 `StateHash(kind 2)`、`Keyframe(kind 6)`、`End(kind 5)` 存 `world_hash`/`parts` 并在 `verify` 中与重算值比对（`replay.rs:942-996`）。代码中**未发现**对旧 `WBH1` 的识别/迁移/显式拒绝：旧 WBH1 录制在新构建上会在首个全图检查点/`End`/`Keyframe` 报 `ReplayError::Diverge`（`FirstDivergence` 显示摘要不同），而 `LightStateHash`（WBL1）未变；`NWRP_VERSION` 仍为 1（12 章 R2 预发布说明 `:602` 已提示 NWRP v1 头部插入 `hash_cadence` 后旧预发布录制不兼容，需正式冻结前升版本或在头注记）。
- **结论**：存档兼容**无影响**；回放为**预发布期不兼容**，缺少显式版本/哈希标签拒绝，属可接受但应记录的风险（建议 `NWRP_VERSION` 升 2 或头加 hash-tag/在文档声明旧预发布回放作废；当前 `WBH1` 作废仅写在 `world_hash.rs:65-66` 注释与报告 §10A，未进 NWRP 文档/测试）。

### 3.3 BLAKE3 单源范围（`wb_core::blake3` 唯一实现？`wb_world`/`wb_data` 是否还用别的）

- **hash 子系统内单源成立**：`wb_world::hash::blake3` 与 `wb_save::blake3` 均为薄重导出；`wb_core::blake3::Hasher` 是全工作区唯一 `pub struct Hasher`；`wb_world` 的 `hash`/`state`/`world` 与 `wb_save` 的 `world_hash`/`container`/`replay`/`fixture`/`migrate` 全部经该链；`wb_narrative` 经 `wb_save::blake3` 间接受益（输出不变）。
- **`wb_data`**：`crates/wb_data/Cargo.toml:22` 仍直接依赖 `blake3 = "=1.8.9"`（crates.io 官方 crate），`src/hash.rs:47-49` `blake3_32` 直接调用它；`cargo tree -i blake3` 显示该 crate 仅经 `wb_data` 进入依赖树（`wb_save`/`wb_sim`/`wb_headless`/`wb_mod`/`wb_net` 作为传递依赖，但 `wb_save` 源码不直接引用）。`wb_data/Cargo.toml:20-21` 注释与 `I2_WBDATA_REPORT` 已登记“待 wb_core 包装就绪后切换”；参考项目 `IMPLEMENTATION_PHASE_PLAN.md:41`/`GAME_DEV_REQUIREMENTS.md:972` 已立 `i1-hash-unify`（T-next-02）处理 `wb_data` 移除直依赖 + `wb_world::gen` 切换 + 重录金值。
- **`wb_world::gen`**：`src/gen/hash.rs:21` `Hasher256` 是自研 256 位草案哈希（**非 BLAKE3**），`content_hash`/`world_hash_draft`/steps 仍用它（`steps_final.rs:107,279,296`），待 `i1-hash-unify` 切 `wb_core::blake3` 并 bump `GEN_VERSION` 重录金值。它不构成“自写 BLAKE3 副本”，但意味着报告 §10A “工作区只剩一份 BLAKE3 实现”若按“全部哈希路径”理解略强；按“BLAKE3 实现”理解成立（另有 crates.io 官方 crate 一份，算法同源但代码独立）。
- **结论**：原审校 P1-5 所指的两份自写 BLAKE3 副本已消除并单源至 `wb_core::blake3`；`wb_data` 直依赖与 `gen` 草案哈希是既有后续任务范围，不阻断本合并，但应在合并说明/台账保留。

### 3.4 `compute_with_parts` 覆盖缺口诚实性

- `LightStateHash::compute` 文档（`state.rs:20-31`）明确：覆盖全量热层块+暖层块+骨架，**不含**实体/事件/元素层/时钟/ID 高水位；`compute_with_parts` 接受调用方 parts（按 tag 规范组装），并说明本缓存不缓存 parts 叶、parts 变化会改变摘要。
- `WBH2` 文档（`wb_save/world_hash.rs:15-19,32-40`）用“已知缺口”行明列未折入 18C 元素层/`chunks_state`/段 8–13/15–17/19–20，并指出 `ElemLayerPart`/`ChunksStatePart` 已可用、待接入时升 `WBH3` 或升 `WBH2` 并更新金样；`wb_world/hash/world.rs:10-14,58` 与 `mod.rs:12-17,33-36` 一致。未见夸大覆盖或隐瞒缺口的表述。

## 4. 门禁与测试/基准实测（本复验）

- `cargo fmt --all -- --check`：**exit 0**（`E:\rust\recheck-hash-logs\fmt.log`）。
- `cargo clippy --workspace --all-targets --locked -- -D warnings`：**exit 0，0 warning**（`clippy.log`）。
- `cargo test --workspace --locked`：**exit 0；1190 passed / 0 failed / 5 ignored**（`test.log`）；分 crate 见 §0（`wb_world 232`、`wb_save 65`、`wb_core 156` 与任务书一致；5 ignored 全为 `#[ignore]` 性能 bench）。
- `cargo run --release -p wb_world --example bench_hash --locked`（exit 0，`bench_hash.log`）：
  - `blake3_scalar_16mib_ms_median=18.847`（849.0 MiB/s，prefix `7280`）
  - `world_layer_hash_1024_ms_median=22.463`（prefix `6b758a27`）；`world_layer_hash_2048_ms_median=108.980`（prefix `792139d3`）
  - `state_hash_full_1024_ms_median=2.794`（prefix `0a0ac4dd`）；`state_hash_full_2048_ms_median=15.425`（prefix `89c7585c`）
  - `state_hash_dirty_1_chunks_1024=0.00380 ms`（3.8 µs，recomputed=1）；`dirty_256_1024=0.62360 ms`；`state_hash_noop_1024=0.00150 ms`
  - `chunk_state_hash_100k=257.353 ms`（2573.5 ns/次）；`hash_cadence_should_state=0.635 ns`、`should_world=0.715 ns`；`scheduler_1200_ticks=1500 ns`（25 state / 4 world）
  - 摘要前缀与报告 §8/新 results 文件 3 次一致；报告 §8 绝对中位（23.107/95.027 ms）在噪声内复现；仓库内 `results/hash_run{1,2,3}.txt` 为高负载重跑（36.4–44.8 / 115.0–144.6 ms），与报告 §8 表并存导致文档不一致（见 §6-5）。

## 5. 合并兼容性（main `3442e42` / merge-base `d422a0c`）

- `git diff main..HEAD --stat`：23 个文件，全部为 `wb_core/src/{hash.rs,lib.rs}`、`wb_save/src/{blake3.rs,terrain.rs,world_hash.rs}`、`wb_save/tests/save_contract.rs`、`wb_world/src/{eco.rs,grid.rs,lib.rs}`、`wb_world/src/hash/**`、`wb_world/examples/bench_hash.rs`、`wb_world/results/hash_run*.txt`、`docs/I1_WBHASH_REPORT.md`、`docs/I4_WBSAVE_REPORT.md`；**无** `elem.rs`/其他 crate 源码改动、无冲突标记。
- `git merge-tree --write-tree main HEAD`：**exit 0，无冲突**（树 `b8b3622…`；合并树 `Cargo.toml` 第 35 行 `repository` 为 main 的 `new-worldbox-game`，因分支相对 merge-base `d422a0c` 未改 `Cargo.toml`，自动合并取 main 侧）。
- 全 workspace（含 `wb_render`/`wb_audio`/`wb_story`/`wb_ai`/`wb_edit`/`wb_app`）clippy+test 全过；旧符号重命名无外部引用破坏（grep 0 命中，编译/测试即证）。
- 备注：`749a285` 对 `crates/wb_render/src/lib.rs` 的 2 行改动仅为 `pub mod audio/anim/atlas` 字母序整理（fmt 稳定项），与 main 当前内容一致（`diff main..HEAD` 未列 wb_render），无功能影响。

## 6. 残留问题与建议（均非代码合并阻断）

1. **HashCadence 归属口径（P2/口径，需主进程裁决书面化）**：`wb_core::hash` vs M-14/SHARED_CONTEXT §15/12 章 §8“纯类型归 `wb_api`”；报告 §10A 的“12 章 §8 落点”表述不实；建议主进程在 `SHARED_CONTEXT.md` §15 / 12 章 / R0 勘误中二选一落账（推荐确认 `wb_core::hash` 并在 `wb_api` 重导出，或迁 `wb_api` 并调整 `wb_world` 依赖/仅保留 `HashSchedule`）。
2. **WBH2 回放兼容（P2/风险）**：NWRP v1 无 hash 算法版本标签/迁移，旧 WBH1 回放验证报 `Diverge` 而非显式版本拒绝；建议 `NWRP_VERSION` 升 2 或在回放头加 `world_hash_tag` 并更新 12 章/R0 回放说明；WBSV 存档不受影响（不存 world_hash），可放心合并。
3. **覆盖缺口（P2，已诚实登记）**：`WBH2` 未折入 elements/`chunks_state`（`ChunksStatePart` 仅 `last_tick`，`SimMode` 类型尚未落地）；待在 wb_sim/元素层接入后按固定槽追加并升 `WBH3`/`WBH2`+更新金样，并回写 R0 `SAVE-10` 段序。
4. **文档残留（P2）**：`wb_world/src/hash/mod.rs:17` 与 `world.rs:23-24` 仍写“过渡唯一副本/待 `i1-wbblake3` 合并后改重导出”（与 749a285 实际已重导出矛盾）；`docs/I1_WBHASH_REPORT.md` 正文仍用旧名（`world_hash`/`StateHash`/`HashCadence`/`FirstDivergence`）、旧 `HashCadence` 结构体示意（§6）、§3.1 “`last_tick` 不入任何哈希”、§7 “26 项”、§10A 测试数“wb_world lib 166/doctests 4”（实际 lib 212/doctests 5）；`docs/I4_WBSAVE_REPORT.md:59,136,140,207` 仍写“HashCadence 暂落 wb_save”“elements=暖层”“open #8 HashCadence 归口”等旧口径；`I1_WBHASH_REPORT.md:244` open #3 的“32 B 摘要口径对齐 TYPE-17”未按 P2-2 改述。
5. **基准文档/结果不一致（P2）**：仓库内 `crates/wb_world/results/hash_run{1,2,3}.txt` 已是换 `wb_core::blake3` 后高负载重跑（world 36.4–44.8 / 115.0–144.6 ms，blake3 473–761 MiB/s），而报告 §8 表仍是旧一轮绝对值（22.4–26.8 / 94.1–105.9 ms）且称“与原始输出逐一吻合”；本次独立复跑（低负载）复现 §8 数量级与摘要前缀，建议报告 §8 更新为指向新结果文件并注明负载区间，或保留两组并标注来源。
6. **其他（P2/后续）**：`state.rs:471` `(by * blocks_x + bx)` 仍 u32 乘法（极端不可达，卫生）；`blake3` 全域单源仍差 `wb_data` 直依赖 crates.io `blake3=1.8.9` 与 `wb_world::gen::hash` 草案 `Hasher256`（已由 `i1-hash-unify`/T-next-02 跟踪）；`SHARED_CONTEXT` 的 HASH/eco dirty 单一消费者约定（open #7）未写；`FirstDivergence` 仍在 `wb_save` 未按 M-14 迁 `wb_api`（既有偏差，非本分支引入）。

## 7. 复验记录

- 只读：未修改 `E:/新worldbox项目调查/game` 或 worktree 源码；未 `git merge`/commit/checkout；仅在 `E:\rust\target-recheck-hash` 构建、日志写入 `E:\rust\recheck-hash-logs\`（`fmt.log`/`clippy.log`/`test.log`/`bench_hash.log`/`merge_tree.txt`）。
- 结束时 `game-worktrees/i1-wbhash` `git status --short` 为空；HEAD `5285b25`。
- 建议：主进程可合入 `feat/i1-wbhash`（合入后 main 将干净保留 `Cargo.toml` 的 `new-worldbox-game` URL）；随后处理 §6-1/§6-2 的书面裁决与 §6-4/§6-5 文档同步（可交文档/收口子进程）。
