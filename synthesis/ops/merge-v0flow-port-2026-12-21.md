# 合并报告 · `feat/v0flow-port-2`（v0_flow 八步闭环 RuntimeScriptExecutor 移植到 main + 神力单空间 id 映射）

- 日期：2026-12-21（train-driver-wave4 续 / Wave-5）
- 分支：`feat/v0flow-port-2` @ `d656af6f1ff6a8e07c7f29af0c88c5c99311cd46`（`a76fa45` WIP 脚本 → `2a69089` 合 main → `a9f0068` RuntimeScriptExecutor + v0_flow/v0_smoke 命名脚本 + power_id_for 真映射 → `63c2595` 集成测试 + input_script 适配 → `d656af6` Agent Note；12 文件 +1364 −136）
- 合并提交：**`7da4d06b60cad55905434c1d525ee48d40ce57dd`**（`--no-ff`，零冲突；`git merge-tree` 树 `d6c39c73`）
- 前一个 main：`b1728a5`（`impl-verify-v0-fix-v1`）
- tag：`impl-v0flow-port-v1` → `7da4d06`
- 依据：`tmp/recovery/V0flow-port.md`（续作完成节）；旧分支 `feat/v0-flow-script @6dd51cc` 保留待批清理

## 1. 内容

- `crates/wb_app/src/session/script/runtime.rs`（新，640 行）：`RuntimeScriptExecutor` —— 真实驱动 `AppSession` 跑脚本步骤（新游戏/生成/时间流动/观察者/编年史/神力面板/施放/存档/读档/继续/总览），`--screenshot-script v0_flow|v0_smoke` 走真运行时而非 `MockScriptExecutor`。
- `crates/wb_app/src/session/mod.rs`：`power_id_for` 改为运行时单空间映射（`PowerRegistry::runtime_id_by_name`/`builtin_id` + `lightning`/`earthquake` 旧 UI 别名归一），修复 UI `PowerId(2)`(fire) → 运行时 `PowerId(16)`、`rain` 等错配；单测 `t0_power_id_for_maps_to_runtime_single_space`。
- `crates/wb_app/src/lib.rs` / `main.rs` / `tour.rs` / `session/script/mod.rs`：`v0_flow`/`v0_smoke` 命名脚本预设、`--screenshot-script` 分发；`crates/wb_app/tests/scripts/{v0_flow.json,v0_smoke.json}`；`tests/v0_flow.rs` 2 集成测试 + `tests/input_script.rs` t08/t10/t14 适配；Agent Note `docs/agent-notes/implemented/testing/2026-12-21-v0-flow-script-port.md`。
- 作者实测：v0_flow 八步 **1..8 全 PASS**（45/45 步、13 张图、第 6 步 FIRE→PowerFact 运行时 `PowerId(16)` Used 烧格+回执；存读档恢复 tick=67 同 state_hash `b739b2a0`；双跑 15 项 sha256 全 SAME）；v0_smoke 双跑 SAME（15/15 步、4 图）。

## 2. 门禁（7da4d06）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0**（`tmp/recovery/train-w4-clippy-v0f.log`） |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：**2630 passed / 0 failed / 17 ignored**（97 suites；`train-w4-test-v0f.log`；b1728a5 2627 → +3：v0_flow 2 集成 + power_id_for 1 单测；`t0_v0_flow_eight_steps_headless_deterministic` / `t0_v0_smoke_named_script_writes_at_least_two_shots` ok） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0**（`train-w4-deps-v0f.log`） |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0**（`train-w4-unsafe-v0f.log`） |

## 3. 推送与 tag

- `workspace/scripts/push_game_github.sh --tags`：`b1728a5..7da4d06 HEAD -> main`、`[new tag] impl-v0flow-port-v1`，exit 0。
- `ls-remote` 核对：`refs/heads/main` = `7da4d06b60cad55905434c1d525ee48d40ce57dd` = tag → MATCH。

## 4. 清理

- worktree `game-worktrees/v0flow-port-2` 已 `remove --force`（干净）；分支 `feat/v0flow-port-2` 已 `branch -d`（was `d656af6`）。
- 旧 WIP `feat/v0flow-port @a76fa45`（worktree 干净）与 `feat/v0-flow-script @6dd51cc`、`fix/app-power-id`（无提交）待批清理；本分支已含 `power_id_for` 修复，`fix/app-power-id` 可废弃/不重复合。

## 5. 遗留（追踪）

- 脚本仅覆盖 headless 软件光栅路径（`realtime=false`）；Bevy 窗口交互不读 `v0_flow.json`、窗口输入未接 `InputRouter`（app-three 既有 P1）。
- `first_minute.json` 未纳入断言；`v0_smoke.json` 末帧 `wait frames 2` 在 1× 速度下未跨 tick（与旧分支同源）。
- `G.budget` P99 120ms、`G.perf_regress` 2 项回归真实性、`E.capture_compare`（待 shots-rebaseline 续作）、`F.app_soak`（待 soak-perf-fix）仍待裁决。

## 6. 回滚

- `git -C game revert -m 1 7da4d06`；本地锚点 `b1728a5`。
