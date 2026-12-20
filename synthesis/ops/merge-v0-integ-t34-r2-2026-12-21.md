# 合并报告 · `feat/v0-integ-t34-r2`（V0-T3 content/bootstrap driver + V0-T4 chronicle producers 二次集成）

- 日期：2026-12-21（train-driver-wave2）
- 分支：`feat/v0-integ-t34-r2` @ `69238ee`（基于 main `d259265`；Merge `e293d15` + `07ce88e` / `7035dfe` / `a209300` / `ba334f7` / `69238ee`；23 文件 +3929/−106）
- 合并提交：**`db43093`**（`--no-ff`，零冲突）
- 前一个 main：`1eb7c13`（`impl-validate-content-port-v1`）
- tag：`impl-v0-integ-t34-r2-v1` → `db43093`
- 依据：`tmp/recovery/INTEG-t34-r2.md`（作者集成报告：冲突 5 文件 6 hunk 已解、B-P1-4 桥重播种、单次 PowerUsed/PowerRefused 发射、全量 2335 passed / 0 failed / 15 ignored；无独立审校——T3/T4 原分支审校见 `impl-review-v0-T3-T4-SUMMARY.md`，本分支为集成合并 + 新增 2 条回归测试）。

## 1. 内容

- **T3**：`SimSession::new_from_bundle` / `new_from_bundle_with`、`SimSessionDriver::{new_session_with_bundle, build_session_with_bundle}`、`BootstrapConfig::from_session_config`、`BootstrapContent::from_bundle`、`from_bootstrapped` 自动注册 `FaunaSystem`、`meta.content_hash/rule_hash` 来自 `ContentBundle`；`wb_headless/real_driver.rs` 消费 bundle。
- **T4**：`session/chronicle_bridge.rs`（960 行，`ChronicleBridge` 把 life/fauna/power/weather/hazard/world 生产者同步进 `StoryState.log` + `SimChronicle`）、`SimSession::sync_chronicle_producers` / `collect_chronicle_input` / `reseed_chronicle_bridge`；`SessionEvent::Chronicle`；`Tick` 末尾 `sync_chronicle_producers(tick, &applied_powers)`；`restore_replay` 末尾 `rebuild_chronicle_from_story`。
- **冲突解法（5 文件 6 hunk，见 INTEG-t34-r2.md §1）**：`systems.rs` 并集 `WeatherSystem::{from_parts, hazards_mut}`；`tick.rs` 以 main T6a 权威路径为底 + T4 `applied_powers` 留档（单次 `push_power_event`）；`host.rs` `restore_from_bytes = new + restore_replay`（带 T2 `next_auto_seq` 修复 + T4 重建）；`ports.rs` `restore_session` 取 main T2 真段恢复 + T3 `new_session_with_bundle`/`new_session`；`tests/bootstrap.rs` `system_count == 8`（含 fauna+powers）。
- **集成必改闭环**：B-P1-4 `ChronicleBridge::reseed` + `restore_from_loaded_inner` 恢复后重播种（防重放前事实重复入账）；`session_driver.rs` 适配 8 系统 + WBH2 语义；`chronicle_session.rs` `power_cmd` 用 `PARAM_USE_DEFAULT`。

## 2. 门禁（db43093）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0** |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：**2349 passed / 0 failed / 15 ignored**（83 suites；日志 `tmp/recovery/train-w2-test-t34r2.log`）；较上一合并 2322 → 2349（+27：T3/T4 集成新增 `chronicle_session` 14、`session_driver` 12、`bootstrap` 适配等） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0** |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0** |

作者侧日志 `tmp/recovery/integ-t34-r2-test.log` = 2335 passed / 82 suites（其运行时点；本次合并树仍解析到更高计数，无失败）。

## 3. 推送与 tag

- `bash workspace/scripts/push_game_github.sh --tags`：`1eb7c13..db43093 HEAD -> main`、`[new tag] impl-v0-integ-t34-r2-v1`，exit 0。
- `ls-remote` 核对：`refs/heads/main` = `db43093ce4dfbe47673828ccc1a735a9b1560a4a` = tag → MATCH。

## 4. 清理

- worktree `game-worktrees/v0-integ-t34-r2` 已移除（仅 CRLF 文档噪声）；分支 `feat/v0-integ-t34-r2` 已 `branch -d`（was `69238ee`）。

## 5. 遗留 / 后续集成注意

1. `SimSession::new` 仍 7 系统（无 fauna）；`from_bootstrapped` 8 系统。
2. `PowerSystem::encode_state` 仍空载荷（T4 集成期）；**T6b `WBPW`/`WBPS` 合入时须替换 `v0_save.rs` 的 `"powers"` 臂并复核 `reseed_chronicle_bridge`**。
3. **T6b 合并时须删 T6b 内联的 `record_power_chronicle`/`push_power_event` 改交 T4 `sync_chronicle_producers`，避免 `PowerUsed`/`PowerRefused` 双写**；`life-births` 合入时须删其 `bridge_life_events_to_story`（T4 `ChronicleBridge::sync_life` 取代）。
4. `LifeState.events`/`PoliWorld::events()` 只读不 drain 长跑增长（P2-7）。
5. `feat/v0-T7-port` 依赖本分支后 `restore_session` 可走真段（`session_driver`）；`feat/v0-T6b-powers` 合入后 8 系统并入 T3 bundle 路径。

## 6. 回滚

- `git -C game revert -m 1 db43093`；本地锚点 `1eb7c13`。
