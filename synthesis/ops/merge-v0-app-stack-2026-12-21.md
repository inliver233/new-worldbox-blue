# 合并报告 · `feat/v0-app-stack`（wb_app 多分支合成「app 栈」集成分支）

- 日期：2026-12-21（train-driver-wave3）
- 分支：`feat/v0-app-stack` @ `3c833cc`（基于 main `ecfd0ba`，已同步 T3/T4 r2 + verify_v0 校准 + perf-regress port；含 app-three-r1、T8d、cjk-font-render、daynight-tint、app-soak、shots-baseline-v0、app-menu-v0 旧 tip、app-three 资产绑定）
- 合并提交：**`7bdd596`**（`--no-ff`，4 文件冲突手工解，以 app-stack 为底 + main 侧保留）
- 前一个 main：`2cf6963`（`impl-t56-audit-fixes-v1`）
- tag：`impl-v0-app-stack-v1` → `7bdd596`
- 依据：`tmp/recovery/INTEG-app-stack.md`（wb_app 167 passed / wb_render 190 / wb_sim 457；fmt/clippy/deps PASS；v0 截图 10/10 双跑 sha256 一致）

## 1. 冲突与解（主侧增量 = hardening-r3 的 D-36）

| 文件 | 解 |
|---|---|
| `crates/wb_app/src/app_shell.rs` | 取 app-stack（invariant 注释行保留分支侧；main 无功能增量） |
| `crates/wb_app/src/headless.rs` | 取 app-stack（`render_world_rt(..., art, ...)` + invariant let-else） |
| `crates/wb_app/src/main.rs` | 取 app-stack（`SceneKey.weather_epoch`、`sprite_light(&scene.lighting)`、invariant let-else） |
| `crates/wb_app/src/session/mod.rs` | 以 app-stack 新 API（`WbsvCodec::decode` + `SimSession::restore_from_loaded_unverified`）为底，保留 D-36：`MAX_APP_RESTORE_TICKS=1_000_000`、`MAX_SAVE_FILE_BYTES=300 MiB`、`read_save_bytes_checked`、`check_restore_tick_bound`（`WbsvCodec::peek` 读 `meta.tick` 越界即拒）；挂在 `LoadJob::restore_from_bytes`、`AppSession::restore_from_bytes`、`AppSession::restore_from_file`；hardening-r3 的 `crafted_save` 测试按新 API 重写（`TickOverrideSource` 覆写段 5 clock tick：1e12 / 上限+1 拒绝、上限含等号接受、tick 0 往返） |

## 2. 门禁（7bdd596）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0**（`tmp/recovery/train-w3-clippy-appstack.log`） |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：**2484 passed / 0 failed / 16 ignored**（87 suites；`tmp/recovery/train-w3-test-appstack.log`） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0**（`train-w3-deps-appstack.log`） |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0**（`train-w3-unsafe-appstack.log`） |

wb_app：lib 141（+D-36 重写测试）/ cjk_font 7 / input_script 15 / save_roundtrip 1 / soak_cli 4 全 passed。

## 3. 推送与 tag

- `workspace/scripts/push_game_github.sh --tags`：`2cf6963..7bdd596 HEAD -> main`、`[new tag] impl-v0-app-stack-v1`，exit 0。
- `ls-remote` 核对：`refs/heads/main` = `7bdd5966e114988c7cc5032667a61133c93e0e4d` = tag → MATCH。

## 4. 清理

- worktree `game-worktrees/v0-app-stack`、分支 `feat/v0-app-stack` 保留（源分支已合，待批清理；`v0-app-three*`/`onboarding-v0-min` 等同批）。

## 5. 遗留（追踪，来自 INTEG-app-stack 报告 §4）

- `tests/screenshots/v0/*.png` 入仓基线为旧录制；`verify_v0` 阶段 E 像素金值需按新渲染重录（shifts：真实资产 + daynight 单 pass 光照 + 真实字宽 CJK）。
- `stats.state_hash` 口径变化（`SimSession::snapshot_state_hash().world_hash` 前 8B LE）→ 外部金值需重录。
- `feat/app-menu-v0 @585befb` 新 tip 未并入；`feat/onboarding-v0-min`、`feat/art-pack-swap` 随后分别并入（art-pack 7564bc5、onboarding 留下一波）；`life-names` 合入后观察器 NAME 已走 `resolve_name`。
- 观察器 `obs.name` 在 app-stack 基线为 `—`（`name_key==0`）已随 life-names（1627c4d）修正。

## 6. 回滚

- `git -C game revert -m 1 7bdd596`；本地锚点 `2cf6963`。
