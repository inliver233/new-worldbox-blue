# 合并报告 · `fix/life-births`（生命平衡：家庭觅食、火种长辈/推定孕期、夹具户）

- 日期：2026-12-21（train-driver-wave3）
- 分支：`fix/life-births` @ `bd99430`（含 `tests/life_population.rs` 6 测与 Agent Note）
- 合并提交：**`bc0caf3`**（`--no-ff`，1 文件冲突：`session/systems.rs` use 段并集）
- 前一个 main：`7564bc5`（`impl-art-pack-swap-v1`）
- tag：`impl-life-births-v1` → `bc0caf3`
- 依据：`tmp/recovery/REVIEW-fixes-b.md`（7.5/10 有条件通过，P0=1/P1=2/P2=4）

## 1. 冲突与落改

| 项 | 处理 |
|---|---|
| `crates/wb_sim/src/session/systems.rs` | use 段并集（`state_codec` + `bootstrap::{INITIAL_HOUSEHOLD_FOOD, INITIAL_PREGNANCY_*}`） |
| P0-1 事件桥双写 | 删除 `tick.rs::bridge_life_events_to_story` 调用与函数、`history_event_from_life`、`LifeSystem.bridged_seq`/`set_bridged_seq`（结构体字段/构造/方法）；`LifeState.events → StoryState.log` 由 main T4 `ChronicleBridge::sync_life` 独占入账 |
| P1-1 codec | `crates/wb_sim/src/life/codec.rs` `LifeConfig` `Enc`/`Dec` 补 `forage_period`（`repro_period` 后）与 `enable_forage`（`enable_repro` 后），与 `hash_config` 顺序一致 |
| 长辈口径（P1-2） | `crates/wb_sim/tests/session_driver.rs` `adult_count == household_count*2 + elder_count`；`crates/wb_headless/src/real_driver.rs` bootstrap 测试 12 → 18（2 站×3 户×(2 成人+1 长辈)）+ `adult_count == humans` + `elder_count == household_count`；`tests/life_population.rs` 去未用 import |

## 2. 门禁（bc0caf3）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0**（`tmp/recovery/train-w3-clippy-lb.log`） |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：**2521 passed / 0 failed / 16 ignored**（91 suites；`tmp/recovery/train-w3-test-lb.log`） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0**（`train-w3-deps-lb.log`） |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0**（`train-w3-unsafe-lb.log`） |

定向：`life_population` 6、`chronicle_session` 14、`bootstrap` 24、`behaviors` 38、`session_root` 47、`session_driver` 12 全 passed。

## 3. 推送与 tag

- `workspace/scripts/push_game_github.sh --tags`：`7564bc5..bc0caf3 HEAD -> main`、`[new tag] impl-life-births-v1`，exit 0。
- `ls-remote` 核对：`refs/heads/main` = `bc0caf398591d604592dfbc1faa0b78b19728b1b` = tag → MATCH。

## 4. 清理

- worktree `game-worktrees/life-births` 已移除；分支 `fix/life-births` 已 `branch -D`（was `bd99430`）。

## 5. 遗留（追踪）

- P2：`step_forage` 借用 `SystemId::FAMILY`；觅食为占位产粮；`life.events` 无上限且每 tick 全量扫描；原「桥 16 类映射测试缺口」随桥删除不再适用。
- 金值：`Tests/screenshots`、`verify_v0` soak/统计的金值若受长辈人口（+1/户）与出生影响需重录（app-stack 报告 §4 同批）。

## 6. 回滚

- `git -C game revert -m 1 bc0caf3`；本地锚点 `7564bc5`。
