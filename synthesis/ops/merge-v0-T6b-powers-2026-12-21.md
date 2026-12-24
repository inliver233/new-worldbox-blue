# 合并报告 · `feat/v0-T6b-powers-fix`（V0-T6b 神力端到端接线 + 审校 P0-1/P1-1..4 落改）

- 日期：2026-12-21（train-driver-wave3）
- 分支：`feat/v0-T6b-powers-fix` @ `67f4241`（`218f1e1` 基于 main 整合 T6b + `f0a25d7`/`ba5f65a` 审校落改与回归 + 4 次 merge main 吸收 perf/hardening/content-balance/t56/life-births；15 文件 +1987 −147）
- 合并提交：**`6ce60fb`**（`--no-ff`，零冲突）
- 前一个 main：`1627c4d`（`impl-life-names-v1`）
- tag：`impl-v0-T6b-powers-v1` → `6ce60fb`
- 依据：`tmp/recovery/T6b-fix.md`；审校 `impl-review-v0-T6b-powers-SUMMARY.md`（7.2/10 修后可合 P0×1/P1×4）

## 1. 内容（作者落改，已在合并树复核通过全量测试）

- P0-1：删除提交期 `record_power_refused_at`（host.rs/ports.rs），越界提交不再写编年史/会话事件；新增「越界提交后 WSIM save→restore 成功」回归。
- P1-1：`v0_save.rs` `dec_powers` 走 `SimSystem::decode_state`（WBPW v2：含实体 `hunger_q/warmth_q`）；`SystemDecoders` 表自动承接。
- P1-2：删 T6b 内联 `record_power_chronicle`/重复 drain，交 T4 `ChronicleBridge` 单写（PowerUsed/PowerRefused 各 1 条）。
- P1-3：`new_from_bundle_with`/`restore_from_loaded` 安装内容注册表（`from_content_bundle`/`install_power_registry`）。
- P1-4：`mark_fire` 提 `pub` 并在外部火源/读档处调用（与 t56 `fire_scan_rev`、content-balance `burning` 集合并存）。
- `MAX_POWER_RADIUS` 64；`RealDriver` 神力映射与 `powers_real_driver` 测试；`v0_slice` 19/19、PowerUsed=6、PowerRefused=2（作者实测）。

## 2. 门禁（6ce60fb）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0**（`tmp/recovery/train-w3-clippy-t6b.log`） |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：**2550 passed / 0 failed / 16 ignored**（92 suites；`tmp/recovery/train-w3-test-t6b.log`；1627c4d 2531 → 2550 = +19） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0**（`train-w3-deps-t6b.log`） |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0**（`train-w3-unsafe-t6b.log`） |

## 3. 推送与 tag

- `workspace/scripts/push_game_github.sh --tags`：`1627c4d..6ce60fb HEAD -> main`、`[new tag] impl-v0-T6b-powers-v1`，exit 0。
- `ls-remote` 核对：`refs/heads/main` = `6ce60fb3c865d9babf50c61ed2009653282a041d` = tag → MATCH。

## 4. 清理

- worktree `game-worktrees/v0-T6b-powers-fix` 已移除（干净）；分支 `feat/v0-T6b-powers-fix` 已 `branch -D`（was `67f4241`）。源分支 `feat/v0-T6b-powers @1887390` 保留待批清理。

## 5. 遗留（追踪）

- `v0_slice.ron` `heal@104 radius 6` 仍被拒（T7 审校 P1-4，`PowerRefused=2` 含此条）；P2×9 见审校摘要。
- `PowerState`/`WBPW` 不含撤销栈 `history`（读档后 Undo 历史清空）——t56/t2 已记录。
- 截图/soak 金值重录仍按 app-stack 报告 §4 执行。

## 6. 回滚

- `git -C game revert -m 1 6ce60fb`；本地锚点 `1627c4d`。
