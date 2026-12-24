# 合并报告 · `feat/onboarding-port-2`（V0 最小引导 ONB-01..08/11/12 状态机 + toast 规则 + F1 帮助 + onboarding 脚本 + raster 非 ASCII 修复）

- 日期：2026-12-22（train-driver-wave5；Wave-5 合并列车）
- 分支：`feat/onboarding-port-2` @ `74dca6e57732bb2140c5a256a121d6430e25e5a0`（`5ca96e5` WIP 检查点 → `2295d90` 合 main → `c2b9782` 接线/状态机/toast/F1/帮助/tour/脚本 op → `54994c4` 集成测试 + onboard 别名 → `ae311af` 提示卡高度含 hint 行 → `c59da51` 合 main（7da4d06 v0flow-port-2，含 raster 非 ASCII FontAtlas 修复）→ `74dca6e` RuntimeScriptExecutor 处理 `ScriptCommand::Onboard`；24 文件 +3329 −82）
- 合并提交：**`7fad6069415013679dc5919f549937ebee4b4a7a`**（`--no-ff`，零冲突；`git merge-tree` 树 `5d070049`）
- 前一个 main：`7da4d06`（`impl-v0flow-port-v1`）
- tag：`impl-onboarding-port-v1`（annotated，`d2ee9ed` → `7fad606`）
- 依据：`tmp/recovery/ONBOARDING-port.md`（WIP 检查点，作者未回填最终门禁/报告）；截图产物 `tmp/recovery/onboarding-port2-shots/{zh,en}`（5 张 ×2）存在但作者未提交入仓；无 Agent Note 提交。

## 1. 内容

- `crates/wb_app/src/onboarding.rs`（新，917 行）：10 步状态机 ONB-01…08/11/12（`OnbStep::ALL`）、只读视图事件 `OnbEvent`、级联推进、`done_step/skip_step/skip_all/reopen`、`to_profile/from_profile/load_profile/save_profile` + `profile_path_for`（`<save_dir>/profile/onboarding.ron`）+ 5 条单测。
- `crates/wb_app/src/hud/onboarding.rs`（新）：左下非模态提示卡（真实字宽 `truncate_px`/`wrap_lines_px`、按钮命中登记）+ 单测；`crates/wb_app/src/hud/toast.rs`/`ui/toast.rs`：`push_keyed`（`kind:target` 去重 50 tick）、悬停暂停 + 离开顺延（上限 300 tick）、右下堆叠、高优先级鎏金竖条、空文案兜底 `ui.toast.empty` + 单测。
- `crates/wb_app/src/panels/help.rs`（新）：帮助面板（`PanelId::Help`）22 快捷键取 `InputMap::default_map()` 单一真源、教学状态、重开教学、V0 禁用原因；`crates/wb_api/src/ui.rs`：`UiAction::OnboardingDone/SkipStep/SkipAll/Reopen` + `PanelId::Help`。
- `crates/wb_app/src/app_shell.rs`（+362）、`state.rs`（`AppKey::F1/F9`）、`main.rs`/`headless.rs`/`lib.rs`/`tour.rs`（`build_onboarding_tour` 5 张）、`ui/i18n.rs`（+247 静态表）、`content/lang/{en,zh_cn}.ron`（各 +18 键）。
- `session/script/{mod,runner,runtime}.rs`：`ScriptStep::Onboard`/`ScriptCommand::Onboard`；`--screenshot-script onboarding` 预设（+ `onboard` 别名）；`RuntimeScriptExecutor` 把 Onboard 路由到 `AppRuntime::apply_action`。
- `crates/wb_app/src/raster.rs`：`draw_ui_text` —— 纯 ASCII 且有资产走资产 8×8 字体，含非 ASCII 走 `FontAtlas`（修复 `--lang zh` 有资产时中文空白回归）+ 单测 `t0_bake_ui_frame_with_art_keeps_non_ascii_text_via_font_atlas`。
- `crates/wb_app/tests/onboarding.rs`（新，577 行，6 条集成测试：事件顺序/持久化、跳过/重开不写世界、on/off state_hash 一致、toast 规则、脚本 onboard 解析+mock、headless 5 图确定性）。

## 2. 合前验证（worktree `E:\rust\target-onboarding-port-2`）

- `cargo test -p wb_app --locked --no-fail-fast`：**exit 0，199 passed / 0 failed / 0 ignored**（`tmp/recovery/train-w5-onboard-wbapp-test.log`；含 onboarding 集成 6/6 与 7 条 onboarding/hud/tour 单测）。

## 3. 门禁（7fad606，main）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0**（`train-w5-fmt-onboard.log`） |
| G2 | `cargo clippy -j 2 --workspace --all-targets --locked -- -D warnings` | **exit 0**（`train-w5-clippy-onboard.log`） |
| G3 | `cargo test -j 2 --workspace --locked --no-fail-fast` | **exit 0**：**2648 passed / 0 failed / 17 ignored**（98 suites；`train-w5-test-onboard.log`；7da4d06 2630 → +18：onboarding 集成 6 + onboarding/hud/tour/help/toast/script 等 12 单测） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0**（`train-w5-deps-onboard.log`） |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0**（`train-w5-unsafe-onboard.log`） |

- 注：首次 wb_sim worktree 测试因宿主机内存/页面文件压力（`os error 1455 页面文件太小`，多子进程并发编译）失败，非代码问题；随后 `-j 2` 复跑全绿。clippy 首次误写 `-j 2` 在 `--` 后触发 `-Z unstable-options`，改置于 `cargo clippy` 前正常。

## 4. 推送与 tag

- `workspace/scripts/push_game_github.sh`：`7da4d06..7fad606 HEAD -> main`，exit 0；`git push --tags`：`[new tag] impl-onboarding-port-v1`。
- `ls-remote` 核对：`refs/heads/main` = `7fad6069415013679dc5919f549937ebee4b4a7a` = `impl-onboarding-port-v1^{}` → MATCH。

## 5. 清理

- worktree `game-worktrees/onboarding-port-2` 已 `remove`；分支 `feat/onboarding-port-2` 已 `branch -d`。
- 旧 WIP `feat/onboarding-port @5ca96e5`、`feat/onboarding-v0-min @0feed98` 已被本分支取代，保留待批清理。

## 6. 遗留（追踪）

- 作者未提交 Agent Note；`tmp/recovery/ONBOARDING-port.md` 仍为 WIP 检查点版（门禁/截图节未回填），截图 `onboarding-port2-shots/{zh,en}` 未入仓。
- ONB-05/07/08 口径仍为「尝试即算」（T6b 后可收紧为 `Receipt::Applied` / `Fact::PowerUsed` / `Receipt::Undone`）。
- 既有截图基线（toast 位置/默认引导卡可见）需由 shots-rebaseline-3 重录。
- `E:\rust\target-onboarding-port-2` 保留未删（由主进程/后续清理）。

## 7. 回滚

- `git -C game revert -m 1 7fad606`；本地锚点 `7da4d06`。
