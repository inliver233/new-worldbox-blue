# 合并报告 · `fix/t56-audit-fixes`（T5/T6a 审计遗留：16G 存档、snapshot 钳制、WSIM 命令编解码、控制面拒绝、火同步、WBPW/WBPS）

- 日期：2026-12-21（train-driver-wave3）
- 分支：`fix/t56-audit-fixes` @ `874e5da`（16 文件 +1796 −385，含 4 个 merge commit、T6b 编解码移植 `f464bbe`、snapshot 加固 `fbd28d4`/`d1dc07c`）
- 合并提交：**`2cf6963`**（`--no-ff`，2 文件冲突手工并集）
- 前一个 main：`0292f58`（`impl-content-balance-v0-v1`）
- tag：`impl-t56-audit-fixes-v1` → `2cf6963`
- 依据：`tmp/recovery/T56-audit-fixes.md`

## 1. 冲突与解

| 文件 | 解 |
|---|---|
| `crates/wb_sim/src/powers/runtime.rs` | 并集：保留 content-balance `burning: BTreeSet<(u16,u16)>` 火生命周期（燃料/焦土/雨熄/4 邻蔓延/降温）**与** t56 `fire_scan_rev: Option<u64>` 块修订签名快速路径 + `pub fn mark_fire`；`spread_fire` 入口 `!has_fire && fire_scan_rev == Some(sig)` 跳过，重扫无火记签名，燃尽清签名下一 8-tick 步重扫确认；WBPW 实体编码/解码补 `hunger_q`/`warmth_q`（与 `state_fingerprint` 字段集一致，`len(23)`→`len(27)`） |
| `crates/wb_sim/tests/save_v0_roundtrip.rs` | 并集：`restore_reactivates_fire_spread_when_saved_terrain_has_burning_cells`（content-balance P1-1 回归）+ `fauna_16g_subzone_written_restored_and_cross_checked` + `fire_spread_continues_after_real_section_restore`（t56） |
| `crates/wb_sim/src/session/v0_save.rs`（自动合并） | 去除重复的 mark_fire 块：恢复中段保留 t56 的 `ps.runtime_mut().mark_fire()`（在 `reseed_chronicle_bridge` 之后），删末尾 content-balance 的重复块 |
| 火测试适配 | t56 的 `t01_external_fire_source_spreads_after_has_fire_fast_path_cleared` 与 `fire_spread_continues_after_real_section_restore` 先铺燃料（`fill_veg`/`set_veg(…,200)`）——content-balance 只点燃 `veg>0 || tree>0` 的格（`can_ignite`） |

## 2. 门禁（2cf6963）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0**（`tmp/recovery/train-w3-clippy-t56.log`） |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：**2389 passed / 0 failed / 16 ignored**（84 suites；`tmp/recovery/train-w3-test-t56.log`） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0**（`train-w3-deps-t56.log`） |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0**（`train-w3-unsafe-t56.log`） |

定向：`wb_sim --lib powers::` 44（含 `t01_external_fire_source…`）、`save_v0_roundtrip` 15、`powers_session` 11、`fauna_save_view` 17、`session_root` 47、`behaviors` 38、`bootstrap` 24、`chronicle_session` 14、`session_driver` 12 全 passed。

## 3. 推送与 tag

- `workspace/scripts/push_game_github.sh --tags`：`0292f58..2cf6963 HEAD -> main`、`[new tag] impl-t56-audit-fixes-v1`，exit 0。
- `ls-remote` 核对：`refs/heads/main` = `2cf6963286960423c064459bb11c3b0fab963478` = tag → MATCH。

## 4. 清理

- worktree `game-worktrees/t56-audit-fixes` 已移除；分支 `fix/t56-audit-fixes` 已 `branch -d`（was `874e5da`）。

## 5. 遗留（追踪）

- `feat/v0-T6b-powers-fix` 与本次 WBPW/WBPS 编解码重叠：合 T6b 时以 T6b 完整实现为准，保留本次 `hunger_q/warmth_q` 编码（WBPW 布局须双向同步）与 t56 的 T5①③/16G/tag 9/控制面拒绝/火签名缓存。
- `fix/t2-audit-port`（SystemDecoders 表）与本次 16G 重叠：后合者吸收（以 t2-audit-port 的 SystemDecoders+校验为主，保留本次 16G 写出/校验为一处）。
- snapshot 钳制（`MAX_DIM=2048`、`MAX_NEXT_ID=1<<20`）覆盖主进程 patrol ARCH-24。

## 6. 回滚

- `git -C game revert -m 1 2cf6963`；本地锚点 `0292f58`。
