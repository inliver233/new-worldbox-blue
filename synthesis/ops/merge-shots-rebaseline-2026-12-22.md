# 合并报告 · `feat/shots-rebaseline-2`（HUD `world_clock` 单一 `display_phase`，D54 DR-3 + 单测更新）

- 日期：2026-12-22（train-driver-wave5；Wave-5 合并列车）
- 分支：`feat/shots-rebaseline-2` @ `8ae3395`（`8ae3395` fix(app) → `8782a17` 合 main；与 main 差异 1 文件 `crates/wb_app/src/ui/mod.rs` +20 −8）
- 合并提交：**`d9c08d6a24c5308fee80efdd6905c6892dd1ff8f`**（`--no-ff`，零冲突：`git merge-tree` 树 `5f1ca468`，`ort` 自动合并 ui/mod.rs，与 onboarding-port-2 的 ui/mod.rs 改动为并集）
- 前一个 main：`7fad606`（`impl-onboarding-port-v1`）
- tag：`impl-shots-rebaseline-v1`（annotated，`50257b2` → `d9c08d6`）

## 1. 内容

- `crates/wb_app/src/ui/mod.rs` `world_clock(tick)`：时:分由 `wb_render::display_phase(tick)` 派生（`(tick % DAY_TICKS) / DAY_TICKS + DISPLAY_PHASE_OFFSET`，偏移 0.30 → tick 0 读 07:12），`minute_total = round(phase × 1440) mod 1440`，与光照 `daynight::lighting_for` 同源（D54 DR-3：全仓不再有第二个 `tick % 240` 小时计算）。
- 单测 `t0_ui_frame_hit_test_and_world_clock` 更新：tick 0/240 → 07:12；tick 12 → 08:24；新增代表 tick 30/78/110/170 → 10:12 / 15:00 / 18:12 / 00:12（与光照相位一致）。
- 明确不含：该分支的 10 张截图尚未提交入仓，本合并**只含代码+单测**（见遗留）。

## 2. 门禁（d9c08d6，main）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0**（`train-w5-fmt-shots2.log`） |
| G2 | `cargo clippy -j 2 --workspace --all-targets --locked -- -D warnings` | **exit 0**（`train-w5-clippy-shots2.log`） |
| G3 | `cargo test -j 2 --workspace --locked --no-fail-fast` | **exit 0**：**2648 passed / 0 failed / 17 ignored**（98 suites；`train-w5-test-shots2.log`；与 7fad606 同数：本合并仅改既有单测期望，不增删测试；`ui::tests::t0_ui_frame_hit_test_and_world_clock` ok） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0**（`train-w5-deps-shots2.log`） |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0**（`train-w5-unsafe-shots2.log`） |

## 3. 推送与 tag

- `workspace/scripts/push_game_github.sh`：`7fad606..d9c08d6 HEAD -> main`，exit 0；`git push --tags`：`[new tag] impl-shots-rebaseline-v1`。
- `ls-remote` 核对：`refs/heads/main` = `d9c08d6a24c5308fee80efdd6905c6892dd1ff8f` = `impl-shots-rebaseline-v1^{}` → MATCH。

## 4. 清理

- worktree `game-worktrees/shots-rebaseline-2` 已 `remove`；分支 `feat/shots-rebaseline-2` 已 `branch -d`。
- 旧分支 `feat/shots-rebaseline @6ce60fb`（被 -2 取代）待批清理。

## 5. 遗留（追踪）

- **10 张截图重录未提交**：由后续子进程 `shots-rebaseline-3` 继续（录制输出见 `tmp/recovery/shots-rebaseline-2-logs/run_default_1/` 仅本地日志，不入仓）。
- 既有截图基线（含 toast 位置/默认引导卡可见）待 shots-rebaseline-3 与 `verify_v0` 的 `E.capture_compare` 统一更新。
- `E:\rust\target-shots-rebaseline-2` 保留未删。

## 6. 回滚

- `git -C game revert -m 1 d9c08d6`；本地锚点 `7fad606`。
