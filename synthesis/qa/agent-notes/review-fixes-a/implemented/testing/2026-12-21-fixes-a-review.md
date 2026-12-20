# Agent Note: 三条修复分支审校（hardening-r3 / perf-spike / content-balance-v0）——可合口径与跨分支语义缺口

Status: implemented

## Problem

三个修复分支需要在合入 main 前独立审校（`review-fixes-a`）：A `fix/hardening-r3`（D-36 读档 tick 上界、D-37 神力 Drag 裁剪、生产 expect 清零）、B `fix/perf-spike`（longrun p99 尖峰：增量地形摘要、`@50` 轻量 StateHash、MacroLife 哈希缓存）、C `fix/content-balance-v0`（火/陨石生命周期 + V0 神力 handler 效果/参数）。审校要回答：修复是否正确且保持确定性、是否引入新 panic 面、是否有回归测试复现原缺陷、是否改预算/阈值、与高速推进的 main（审校 2 小时内由 `01bda43` 推进到 `ecfd0ba`，中途出现 16E 解码臂与 CI 合入）能否无冲突合并。审校过程中三条分支的 tip 都发生了演进（A 增文档笔记；B 由 `bbc5347` 演进到 `b8005e5`，中间出现两处作者自行修复的缺陷；C 由基于旧基线的 `1dd85fc` rebase 为 `ecfe7ae`），结论必须以最终 tip 为准并记录演进。

## Decision

审校结论（2026-12-21，针对最终 tip；main 收尾快照 `ecfd0ba`）如下，均已落盘 `synthesis/qa/impl-review-<name>-2026-12-21.md` 与 `-SUMMARY.md`：

1. **A `fix/hardening-r3 @ d69d02e`：可合，8.8/10，P0=0 / P1=0 / P2=4，0 冲突，合并前必改项无。** D-36（`MAX_APP_RESTORE_TICKS=1_000_000`、`MAX_SAVE_FILE_BYTES=300 MiB`、`LoadJob::restore_from_bytes` 与 `finish_restore` 双点校验、`metadata().len()` 预检）与 D-37（`shape_cells` 圆/矩形按世界边界裁剪、`bresenham_clipped` 越界朝外即停、`r²` 改 i64）正确且有回归测试；生产 `expect` 清零成立，但合并 main 后 `crates/wb_sim/src/session/tick.rs:369 .expect("PowerSystem downcast")`（main `5873c69` 引入）仍在，需后续改 `let-else` 使红线真为 0。P2 另含 `MAX_APP_RESTORE_TICKS` 与地图尺寸无关、`load_from`/`read_save_meta` 无大小预检、`bevy_main` 改动未在默认 features 下编译。
2. **B `fix/perf-spike @ b8005e5`：可合，8.6/10，P0=0 / P1=0 / P2=5，0 冲突，合并前必改项无。** 增量地形摘要（`wb_core::blake3` 叶/分段树 + `TerrainDigestCache`）与 `terrain_digest` 参照逐字节一致；`@50` 轻量 `WB-SIM-STATE-v1` 只折入有 `PartsHash` 槽位的 7 个系统、`@400` 全量 WBH2；`MacroLife::state_hash` 缓存 O(1)。recovery JSON 显示 512² p99 33.0→1.07–1.32 ms、1024² 137.1→1.13–1.29 ms 且前后 `final_state_hash` 一致。审校期间发现并被作者在后续 tip 修复的两项须记住：`37ce2eb` 的 `Dec for MacroLife` 漏初始化 `cached_hash` 不编译；`3152c16` 把 `powers` 指纹与 `revision` 折入轻量摘要导致 `save_load_continue_matches_continuous_run_with_commands` 失败（`a287336` 修复）。残留 P2：`MacroLife::step` 的 `n==0` 早退不更新缓存、`compute_light_state_hash` rustdoc 陈旧、`@50` `state_hash().world_hash` 语义变更、`blake3` 新公开函数 `assert!`、文档基线 hash 两套数字。
3. **C `fix/content-balance-v0 @ ecfe7ae`：可合（带条件），8.0/10，P0=0 / P1=1 / P2=6，1 冲突文件 `crates/wb_sim/src/session/v0_save.rs`。** 火生命周期（燃料消耗→焦土、雨天 `fire_mult==0` 熄灭、`MAX_BURNING_CELLS=4096`、`burning` 集合跟踪 + 惰性重建）与 handler 效果/参数五处同步（`powers.ron`/`registry.rs`/`onboarding.ron`/`data_world.mjs`/`manifest.ron`，140 条 sha256 重算一致）正确；`wt-CM3` 取 main 版 `v0_save.rs` 后 8 套测试全绿。冲突根因是 main `3932014` 已加 `"fauna"`/`"powers"` 解码臂（带 seed/size 且校验空载荷），**解法为保留 main 版 `v0_save.rs`**。P1-1：T2 恢复用 `PowerSystem::new` 重建空运行时（`has_fire=false`）且不重放命令日志，而 `spread_fire` 入口 `if !self.has_fire { return; }`，存档时正在燃烧的格恢复后不再燃烧/蔓延/被雨熄灭——合并时顺手调用 `mark_fire()` 或建单交 T6/T8d。
4. **审校方法口径**：结论以「当前 tip + 与当前 main `merge-tree` 试合 + 独立 `CARGO_TARGET_DIR` 实跑定向套件」为准；分支 tip 在审校期间会变，报告必须写明被审 commit hash 与 main 快照 hash；共享 target 目录在多 worktree 并发下可能出现陈旧产物（曾出现 `wb_sim` 引用不到 `wb_core` 新符号的假编译错），关键复跑用独立 target 或 `touch` 源文件后再判。

## Alternatives considered

- **以开工时的 tip（`5973417`/`bbc5347`/`1dd85fc`）出结论**：最强理由是审校任务书列的就是这三个 hash。但审校进行中 A 加了文档笔记、B 增了 MacroLife 缓存与轻量 `@50` 且 `37ce2eb` 曾不编译、C 已 rebase 到新 main 把 2 文件冲突降为 1 文件；按旧 tip 出结论会把已修问题报成 P0、把已解冲突报成未解，故否决，改为对最终 tip 出结论并把中间发现作为「已闭环」记录。
- **只做静态读 diff 不跑测试（节省时间）**：最强理由是分支自带测试报告与 recovery JSON。但本次审校的实质发现（B 的 `Dec` 漏字段不编译、`powers`/`revision` 折入轻量摘要致续跑测试失败、C 的 `v0_save.rs` 冲突需取 main 版）都是实跑 `save_v0_roundtrip`/`cargo check`/`merge-tree` 才暴露的；故否决，保留定向实跑。
- **C 的冲突取分支版 `v0_save.rs` 或手工合并两臂**：最强理由是保留分支改动。但 main 的 `"powers"` 臂校验 `data.is_empty()` 且用 `(seed,size,size)` 构造，比 C 的 `(0,32,32)` 更严格；分支改动只是为旧 main 补缺失臂，现已冗余，故取 main 版。
- **B 的 `@50` 轻量摘要继续折入 `powers` 指纹与 `revision`**：最强理由是「状态哈希应覆盖全部子系统」。但 T2 存档不持久化 `PowerRuntime` 状态且恢复不还原 `revision`，折入会使「读档续跑」与「连续跑」在 @50 处摘要不等，破坏 DA-06 对拍；且 `wb_api::GameSession` 契约只要求 `@400` 检查点 `state_hash().world_hash == world_hash()`，故只折入有 `PartsHash` 槽位的系统。

## Consequences

- **收益**：三条分支的合并口径、必改项与残留 P2 全部落盘，合并 runner 可直接按「取 main 版 `v0_save.rs`、合并后跑 `save_v0_roundtrip`/`powers_session`/`session_codec_roundtrip`」执行；B 的两处中间缺陷与 A 的 `tick.rs:369` 非本分支 `expect` 被记录，避免后续误判红线；「共享 target 陈旧产物」的坑被记下。
- **代价与已知上限**：B 的 longrun 数字沿用 `tmp/recovery` JSON，本次未重跑 longrun；A 的 `bevy_main` 改动未在 `--features bevy_view` 下编译验证；三份报告均未跑全 workspace（仅定向套件）；`tmp/recovery/PERF-spike.md` 在开工时不存在、收尾时才出现，B 结论部分依赖作者笔记与 recovery JSON。
- **触发重访的信号**：若 main 在合并前再改 `powers/runtime.rs`、`session/host.rs`、`session/v0_save.rs`，需重跑 `merge-tree` 与对应套件；若 C 合并时未顺手修 P1-1，T6/T8d 必须补 `restore 后 mark_fire()`；若 `wx::HAZARD_DEFS` quake 半径接入自然灾害路径，须与 `hazards.ron` 的 16..64/64 对齐。

## Testing

- 实跑（2026-12-21，独立 `CARGO_TARGET_DIR`，临时 worktree 均已移除、target 已删）：`wt-AM3`（main `ecfd0ba` × A）`session_root` 47、`powers::` 35、`wb_app session::` 8、`session_roundtrip` 22、`session_codec_roundtrip` 3、`observatory::` 39 全 passed；`wt-BM3`（main `ecfd0ba` × B `b8005e5`）`wb_core blake3` 13/1 ignored、`terrain_cache_tests` 3、`ai::life` 13、`session_root` 47、`save_v0_roundtrip` 12、`session_codec_roundtrip` 3 全 passed；`wt-CM3`（main `ecfd0ba` × C `ecfe7ae`，`v0_save.rs` 取 main）`powers::` 41、`session_root` 47、`powers_session` 9、`content_alignment` 6、`session_codec_roundtrip` 3、`powers_world_hash` 2、`content_pack` 9、`save_v0_roundtrip` 12 全 passed；C 分支自身 `wt-C`：powers 41、registry 3、`wb_data --lib` 43 passed，`check_content.mjs` OK、`check_ron_balance.mjs` 141 files OK、manifest 140 条 sha256 重算 0 mismatch。
- 基线对照：main@`01bda43` 上 `session_root::session_save_source_and_restore_via_loaded_session` 与 `session_codec_roundtrip` 2 项因 `E-SAVE-SIM-SYSTEM-UNKNOWN` 失败（T2×T6a 16E 解码缺口），main@`3932014` 后修复，A/B/C 试合后均绿；main@`ecfd0ba` 上 `save_v0_roundtrip` 12/12 绿。
- 红线扫描（排除 `#[cfg(test)]` 与 bench）：A 合并后生产 `unwrap/panic/unreachable/todo/unsafe` 全 0、`expect` 1（`tick.rs:369`，main 引入）；B/C 无新增生产 panic 面。三分支均未改 `PERF_BUDGET`/`thresholds.json`/预算常量/门禁脚本。
- 详细记录：`synthesis/qa/impl-review-hardening-r3-2026-12-21.md`、`impl-review-perf-spike-2026-12-21.md`、`impl-review-content-balance-v0-2026-12-21.md` 及各自 `-SUMMARY.md`；`tmp/recovery/REVIEW-fixes-a.md`。
