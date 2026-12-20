# I6 演化观察台 P0（`wb_sim::observatory`）独立实现审校报告（task `review-i6-evo-observatory-p0`，`536bb49`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i6-evo-observatory-p0`，分支 `feat/i6-evo-observatory-p0`，commit `536bb49`（父 `d7f7d78` = `merge(I1): wb_world::hash …`，**未合**）。
> 审校时 `main`：`9933317`（`merge(fix): patrol d r2`，`git rev-parse main`）；分支与 main 的 merge-base 为 `d7f7d78`，main 已领先 689 文件（内容包/`wb_world::ecol`/`wb_sim::fauna`/`wb_sim::content`/`wb_data::loc` 等均已入 main，见 §4）。
> 改动面（14 文件，+6,390 −0）：`crates/wb_sim/src/observatory/{mod,lineage,population,traits,niche,snapshot,codec,tests}.rs`（1,164 / 334 / 185 / 174 / 356 / 737 / 910 / 1,728 行）、`crates/wb_sim/examples/observatory_bench.rs`（452）、`crates/wb_sim/results/obs_run{1,2,3}.txt`（36×3）、`crates/wb_sim/src/lib.rs`（**+6**：`pub mod observatory;` + 5 行 re-export）、`docs/I6_EVO_OBSERVATORY_REPORT.md`（236）。未改 `Cargo.toml`/其他 crate。
> 权威依据：`synthesis/ideas/I-08-evolution-lab/verdict.md`（P0：只读、不改世界、不引入新模拟规则、零契约风险；EVO 默认关；不建实验档/铸造器）、`exploration.md` EV-01/06/07/12、草案 `04` §7.1/§8.5/§8.6（营养级 ≤6、`evolve_from` 加权 DAG）、`20` §7.3（`_lineage.ron`）、`GAME_DEV_REQUIREMENTS.md` F-189 / UI-SCR-10、`main` 当前 `wb_data::schema::creature`、`wb_sim::story`、`wb_api::view`。
> 审校方式：只读审查全部源码/测试/基准/结果/报告；`git show/diff/merge-tree` 做 main 对齐与合并面分析；在临时 detached worktree（`tmp-review-obs-merge`，main `9933317` + merge `536bb49`，手工并集 `lib.rs` 冲突）实跑 fmt/clippy/test 并运行 5 条临时探针（已删除）；在分支 worktree 独立复跑 fmt/clippy/test 与 release 基准一次；未修改分支源码/未合并/未做分支 git 写/未访问 `repos/`；临时 worktree 已清理，分支 `git status --short` 为空。`CARGO_TARGET_DIR='E:\rust\target-review-obs'`（合并树用 `E:\rust\target-review-obs-merge`）。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass）；无 P0；P1×3（P1-1、P1-2 为快照往返/一致性缺陷，建议合并前修；P1-3 为报告 §2 集成基线与当前 main 不符 + 真实内容接入缺口）+ P2×13。** 模块划分清晰（`LineageTree`/`PopulationCurve`/`TraitTrajectory`/`NicheRelation`/`ObservatorySnapshot`/`Observatory` + 零依赖 `codec`），全整数、无浮点、无 RNG、无墙钟、`BTreeMap`/规范排序；只读契约严格（不持有 `&mut WorldMap`、只经 `&dyn WorldView` 读、测试断言 `world_layer_hash` 前后一致、不改 `world_hash`、不触碰 `Scheduler`/`FREQ_TABLE`，EVO 默认关不受影响）；谱系断环/缺失父占位、营养级有界迭代封顶 6、严格 JSON/RON 解析（精确字段集 + schema 版本 + 重放校验）均实现到位；28 项测试（25+3）与报告清单一致、有实质断言；基准数字与 `obs_run1..3.txt` 逐项吻合且本审校独立复跑量级一致。**缺陷集中在"快照导出→导入重放"不变量边界**：① 同 tick 覆盖为更小种群值时 `peak_population` 仍保留旧峰值，导出后再导入报 `InconsistentSnapshot`；② 事件乱序喂入（如先 `Extinct(100)` 后 `Reintroduced(50)`）时快照按 tick 排序重放得到不同灭绝态，同样无法回导。两处均为局部、小改动可修，并补对应测试即可。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 正确性（谱系/种群/性状/生态位/快照） | 8.0 | 算法与边界整体扎实；P1-1/P1-2 两处往返不变量缺陷；P2-3/4/5 小语义偏差 |
| 2. 只读契约与确定性（I-08 P0） | 9.5 | 不写世界、不消费 RNG、不碰 `world_hash`、无浮点/墙钟/`HashMap` 迭代序；`observe_view` 只经 `&dyn WorldView`；确定性测试充分 |
| 3. 编解码/快照健壮性 | 8.0 | 严格字段集/schema/派生重放校验、JSON 转义含代理对；RON 控制字符转义不对称（P2-1）、解析无递归深度上限（P2-2） |
| 4. API/分层/可维护性 | 8.2 | 模块边界干净、零外部依赖、文档齐全；真实内容接入适配缺位（`_lineage.ron` 无加载器、`extends` 在真实内容为空，P1-3）；`add_species` 不能清父（P2-4） |
| 5. 测试质量 | 8.3 | 28 测覆盖谱系/环/占位/曲线/轨迹/关系/往返/金样/确定性/只读/大 N/桥接；缺口恰是两处 P1 与 P2-11 所列边界 |
| 6. 性能与基准 | 8.5 | 冷路径量级合理、报告数字与结果文件逐项吻合、独立复跑一致；`niche()` O(V²) 与 `observe_view` O(块×实体) 扩展性已披露/见 P2-6/7 |
| 7. 报告一致性与可合并性 | 7.5 | 行数/测试数/基准表准确；§2 对 main 现状描述过时、`lib.rs +14` 应为 +6；仅 `lib.rs` 1 处冲突，合并树可编译且 28/28 观察台测试全过 |
| **总评** | **8.2 / 10** | **有条件可合并**：先修 P1-1/P1-2（各约 10–30 行 + 补测）并更新报告 §1/§2，再 merge/rebase 当前 main 解 `lib.rs` 冲突 |

**门禁复核（本审校实跑）**：

| 环境 | 命令 | 结果 |
|---|---|---|
| 分支 `536bb49`（`d7f7d78` 基线） | `cargo fmt --check` | PASS（exit 0） |
| 分支 | `cargo clippy -p wb_sim --all-targets --locked -- -D warnings` | PASS（0 warning） |
| 分支 | `cargo test -p wb_sim --locked` | PASS：lib **360 passed / 0 failed / 3 ignored**（含 `observatory` 28/28）；`pipeline_smoke` 1 passed |
| 合并树（main `9933317` + `536bb49`，`lib.rs` 并集） | `cargo fmt --check` / `cargo clippy -p wb_sim --all-targets --locked -- -D warnings` | PASS（0 warning） |
| 合并树 | `cargo test -p wb_sim --locked` | lib **439 passed / 0 failed / 5 ignored**（含 `observatory` 28/28 全过）；`session_root` **3 failed**——纯 main 上同样失败（`restore_rejects_target_tick_over_max_immediately`、`decode_state_payload_small_payload_with_huge_log_len_is_rejected`、`state_payload_meta_matches_saved_tick_and_log_len`，main `9933317` 既有，与分支无关） |
| 分支（release） | `cargo run --release -p wb_sim --locked --example observatory_bench` | PASS；独立复跑：build 8.50 ms、`observe_event` 387 ns、`record_population` 267 ns、`record_trait_gen` 372 ns、`lineage()` 540 µs、`population_curve` 1.0 µs、`trait_trajectory` 1.9 µs、`niche()` 1.89 ms、`snapshot()` 4.80 ms、`export_json` 45.0 ms（bytes=1,471,872 精确一致）、`import_json` 138.8 ms、`observe_view` 198 µs |

---

## 1. 检查项结论表

| # | 检查项 | 结论 | 关键位置与说明 |
|---:|---|---|---|
| 1 | `LineageTree` 构建/查询/缺失父占位/断环 | **PASS** | `lineage.rs:60-209`：节点全集 = 记录 ∪ 被引用父 id；缺失父物化为 `placeholder=true`（`name=id`、`zh=""`）；自指视为根；`from_species` 环检测每轮取环内最小 id 断父边升根（确定性、不 panic/不死循环）；根 BFS 计深度；`subtree` 迭代前序、子节点升序。测试 `lineage_tree_build_query_and_subtree`、`lineage_missing_parent_materializes_placeholder`、`lineage_from_cyclic_records_breaks_cycle_deterministically`、`lineage_ancestors_and_paths_deep_chain` 覆盖。 |
| 2 | 写入侧环校验 | **PASS** | `mod.rs:393-414, 420-451, 467-490, 574-597`：`add_species`/`set_parent`/`observe_event(Appeared)` 加边前沿父链只读检查，成环 `LineageCycle` 且状态不变（测试 `lineage_cycle_rejected_and_state_unchanged` 比较整份快照）。 |
| 3 | 灭绝/首现/峰值派生与事件语义 | **PARTIAL（P1-1/P1-2）** | `Extinct` 首次置 `extinct_tick`、`Reintroduced`/`Appeared` 清除、`Outbreak`/`Migration` 仅记录、`first_tick` 取 min 均正确；但 `record_population` 同 tick 覆盖为更小值时 `peak_population` 不回退（P1-1），事件乱序喂入与快照规范排序重放不一致（P1-2）。 |
| 4 | `PopulationCurve` 采样/趋势/边界 | **PASS（P2-3）** | `population.rs:81-185`：同 tick 后写覆盖、乱序二分插入（`mod.rs:983-996`）；`trend` 用 `last.tick - 400` 前最近样本（跨度不足用首样本）；`sample_at`/`value_at`/`in_range` 闭区间；并列峰值取最早。全 0 采样时 `peak_tick=None`（P2-3，与"无样本为 None"措辞不符）。 |
| 5 | `TraitTrajectory` 统计 | **PASS** | `traits.rs:49-174`：i128 中间量；`mean_q12` 四舍五入（远离零）；偶数中位数 `div_euclid(2)` 向下取整；`rate_per_1k_ticks_q12` 饱和转换；空/单样本边界有测试；负值测试正确（`[-8,-5,0,10]` 中位数 `-3`）。 |
| 6 | `NicheRelation` 捕食/竞争/共生/营养级 | **PASS（P2-5/P2-7）** | `niche.rs:97-275`：捕食双向证据权重、自食/空 id 忽略；竞争共享食性描述符（物种内去重）、无向 `(min,max)`、权重 = 共享资源数；共生 `symbiont_of` 双向声明计 2；营养级 7 轮有界迭代封顶 6（在 `MAX_TROPHIC_LEVEL=6` 下对任意长链/环均足够，`niche_trophic_level_cycle_capped` 验证）；单遍统计。`edges_of_kind` 注释误写"某物种"（P2-5）；竞争边 O(V²)（P2-7）。 |
| 7 | 快照 JSON/RON 往返与确定性 | **PARTIAL（P1-1/P1-2/P2-1）** | `snapshot.rs:626-737`、`codec.rs:197-356`：字段顺序固定、紧凑/缩进 JSON 与 RON 输出、金样 `empty_observatory_roundtrip_and_golden`；同输入逐字节一致、物种插入顺序无关；严格解析精确字段集/类型/schema 版本。但控制字符（`\u{1}` 等）JSON 可往返、RON 写出 `\u0001` 而 RON 解析器拒绝（探针确认 `SnapshotParse("RON 未知转义 \\u")`，P2-1）；解析递归无深度上限（P2-2）。 |
| 8 | 导入重放校验 | **PARTIAL（P1-1/P1-2）** | `mod.rs:722-790`：重放物种→事件→种群→性状，重建快照逐字段比较，分区定位错误；schema 不符/未知字段/缺失字段/重复字段/派生篡改/事件乱序均拒绝（测试 `snapshot_import_rejects_bad_input`）。但原观察台自身在两种合法调用下（同 tick 降值覆盖、事件非时序喂入）导出的快照无法通过自身导入（见 §2.4）。 |
| 9 | 只读契约（I-08 P0） | **PASS** | 库代码无 `unsafe`、无 `std::fs`、无 `std::time`、无 RNG 调用、无全局/内部可变状态；不持有 `WorldMap` 可变引用；`observe_view` 仅调 `WorldView::visible_chunks`/`in_rect`（只读）；不注册/不改 `FREQ_TABLE`/`Scheduler`，EVO 默认关不受影响；不写 `world_hash`（测试 `observe_view_reads_worldview_and_preserves_world_hash` 用 `wb_world::world_layer_hash` 断言前后一致）；`add_species`/`observe_*` 仅改观察台自身容器。 |
| 10 | 确定性（DetL1） | **PASS** | 全整数（库内无浮点；`f64` 仅在基准示例计时）；`BTreeMap`/排序 `Vec`；无 `HashMap`；事件/边/统计/曲线/轨迹全部规范排序；`from_snapshot` 重放结果稳定；测试 `determinism_species_insertion_order_independent`、`snapshot_json_roundtrip_and_determinism`、`snapshot_ron_roundtrip_and_determinism`。 |
| 11 | `wb_data::CreatureDef` 映射 / `story::EventLog` 桥 / `WorldView` 适配 | **PARTIAL（P1-3）** | `mod.rs:1038-1164`：`niche_name` 覆盖 `Niche` 全 10 变体、`diet_descriptor` 覆盖 `Diet` 全 10 变体（含 `Prey:<id>`），与 main 的 `SpeciesView.diet` 规范串一致；`event_from_history` 4 类映射正确（负/越界/空表跳过）；`observe_view` 块去重升序 + `in_rect` 32×32（layer 0）与 main `SimView`/`wb_app` 的 `in_rect` 语义（x/y 独立边界）一致。缺口：真实内容 `CreatureDef.extends` 为空，`species_input_from_creature` 取 `extends` 对 101 个真实物种全部成根；`_lineage.ron` 无 Rust 加载器（P1-3）。 |
| 12 | 与当前 main 类型对齐/合并面 | **PASS（1 处冲突）** | `wb_data::schema::creature`（`CreatureDef`/`Diet`/`Niche`/`Taxonomy`）、`wb_sim::story`（`HistoryEvent.arg_len/arg`、`EventLog::iter_ordered`、`EventKind::{NewSpecies,Extinction,SpeciesOutbreak,MigrationWave}`）、`wb_api::{WorldView,EntityView,Cell,ChunkCoord}`、`wb_world::{CHUNK,world_layer_hash}` 在 main `9933317` 与基线 `d7f7d78` 间均兼容（`WorldView` 仅新增默认方法）。`git merge-tree main 536bb49` 唯一冲突 `crates/wb_sim/src/lib.rs`（`path_bridge` vs `observatory` 两处并集）；合并树编译/28 测全过。 |
| 13 | 28 项测试有效性 | **PASS（缺口见 P2-11）** | 28/28 全绿（分支与合并树）；断言实质（字段级、金样、逐字节、哈希、错误变体）；大 N 冒烟 101 物种/10k 事件/10,100 种群/5,050 性状往返通过。缺口：P1-1/P1-2/RON 控制字符/全 0 峰值/512 物种/解析器 fuzz 未覆盖。 |
| 14 | 基准与报告一致性 | **PASS（P2-12）** | `obs_run1..3.txt` 与报告 §5 表格逐项核对一致（中位数取法正确）；本审校独立复跑量级与字节数一致。报告 §1 `lib.rs +14` 实为 +6；§2 对 main 现状描述过时；§9 声称的 workspace 全量测试未由本审校复跑（仅 `-p wb_sim`）。 |
| 15 | 报告 open 诚实性 | **PASS** | §10 九条 open 覆盖依赖缺口、临时 args 编码、共生字段缺失、启发式竞争/营养级、快照体积、派生缓存、layer 0、UI 未接线、结果文件可再生成，与代码一致；未披露 P1-1/P1-2。 |

---

## 2. 正确性审阅详述

### 2.1 `LineageTree`（PASS）
- `from_species`（`lineage.rs:60-209`）：`by_id` 去重（重复 id 后写覆盖，P2-14 轻微）；父 id 入 `node_ids`；`parent == id` 或空串视为根；断环循环每次重跑 3 色 DFS，找到环取环内最小 id 断父边（每轮至少减一条环边，≤V 轮终止，确定性）；`children` 升序；根 BFS 赋深度（断环后为森林，全部可达）。
- `subtree` 用显式栈（`children.iter().rev()`）前序且子序升序；`ancestors` 带 `steps > len` 防御；`top_by_peak` 降序 + id 升序；`living_count`/`extinct_count` 排除占位节点。
- 写入侧 `check_cycle` 步数上限 `species.len()+1`，对既有无环图足够；成环返回 `LineageCycle` 且不先改任何字段（先校验后 `ensure_species`）。

### 2.2 `PopulationCurve` / `TraitTrajectory`（PASS，P2-3/P2-9）
- 采样插入：末尾快速路径（同 tick 覆盖 / 递增 push），否则 `partition_point` 二分插入；重复点去重保留后写者，与文档一致。
- 趋势：`cutoff = last.tick.saturating_sub(400)`；`baseline = ≤ cutoff 的最后样本，否则首样本`；`delta` 用 i128 计算再饱和到 i64；`<2` 样本 `InsufficientData`。
- 峰值：严格 `>` 更新，保留最早达到峰值的 tick；**但初始 `peak=0` 使全 0 采样（如 `[5:0, 10:0]`）`peak_tick=None`**，与字段注释"无样本为 None"不一致（P2-3；不影响往返）。
- `TraitTrajectory`：`sum * 4096` i128；`median` 偶数 `div_euclid(2)`；`rate = round(delta*4096*1000/span)`；`span=0` 为 0；`latest_at`/`value_at`/`in_range` 二分。`round_div_i128` 远离零舍入并饱和到 i64。

### 2.3 `NicheRelation`（PASS，P2-5/P2-7）
- 捕食：`diet` 中 `Prey:<to>` 与 `to.prey_of` 含 `from` 各 `bump` 一次（双向声明权重 2，测试验证）；自食/空 id 忽略；未知猎物保留为边端点但不进 `stats`（P2-5 文档提示）。
- 竞争：按资源 `BTreeMap<String, Vec<species>>` 分桶（物种内去重），每桶两两配对规范化为 `(min,max)` 并累计共享资源数；对 101 物种共享 `Plant:grass` 约 2.3k 边（1.6–2.1 ms）；512 物种共享单资源最坏 130,752 边（P2-7）。
- 共生：`symbiont_of` 无向规范化；双向声明权重 2。
- 营养级：`prey_targets` 仅取 `from ∈ by_id` 的捕食边；`MAX_TROPHIC_LEVEL+1 = 7` 轮 Gauss-Seidel 迭代；因每轮沿链推进 ≥1 且封顶 6，7 轮对任意链长/环均饱和到正确层级或 6（`a↔b` 环 + `c→a` 实测均 6，未知猎物 `d→unknown` 为 2，自食为 1）。
- 统计：单遍扫边；`degree = prey + predator + competitor + symbiont`；`top_by_degree` 降序 + species 升序。

### 2.4 快照导出/导入与两处 P1（已用探针复现）
- **P1-1 同 tick 降值覆盖破坏往返**（`mod.rs:495-513, 983-996`）：
  - `record_population(10,"s",100)` 后 `record_population(10,"s",10)`：采样点被覆盖为 10，但 `peak_population` 只在 `count > peak` 时更新，保留 100。
  - `snapshot()` 中 `species[s].peak_population=100`，`populations[s].peak=10`；`from_snapshot` 重放仅见最终样本 10 → `peak_population=10` ≠ 100 → `Err(InconsistentSnapshot("快照派生字段与重放不一致（species）"))`。
  - 同 tick 覆盖是文档明确承诺的行为（"同 tick 后写覆盖"），降值完全合法。**修复**：`peak_population` 作为当前采样的派生量重算（如覆盖后 `points.iter().map(|p| p.count).max()`；或仅当旧值等于被覆盖点且无其他同值样本时重扫）。
- **P1-2 乱序事件喂入破坏往返**（`mod.rs:574-630, 700-790`）：
  - `observe_event(Extinct@100)` 后 `observe_event(Reintroduced@50)`：实时状态 `extinct=false`；导出事件按 `(tick, kind, species, …)` 排序为 `Reintroduced@50, Extinct@100`；`from_snapshot` 重放得 `extinct=true, extinct_tick=100` → 与快照物种记录（`extinct=false`）不一致 → `InconsistentSnapshot("…（species）")`。
  - 事件 API 未要求按时序喂入（`observe_events` 接受任意切片；文档写"事件入观察台事件表（原始顺序）；快照导出时规范排序"），而采样/曲线明确支持乱序；`observe_history` 走 `iter_ordered` 是时序的，但直接喂 `ObservatoryEvent` 或未来多源合并会产生乱序。**修复建议**：让派生状态成为规范序（按 tick 排序）事件的函数——如事件按规范序维护/应用，或 `observe_event` 写入后按该物种事件时序重算 `extinct/extinct_tick/first_tick`；并加乱序事件往返测试。
- 其他重放细节：`Appeared(parent)` 在重放时因物种记录已带最终父而不再覆盖（一致）；`first_tick`/`peak_population`（正常递增采样）/`tick` 均顺序无关；`tick` 以 `snap.tick` 覆盖，允许任意值（`set_tick` 语义）。快照中 `species`/`populations`/`traits` 顺序不对会在重放比较时报 `InconsistentSnapshot`（测试 `snap4.events.reverse()` 已验证事件乱序被拒）。

### 2.5 编解码（PASS，P2-1/P2-2）
- JSON 写出：字符串转义 `\" \\ \n \r \t \b \f` 与 `<0x20` 的 `\uXXXX`；非 ASCII 原样 UTF-8；解析支持 `\uXXXX` 与代理对、拒绝浮点/尾随/未转义控制字符；数字仅接受 `-?digits`（不校验前导零，宽松但无害）。
- RON 写出：`Struct(field: v, ...)`、枚举裸标识符（非标识符回退引号）、`Some(x)`/`None`、`//` 行注释与尾逗号解析；`Some` 严格要求单位置参数，结构体拒绝位置参数。
- 严格性：`take_struct` 校验结构体名（RON）、精确字段数、缺失/重复/未知字段；`parse_opt_*` 兼容 `null`/`None`/`Some`/裸值（RON 对 `parent: "x"` 也接受，略宽松）；JSON `as_text` 对 RON 裸标识符亦接受（略宽松，无安全影响）。
- **P2-1**：`write_quoted`（`codec.rs:197-215`）同时服务 JSON 与 RON，会写出 `\b`、`\f`、`\uXXXX`，但 `RonParser::parse_string`（`:661-691`）只识别 `\" \\ \n \r \t`，对 `\u`/`\b`/`\f` 报错（探针：物种名含 `\u{1}` → RON 导入 `SnapshotParse("RON 未知转义 \\u")`，JSON 正常）；同时 RON 解析器接受原始控制字符，与 JSON 不一致。建议 RON 解析补齐 `\b`/`\f`/`\uXXXX`（含代理对）并拒绝 `<0x20` 原始字符。
- **P2-2**：JSON/RON 解析为递归下降（`codec.rs:390-415, 646-659`），无嵌套深度上限；恶意/损坏快照（如 10 万层 `[`）可栈溢出 abort。建议加深度计数（如 64/128）返回 `SnapshotParse`。

---

## 3. 只读契约与确定性（PASS）

- 库内无 `unsafe`（crate 级 `#![forbid(unsafe_code)]`）、无 `std::fs`/`std::net`/`std::time`、无外部依赖（`Cargo.toml` 未改；`wb_sim` 既有依赖 `wb_core/wb_api/wb_world/wb_path/wb_data` 均为允许层）。
- 无任何 RNG 调用（未引用 `wb_core::rng`）；不注册系统、不写 `FREQ_TABLE`/`Scheduler`/`BudgetGuard`；不触碰 `EVO` 子系统；`Observatory` 是纯被动容器，调用方喂什么记什么。
- `observe_view(&dyn WorldView, …)` 只调用只读 trait 方法 `visible_chunks()`/`in_rect()`；`WorldMap` 仅作为 `&dyn WorldView`（测试中实际传合成 `TestView`，并另建 `WorldMap` 断言 `world_layer_hash` 前后逐字节一致；因类型系统上不持有 `&mut WorldMap`，只读性由接口保证）。
- 确定性：全整数、`BTreeMap`、规范排序、无 `HashMap` 迭代序、无墙钟；同输入（含物种插入顺序无关）导出逐字节一致；`from_snapshot` 重放稳定（除 P1-1/P1-2 外）。
- 唯一"外部状态"是 `wb_sim::story::EventLog` 的只读遍历（`iter_ordered`），不写事件账本；`event_from_history` 纯函数。

---

## 4. 与当前 main 的兼容/对齐（审校时 main `9933317`）

### 4.1 合并面
- `git merge-tree --write-tree main 536bb49`：**仅 `crates/wb_sim/src/lib.rs` 冲突**（`pub mod path_bridge;` vs `pub mod observatory;` 及 `pub use path_bridge::{…}` vs `pub use observatory::{…}` 两处，纯并集）；其余 13 文件均为新增无冲突。
- 临时 detached worktree 合并后手工并集 `lib.rs`：`cargo fmt --check`、`clippy -p wb_sim --all-targets --locked -D warnings` 0 warning；`cargo test -p wb_sim --locked` lib **439 passed / 0 failed / 5 ignored**，其中 `observatory::*` **28/28 全过** → 分支用到的 `wb_data::CreatureDef/Diet/Niche/Taxonomy`、`wb_sim::story::{EventLog,HistoryEvent,EventKind}`、`wb_api::{WorldView,EntityView,Cell,ChunkCoord}`、`wb_world::{CHUNK,world_layer_hash}` 在 main 均兼容（`CreatureDef`/`Diet`/`Niche`/story 在 `d7f7d78..main` 无实质变更；`WorldView` 仅新增默认方法，旧实现免改）。
- **既有失败（非分支引入）**：合并树与纯 main 上 `crates/wb_sim/tests/session_root.rs` 的 3 个测试均失败（`restore_rejects_target_tick_over_max_immediately`、`decode_state_payload_small_payload_with_huge_log_len_is_rejected`、`state_payload_meta_matches_saved_tick_and_log_len`），系 main `9933317`（patrol-D r2 合并）自身问题；合并本分支前主进程需知悉该红，不应记到本分支。

### 4.2 报告 §2 过时（P1-3）与真实内容接入缺口
报告 §2 基于 `d7f7d78` 写"main 尚无运行期物种/谱系实体；`wb_world::ecol`/`content/` 在 feat 分支未合；`HistoryEvent` 不带物种 id；`wb_sim::life::LineageId` 是家系"——当前 main 已大不相同：
- `wb_world::ecol`（已合）：24 个内置 `SpeciesProto`（`prey: &[(u16,u8)]`、`Guild`/`NicheTag`/`habitat_mask`）、`EcoState`（区域×物种种群）、`TraitSet`（8 位点 `loci: [i8;8]`）、`evo_step`（默认关）。
- `wb_sim::fauna`（已合）：`FaunaSpeciesTable`/`FaunaSpeciesDef`（`prey: Vec<u16>`、`diet`、`content_id`）；`wb_api::EntityExtView` 含 `species: u16`（默认方法 `WorldView::entity_ext`，但 **`SimView`/`wb_app` 尚未覆写**，真实会话暂无法从 `WorldView` 取物种）。
- `wb_sim::content`（已合）：`ContentTables::{powers,species,biomes}`、`SpeciesTable`；`wb_api::content::SpeciesView` 已含 `name_zh`/`name_en`/`diet: Vec<String>`（规范串 `Plant:grass`/`Prey:deer`，与本模块 `diet_descriptor` 格式一致）/`prey_of: Vec<SpeciesId>`/`variant_of: Option<SpeciesId>`/`habitat`。
- 内容与本地化（已合）：`content/creatures/batch1/*.ron`（41 个 `CreatureDef`，带 `loc: "creature.deer"` 等）、`content/species/_lineage.ron`（101 条 `LineageEntry { id, evolve_from: Option<String>, branch, note }`）、`content/lang/{zh_cn,en}.ron`、`wb_data::loc::LocBundle`（`get_or_key`/`display_name`）。
- 事件：main 上仍**无** `NewSpecies`/`Extinction`/`SpeciesOutbreak`/`MigrationWave` 的生产者（`git grep` 仅 `story/importance.rs` 引用 `EventKind`），`event_from_history` 的 `args[0]=species_table 下标` 仍是临时约定（与报告 open #2 一致）。

**接入缺口**：真实内容里 `CreatureDef.extends` 为空（`git grep extends content/creatures` 仅 README），`species_input_from_creature` 默认取 `extends` → 对 101 个真实物种全部成根；谱系只能由调用方从 `_lineage.ron` 的 `evolve_from`/`branch` 显式喂 `SpeciesInput::with_parent/with_branch`（`wb_data` 尚无 `LineageFile` Rust 类型）。建议后续任务补一个只读适配层（`ContentBundle.species`/`SpeciesView` + `_lineage.ron` 解析 + `LocBundle` → `SpeciesInput`；`EcoState` 种群/`TraitSet` → `record_population`/`record_trait_gen`；`FaunaSpeciesTable` + `entity_ext.species` → `observe_view` 闭包），并接 UI-SCR-10 面板与 `wb_headless observatory --export-*`（报告 §7 已给出 ViewModel 接法，方向正确）。

---

## 5. API / 分层 / 可维护性

- 模块拆分合理：`mod.rs` 管目录/事件/增量 API/查询/错误；`lineage`/`population`/`traits`/`niche` 各自独立数据结构与查询；`snapshot` 字段表 + `Val` 转换；`codec` 零依赖 JSON/RON。全部公开类型/字段/方法有中文 doc 注释；`ObsError` 可比较、`Display` 清晰、分区错误提示友好。
- 顶层 re-export 了 18 个类型（未导出 `OBSERVATORY_SCHEMA_VERSION`/`DIET_PREY_PREFIX` 等常量与 4 个映射函数，但可经 `wb_sim::observatory::` 访问；可考虑一并导出常量，P2 级别建议）。
- 小 API 瑕疵：`add_species` 对已存在物种 `parent=None` 保留旧父（探针确认：先 `with_parent("p",500)` 再 `add_species(new("a","A2",""))` 仍 `Some("p")`），且会覆盖 `diet/prey_of/habitat/symbiont_of/branch/niche` 为空——"更新"语义不对称，且无法把物种恢复为根；`parent_weight_permille` 无 0..=1000 校验（`u16` 任意值可入、可往返）；`edges_of_kind` 文档误写"某物种的"；`Observatory` 的 `PartialEq` 对事件按插入序敏感（`snapshot` 却排序），比较两个观察台时可能意外不等。均不阻塞（P2-4/P2-5/P2-10）。
- 可维护性：`TREND_WINDOW_TICKS=400` 与 `wb_sim::phase::TICKS_PER_YEAR` 重复字面量（P2-9）；`from_species` 断环每轮重建状态图（P2-13，512 规模可接受）；`niche()`/`lineage()` 每次重建无缓存，报告已明确要求调用方缓存（open #6），合理。

---

## 6. 测试质量与缺口

- 28 项全绿（分支 `360 passed`、合并树 `439 passed`）；逐项核对报告 §6 名称/顺序一致。实质断言充分：谱系结构/占位/断环后快照不变；曲线上升/下降/持平/样本不足/并列峰值/乱序/覆盖/区间；性状均值 Q12/中位数（含负值向下取整）/变化率/趋势/同 tick 覆盖；关系边权重（双向证据=2）/度数/营养级环封顶 6/未知猎物/自食；`CreatureDef` 映射（`extends` 占位）；JSON/RON 往返/金样/跨格式一致/同输入同字节/插入顺序无关；坏输入拒绝（schema、语法、未知/缺失字段、派生篡改、事件乱序）；`EventLog` 桥 5 类（含忽略 Birth/越界/负下标/无参数）；`observe_view` 块去重/计数/重复观察/空视图 + `world_layer_hash` 不变；`large_n` 101 物种/10k 事件/10,100 种群/5,050 性状全量往返。
- **缺口（P2-11）**：① 同 tick 降值覆盖（P1-1）；② 乱序事件往返（P1-2）；③ 含控制字符的 RON 往返（P2-1）；④ 全 0 采样 `peak_tick`；⑤ `add_species` 清父/权重越界；⑥ 512 物种共享资源竞争边/快照体积上界；⑦ 解析器截断/畸形输入批量扫（fuzz/属性测试）与深度上限；⑧ 真实内容适配（`SpeciesView`/`_lineage.ron`/`LocBundle`）无集成测；⑨ `observe_view` 未测多块边界实体/重复 `PermId` 视图；⑩ `from_snapshot` 对重复 population/trait 条目/非规范 species 顺序仅靠重建比较间接覆盖。

---

## 7. 基准复核

- 报告 §5 与 `obs_run1..3.txt` 逐项核对一致：full build 7.24/9.46/31.99 ms（run3 抖动已注明）；`observe_event` 303/418/2674 ns；`record_population` 242/315/280 ns；`record_trait_gen` 323/340/352 ns；`add_species` 1.5–1.6 µs；`lineage()` 377/466/410 µs；`population_curve` 1.3–1.4 µs；`trait_trajectory` 1.2–1.8 µs；`niche()` 1633/2052/1815 µs；`snapshot()` 3.50/4.08/4.81 ms；`export_json` 28.6/28.7/59.7 ms（1,471,872 B）；`export_json_pretty` 2,851,766 B；`export_ron` 1,840,218 B；`import_json` 147/145/123 ms；`import_ron` 149/209/174 ms；`observe_view` 198/255/185 µs（16 块/1024 实体/101 物种）。口径诚实（冷路径只读派生、无每 tick 预算、`niche()` 每次重建需调用方缓存、大物种数竞争边 O(V²) 已在 open #6 披露）。
- 本审校独立复跑（release，`--locked`）：量级与字节数完全一致（见 §0 表）；个别 rep 受机器调度抖动（如 `niche()` 一 rep 6.8 ms、`export_json` 45 ms），与报告"run3 抖动"说明一致。
- 扩展性提醒（P2-6/P2-7）：`observe_view` 对每个可见块调一次 `in_rect`；main `SimView::in_rect`（`crates/wb_sim/src/session/view_source.rs:149`）为线性扫描全部实体（且不按 layer 过滤）。基准仅 16 块×1,024 实体 ≈ 16k 次比较（0.2 ms）；1024² 全图 1,024 块 × 1,024 实体 ≈ 100 万次比较（按比例 ~10 ms+，实体更多时线性上升），仍属冷路径可接受，但 UI 常驻刷新需按报告 §7 缓存/节流或未来直接读实体组件。`niche()` 在 512 物种共享单资源时 C(512,2)=130,752 条竞争边（快照体积与导出耗时显著上升），建议后续加 `max_competition_pairs` 或按资源分桶缓存。

---

## 8. 报告一致性核对

- 准确：文件行数表（1,164/334/185/174/356/737/910/1,728/452）全部吻合；测试清单 28 项名称与内容一致；基准表与结果文件逐项吻合；门禁结果与本次 `-p wb_sim` 复核一致（360 passed / 0 failed / 3 ignored）；open 清单诚实。
- 不准确（P2-12/P1-3）：① §1 表 `lib.rs | +14` 实为 **+6**（`pub mod observatory;` + 5 行 re-export）；② §2 "main 现状" 过时（见 §4.2：`wb_world::ecol`/`wb_sim::fauna`/`wb_sim::content`/`SpeciesView`/`content/` 41 生物 + `_lineage.ron` 101 条/`wb_data::loc` 均已在 main；`CreatureDef.extends` 在真实内容为空）；③ §9 声称 `cargo test --workspace --locked` 全过仅在基线 `d7f7d78` 上成立，合并到当前 main 后 `session_root` 有 3 项 main 既有失败（非本分支）；④ 未提及 P1-1/P1-2。

---

## 9. 问题清单（P0 / P1 / P2）

### P0（阻断）
- 无。

### P1（建议合并前修 / 需主进程知悉）
- **P1-1 同 tick 降值覆盖导致快照无法回导**（`mod.rs:495-513` 与 `983-996`）：`peak_population` 单调不减，与"当前采样最大值"派生定义不一致；探针复现 `record_population(10,"s",100)`→`record_population(10,"s",10)`→`import_json(export_json())` = `Err(InconsistentSnapshot("…（species）"))`。修复：覆盖后按当前采样重算该物种 `peak_population`（或等价逻辑），补测试（同 tick 降值覆盖往返 + 正常覆盖）。
- **P1-2 乱序事件喂入导致快照无法回导**（`mod.rs:574-630` 与 `722-790`）：事件状态按喂入序累积，快照按 tick 排序重放；探针复现 `Extinct@100` 后 `Reintroduced@50` → `Err(InconsistentSnapshot("…（species）"))`。修复：派生状态以规范序（按 tick）事件为准（写入时有序应用或重算该物种事件态），或明确拒绝非单调事件并返回错误；补乱序事件往返测试。
- **P1-3 报告 §2 集成基线过时 + 真实内容接入缺口**：`docs/I6_EVO_OBSERVATORY_REPORT.md` §2 仍称 main 无 `ecol`/`content`/`fauna`/`loc`，与 main `9933317` 不符；真实内容 101 物种 `CreatureDef.extends` 全空、`_lineage.ron` 无 Rust 加载器，按当前 API 直接 `add_creature` 会得到全根谱系。修复：更新报告 §2（列当前 main 实际数据源与 `SpeciesView`/`_lineage.ron`/`LocBundle`/`EcoState` 接法）；后续派发适配层任务（可与 UI-SCR-10 面板/`wb_headless` 导出合并为一个接线任务）。

### P2（不阻断，建议后续/顺手修）
1. **RON 控制字符转义不对称**（`codec.rs:197-215, 661-691`）：`\b`/`\f`/`\uXXXX` 可写出但 RON 解析器拒绝（探针 `SnapshotParse("RON 未知转义 \\u")`），且 RON 接受原始控制字符；补齐 `\b`/`\f`/`\uXXXX`（含代理对）并拒绝 `<0x20` 原始字符，补含控制字符往返测试。
2. **JSON/RON 解析无深度上限**（`codec.rs:390, 646`）：深层嵌套可栈溢出 abort；加深度计数（如 64/128）返回 `SnapshotParse`，加测试。
3. **全 0 采样 `peak_tick=None`**（`population.rs:103-113`）：与"无样本为 None"不符；建议非空采样时 `peak_tick=Some(最早达到峰值 tick)`（即首样本 tick 当 peak=0）。
4. **`add_species` 更新语义不对称 + 权重未校验**（`mod.rs:420-451`）：`parent=None` 保留旧父、无法清父；其余目录字段被输入覆盖为空；`parent_weight_permille` 无 `0..=1000` 校验。建议提供显式清父/更新语义与文档，权重 clamp 或拒绝越界。
5. **`edges_of_kind` 文档误写**（`niche.rs:290`："某物种的指定类别边"但无 species 参数）；另 `NicheStats` 不含仅作为未知端点的物种（如 `prey_of` 声明的未知捕食者），建议在文档说明或补占位统计。
6. **`observe_view` 扩展性与去重**（`mod.rs:665-697`）：逐块 `in_rect` 在真实 `SimView` 线性扫描下为 O(块×实体)（全图 1024 块 ~10 ms+）；若视图返回重叠实体可能重复计数（可按 `PermId` 去重）；`EntityExtView.species` 已存在但 `SimView`/`wb_app` 未覆写 `entity_ext`，接入前需先补该覆写。
7. **`niche()` 竞争边 O(V²)**（`niche.rs:128-152`）：512 物种共享资源最坏 130,752 边，快照体积/导出耗时上升；建议 `max_competition_pairs` 或分桶缓存（报告 open #6 已披露）。
8. **`event_from_history` 临时 args 约定**（`mod.rs:1107-1164`）：`args[0]=species_table 下标`、`args[1]=父下标/计数`（i32 可为负，Outbreak/Migration 负值直接入 `value`）；main 尚无生产者，待 R0/生态登记正式字段后替换（报告 open #2 已披露）。
9. **`TREND_WINDOW_TICKS` 字面量 400 重复 `crate::phase::TICKS_PER_YEAR`**（`population.rs:7`）：建议 `= crate::phase::TICKS_PER_YEAR as u64` 防漂移。
10. **`Observatory` `PartialEq` 对事件插入序敏感**（`mod.rs:345-352`）：与快照规范排序不一致；文档注明或改为按规范序比较（或提供 `eq_canonical`）。
11. **测试缺口**（见 §6 十项）：优先补 P1-1/P1-2/P2-1/P2-2 对应测试；建议加 512 物种/大竞争边上界冒烟与 codec 截断/畸形批量扫。
12. **报告小错**：§1 `lib.rs +14` → +6；§2 更新（P1-3）；§9 补充"合并到当前 main 后 `session_root` 3 项 main 既有失败"说明。
13. **`LineageTree::from_species` 断环实现**（`lineage.rs:84-124`）：每断一条环边重建 `state` 图 O(C·V log V)；512 规模可接受，后续可单遍 Tarjan/迭代；重复记录 id 后写覆盖（P2-14 轻微，可文档注明）。

---

## 10. 可合并性与合并步骤建议

- **可合并性**：代码与当前 main `9933317` 仅 `crates/wb_sim/src/lib.rs` 1 处冲突（两处纯并集）；合并树 fmt/clippy 0 warning、`wb_sim` lib 439 passed（观察台 28/28 全过）；无类型漂移、无契约改动、无 `Cargo.toml`/其他 crate 改动。**需 rebase/merge main**（至少解决 `lib.rs` 冲突），不是直接 fast-forward。
- **建议顺序**：① 在分支修 P1-1、P1-2（+补测）与 P2-1/P2-2（可选，改动很小）→ ② 更新 `docs/I6_EVO_OBSERVATORY_REPORT.md`（§1 `lib.rs +6`、§2 当前 main 数据源、§9 门禁说明、§10 open 补充）→ ③ `git merge main` 进分支，解 `lib.rs`（保留 `path_bridge` 与 `observatory` 两段）→ ④ 在合并态复跑 `cargo fmt --check`、`clippy -p wb_sim --all-targets --locked -- -D warnings`、`cargo test -p wb_sim --locked`（预期 observatory 30/30；`session_root` 3 项 main 既有红不归本分支）→ ⑤ 主进程合入 main 并派发后续接线任务（`SpeciesView`/`_lineage.ron`/`LocBundle`/`EcoState` 适配 + UI-SCR-10 面板 + `wb_headless observatory` 导出）。
- 若主进程决定先合后修：鉴于模块全新、无调用方、只读零契约风险，也可合并并立即派发 P1-1/P1-2 修复单；但两处均破坏"导出→导入"自校验不变量，建议至少随分支修掉再合。

---

## 11. 证据与限制

- 代码/测试/基准/结果/报告：`E:/新worldbox项目调查/game-worktrees/i6-evo-observatory-p0/`（`git status --short` 为空，未改）。
- 临时探针（在临时 detached 合并 worktree 中运行后删除，结果）：① 同 tick 降值覆盖 → `Err(InconsistentSnapshot("快照派生字段与重放不一致（species）"))`；② 乱序事件 → 实时 `extinct=false`，导入 `Err(InconsistentSnapshot("…（species）"))`；③ RON 控制字符 → `Some(SnapshotParse("RON 未知转义 \\u"))`，JSON 可导入；④ 全 0 采样 `peak_tick=None peak=0`；⑤ 重加物种保留旧父 `Some("p")`。
- 日志/产物：`/tmp/obs_fmt.log`、`/tmp/obs_clippy.log`、`/tmp/obs_test.log`、`/tmp/obs_merge_*.log`、`/tmp/obs_bench_review.txt`（本地临时）；`CARGO_TARGET_DIR='E:\rust\target-review-obs'`（分支）与 `'E:\rust\target-review-obs-merge'`（合并树，已保留缓存）；临时 worktree `E:/新worldbox项目调查/game-worktrees/tmp-review-obs-merge` 已 `git worktree remove --force` 清理。
- 限制：未跑全 workspace `cargo test --workspace`（仅 `-p wb_sim`，覆盖本任务改动面）；未跑 `wb_app`/`wb_headless`（本分支未触碰）；审校时 main 为 `9933317`，审校期间 main 可能继续前进；`session_root` 3 项失败为 main 既有，未深究其根因。


---

## 12. 修复复验（修复子进程 `i6-evo-observatory-fix`，2026-12-18）

- 分支 `feat/i6-evo-observatory-p0`：合并提交 `bb11de8`（`git merge main` 自 `f67303a`；仅 `crates/wb_sim/src/lib.rs` 冲突，按并集解决：`pub mod observatory;` + `pub mod path_bridge;` 与两段 re-export 并存）+ 修复提交 `44bfee2`（`fix(obs): observatory P1×3 (same-tick update, out-of-order snapshot export, content hookup) + P2 + merge main`）。`Cargo.toml`/`Cargo.lock` 未改。
- **P1×3 处理**：
  - **P1-1 同 tick 降值覆盖**：`record_population` 同 tick 覆盖为更小值且旧值等于 `peak_population` 时按当前采样重算峰值（`insert_or_replace_point` 返回旧值）；新增 `same_tick_population_overwrite_recomputes_peak_and_roundtrips`（降值覆盖 + JSON/RON 回导、非峰值点覆盖、并列峰值、乱序二分覆盖）。
  - **P1-2 乱序事件**：事件表始终按规范键 `(tick, kind, species, parent, value)` 存储（顺序到达追加 O(1)，乱序到达二分插入），派生状态（`extinct`/`extinct_tick`、事件派生父）由规范序事件回放（`recompute_event_state`）决定，显式父（`add_species`/`set_parent`）优先于 `Appeared` 事件父；新增 `out_of_order_events_roundtrip_and_canonical_order`（`Extinct@100`+`Reintroduced@50` 原序/反序逐字节一致且 JSON/RON 回导一致、同 tick 事件规范序、`Appeared(parent)` 乱序规范父、`PartialEq` 规范）。
  - **P1-3 报告 §2 + 内容接入**：新增 `crates/wb_sim/src/observatory/content.rs`：`LineageEntry`、`parse_lineage_ron`（解析真实 `_lineage.ron`，101 条）、`species_input_from_view`、`species_input_from_creature_with_lineage`、`Observatory::{add_species_view, observe_content, from_content, observe_history_with_table, observe_fauna}`；新增集成测试 `crates/wb_sim/tests/observatory_content.rs`，用真实 `build_bundle_from_dir`（163 物种：101 生物 + 62 变体）+ `_lineage.ron`（101 条/45 亲本）+ `EventLog`（真实 `SpeciesTable` 下标）验证；另 `observe_fauna` 用真实 `FaunaState::with_builtin` 单测。报告 §1/§2/§3/§4/§5/§6/§9/§10 已更新到 main `f67303a` 现状，§2 列出剩余缺口（`SpeciesView` 无 `taxonomy.niche` 投影、4 类物种事件仍无生产者、`SimView` 未覆写 `entity_ext`、`EcoState`/`TraitSet` 运行期采样适配待接线、UI-SCR-10/`wb_headless` 未接线）。
- **P2×13 处理（修 10，另 P2-11 测试缺口大部分补测）**：
  - 已修：P2-1（RON `\b`/`\f`/`\uXXXX`/代理对对称解析并拒绝原始控制字符；JSON 代理对解析同步收紧）、P2-2（JSON/RON 解析深度上限 128，返回 `SnapshotParse`）、P2-3（非空全 0 采样 `peak_tick` 取最早 tick）、P2-4（`add_species(parent=None)` 清父/权重 0；`parent_weight_permille > 1000` 返 `InvalidParentWeight` 且不变更状态；`set_parent` 同）、P2-5（`edges_of_kind` 文档 + `NicheStats` 未知端点说明）、P2-6（`observe_view` 按 `PermId` 去重；`SimView.entity_ext` 覆写属 session 模块未改）、P2-8（历史桥 Outbreak/Migration 负计数钳制 0）、P2-9（`TREND_WINDOW_TICKS = crate::phase::TICKS_PER_YEAR`）、P2-10（事件规范存储使 `PartialEq` 不依赖喂入序）、P2-12（报告 `lib.rs +7` 相对 main、§2 过时、§9 说明、§10 open）。
  - 未修（报告 §10 #10 已说明）：P2-7 `niche()` 竞争边 O(V²)、P2-13 断环逐轮重扫（lineage 文档注明重复 id 后写覆盖）、P2-11 中 512 物种/解析器 fuzz 批量冒烟。
- **测试**：新增 11 单元（`observatory/tests.rs` +10、`codec.rs` +1）与 2 集成（`tests/observatory_content.rs`）；`cargo test -p wb_sim --lib observatory` 过滤 **39 passed**（28 → 39；测试清单见报告 §6）；`tests/observatory_content.rs` 2/2。
- **门禁（`CARGO_TARGET_DIR=E:\rust\target-obs`）**：`cargo fmt --all -- --check` PASS；`cargo clippy --workspace --all-targets --locked -- -D warnings` PASS（0 warning）；`cargo test --workspace --locked` EXIT=0（77 个测试二进制/文档测试全 ok、0 failed；`wb_sim` lib **450 passed / 0 failed / 5 ignored**，含 observatory 39/39；`observatory_content` 2/2；`session_root` **47/47**——审校时 main `9933317` 上 3 项既有失败已在 main `f67303a` 消除，与本分支无关；首次默认并行构建遇第三方 `wesl` rustc `0xc0000409` + `serde_core` rlib 暂缺的并行环境故障，`-j 4` 后默认并行精确命令二次复跑全绿）；release 基准复跑 `observatory_bench` 量级一致、快照字节数逐字节一致（`export_json` 1,471,872 B / pretty 2,851,766 B / RON 1,840,218 B）。
- **合并面与结论**：仅 `crates/wb_sim/src/lib.rs` 1 处冲突已按并集解决；工作树 `git status --short` 为空。**修复完成，可合并**（P1×3 已修、P2×10 已修、main 已 merge、门禁全绿；剩 P2-7/P2-13/P2-11 部分为已披露后续项）。
