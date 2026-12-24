# 合并报告 · `fix/t2-audit-port`（T2 存档/恢复审校硬化：SystemDecoders 表 + 16G + highwater13/18D + 预分配钳制）

- 日期：2026-12-21（train-driver-wave3）
- 分支：`fix/t2-audit-port` @ `1f96360`（`1dfa82e` 移植 + `ac0b640`/`8a5e127`/`3d8d3fa` 三次 merge main（b6582b8、2cf6963）+ `6c13bdd` note + `1f96360` fmt；10 文件 +1465 −202）
- 合并提交：**`0816a42`**（`--no-ff`，零冲突）
- 前一个 main：`7bdd596`（`impl-v0-app-stack-v1`）
- tag：`impl-t2-audit-port-v1` → `0816a42`
- 依据：`tmp/recovery/T2-audit-port.md`

## 1. 内容

- `SystemDecoders` 可插拔解码表（8 内置；`register_system_decoder`；`restore_from_loaded[_unverified]_with`；保存期无解码器拒存；`powers` 表项走 `SimSystem::decode_state`，已自动承接 t56 移植的 WBPW v1）。
- 16G `SUB_16G_FAUNA` 写出/校验；`highwater13` 全量比对；16W 必需 + 有 Econ/Weather/Fauna 时 16B/16C/16G 必需；段 18/18D 必需；18D↔16F `world_hash`；`world_id`/`session_config`/尺寸校验；18B 严格 varint。
- 预分配钳制（`state_codec::Vec<T>::dec`、`decode_runtime`、16E count、`story/codec`、`fauna/snapshot` 等）；`Command`/`PowerOp` 走 wb_api 规范编码；`restore_session` 仅 `Unavailable` 回退 unverified。
- 新测试 `crates/wb_sim/tests/save_v0_hardening.rs`（11 项）+ `prealloc_clamp_tests` 3 项。

## 2. 门禁（0816a42）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0**（`tmp/recovery/train-w3-clippy-t2ap.log`） |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：**2498 passed / 0 failed / 16 ignored**（88 suites；`tmp/recovery/train-w3-test-t2ap.log`；7bdd596 2484 → 2498 = +14） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0**（`train-w3-deps-t2ap.log`） |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0**（`train-w3-unsafe-t2ap.log`） |

## 3. 推送与 tag

- `workspace/scripts/push_game_github.sh --tags`：`7bdd596..0816a42 HEAD -> main`、`[new tag] impl-t2-audit-port-v1`，exit 0。
- `ls-remote` 核对：`refs/heads/main` = `0816a4217dad7689934ec1e963b2e6c713b78da9` = tag → MATCH。

## 4. 清理

- worktree `game-worktrees/t2-audit-port` 已移除；分支 `fix/t2-audit-port` 已 `branch -d`（was `1f96360`）。worktree 的 4 个 docs CRLF 未提交改动为行尾噪音。

## 5. 遗留（追踪）

- 与 `feat/v0-T6b-powers-fix` 的重叠：T6b 分支已先吸收 t56 审计修复（`00af287`），合 T6b 时以其完整实现为准并保留 SystemDecoders 表（`powers` 表项走 `decode_state` 自动承接 T6b 的 WBPW）。
- `feat/robustness-tests` 与本次 snapshot/state_codec 钳制重叠：后合者取更严格者（snapshot `MAX_DIM=2048` 等）。

## 6. 回滚

- `git -C game revert -m 1 0816a42`；本地锚点 `7bdd596`。
