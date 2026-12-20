# hardening-r3 审校摘要（`review-fixes-a`，2026-12-21）

**结论：可合（Pass），8.8/10，P0×0 / P1×0 / P2×4。** 被审 tip：`fix/hardening-r3 @ d69d02e`（功能提交 `5973417` + 文档笔记 `d69d02e`；merge-base main `785dd4d`）。对 main@`ecfd0ba`（审校收尾时 main，期间 main 由 `01bda43` 推进到 `ecfd0ba`）`git merge-tree --write-tree` **0 冲突**（tree `f49bace`）；`git diff --stat 785dd4d 5973417`：12 文件 +351/−105。详版 `synthesis/qa/impl-review-hardening-r3-2026-12-21.md`。

**审校方法**：静态读 diff 全量（12 文件）+ 在临时 worktree 实跑：分支试合 main@`01bda43`（`wt-A`）与试合 main@`ecfd0ba`（`wt-AM3`），独立 `CARGO_TARGET_DIR`。`wt-AM3` 结果：`wb_sim --test session_root` 47 passed、`wb_sim --lib powers::` 35 passed、`wb_app --lib session::` 8 passed（含新回归 `t0_restore_rejects_unbounded_tick_and_inconsistent_meta`）、`wb_save --test session_roundtrip` 22 passed（含新 `t0_fixture_new_rejects_invalid_size_and_oversized_persons`）、`wb_headless --test session_codec_roundtrip` 3 passed、`wb_sim --lib observatory::` 39 passed。全部 0 failed。未改预算/阈值/门禁脚本。

**三项修复核实（PASS）**：
- **D-36**（`crates/wb_app/src/session/mod.rs`）：`MAX_APP_RESTORE_TICKS=1_000_000`、`MAX_SAVE_FILE_BYTES=300 MiB`；`LoadJob::restore_from_bytes` 在构造 plan 前拒 `tick > 上限` 与 `AppSaveMeta.tick != snap.world.tick`；`finish_restore` 入口二次防御；`LoadJob::restore_from_file`/`GameSession::restore_from_file` 走 `read_save_bytes_checked`（`metadata().len()` 预检再整读）。`crafted_save` 回归测试构造 `world.tick=1e12` 合法 WBSV，`LoadJob`/`GameSession` 立即 `Err`，并覆盖 `上限+1`、tick 不一致、越界 plan 三条负例。逻辑正确、无 panic 面。
- **D-37**（`crates/wb_sim/src/powers/shape.rs`）：`Point` 圆先按 `[0,w)×[0,h)` 裁剪 dx/dy 区间、`i64` 判 `dx²+dy²<=r²`（原 `r*r` 为 i32 乘法在 r=65535 会溢出，现改 i64）；`Drag` 矩形按边界求交后再 `push`；`radius==0` 的 Bresenham 改为 `bresenham_clipped`：越界且继续朝外侧单调移动即 `break`（x/y 单调朝目标，正确），与「先画后过滤」同序。新增回归 `shape.rs::t0_drag_far_to_is_clipped_to_bounds` 与 `powers/tests.rs::t0_drag_to_far_corner_resolves_bounded_and_clipped`（32×32 世界 `to=(65535,65535)` → 1024 格矩形/32 格线，预览 bbox 在界内），实跑通过。`PowerRuntime::resolve_op` 不再挂起。
- **生产 expect 清零**：`wb_app` 5 处（`app_shell.rs:454/813`、`headless.rs:42`、`main.rs:557/602`）改 `let Some(..) else`；`SessionState::new` 改 `Result<Self, SessionIoError>` + `MAX_FIXTURE_PERSONS=65_536`（消除 `WorldMap::new(..).expect` 与无界 `with_capacity`）；`observatory` 解析器 `expect` 改名 `expect_byte`（消 `check_layering` 误报）。复扫合并后 worktree（排除 `#[cfg(test)]`/bench）：生产 `unwrap/panic/unreachable/todo/unsafe` 全 0；`expect` 仅剩 1 处且**非本分支引入**（见 P2-1）。

**P2（4）**：
1. **合并 main 后生产 `expect` = 1（非 A 引入）**：`crates/wb_sim/src/session/tick.rs:369 .expect("PowerSystem downcast")` 来自 main `5873c69`（T6a，A 的基线 `785dd4d` 无此文件行）；前有 `downcast_ref::<PowerSystem>().is_some()` 守卫，逻辑不可达，但 A 笔记「生产 expect 归零」在合 main 后应加注或顺手改 `let Some(ps)=... else`。
2. **`MAX_APP_RESTORE_TICKS=1M` 与尺寸无关**：构造合法 WBSV 且 `tick` 略低于 1,000,000 时 `finish_restore` 仍同步重放（64² 约数十秒、1024² 可达数分钟）。符合 patrol-d r3「≤1,000,000」建议口径且笔记已披露，但 D-38 类尺寸感知预算/分帧仍未做。
3. **D-39 残余**：`GameSession::load_from`（`session/mod.rs:1083`）与 `app_shell::read_save_meta`（`:63`）仍无大小预检直接 `std::fs::read`（笔记已披露为遗留）。
4. **`bevy_main` 改动未在本次编译验证**：`wb_app/src/main.rs` 改动仅在 `--features bevy_view` 下编译（D49 默认关）；`if is_world { let Some(sess) else { return; }; }` 的 `return` 若未来被触发会跳过 `drive()` 其余逻辑（当前 `is_world` 已保证 `session.is_some()`，不可达）；建议改 `if let` 而非 `return`。另 `PowerRuntime::resolve_op` 对越界 `to` 取「裁剪」而 `session::host::resolve_power_op` 取「拒绝」，两口径并存（笔记 Alternatives 已说明有意保留）。

**合并前必改项**：无。建议合并后立即跟进：P2-1（`tick.rs:369` 改 `let-else` 使红线真归零）、P2-2（尺寸感知重放预算，D-38）。
