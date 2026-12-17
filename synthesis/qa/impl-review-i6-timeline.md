# I6 `wb_save::timeline` 实现审校报告（task `i6-timeline`，commit `33815e5`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i6-timeline`，分支 `feat/i6-timeline`，commit `33815e5`（父 `1736fc8` = main I4 合并；审校时 `main` 为 `5e37b6e`）。`git show --stat 33815e5`：18 文件 / +4578 —— `crates/wb_save/src/timeline/{mod,keyframe,scrub,events,branch,view,bench}.rs`、`src/timeline/tests/{mod,keyframe,scrub,events,branch,view}.rs`、`src/lib.rs`（+6）、`crates/wb_save/results/timeline_run1..3.txt`、`docs/I6_TIMELINE_REPORT.md`。未触碰 `wb_core`/`wb_api`/`wb_world`/`wb_data`/根配置/`Cargo.lock`，未改 `wb_save` 既有模块语义。
> 权威依据：`synthesis/ideas/I-06-world-time-machine/verdict.md`（路线 B 分阶段：P0 只读回放观看＋时间轴；P1 If-分支需 R0 v0.4；驳回实时倒带/内嵌编码器）、`exploration.md`/`debate.md`（I-06）、草案 12 章 §10.1–§10.5（NWRP v1/`HashCadence`/时间轴与分支提案、DA-25…28）、草案 22 章（`HistoryEvent`/`cause_event_id`/`importance`/`cause_tree(max_depth=8, QueryBudget=256)`）、`CONTRACTS-R0.md` v0.3.1（§2.4 `SYS-0086 HASH`、§3.4 `SAVE-00..22`、`TYPE-17`、`C-04/BUD-VIEW`）、`synthesis/blueprint/prototype-results-save.md`、`prototype-results-timemachine.md`、`game/docs/DEV_STANDARDS.md`（main v1.1）。
> 审校方式：只读审查全部源码/测试/结果/报告与 diff；在 `i6-timeline` worktree 内独立复跑门禁与 release 基准（`CARGO_TARGET_DIR=E:\rust\target-review-tl`）；另将 `main`（`5e37b6e`）与 `feat/i6-timeline` 用 `git merge-tree --write-tree` 做无冲突合并验证并把合并树解包到仓库外临时目录（`E:/rust/mergecheck-i6`）复跑 `cargo test -p wb_save --locked`（98 lib + 10 集成 + 3 doctest 全过），随后在临时副本（非仓库）中加入探针测试验证两处正确性问题并复验候选修法；未修改 game 仓库任何文件、未做 git 写操作（复核前后 `i6-timeline` worktree `git status --short` 为空）；未访问 `repos/`。临时目录已清理。
> 环境：`rustc 1.100.1`；Windows 11 / i7-12700H；`CARGO_TARGET_DIR=E:\rust\target-review-tl`（不写 C 盘）；复跑基准时机器有并行负载。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass）｜总评 8.1 / 10｜P0×0、P1×2、P2×14（另 P3 观察若干）。**

实现质量高、范围克制、诚实度好：只新增 `crates/wb_save/src/timeline/**` + `lib.rs` 6 行最小导出 + `results/` + 报告，零外部依赖、`#![forbid(unsafe_code)]`、非测试/非 bench 库代码无 `unwrap/expect/panic`、无 `HashMap/HashSet`、无墙钟（`Instant` 仅 `bench.rs`）；`KeyframeIndex`（二分查找、`from_replay`/`from_table` 校验、arena 快照）、`TimelineScrubber`（范围校验、最近带快照关键帧起点、`seq` 去重、`StateHash`/`LightStateHash`/纯哈希链关键帧/`End` 校验、`max_tick_gap`、`on_step` 回调、只读无状态前进/后退）、`EventIndex`（规范 `(tick,event_id)` 全序、五类过滤、因果链环/缺失/深度保护）、`BranchNamespace`/`BranchMeta`（P1 提案、写操作 `NotImplemented` + `BRANCH_R0_NOTE`）、`TimelineView` 纯函数、手写基准均按报告与契约落地；`cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace --locked` 全绿（`wb_save` lib 98 passed / 1 ignored；timeline 45 passed / 1 ignored；集成 10 passed；doctest 3 passed）；报告 §8 基准表与 `results/timeline_run1..3.txt` 逐项中位吻合，我复跑 3 次同量级；与 `main`（`5e37b6e`）`merge-tree` 无冲突且合并树测试全过。**无 P0。**

需处理的 **2 条 P1**（均集中在 `TimelineScrubber` 的 tick/命令语义，修复量小，已在临时副本验证修法）：

1. **P1-1（外部表/无 `record_index` 起点丢同 tick 命令 → 静默错误 `state_hash`）**：`scrub.rs:271` `_ => records.partition_point(|r| r.tick <= kf.tick)` 跳过所有 `tick == kf.tick` 的记录；而 NWRP 录制顺序（`build_replay`/`record_replay`）中，关键帧 `K` 在 tick `T` 的记录位于该 tick 的命令记录**之前**（快照=命令应用前状态），`from_replay` 路径 `record_index + 1` 会处理这些命令，外部表路径却全部丢弃 → `commands_applied=0`、`state_hash` 与顺序回放/`from_replay` 不一致。临时副本探针：`build_replay(..., 120, seed, 40, 0)` 59 个种子中 **19 个**在 `from_table`（`record_index=None`）路径与 `sequential_hash_at` 不一致（如 seed=3 tick 0：`from_replay` 应用 2 条命令、`from_table` 0 条）；现有测试 `t0_scrub_from_table_index_without_record_index_works`（`tests/scrub.rs:487-506`）用的 seed `0x3030` 在关键帧 tick 0/40/80/120 恰好无命令，属侥幸通过。把 fallback 改为 `r.tick < kf.tick`（或定位 tick==K 的 `Keyframe` 记录并从其后继续）后探针 0/59 不一致、45 项测试全过。
2. **P1-2（`ReplayCursor.expected_hash` 与 `ScrubReport.state_hash` 在“命令提交于录制哈希 tick”时语义错位）**：录制器在 tick `T` 记录 `StateHash`/`Keyframe` 时状态是**该 tick 命令应用前**（`build_replay`/`record_replay` 在 `sim.step()` 后、下一轮命令前记录），而 `scrub(T)` 会应用 `commit_tick == T` 的命令后再算 `state_hash`（与 `sequential_hash_at` 一致，见 `tests/scrub.rs:26-56`）。两者仅当 `T` 无命令时相等；有命令时 `cursor_at(T).check(scrub(T).state_hash)` 返回假 `HashMismatch`。临时副本探针（seed 7、`hash_every=40`）：tick 40 有 2 条命令，`expected_hash != scrub(40).state_hash`、`check_scrub=false`、`expected != sequential`；现有测试 `t0_replay_cursor_distance_expected_hash_and_check`（`tests/keyframe.rs:262-272`）与 `t0_scrub_at_keyframe_tick_is_zero_steps`（`tests/scrub.rs:6-23`）仅因 seed `0x55`/`0x11` 在 40/80/120 无命令而通过；报告 §3 第 98 行“测试断言在录制哈希点 `expected_hash == scrub(T).state_hash`”不成立。修法：明确 `expected_hash` = 该 tick 命令应用前的录制哈希（与 `on_step(T)` 回调处 `sim.world_hash()` 一致），`ScrubReport` 可选增 `pre_command_hash` 或在文档中指明用 `on_step` 校验；测试改用有命令落于录制 tick 的 seed 并覆盖两种情形；改报告 §3。

另 **14 条 P2**（见 §8），均不阻塞合并；其中建议合并前/紧随修补的文档类项：`bench.rs` 文档命令与 `#[ignore]` 消息用了短测试名 + `--exact`（实测匹配 **0 个测试**，须用报告 §9 的完整路径 `timeline::bench::tests::bench_timeline_run`）；`TimelineScrubber::new`/`mod.rs` 未提示 `record_replay` 只产纯哈希链关键帧（scrub 必报 `NoSnapshotKeyframeAtOrBefore`，仅报告 open #2 提及）；`ExternalInput` 默认静默忽略与 `ReplayOptions::reject_external=true` 不一致；`HashMismatch` 无 `FirstDivergence` 部件定位；`pub mod bench` 进入发布库公开 API。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 正确性（keyframe/scrub/events/view/branch） | 7.4 | 主路径（`from_replay`）正确、损坏快照/哈希篡改/`seq` 去重/`max_tick_gap`/因果链环与深度保护/纯函数均扎实；**外部表起点丢同 tick 命令（P1-1）** 与 **cursor 期望哈希 vs scrub 状态哈希错位（P1-2）** 为真实语义缺陷，现有测试因 seed 巧合未覆盖。 |
| 2. 契约/蓝图一致性 | 8.3 | `NotImplemented` + `BRANCH_R0_NOTE`（R0 v0.4/P1 未接线）正确；`ExternalInput` 默认静默忽略、scrub 默认不校验检查点且失配无 `FirstDivergence` 部件定位、`record_replay` 无快照关键帧提示（仅 open #2）；`BranchMeta`/`KeyframeRef` 与草案 12 §10.5 提案字段/偏移语义有差异（提案未冻结，待 R0 v0.4 对齐）。 |
| 3. 性能/基准 | 8.5 | 报告 §8 全部 14 项中位与 `results/timeline_run1..3.txt` 精确一致；独立复跑 3 次同量级（1024² 0 步 72.2 vs 71.7 ms；事件索引 3.6 vs 3.7 ms；查询 2.1/0.77/0.11 µs；因果链 0.71 vs 0.68 µs）；1024² 399 步/斜率方差大（报告已标 `[波动]`）；bench 查找含 RNG/构建含 clone、`nearest_with_snapshot` 最坏 O(n)。 |
| 4. API 稳定性/可替换性/分层 | 8.4 | `TimelineError` `#[non_exhaustive]` + 10 个稳定码；不依赖 `wb_sim`、不泄漏内部类型（`ReplayFile`/`LoadError` 等本就是 crate 公开类型）；`pub mod bench` 公开 `run_benchmarks`（含 `Instant`/`println!`）；`lib.rs` 根再导出与 `mod.rs` 子模块再导出不完整/不一致；`HashMismatch.kind` 为 `&'static str`。 |
| 5. 测试充分性 | 7.7 | 44 功能 + 1 bench 自检 = 45 passed / 1 ignored，覆盖空/单/边界、损坏快照、哈希篡改、纯哈希链回退、回调、确定性、因果环/缺失/深度、分支坏字节、view 纯函数；**缺** P1-1/P1-2 回归 seed、`ExternalInput`、`End.end_tick != rec.tick`、scrub 非单调记录、`MAX_CAUSAL_DEPTH` 真钳制、`max_bookmarks=0`/`u64::MAX` 饱和等。 |
| 6. 代码质量/文档 | 8.6 | 无 `unsafe`/`HashMap`/墙钟（非 bench）；无溢出/越界（`checked_add`/`saturating_*`/减法前比较）；`missing_docs` 全过；报告行数/测试数/门禁/基准与代码一致且 open 8 项诚实；两处表述不准（§3 cursor 断言、§4 “最窄候选”）；提交类型 `impl(I6)` 违 `DEV_STANDARDS` §9。 |
| 7. 可合并性 | 9.3 | 仅动 `crates/wb_save/**` + 报告，无 `Cargo.lock` 改动；与 `main 5e37b6e` `merge-tree` 零冲突，合并树 `cargo test -p wb_save --locked` 98+10+3 全过；main 新并入 `wb_core::blake3` 与 `wb_save::blake3` 并存为既有 E2-01 事项，本分支未新增冲突。 |
| **总评** | **8.1 / 10** | 可合并；建议合并前或紧随补丁修 P1-1/P1-2（均在 `src/timeline/` 内，<1 h）并补回归测试，再处理 P2 文档/契约项。 |

复核结果（本地实跑，只读）：
- `cargo fmt --all -- --check` → OK（exit 0，无输出）。
- `cargo clippy --workspace --all-targets -- -D warnings` → OK（exit 0，0 warning）。
- `cargo test --workspace --locked` → 退出码 0；`cargo test -p wb_save --lib timeline --locked`：**45 passed, 0 failed, 1 ignored, 53 filtered out**；`wb_save` lib：**98 passed, 0 failed, 1 ignored**；`wb_save` 集成 10 passed；doctest 3 passed（含 `timeline/mod.rs` `no_run` 示例编译）。
- release 基准 `cargo test --release -p wb_save --lib --locked timeline::bench::tests::bench_timeline_run -- --ignored --exact --nocapture` 独立跑 3 次：见 §3（与报告/`results/` 同量级；复跑机有并行负载，绝对数偏 10–30%，1024² worst/delta 噪声大）。
- 合并验证：`git merge-tree --write-tree main feat/i6-timeline` → exit 0（树 `eafc510…`，零冲突）；解包合并树到 `E:/rust/mergecheck-i6` 跑 `cargo test -p wb_save --locked` → 98 lib + 10 集成 + 3 doctest 全过、无 warning；临时目录已删。

---

## 1. 正确性（检查项 ①）— **PARTIAL（P1-1、P1-2）**

### 1.1 `KeyframeIndex`（PASS）
- `keyframe.rs:98-138` `from_replay`：遍历 `ReplayFile.records` 收集 `Keyframe`；快照非空复制入 `arena`，`blob_len==0` 为纯哈希链；同 tick → `DuplicateKeyframe`、tick 非升序/单快照 > `u32` → `InvalidIndex`；`record_index=Some(i)` 指向源记录。`from_table`（`:146-186`）：严格升序/重复校验、`checked_add` 防溢出、`end > arena_len` 拒绝、纯哈希链仅校验 `offset ≤ arena_len`。`snapshot_of`（`:220-228`）`usize::try_from` + `checked_add` + `arena.get` 安全。
- 查询：`nearest_at_or_before`/`nearest_before`/`nearest_after`/`keyframes_in_range`/`interval` 均为 `partition_point` 二分，边界（空、单条、0、`u64::MAX`、`a > b`）正确且有测试（`tests/keyframe.rs:15-98`）。`nearest_with_snapshot_at_or_before`（`:257-266`）语义正确（向后跳过纯哈希链），最坏 O(n) 见 P2-11。
- `ReplayCursor`（`:288-322`）字段/`check`/`matches` 逻辑正确；`expected_hash` 的语义错位见 P1-2。

### 1.2 `TimelineScrubber`（**P1-1、P1-2**；其余 PASS）
- 范围校验（`scrub.rs:216-228`）：`target < start_tick → TargetBeforeStart`；`> horizon → TargetBeyondEnd`（`horizon = End.end_tick` 或最后记录 tick，`from_parts :93-120`）。
- 起点：`nearest_with_snapshot_at_or_before(target)`；无关键帧/仅哈希链分别 `NoKeyframeAtOrBefore`/`NoSnapshotKeyframeAtOrBefore`（`:176-182`）；`sim.tick() != kf.tick → CorruptKeyframe`；`verify_base_hash` 默认开，`world_hash != kf.hash → KeyframeHashMismatch`（`:240-259`）。
- 重放（`:280-382`）：`rec.tick > target` 提前退出；`rec.tick < sim.tick()` → `Replay(BadReplay)`；`gap > max_tick_gap` → `Replay(BadReplay)`（含尾部 `:384-399`）；`while sim.tick() < rec.tick { step; on_step }`；`Cmd` 按 `seq` 去重（`BTreeSet`）后应用；`StateHash`/`LightStateHash`/纯哈希链 `Keyframe`/`End` 按选项校验（`End` 恒校验 `end_tick == rec.tick`，`final_hash` 在 `verify_state_hashes` 下校验）；`Speed`/`Pause` 忽略；`ExternalInput` 忽略（P2-1）；`on_step` 在步进后、该 tick 命令应用前调用（文档与代码一致）。
- 收尾优化（`:400-406`）：`verify_base_hash && steps == 0 && commands_applied == 0` 复用 `kf.hash`——逻辑正确（同 tick 命令会令 `commands_applied > 0`；作者已注意）。`replayed_ticks = target - kf.tick` 无下溢（`kf.tick ≤ target`）。前进/后退无状态、双实例确定性与 0..=200 全 tick 对拍顺序回放均有测试（`tests/scrub.rs:26-79, 463-484`）。
- 损坏处理：快照翻字节 / 快照 tick 不符 → `CorruptKeyframe`；索引哈希篡改 → `KeyframeHashMismatch`（`verify_base_hash=false` 可降级）；测试覆盖（`tests/scrub.rs:178-242`）。

#### P1-1：外部表/无 `record_index` 起点跳过 `tick == K.tick` 的记录 → 丢同 tick 命令、静默错哈希
- 位置：`crates/wb_save/src/timeline/scrub.rs:263-272`：
  ```rust
  let start_idx = match kf.record_index {
      Some(i) if i < records.len() && records[i].tick == kf.tick
          && matches!(records[i].kind, RecordKind::Keyframe { .. }) => i + 1,
      _ => records.partition_point(|r| r.tick <= kf.tick),
  };
  ```
- 原因：`build_replay`（`tests/mod.rs:32-80`）与 `record_replay`（`replay.rs:1060-1093`）在 `sim.step()` 之后（`now == T`）记录 `StateHash`/`Keyframe`，而 `commit_tick == T` 的命令在**下一轮**才记录——即同一 tick 的记录顺序是 `[StateHash@T, Keyframe@T, Cmd@T…]`；快照是 tick `T` 命令应用前状态。`from_replay` 路径 `i + 1` 会处理 `Cmd@T`（正确）；`from_table`（`record_index=None`）或 `record_index` 指向无效记录时 fallback `r.tick <= kf.tick` 把 `tick == T` 的**全部**记录（含 `Cmd@T`）跳过。
- 影响：`TimelineScrubber::from_parts` + `KeyframeIndex::from_table`（公开 API，报告 §2/§3 与 open #3 将其列为外部表/零拷贝加载方向）对任何在关键帧 tick 有命令的回放返回**静默错误的 `state_hash`/`commands_applied`**（默认 `verify_state_hashes=false` 不会报错；开启时会在后续检查点报 `HashMismatch`，表现为“假分歧”）。
- 证据（仓库外临时副本探针，`build_replay(120, seed, keyframe_every=40, hash_every=0)`，把索引 `record_index` 置 `None` 后 `from_parts` 重建）：59 个 seed 中 19 个 `from_table` 路径 `state_hash != sequential_hash_at`，而 `from_replay` 路径全部一致；例 seed=3 tick 0：`from_replay commands_applied=2` vs `from_table commands_applied=0`，`r2==seq:false`；seed=7 tick 40：`cmds1=2` vs `cmds2=0`。现有测试 `t0_scrub_from_table_index_without_record_index_works`（`tests/scrub.rs:487-506`）seed `0x3030` 在 tick 0/40/80/120 恰无命令（探针 `cmds_at_tick=0`），未暴露该 bug。
- 修法（已验证）：fallback 改为定位 `records` 中 tick == `kf.tick` 的 `Keyframe` 记录并从其后继续；找不到时从 `partition_point(|r| r.tick < kf.tick)` 起（与录制约定“快照为命令应用前状态”一致）。在临时副本改为 `r.tick < kf.tick` 后：探针 0/59 不一致，现有 45 项 timeline 测试全过。补回归测试：用 seed 3（tick 0 有命令）或 seed 7（tick 40 有命令）断言 `from_table` 结果 == `sequential_hash_at` 且 `commands_applied` 一致；并同步改报告 §3 第 83 行“`partition_point(tick <= K.tick)`”。

#### P1-2：`ReplayCursor.expected_hash` 与 `ScrubReport.state_hash` 在“命令提交于录制哈希 tick”时错位
- 位置：`scrub.rs:145-174`（`cursor_at` 用 `hash_points` 取“该 tick 录制的 `world_hash`”）与 `scrub.rs:280-406`（`scrub_with` 处理 `tick == T` 的全部记录，包括 `Cmd@T` 后才算 `state_hash`）；`keyframe.rs:288-322`（`ReplayCursor::check/matches`）；测试 `tests/keyframe.rs:262-272`、`tests/scrub.rs:6-23`；报告 `docs/I6_TIMELINE_REPORT.md:98`。
- 原因：录制器在 tick `T` 写入的 `StateHash`/`Keyframe`/`End` 哈希是 **`Cmd@T` 应用前**状态（`build_replay` 在 `sim.step()` 后记录，`Cmd@T` 在下一轮记录）；`scrub(T)` 按“处理全部 `tick ≤ T` 记录”语义会应用 `Cmd@T` 后返回 `state_hash`（与 `sequential_hash_at(T)` 一致）。`cursor_at(T).expected_hash` = 录制值（命令前），二者仅在 `T` 无 `Cmd` 时相等。
- 影响：调用方按 `ReplayCursor::check(actual)` 的文档/测试用法把 `scrub(T).state_hash` 传入，会在约 1/8 的录制哈希 tick（命令率 ~1/8）上得到**假 `HashMismatch`**；`tests/keyframe.rs:262-272` 断言 `report.state_hash == expected` 仅因 seed `0x55` 在 40/80/120 无命令而通过；`t0_scrub_at_keyframe_tick_is_zero_steps` 断言每个关键帧 tick `state_hash == kf.hash` 同样仅因 seed `0x11` 无命令；报告 §3 第 98 行“测试断言在录制哈希点 `expected_hash == scrub(T).state_hash`”不成立。
- 证据（临时副本探针，seed 7、`keyframe_every=40, hash_every=40`）：tick 40 `cmds_at_tick=2`，`expected==scrub:false`、`expected==seq:false`、`scrub==seq:true`、`check(scrub.state_hash).is_ok()=false`；tick 0/80/120（无命令）三者相等。seed `0x55` 在 0/40/80/120 命令数均为 0。
- 修法（二选一，均小）：(a) 文档语义化：在 `ReplayCursor`/`ScrubReport` 文档明确 `expected_hash` 是“该 tick 命令应用前录制哈希”，与 `on_step(T, &sim)` 回调处的 `sim.world_hash()` 对应；`ReplayCursor::check` 应在 `on_step` 校验；`ScrubReport.state_hash` 是“含 `commit_tick==T` 命令后”状态（与顺序回放一致）；(b) 或在 `ScrubReport` 增加 `pre_command_hash: Option<[u8; 32]>`（当 `target` 有录制哈希且 `commands_applied>0` 时返回命令前哈希）供 `cursor.check` 使用。同步修正 `tests/keyframe.rs:262-272`、`tests/scrub.rs:6-23` 为有命令落于录制 tick 的 seed（如 7）并分别断言；修正报告 §3 第 98 行。

### 1.3 `EventIndex` / `CausalChain`（PASS；P2-6/P2-8/P2-14 注记）
- `events.rs:196-232` `build`：按 `(tick, event_id)` 稳定排序（输入可乱序），`by_id` 拒绝重复 `event_id`；`by_kind`/`by_actor`（同事件重复 actor 去重）/`by_place`（仅 `Some`）/`children`（按规范顺序）构建正确。`query`（`:255-280`）对 tick 闭区间/kind/actor/place/importance 组合过滤结果正确（含 `tick_from > tick_to`、未知 actor/place/kind → 空）；注释/报告“先选最窄候选列表”与实际固定优先级（actor > place > kind > 区间 > 全量）不符（P2-6）。`events_in_range`/`at_tick`/`by_kind`/`by_actor`/`by_place`/`bookmarks`/`children_ids`/`children_of` 边界正确。
- `causal_chain_with`（`:352-388`）：`clamp(1, 256)`；`visited: BTreeSet` 检测互指/自指环 → `cycle_detected=true` 并停止（含自指 `[3]`）；缺失 cause → 链止于已知事件、`missing_cause=Some(缺失 ID)`；未知起点 → `chain=[]`、`missing_cause=Some(起点 ID)`；达到 `max_depth` 且仍有 cause → `truncated=true`；`chain` 从起点回溯 `[id, cause, …]`。测试覆盖正常/缺失/环/自指/深度/未知（`tests/events.rs:276-400`）。注意：`tests/events.rs:374-378` 的 `10_000` 仅验证“不 panic”，20 节点链未真正触发 256 钳制（P2-14）。

### 1.4 `TimelineView`（PASS）
- `view.rs:64-113`：纯函数（仅读 `&EventIndex`/`&KeyframeIndex`，返回 owned clone）；`bookmarks` 取 `[tick - lookback, tick]` 且 `importance >= min`，超过 `max_bookmarks` 时 `drain(..drop)` 保留最近者；`nearby_events` 用 `saturating_sub`/`saturating_add` 对称窗口；`keyframe_tick/distance` 按带快照关键帧（与 scrub 口径一致），`next_keyframe_tick = nearest_after(tick)`（任意种类，文档一致）；`estimated_scrub_cost_us = distance.saturating_mul(us_per_step)`。`tests/view.rs` 覆盖空、阈值/窗口/截断、纯函数输入不变、双调用相等、纯哈希链跳过、尾部、0 边界。

### 1.5 `branch.rs`（PASS；P2-7/P2-8 注记）
- `BranchMeta::encode/decode`（`branch.rs:158-251`）：`WBBM`+ver 1、小端、`validate` 先于 `encode`（name 长度 ≤ 256 保证 `as u16` 安全）、解码校验 magic/version/parent flag/seed tag/name_len(1..=256)/UTF-8/尾随字节/截断；`BranchId` Display 十六进制；`SeedDerivation::derive` 确定性（`mix64`）；`branch_diff` `fork_tick=min`、`fork_tick_delta` 饱和（`u64::MAX` 差 → `i64::MAX`/`-i64::MAX`，无溢出）。`create_branch`/`BranchNamespace::create_branch`/`apply_delta`/`restore_branch` 与 `BranchDelta::{create,apply,restore}` 恒 `NotImplemented(BRANCH_R0_NOTE)` 且不改命名空间；`register_meta`/`get`/`iter`/`len` 为纯内存元数据登记；`BRANCH_R0_NOTE` 明确“需 R0 v0.4 登记段/字段（分支命名空间/增量快照；I-06 verdict P1，未接线）”。stub 不误导（文档/错误均显式）。小问题：`SeedDerivation::decode_from` 对 tag 0 接受非零 payload（非规范编码）；`IncrementalBranchDelta::decode` 任意字节恒 `Ok`（占位直通，文档注明）；`BranchNamespace::diff` 未知 ID 复用 `BadBranchMeta`；`KeyframeRef` arena 偏移语义（P2-7）。

---

## 2. 契约/蓝图一致性（检查项 ②）— **PARTIAL（P2-1、P2-2、P2-3、P2-7）**

- **`BranchDelta`/`BranchMeta` 标 `NotImplemented` 与 R0 v0.4 注记：正确。** verdict P1 要求“需 R0 v0.4 变更或 12 章接口扩展”；`BRANCH_R0_NOTE`/模块文档/`BranchDiff.note` 均注明 R0 v0.4、P1、未接线；R0 v0.3.1 无分支段/字段（grep `v0.4` 仅见于待办/OPEN），实现未擅占 0–22 段号。`BranchMeta` 与草案 12 §10.5 提案（`branch_id, parent_world_id, parent_tick, parent_world_hash, label, created_tick`）字段名/集合不同（实现为 `branch_id, parent_branch, fork_tick, keyframe_ref, name, seed_derivation`），因 §10.5 明确“提案，未冻结”，可接受，但须在 R0 v0.4 登记前对齐（P2-7）。
- **`record_replay` 需关键帧的提示：不足（P2-3）。** `replay.rs:1087` 只写 `record_keyframe(now, sim.world_hash(), None)`（纯哈希链）；`TimelineScrubber::new`/`KeyframeIndex::from_replay`/`mod.rs` 快速上手均未提示“`record_replay` 产物无可 seek 快照，scrub 会恒报 `NoSnapshotKeyframeAtOrBefore`；需 `ReplayRecorder::record_keyframe(tick, hash, Some(snapshot))`”。仅报告 §10 open #2 说明。建议在 timeline 模块/`TimelineScrubber::new` 文档加一句交叉提示，并排后续 `keyframe_snapshot_every` 任务。
- **`ExternalInput` 忽略：不完全合契约（P2-1）。** 草案 12 §10.2 明确 `kind=7 ExternalInput` 进回放等式（Strict/回放模式应 `apply_external_input`）；同 crate 的 `ReplayOptions` 默认 `reject_external: true`；`scrub_with`（`scrub.rs:378-380`）默认静默忽略 `ExternalInput`，且 `ScrubOptions` 默认关闭全部哈希校验 → 对含外部输入的回放会**静默返回与录制不符的 `state_hash`**。报告 open #5 已承认并注明“最小模拟无外部输入端口；完整 LLM 回放接入后需处理”。建议：`ScrubOptions` 增 `reject_external: bool`（默认 `true`，遇 `ExternalInput` 返回 `TimelineError::Replay(BadReplay)`），或在 `ScrubReport` 报 `external_inputs_ignored` 计数；补测试。
- **verdict P0 “回放中 StateHash@50/world_hash@400（M-08-2）校验与 `FirstDivergence` 定位”：部分（P2-2）。** scrub 支持按选项校验 `StateHash`（全图，400）/`LightStateHash`（50）/纯哈希链 `Keyframe`/`End`（`scrub.rs:312-377`），但 (a) 默认 `verify_state_hashes`/`verify_light_hashes`/`verify_keyframes` 全为 `false`（仅起点关键帧哈希校验）；(b) 失配返回 `TimelineError::HashMismatch { tick, kind, expected, actual }`，**无部件级 `FirstDivergence`**（`StateHash`/`LightStateHash` 记录含 `parts`，`ReplaySim::parts_hash()` 可用；`ReplayFile::verify` 已返回 `ReplayError::Diverge(FirstDivergence)`）。建议失配时用 `FirstDivergence::from_hashes(tick, expected, actual, recorded_parts, Some(&sim.parts_hash()))` 附带 `part`/摘要，或提供 `ScrubOptions::verify_all()` 预设并在报告/文档指明全量 `FirstDivergence` 走 `ReplayFile::verify`。
- **DA-25…DA-28 状态**：DA-25 在 `wb_save` 层有等价性测试（`t0_scrub_matches_sequential_replay_for_all_ticks` 对 `sequential_hash_at`），但未接 `wb_headless replay --to`（本任务范围外）；DA-26 `cursor_tick` 不入哈希由类型边界保证但无显式测试；DA-27 `StateHash@50/world_hash@400` 校验可选、无 `.wbd` 取证包/`FirstDivergence` 部件定位（`wb_save` 无 `.wbd` writer）；DA-28 P1 分支为 stub（待 R0 v0.4，符合预期）。报告未声称已关闭这些用例（诚实）。
- **22 章 `HistoryEvent`**：`EventBookmark` 为最小子集（`event_id/tick/kind/actors/place/cause_event_id/importance`；无 `cause_ids`/`tags`/`payload_ref`/`flags`/`ActorRef.role`），`importance` 文档 0..=100 未校验；`DEFAULT_CAUSAL_DEPTH=8`、`MAX_CAUSAL_DEPTH=256` 对齐 22 章 `cause_tree(max_depth=8, QueryBudget≈256)`；报告 open #6 已列。

---

## 3. 性能与基准（检查项 ③）— **PASS（P2-5、P2-10、P2-11）**

### 3.1 报告 §8 表 vs `results/timeline_run1..3.txt`（逐项核对，全部精确一致）

| 指标 | run1 | run2 | run3 | 报告 3 次中位 | 核对 |
|---|---:|---:|---:|---:|---|
| keyframe 查找 ns | 14.46 | 14.73 | 15.34 | 14.73 | ✓ |
| keyframe 索引构建（from_table 1000） | 22.5 µs | 37.5 | 31.7 | 31.7 µs | ✓ |
| scrub 平均 kf40 | 1450.5 µs | 1466.1 | 1460.9 | 1460.9 µs | ✓ |
| scrub 最坏 kf40 | 1.427 ms | 1.440 | 1.472 | 1.440 ms | ✓ |
| scrub 平均 kf400 | 1707.3 µs | 1678.2 | 2624.2 | 1707.3 µs | ✓ |
| scrub 最坏 kf400 | 1.741 ms | 1.737 | 2.781 | 1.741 ms | ✓ |
| 每步斜率 `(kf400.avg−kf40.avg)/180` | 1.426 µs/tick | 1.178 | 6.462 | 1.426 µs/tick | ✓ |
| scrub 1024²/20k 0 步 | 71.741 ms | 69.382 | 99.404 | 71.741 ms | ✓ |
| scrub 1024²/20k 399 步 | 91.591 ms | 92.900 | 123.453 | 92.900 ms | ✓ |
| 事件索引构建 10k | 3.701 ms | 3.627 | 4.913 | 3.701 ms | ✓ |
| 查询 by actor | 2.065 µs | 2.056 | 3.319 | 2.065 µs | ✓ |
| 查询组合 | 0.616 µs | 0.575 | 0.860 | 0.616 µs | ✓ |
| 区间查询 1000 tick | 0.110 µs | 0.106 | 0.162 | 0.110 µs | ✓ |
| 因果链深度 10 | 0.6837 µs | 0.6753 | 0.8468 | 0.6837 µs | ✓ |

- 与 save-bench 对照引用正确：`prototype-results-save.md:42,55,78` 读档 51.90 ms、回放 0.476 ms/tick（step 0.399 + hash 0.062）、`world_hash` 23.22 ms；`0.066 ms/tick` 确实不在该文档（`grep 0.066` 零命中），报告 §8 对任务书口径的澄清诚实准确。
- 报告 §8 “399 步增量 23.5 ms ≈ 399×TestSim step + 终点一次全图 `world_hash`（23 ms 量级）”与 run2 delta 23.519 ms 一致；“0 步 71.7 ms ≈ 解码（51.9 量级）+ 起点 hash（23.2 量级）”合理。
- 环境/口径：`profile=release`、`[profile.release.package.wb_save] overflow-checks = true`（根 `Cargo.toml:70-71` 属实）；`i7-12700H` 属实；`[波动]` 标注与 run3 全项偏高一致。

### 3.2 独立复跑（release，3 次，`CARGO_TARGET_DIR=E:\rust\target-review-tl`；复跑机有并行负载）

| 指标 | 复跑 run1 / run2 / run3 | 复跑中位 | 报告中位 | 判定 |
|---|---:|---:|---:|---|
| keyframe 查找 ns | 19.21 / 22.90 / 16.50 | 19.21 | 14.73 | 同量级（+30%，负载） |
| 索引构建 µs | 25.5 / 42.3 / 30.1 | 30.1 | 31.7 | 一致 |
| scrub kf40 平均 µs | 1726.2 / 2592.6 / 1496.5 | 1726.2 | 1460.9 | 同量级（+18%） |
| scrub kf40 最坏 ms | 1.446 / 2.603 / 1.718 | 1.718 | 1.440 | 同量级 |
| scrub kf400 平均 µs | 1785.4 / 2821.3 / 1916.2 | 1916.2 | 1707.3 | 同量级（+12%） |
| scrub kf400 最坏 ms | 1.821 / 2.893 / 2.264 | 2.264 | 1.741 | 同量级（+30%） |
| 每步斜率 µs/tick | 0.329 / 1.270 / 2.332 | 1.270 | 1.426 | 同量级（高方差） |
| 1024²/20k 0 步 ms | 72.239 / 71.255 / 76.102 | 72.239 | 71.741 | 一致（+0.7%） |
| 1024²/20k 399 步 ms | 125.887 / 94.119 / 119.609 | 119.609 | 92.900 | 噪声大（run2 94.1 接近；run1 min 91.96/max 146.6） |
| 事件索引 10k ms | 5.776 / 3.624 / 3.558 | 3.624 | 3.701 | 一致 |
| 查询 by actor µs | 6.268 / 2.086 / 2.031 | 2.086 | 2.065 | 一致 |
| 查询组合 µs | 1.115 / 0.684 / 0.773 | 0.773 | 0.616 | 同量级 |
| 区间查询 µs | 0.150 / 0.110 / 0.114 | 0.114 | 0.110 | 一致 |
| 因果链深度 10 µs | 1.1297 / 0.7066 / 0.6988 | 0.7066 | 0.6837 | 一致 |

- 结论：全部指标同量级，事件索引/查询/因果链与 1024² 0 步与报告吻合；`scrub` 平均/最坏与斜率受机器并行负载影响方差明显（报告自身也标 `[波动]`），报告给出的量级结论（每步斜率 ~1–1.5 µs/tick、scrub 延迟由快照解码+全图 `world_hash` 主导）可信。
- 事件索引：10k 构建 3.6 ms、查询 0.1–2 µs、因果链 0.7 µs，满足 `C-04/BUD-VIEW`（UI ≤1 ms）单次刷新预算（不含渲染；scrub 本身 71.7/92.9 ms 需后台线程，报告 open #4 已说明）。
- **P2-5（基准口径）**：`bench.rs:141` 查找计时循环内包含 `rng.next_u64() % 410_000`（SplitMix64+取模），14.73 ns 为“RNG+查找”上界；`bench.rs:127` 构建计时含 `entries.clone()`/`arena.clone()`（16 KB）；`worst_ms` 每样本仅 1 次 scrub（方差大）。建议在 `[info]` 注明或调整。
- **P2-11**：报告 §2 第 68 行/`keyframe.rs:4` 称“全部查询 `partition_point` 二分 O(log n)”，但 `nearest_with_snapshot_at_or_before`（`keyframe.rs:257-266`）在大量纯哈希链关键帧时为向后线性扫描 O(n)（每 scrub/`cursor_at`/`timeline_view` 调用一次；当前量级可忽略，但文档不准确，可预存带快照索引表）。
- **P2-10**：`pub mod bench`（`mod.rs:35`）编入发布库并公开 `run_benchmarks()`（`bench.rs:391`），库面包含 `Instant`/`println!` 与 bench 内 `.expect()/.unwrap()`（`bench.rs:64,127,132,174,187,201,243,298,302`）；报告称 `lib.rs` 最小导出，但 `wb_save::timeline::bench` 仍是公开 API。建议 `#[cfg(test)]` 或 `#[doc(hidden)]`/feature 门控，或移 `examples/`。

---

## 4. API 稳定性 / 可替换性 / 分层（检查项 ④）— **PASS（P2-9、P2-10）**

- **分层**：`wb_save::timeline` 仅依赖 `wb_core`（`mix64`/`SplitMix64`）与 `wb_save` 自身公开类型（`ReplayFile`/`RecordKind`/`ReplaySim`/`LoadError`/`ReplayError`/`codec`/`blake3`）；不依赖 `wb_sim`/`wb_api` 新接口；`wb_sim` 不知道本模块存在；未新增 crate/外部依赖；`Cargo.toml` 未改（零第三方依赖，符合 `CRATE-10` 与 main CI `deps` 白名单 `wb_core wb_api wb_world wb_data`）。
- **不泄漏内部类型**：`TimelineScrubber` 私有字段；`KeyframeIndex` 私有 `entries`/`arena`，仅经 `entries()`/`arena()`/`snapshot*` 暴露；`TimelineError` `#[non_exhaustive]` 且 10 个稳定错误码（`E-TL-LOAD/REPLAY/INDEX/NOKF/CORRUPT/DIVERGE/RANGE/EVENT/BRANCH/NOTIMPL`）；`Load(LoadError)`/`Replay(ReplayError)` 为 crate 既有公开类型；`Display` 用 `&hex(..)[..16]` ASCII 安全；`std::error::Error` 实现。
- **最小导出**：`lib.rs:124-128` 根再导出 17 个名字 + `pub mod timeline`（+6 行属实）。**P2-9**：根导出不完整/不对称（导出 `BranchId/BranchMeta/BranchNamespace`，未导出 `BranchDelta/IncrementalBranchDelta/SeedDerivation/BranchDiff/FirstBranchDiff/branch_diff/create_branch/BRANCH_R0_NOTE`；未导出 `KeyframeInterval`、`DEFAULT_CAUSAL_DEPTH/MAX_CAUSAL_DEPTH`、`DEFAULT_*`、`BOOKMARK_IMPORTANCE_MIN`）；`mod.rs:45-57` 也未再导出 `BRANCH_META_MAGIC/VERSION/MAX_BRANCH_NAME_BYTES` 与 `BOOKMARK_IMPORTANCE_MIN`（可经子模块路径访问）。建议统一口径（根仅 P0 稳定类型，或全量再导出）并文档化。
- **可替换性**：`TimelineScrubber::scrub<S: ReplaySim>` 泛型化，未来 `wb_sim` 实现 `ReplaySim` 即可复用；`KeyframeIndex::from_table` + `KeyframeRef` 为外部/懒加载预留；`ReplayCursor.expected_hash` 语义见 P1-2；`HashMismatch.kind: &'static str` 建议改枚举（P2-2 附带）。
- **文档**：`#![warn(missing_docs)]` + clippy `-D warnings` 全过（所有 pub 项有文档）；`mod.rs` `no_run` 快速上手编译通过；`TimelineScrubber::new` 缺少对 `record_replay` 纯哈希链关键帧的提示（P2-3）。
- **分支 stub 不误导**：模块文档/`BRANCH_R0_NOTE`/`BranchDiff.note`/`FirstBranchDiff` 字段注释均标明 P1/R0 v0.4/未接线；`BranchDelta::decode` 占位直通、`IncrementalBranchDelta::decode` 任意字节 `Ok` 见 P2-8。

---

## 5. 测试充分性（检查项 ⑤）— **PARTIAL（P1 盲区 + P2-14）**

- **复跑计数**：`cargo test -p wb_save --lib timeline --locked` → **45 passed, 0 failed, 1 ignored, 53 filtered out**；分文件 `#[test]` 数：keyframe 7、scrub 17、events 11、branch 6、view 3（=44 功能）+ `bench.rs` 1 项夹具自检 = 45 passed；`bench_timeline_run` 1 项 `#[ignore]`。`wb_save` 全量 lib **98 passed / 1 ignored**；集成 10 passed；doctest 3 passed。与报告 §7/§9 一致。
- **覆盖好的**：关键帧空/单/0/末尾/`u64::MAX`、`from_replay` 偏移/快照/`record_index`、重复 tick/非升序/坏表（越界/溢出/重复）、`nearest_with_snapshot` 跳过纯哈希链、`ReplayCursor` 基本行为；scrub 关键帧 tick 0 步、**0..=200 全 tick 对拍顺序回放**（含 `verify_state_hashes`+`verify_light_hashes`）、前进/后退/双实例确定性、区间定位、尾部/首关键帧前/`start_tick>0` 越界、损坏快照（翻字节/快照 tick 不符）、关键帧哈希不符及 `verify_base_hash=false` 降级、纯哈希链回退与全无快照、`StateHash`/`End`/纯关键帧/轻量哈希篡改、`on_step` 逐 tick、`max_tick_gap`、无关键帧、`from_table` 重建（但见 P1-1 盲区）；events 空/单/排序/重复/组合过滤/区间/`at_tick`/actor 去重/place None/children/因果链正常/缺失/互指+自指环/深度截断与钳制/未知事件；branch 全变体 round-trip/确定性编码/坏字节（magic/版本/parent flag/seed tag/空名/超长/非 UTF-8/截断/尾随）/`validate`/stub `NotImplemented`+R0 说明/占位 round-trip/命名空间登记/重复/非法/迭代序/stub 不改状态/diff/饱和差；view 空/阈值/窗口/截断/纯函数/边界。
- **被忽略的基准**：`bench_timeline_run`（`bench.rs:415`）release 约 4.3–5.7 s/次，可用；但 `bench.rs:4` 模块文档与 `#[ignore]` 消息中的命令 `cargo test --release -p wb_save --lib bench_timeline_run -- --ignored --exact --nocapture` 因 `--exact` 要求完整路径而**匹配 0 个测试**（实测 `cargo test -p wb_save --lib bench_timeline_run -- --ignored --exact --list` → `0 tests, 0 benchmarks`），报告 §9 的 `timeline::bench::tests::bench_timeline_run` 才正确（P2-4）。
- **缺失/建议补的测试（P2-14）**：
  1. `from_table`（`record_index=None`）在关键帧 tick 有 `Cmd` 的回归（P1-1；seed 3 tick 0 / seed 7 tick 40）。
  2. `cursor_at(T).expected_hash` 与 `scrub(T).state_hash` 在“命令提交于录制 tick”时的一致性/文档化断言（P1-2；seed 7 tick 40；`on_step` 处哈希 == `expected_hash`）。
  3. scrub 遇到 `ExternalInput` 的行为（当前静默忽略，P2-1）。
  4. `End.end_tick != rec.tick` → `Replay(BadReplay)`；scrub 遇到 tick 回退记录（内存构造非单调 `ReplayFile`）→ `BadReplay`。
  5. `from_table` 路径 `verify_keyframes=true` 时起点关键帧记录是否计入 `keyframe_checks`（修 P1-1 后行为变化）。
  6. `causal_chain_with` 真实超过 256 节点链验证 `MAX_CAUSAL_DEPTH` 钳制（现有 20 节点 + `max_depth=10_000` 未区分 256 与 10 000）。
  7. `TimelineView` `max_bookmarks=0`、`tick=u64::MAX` 的 `nearby_events` 饱和、`estimated_us_per_step` 饱和乘。
  8. `EventFilter` 仅 `tick_from` 或仅 `tick_to`（走全量分支）的结果；`query` 中 `tick_from > tick_to` + actor 组合。
  9. `KeyframeIndex::from_replay` 空 `Some(vec![])` 快照按纯哈希链处理；`from_parts` 注入 `record_index` 指向非 `Keyframe` 记录的 fallback。
  10. `SeedDerivation::decode` 非零 payload 的 SameSeed（规范编码）；`BranchMeta` 名称恰 256 字节边界。
  11. `DA-26 timeline_cursor_not_in_hash` 显式测试（`scrub` 后 `scrubber.file()`/索引字节不变、`world_hash` 不因 cursor/view 变化）。

---

## 6. 代码质量与报告一致性（检查项 ⑥⑦）— **PASS（P2-4、P2-5、P2-6、P2-8、P2-12、P2-13）**

- **规范**：`#![forbid(unsafe_code)]`（`lib.rs:66`）；`grep -rnE '\bunsafe\b' timeline/` 仅文档/输出字符串命中；零外部依赖；非测试/非 bench 代码无 `unwrap/expect/panic/unreachable/todo`（仅 `unwrap_or`/`unwrap_or_default`；`bench.rs` 内 `.expect()/.unwrap()` 属 bench 模块，P2-10）；无 `HashMap/HashSet`（全 `BTreeMap/BTreeSet`/排序 `Vec`）；无墙钟（`Instant` 仅 `bench.rs`）；`missing_docs` 全过。
- **溢出/越界**：`from_replay` `u32::try_from`；`from_table`/`snapshot_of` `checked_add` + `get`；`scrub` 减法前比较（`rec.tick < sim.tick()`、`sim.tick() < target_tick`、`kf.tick ≤ target`）；`view` `saturating_*`；`branch_diff` 饱和差；release `wb_save` 开 `overflow-checks`。未发现 panic/溢出路径。
- **可维护性**：命名清晰、模块边界合理、错误码集中；`bench.rs` `build_replay_with_snapshots` 与 `tests/mod.rs::build_replay` 有轻微重复（可接受）；`from_parts` 返回 `Result` 但当前无错误分支（预留）。
- **报告一致性（逐项核对）**：`docs/I6_TIMELINE_REPORT.md` 193 行；§0 行数表（mod 223、keyframe 322、scrub 419、events 389、branch 468、view 113、bench 435、tests/mod 178、tests 293/506/400/328/224、lib.rs +6）与 `wc -l`/diff 逐一相符；§1 类型/错误码（15 变体、10 码）与代码相符；§7 测试数/分布（44+1、45 passed/1 ignored、wb_save 98/1）与实跑一致；§8 基准表 14 项中位与 `results/` 精确一致；§9 门禁表（fmt/clippy/workspace test/bench 命令）复跑通过；§10 open 8 项诚实（含 `record_replay` 仅纯哈希链、arena 内存 137 MiB、scrub 延迟主导项、ExternalInput、事件最小子集、估计参数占位、基准方差）。**表述不准处**：(1) §3 第 98 行 `expected_hash == scrub(T).state_hash`（P1-2）；(2) §4 第 105 行“先选最窄候选列表”（P2-6）；(3) §3 第 83 行如实描述但实为 bug 的 `partition_point(tick <= K.tick)`（P1-1）；(4) §10 open #3 第 188 行称 `KeyframeRef.blob_offset/blob_len` “为外部表/文件偏移预留口径”，实际是索引 arena 偏移（`keyframe.rs:21,42`，P2-7）；(5) §8 `[波动]` 仅标 run3，实际 1024² worst/delta 与斜率在 3 次间方差亦大（已如实标 `[波动]`，可补充范围）。
- **提交规范（P2-13）**：commit `33815e5` 类型 `impl(I6)` 违反 `DEV_STANDARDS.md:288`（`impl` 仅 I0 遗留例外，后续禁用；同 I4 P2-13）；subject 122 字符 > 72。由主进程合并时规范化（`feat(I6): …`）。

---

## 7. 可合并性（检查项 ⑧ + 合并验证）— **PASS**

- **改动面**：仅 `crates/wb_save/src/timeline/**`（新增）、`crates/wb_save/src/lib.rs`（+6）、`crates/wb_save/results/timeline_run1..3.txt`、`docs/I6_TIMELINE_REPORT.md`；未改 `Cargo.lock`/其他 crate/根配置/`wb_save` 既有模块。
- **与 main（`5e37b6e`）合并**：`git merge-tree --write-tree --name-only main feat/i6-timeline` → exit 0（树 `eafc510c90cdb9ee45cb8d56fce03d3d03203cdc`，无冲突）；解包合并树到 `E:/rust/mergecheck-i6` 跑 `cargo test -p wb_save --locked` → 98 lib passed/1 ignored + 10 集成 + 3 doctest 全过，无 warning（临时目录已删）。main 在 `1736fc8` 后未改 `crates/wb_save`（`git diff 1736fc8 main -- crates/wb_save` 为空），故合并风险仅来自 `Cargo.lock`/`wb_core` API 演进，实测兼容。
- **合并后注意**：main 已并入 `feat/i1-wbblake3`（`wb_core::blake3`），`wb_save::blake3` 仍是独立实现（既有 E2-01 单源问题）；timeline 仅用 `crate::blake3::hex` 做 Display，无新增冲突，待 hash 单源裁决时随 `wb_save` 一并切换即可。`wb_core::blake3` 当前无 `hex` 辅助，切换时需补或保留本地 hex。
- **建议处置**：合并 `feat/i6-timeline`（`git merge main`/重生成 lock 无必要，实测 clean）；合并前或紧随补丁修 **P1-1**、**P1-2** 并补回归测试，同步修正报告 §3 第 83/98 行；随后按 P2 清单做小批文档/契约清理（P2-1…P2-14）。

---

## 8. 问题清单

### P0
- 无。

### P1
| ID | 问题 | 位置 | 修法 |
|---|---|---|---|
| P1-1 | 外部表/无 `record_index` 起点 `partition_point(|r| r.tick <= kf.tick)` 跳过 `tick == K.tick` 的全部记录，丢弃关键帧 tick 上的 `Cmd`（NWRP 录制顺序为 `Keyframe@T` 后跟 `Cmd@T`）→ `from_table`+`from_parts` 路径静默错误 `state_hash`/`commands_applied`；探针 19/59 seed 不一致，现有测试 seed `0x3030` 在关键帧 tick 无命令而漏检 | `scrub.rs:263-272`（`:271`）；`tests/scrub.rs:487-506`；报告 `:83` | 定位 tick==`kf.tick` 的 `Keyframe` 记录并从其后继续，否则 `partition_point(|r| r.tick < kf.tick)`（已验证 0/59 不一致 + 45 测试全过）；补 seed 3/7 回归测试；更新报告 §3 |
| P1-2 | `ReplayCursor.expected_hash`（该 tick 录制值=命令应用前）与 `ScrubReport.state_hash`（应用 `commit_tick==T` 命令后，匹配顺序回放）在“命令提交于录制哈希 tick”时不等；`cursor_at(T).check(scrub(T).state_hash)` 假 `HashMismatch`；`tests/keyframe.rs:262-272` 与 `tests/scrub.rs:6-23` 断言依赖 seed 无命令的巧合；报告 §3 第 98 行不成立 | `scrub.rs:145-174, 400-406`；`keyframe.rs:288-322`；`tests/keyframe.rs:262-272`；`tests/scrub.rs:6-23`；报告 `:98` | 明确语义：`expected_hash` 对应命令应用前（`on_step(T)` 处 `world_hash`），或在 `ScrubReport` 增 `pre_command_hash` 供 `cursor.check`；文档写明 `state_hash` 含同 tick 命令；测试改用 seed 7 并覆盖两种情形；改报告 §3 |

### P2
| ID | 问题 | 位置 |
|---|---|---|
| P2-1 | `ExternalInput` 默认静默忽略，与 `ReplayOptions::reject_external=true` 及草案 12 §10.2“ExternalInput 进回放等式”不一致；默认选项下含外部输入的回放会静默给出不符的 `state_hash`（open #5 已承认） | `scrub.rs:378-380`；`replay.rs:698-712` |
| P2-2 | verdict P0“StateHash@50/world_hash@400 校验与 `FirstDivergence` 定位”：`verify_state_hashes/verify_light_hashes/verify_keyframes` 默认全 `false`；失配 `HashMismatch` 只有 tick/kind/expected/actual，无 `FirstDivergence` 部件定位（记录含 `parts`、`ReplaySim::parts_hash()` 可用）；`kind: &'static str` 可改枚举 | `scrub.rs:23-48, 312-377`；`mod.rs:102-112` |
| P2-3 | `record_replay` 只写纯哈希链关键帧（`snapshot: None`），其回放 scrub 恒 `NoSnapshotKeyframeAtOrBefore`；`TimelineScrubber::new`/`mod.rs`/`KeyframeIndex::from_replay` 文档无提示（仅报告 open #2）；建议加文档交叉提示并排 `keyframe_snapshot_every` 后续任务 | `replay.rs:1087`；`scrub.rs:82-90`；`mod.rs:22-33`；报告 `:187` |
| P2-4 | `bench.rs:4` 与 `#[ignore]` 消息（`bench.rs:415`）的基准命令用短测试名 + `--exact`，实测匹配 0 个测试；应改为 `timeline::bench::tests::bench_timeline_run`（报告 §9 正确） | `bench.rs:4, 415` |
| P2-5 | 基准口径：查找计时含 `rng.next_u64() % 410_000`；构建计时含 `entries.clone()`/`arena.clone()`；`worst_ms` 每样本仅 1 次 scrub（方差大）；建议注明或拆分 | `bench.rs:127, 141, 217` |
| P2-6 | `EventIndex::query` 注释与报告称“先选最窄候选列表”，实际固定优先级 actor > place > kind > 区间；结果正确但文档不准/偏斜列表非最优 | `events.rs:256-272`；报告 `:105` |
| P2-7 | `KeyframeRef.blob_offset/blob_len` 是索引 arena 偏移（`keyframe.rs:21,42`），`BranchMeta.keyframe_ref` 与报告 open #3 称“为外部表/文件偏移预留口径”语义含混；R0 v0.4 持久化前应明确文件偏移/记录索引/tick+hash；另 `BranchMeta` 字段与草案 12 §10.5 提案（`parent_world_id/parent_tick/parent_world_hash/label/created_tick`）不一致，需对齐 | `keyframe.rs:12-25, 42-45`；`branch.rs:125-126`；报告 `:188` |
| P2-8 | 规范/校验小项：`SeedDerivation::decode_from` 接受 tag 0 非零 payload（非规范）；`EventBookmark.importance` 文档 0..=100 未校验；`IncrementalBranchDelta::decode` 任意字节恒 `Ok`（占位易误用）；`BranchNamespace::diff` 未知 ID 复用 `BadBranchMeta` | `branch.rs:98-113, 301-305, 459-467`；`events.rs:40-41` |
| P2-9 | `lib.rs:124-128` 根再导出不对称/不完整（导出 `BranchMeta/BranchNamespace` 未导出 `BranchDelta/IncrementalBranchDelta/SeedDerivation/BranchDiff/branch_diff/create_branch/BRANCH_R0_NOTE`，未导出 `KeyframeInterval/DEFAULT_*/MAX_CAUSAL_DEPTH`）；`mod.rs:45-57` 未再导出 `BRANCH_META_MAGIC/VERSION/MAX_BRANCH_NAME_BYTES/BOOKMARK_IMPORTANCE_MIN` | `lib.rs:124-128`；`mod.rs:45-57` |
| P2-10 | `pub mod bench` 编入发布库并公开 `run_benchmarks()`（含 `Instant`/`println!`/bench 内 `.expect()/.unwrap()`），与“最小导出”表述不符；建议 `#[cfg(test)]`/feature/`#[doc(hidden)]` 或移 `examples/` | `mod.rs:35`；`bench.rs:64,127,132,174,187,201,243,298,302,391` |
| P2-11 | `nearest_with_snapshot_at_or_before` 为向后线性扫描 O(n)（大量纯哈希链关键帧时），与 `keyframe.rs:4`/报告 §2 第 68 行“全部 `partition_point` 二分 O(log n)”不符 | `keyframe.rs:4, 257-266`；报告 `:68-70` |
| P2-12 | `from_parts` 对 `End` 按 `end_tick` 而非 `rec.tick` 写入 `hash_points` 并设 `horizon`；`end_tick != rec.tick` 的畸形档在 `cursor_at(end_tick)` 会先返回期望哈希，scrub 到达 `End` 才报 `BadReplay` | `scrub.rs:103-113, 355-364` |
| P2-13 | commit `33815e5` 类型 `impl(I6)` 违反 `DEV_STANDARDS.md:288`（`impl` 仅 I0 遗留例外），subject 122 字符 > 72；合并时规范化 | commit `33815e5`；`docs/DEV_STANDARDS.md:288` |
| P2-14 | 测试缺口：P1-1/P1-2 回归、`ExternalInput`、`End.end_tick != rec.tick`、scrub 非单调记录、`MAX_CAUSAL_DEPTH` 真钳制、`max_bookmarks=0`/`u64::MAX` 饱和、`query` 单边 tick、`from_replay` 空快照、`from_parts` 无效 `record_index` fallback、`SameSeed` 非零 payload、256 字节名边界、DA-26 显式测试 | `tests/**`；`tests/events.rs:374-378`；`tests/keyframe.rs:262-272` |

### P3（观察，不阻塞）
- `TimelineError::HashMismatch.kind` 为字符串字面量（可枚举化）；`TimelineScrubber: Clone` 会复制整个 `ReplayFile`+arena；`causal_chain_with` 在深度上限恰遇环时报告 `truncated` 而非 `cycle_detected`；`EventIndex::query` 每次克隆候选 `Vec<usize>`；`KeyframeIndex::from_replay` 未校验关键帧 tick ≥ `header.start_tick`；报告 §8 `[波动]` 可补 1024² worst/delta 范围。

---

## 9. 建议与附录

- **推荐处置**：合并 `feat/i6-timeline`（与 `main 5e37b6e` `merge-tree` 零冲突、合并树测试全过），合并前或紧随补丁修 **P1-1**（`scrub.rs:271` 一行 + 回归测试）、**P1-2**（文档/可选 `pre_command_hash` + 测试 + 报告 §3），并顺手修 P2-4（bench 文档命令）、P2-3（scrub 文档提示）、P2-1（`ScrubOptions.reject_external` 默认 true 或计数）。本次审校不改代码、不做 git 写；已在 `synthesis/blueprint/INBOX.md` 追加 1 条（from=`impl-review-i6-timeline`）。
- **复核命令**（均已只读执行）：
  - `cargo fmt --all -- --check`；`cargo clippy --workspace --all-targets -- -D warnings`；`cargo test --workspace --locked`；`cargo test -p wb_save --lib timeline --locked`；
  - `cargo test --release -p wb_save --lib --locked timeline::bench::tests::bench_timeline_run -- --ignored --exact --nocapture`（×3）；
  - 合并检查：`git -C game merge-tree --write-tree --name-only main feat/i6-timeline` → 解包 `eafc510…` 到 `E:/rust/mergecheck-i6` → `cargo test -p wb_save --locked`（98+10+3 全过）。
- **关键文件**：
  - `E:/新worldbox项目调查/game-worktrees/i6-timeline/crates/wb_save/src/timeline/{mod,keyframe,scrub,events,branch,view,bench}.rs`
  - `.../crates/wb_save/src/timeline/tests/{mod,keyframe,scrub,events,branch,view}.rs`、`crates/wb_save/results/timeline_run1..3.txt`、`docs/I6_TIMELINE_REPORT.md`
  - `.../crates/wb_save/src/{lib,replay,world_hash,fixture}.rs`
  - `E:/新worldbox项目调查/参考项目/synthesis/ideas/I-06-world-time-machine/{verdict,exploration,debate}.md`
  - `E:/新worldbox项目调查/参考项目/synthesis/blueprint/CONTRACTS-R0.md`（v0.3.1 §2.4/§3.4）、`prototype-results-save.md`、`prototype-results-timemachine.md`
  - `E:/新worldbox项目调查/参考项目/从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md` §10、`22-宏观历史与涌现叙事.md`、`26-Demo与逻辑验证用例集.md`（DA-25…28）

---

## 10. 修复复验（修复子进程 `i6-timeline-fix`，2026-12-18）

- **提交**：分支 `feat/i6-timeline`，修复 commit `87557f6`（`fix(I6): wb_timeline P1×2 + P2 quick fixes + merge main`），父 `f240d56`（`git merge main`，合入 `3442e42`，零冲突；`Cargo.lock`/`Cargo.toml` 按 main 更新后 `--locked` 通过）；再父 `33815e5`（原实现）。
- **P1×2（2/2 已修 + 回归测试）**：
  - P1-1：`scrub.rs` 起点 fallback 改为定位 `records` 中 `tick == K.tick` 的 `Keyframe` 记录并从其后继续，否则 `partition_point(|r| r.tick < kf.tick)`；起点关键帧记录不计入 `keyframe_checks`。回归：`t0_scrub_from_table_applies_commands_on_keyframe_tick`（seed 3 tick 0 / seed 7 tick 40，0..=120 全 tick 外部表结果 == `from_replay` == `sequential_hash_at`，`commands_applied == 同 tick Cmd 数 > 0`）、`t0_scrub_from_parts_invalid_record_index_falls_back_to_keyframe_record`、`t0_scrub_from_table_verify_keyframes_excludes_start_record`。
  - P1-2：`ScrubReport` 新增 `pre_command_hash: Option<[u8; 32]>`（目标 tick 有录制全图哈希点时为首条 `Cmd@T` 应用前哈希，与 `on_step(T,&sim)` 及 `ReplayCursor.expected_hash` 一致；无同 tick 命令时等于 `state_hash`）；`ReplayCursor`/`check`/`cursor_at`/`scrub_with` 与报告 §3 文档明确“expected_hash=命令前录制值、state_hash=含同 tick 命令后”；校验游标传 `pre_command_hash`。回归：`t0_scrub_cursor_expected_hash_is_pre_command_at_recorded_tick`（seed 7 录制 tick 有/无命令两情形 + `on_step(40)` 哈希 == expected_hash + 无录制 tick 为 `None`）、`t0_replay_cursor_expected_hash_pre_command_with_commands`（keyframe.rs）；既有两测试补 `pre_command_hash` 断言并注明 seed 无命令巧合；报告 §3 第 98 行已改。
- **P2**：已修/部分修 **14/14**（其中完整修：P2-1 `ScrubOptions.reject_external` 默认 `true` + 测试、P2-3 文档交叉提示、P2-4 bench 完整路径、P2-5 口径 info、P2-6 文档、P2-9 全量再导出、P2-10 `#[cfg(test)]` bench、P2-11 文档、P2-12 畸形 `End` 不产生哈希点/不作 horizon + 测试、P2-14 测试；部分：P2-2 新增 `ScrubOptions::verify_all()` 预设 + 文档指明 `FirstDivergence` 走 `ReplayFile::verify`（`kind` 仍 `&'static str`）、P2-7 口径文档（字段对齐待 R0 v0.4）、P2-8 `SeedDerivation` SameSeed 非零 payload 拒绝 + 占位 decode 文档、P2-13 原 commit 不改、本 fix commit 规范）。详见 `docs/I6_TIMELINE_REPORT.md` §11。
- **测试**：`wb_save` lib **113 passed / 1 ignored**（timeline **60 passed / 1 ignored**，较修前 45 增 15 项：keyframe 8 / scrub 27 / events 13 / branch 7 / view 4 + bench 自检 1）；集成 10 passed；doctest 3 passed；bench 完整路径 `--list` 匹配 1 项。
- **门禁（复跑，`CARGO_TARGET_DIR=E:\rust\target-timeline`）**：`cargo fmt --all -- --check` 通过；`cargo clippy --workspace --all-targets --locked -- -D warnings` 通过（0 warning）；`cargo test --workspace --locked` 退出码 0（44 test target 全 ok）；`cargo test -p wb_save --locked` 退出码 0。未重跑 release 基准（测量循环未变，results 文件保留原 3 次输出；bench `[info]` 行新增口径说明）。
- **结论**：P1×2 已闭环、P2 快速项已处理、合并 main 后门禁全绿，**可合并**（分支 `feat/i6-timeline` @ `87557f6`；未 push/未 merge 到 main）。
