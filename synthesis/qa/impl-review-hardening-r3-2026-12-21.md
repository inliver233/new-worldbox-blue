# hardening-r3 审校报告（`review-fixes-a`，2026-12-21）

- 被审：`fix/hardening-r3 @ d69d02e37f1eac7c27f4241b341fe2e98b646a9b`（`5973417` 功能提交 + `d69d02e` 文档笔记）；merge-base main `785dd4d`；审校收尾 main `ecfd0ba`。
- 审校者：独立子进程 review-fixes-a（只读分支；临时 worktree `tmp/review-fixes-a/wt-*` 已全部移除；`E:/rust/target-review-fixes-a*` 已删）。
- 结论：**可合（Pass），8.8/10，P0×0 / P1×0 / P2×4**。合并前必改项：无。

## 1. 分支概况

```
git -C game log --oneline main..fix/hardening-r3
d69d02e docs(agent-notes): hardening-r3 restore tick bound / Drag clip / expect-zero note
5973417 fix(hardening-r3): D-36 restore tick bound, D-37 Drag clip, production expect=0
git -C game diff --stat 785dd4d 5973417
 12 files changed, 351 insertions(+), 105 deletions(-)
```

`git merge-tree --write-tree main fix/hardening-r3` → exit 0，tree `f49bace`（对 `ecfd0ba`）/ `2a42b22`（对 `01bda43`）/ `551c4a1`（对 `81a9918`），**0 冲突**。

## 2. 逐项审阅（diff 全量 12 文件）

### 2.1 D-36 `wb_app` 读档 tick 上界 + 文件预检（`crates/wb_app/src/session/mod.rs`）

- 新常量 `MAX_APP_RESTORE_TICKS: u64 = 1_000_000`、`MAX_SAVE_FILE_BYTES: u64 = 300 * 1024 * 1024`（与 `wb_headless::sim_save::MAX_SAVE_FILE_BYTES` 同口径）。
- `read_save_bytes_checked(path)`：`std::fs::metadata(path)?.len() > MAX_SAVE_FILE_BYTES` → `Err`，否则 `std::fs::read`；用于 `LoadJob::restore_from_file` 与 `GameSession::restore_from_file`。
- `LoadJob::restore_from_bytes`：解析 `AppSaveMeta` 与 `snap.world.tick` 后，先 `tick > MAX_APP_RESTORE_TICKS` 拒绝，再 `app.tick != tick` 拒绝，再构造 `RestorePlan`。
- `GameSession::finish_restore` 入口重复 `plan.tick > MAX_APP_RESTORE_TICKS` 校验（防公开 API 直接调用绕过）。
- 回归测试 `t0_restore_rejects_unbounded_tick_and_inconsistent_meta`（`session/mod.rs` tests）：`crafted_save(world_tick, app_tick)` 用 `wb_world::worldgen::generate(64², 3271, Watershed)` + `SaveBuilder` 造合法 WBSV：`(1e12,1e12)` → `LoadJob`/`GameSession` 立即 `Err` 且信息含「超过读档重放上限」；`(上限+1, 上限+1)` → `Err`；`(30,31)` → `Err` 含「不一致」；`finish_restore` 直接收 `tick=上限+1` 的 `RestorePlan` → `Err`。
- 评估：正确；`restore_from_bytes` 同步路径先 `LoadJob` 校验再 `tick_step` 生成、再 `finish_restore` 回放，挂死面已封。未放宽任何既有阈值。

### 2.2 D-37 `powers::shape` 裁剪（`crates/wb_sim/src/powers/shape.rs`）

- `Aim::Point`（radius>0）：`r2 = i64::from(r)*i64::from(r)`；`dx_lo=(-r).max(-cx)`、`dx_hi=r.min(w-1-cx)`、`dy_lo/dy_hi` 同理；空区间跳过；`i64` 判 `dx²+dy²<=r2`；遍历量 ≤ w×h。原 `r.saturating_mul(r)` 在 `r=65535` 时 i32 饱和为 `i32::MAX` 而 `dx*dx` 溢出（debug panic/release wrap），现修复。
- `Aim::Drag{to} if op.radius==0`：`bresenham_clipped(cx,cy,tx,ty,w,h,emit)`：逐点判 `inside` 才 emit；否则若「`x<0 && sx<0` 或 `x>=w && sx>0` 或 `y<0 && sy<0` 或 `y>=h && sy>0`」即 break。Bresenham 的 x、y 各自只沿 `sx`/`sy` 单调（或不动），一旦在界外且步进方向朝外，后续点不可能回界内；与「全段绘制后按界过滤」界内序列一致（`t0_drag_far_to_is_clipped_to_bounds` 验证 `(0,0)→(65535,65535)` 在 8×8 留 8 格对角线）。
- `Aim::Drag{to}`（radius>0）：`x0=cx.min(tx).max(0)`、`x1=cx.max(tx).min(w-1)`（y 同）；`x0<=x1 && y0<=y1` 时直接 `cells.push(Cell::new(x as u16,y as u16,0))`；`w-1` 在 `width=0` 时为 -1，区间空，安全。
- 输出仍 `sort_by_key((y,x))` + `dedup_by_key`。
- 测试：`shape.rs::t0_drag_far_to_is_clipped_to_bounds`（Rect 64 格、Line 8 格、Circle r=u16::MAX 64 格）；`powers/tests.rs::t0_drag_to_far_corner_resolves_bounded_and_clipped`（`PowerRuntime::resolve_op` 32×32 世界 raise Drag `(65535,65535)` → Rect 1024 格全界内、Line 32 格、`preview_readonly` legal 且 bbox 界内）。
- 边界：`center` 越界仍由 handler `in_bounds` 拒绝；`to` 越界语义为裁剪（与 `session::host::resolve_power_op` 的拒绝不同，笔记 Alternatives 已论证保留裁剪以兼容既有契约/预览）。

### 2.3 生产 expect 清零

- `wb_app/src/app_shell.rs:454/813`、`headless.rs:42`、`main.rs:557/602`：`expect("checked")` → `let Some(..) = .. else { return ... }`；行为等价（前有守卫）。
- `wb_save/src/session_io/state.rs`：`SessionState::new` → `Result<Self, SessionIoError>`；`persons > MAX_FIXTURE_PERSONS (65_536)` 或 `WorldMap::new` 失败 → `SessionIoError::Input`；所有测试/示例/文档调用点改 `.expect("fixture state")`；新回归 `t0_fixture_new_rejects_invalid_size_and_oversized_persons`（size 0/33/5000、persons 65537）。
- `wb_sim/src/observatory/{codec,content}.rs`：`fn expect(&mut self, ch: u8)` → `expect_byte`（纯改名，消 `check_layering` 误报 13 处）。
- 复扫（排除 `#[cfg(test)]` 与 bench）：生产 `unwrap` 18（全在 bench 文件）/`panic` 0/`unreachable` 0/`todo` 0/`unsafe` 0；`expect` 仅 1 处非 bench：`wb_sim/src/session/tick.rs:369 .expect("PowerSystem downcast")`（main `5873c69` 引入，非 A）。

## 3. 实跑证据（临时 worktree，独立 target，`--locked --offline`）

| worktree | 内容 | 结果 |
|---|---|---|
| wt-A（main `01bda43` × A） | `wb_sim --lib powers::` | 35 passed |
| wt-A | `wb_app --lib session::` | 8 passed |
| wt-A | `wb_save --test session_roundtrip` | 22 passed |
| wt-A | `wb_sim --lib observatory::` | 39 passed |
| wt-A | `wb_sim --test session_root` | 46 passed / 1 failed（`E-SAVE-SIM-SYSTEM-UNKNOWN`，main 基线同样失败，非 A 引入） |
| wt-A | `wb_headless --test session_codec_roundtrip` | 1 passed / 2 failed（同上，main 基线同失败） |
| wt-A2（main `d259265` × A） | 上述 5 套件 | session_root 47 passed；headless 3 passed；wb_app session 7 passed；powers 41 passed；session_roundtrip 22 passed |
| wt-AM3（main `ecfd0ba` × A） | session_root 47 / powers 35 / wb_app session 8 / session_roundtrip 22 / headless 3 / observatory 39 | **全 passed，0 failed** |

（`wt-A` 的 1+2 失败经 `wt-MAIN` 复现确认是 main@`01bda43` 的 T2×T6a 16E 解码缺口，后由 main `3932014` 修复。）

## 4. 问题清单

| # | 级别 | 项 | 证据/建议 |
|---|---|---|---|
| P2-1 | P2 | 合并后生产 `expect` 仍 1 处（非 A 引入） | `crates/wb_sim/src/session/tick.rs:369 .expect("PowerSystem downcast")`（main `5873c69`）；前有 `downcast_ref::<PowerSystem>().is_some()` 守卫；建议改 `let Some(ps)=... else { continue }` 使红线真为 0，并同步 A 的笔记表述 |
| P2-2 | P2 | `MAX_APP_RESTORE_TICKS=1M` 与尺寸无关 | 合法 WBSV `tick=999_999` 仍同步重放（64² 数十秒、1024² 数分钟）；符合 patrol-d r3 建议且已披露；D-38 尺寸感知预算/分帧留后续 |
| P2-3 | P2 | D-39 残余 | `GameSession::load_from`（`session/mod.rs:1083`）与 `app_shell::read_save_meta`（`:63`）仍 `std::fs::read` 无大小预检（笔记已披露） |
| P2-4 | P2 | `bevy_main` 未编译验证 + `return` 风格 | `wb_app/src/main.rs` 改动仅在 `--features bevy_view` 编译；`if is_world { let Some(sess) else { return; }; }` 的 `return` 若触发会跳过 `drive()` 其余部分（当前 `is_world` 已含 `session.is_some()`，不可达）；建议改 `if let Some(sess) = ... { ... }` |

## 5. 确定性 / 性能 / 安全

- 无浮点/无 RNG/无 HashMap 迭代序引入；`shape_cells` 输出仍行主序去重。
- 性能：D-37 将 Drag 最坏遍历从 ~4.3e9 降到 ≤ w×h；圆/线同理。D-36 预检 O(1)。
- 无 `unsafe`；无新依赖；未改 `Cargo.toml`/预算/阈值。

## 6. 结论

**可合（Pass），8.8/10，P0=0、P1=0、P2=4。** 合并前必改项：无。合并后跟进 P2-1（`tick.rs:369`）与 P2-2（D-38）。
