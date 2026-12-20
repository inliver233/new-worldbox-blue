# Agent Note: V0 App 三合分支独立审校（feat/v0-app-three @ 738d719）

Status: implemented

## Problem

`feat/v0-app-three @ 738d719` 把 `feat/v0-10b-assets-bind @ 99c987f`（真实像素资产绑定）与 `feat/v0-14-input-script @ 6257bd1`（仅 app 路径）合到 main `4f5525d`（含 v0-12 HUD）并重录 26 张截图，是 V0 可玩画面（P03/P13/P18）的关键前置。合并前要回答四件事：① 冲突解法是否丢了 main 的 first-screen P0/P1 或 v0-10b/v0-14 功能，branch 落后的 5 个 main 提交（含 `f67303a` hardening-s-batch-1）是否与本分支依赖面冲突；② 截图/脚本化输入是否确定性、可复现；③ `assets/art`/`assets/ui`/字体 CJK 到底绑定了什么；④ 分支自报的测试数与门禁是否可信、默认 feature `bevy_view` 是否触犯主进程 D49 与 `LAY-DEP-03`。

## Decision

审校结论为**有条件通过（Conditional Pass），7.8/10，P0=0 / P1=3 / P2=12**，报告落盘 `synthesis/qa/impl-review-v0-app-three.md` 与 `-SUMMARY.md`。核心判定事实如下：

- **可合并性成立**：`git merge-tree --write-tree main feat/v0-app-three` 对 `f67303a` exit 0、零文本冲突；落后 5 提交均未触 `wb_app`/`Cargo.toml`/`Cargo.lock`（`wb_render::atlas::palette` 仅内部去 `expect`，`wb_sim::session` 为加法 API）。main 的 P0/P1 修复全部保留：`meta.highwater[0]`（`session/mod.rs:992-1000`）、默认 1024/Watershed（`lib.rs:159-160`）、速度 1/2/5/10、`Box<dyn UiBackend>`、DET、`wb_api::ui`，`check_deps_gate.sh` PASS。冲突按语义并集解决（`DrawOp::{Ring,Icon}`、`UiFrame::icon`、v0-12 `hud::build_world_hud` + v0-10b 真实图标、`--screenshot-script hud|screens|<file>` 双模）。
- **实测**：`cargo test -p wb_app --no-default-features --locked` 136 passed（120 lib + 15 `input_script` + 1 `save_roundtrip`）；`cargo check -p wb_app --all-targets --locked`（默认 `bevy_view`）exit 0 / 0 warning；headless 双跑 `v0_10` 9 图 sha256 逐字节一致且 `state_hash` 与提交 Bevy metrics 同值（512 `c43379f710bdb35d`、1024 `7c5ecece1a0875d3`、v0_12 `6fd747f838c2ffbd`）。
- **P1-1（合并前必改）**：`crates/wb_app/Cargo.toml:48 default = ["bevy_view"]`（继承 main `a074593`，本分支未改）→ `check_layering.mjs` 实测 `FAIL P0=1 / WARN=70`（`LAY-DEP-03`「wb_app 的 default feature 启用了 bevy（必须默认关闭）」）。按主进程 D49（`default` 必须为空、`bevy_view` 可选）改为 `default = []` 并同步注释/CI/可玩启动命令。
- **P1-2（追踪，不阻塞三合）**：v0-14 真实输入/脚本执行器未接 Bevy 宿主（Bevy 仍走 main `AppKey`/`ui::InputMap`；`--screenshot-script <file>` 只跑 headless `MockScriptExecutor` 出 JSONL；双套 `InputMap`/`PanelId`；示例脚本 `F` 键旧口径）；报告 §4.2 已诚实列明，合并后不得把 V0-14 记完成。
- **P1-3（D46 字体/CJK，继承 main）**：`ui/font.rs:391-415` `cjk_font_available()` 以 `assets/fonts/bitmap8.json` 存在为准，但 bitmap8 仅 ASCII+37 符号；`L` 键切中文后 `draw_text_atlas`（`ui/font.rs:530`）跳过非 ASCII，可玩构建中文 UI 会空白/错字；`assets/ui/atlas_ui.*`（39 个 `ui_icon_*`）零读取，HUD/菜单仍用 `assets/art` `art_icon16_*` 与 deprecated 的 `art/font.png`。
- **P2 要点**：报告 §5「01/02/03 字节一致」失实（仅 01 相同）；`v0_first_screen_metrics.json`/`v0_10_metrics.json` 性能字段被采集负载污染（gen_ms 10.7–11.5 s、fps 11–22，空闲 headless 0.38/1.79 s、tick 0.03–0.05 ms）；`--screenshot-script` 非法值静默不报错（`lib.rs:288-293`、`tour.rs:100-102`）；`input/mod.rs:27` 死链 `docs/V0_14_INPUT_SCRIPT_REPORT.md`；继承 `expect("checked")` 无 `// invariant:`（`main.rs:622/668`、`headless.rs:43`）；新 `#[allow]` 缺 `reason`；`cargo test` 留未跟踪 `saves/slot1.wbsv`；仓库外 exe 找不到 `assets/art` 静默回退；Bevy 双跑确定性无证据。

## Alternatives considered

### 把 D49（`default = []`）当作 main 遗留、不列入本分支 P1

`git diff main...feat/v0-app-three -- crates/wb_app/Cargo.toml` 为空，该默认值确系 main `a074593` 引入而非本三合新增，按「分支自身缺陷」口径可只记 P2；但主进程 D49 明确要求 default 为空、`bevy_view` 可选，且 `check_layering` 在当前分支树上实测 P0=1 FAIL，本分支合入后门禁照旧红、V0 可玩构建迁移命令也无人拍板，故仍列为合并前必改 P1-1，并注明继承来源，避免把责任错记到实现分支。

### 把 `assets/ui` 未接与 CJK 空白记为 P0/P1 阻塞合并

D46 要求 `assets/ui/atlas_ui.*` 为 UI 图标唯一权威、`assets/fonts/` 为字体唯一真源，本分支只接了 `assets/art`；但 ① 默认语言 `Lang::En` 的截图/可玩路径不受影响，② CJK 开关失真继承自 main（`4f5525d` 已有 `cjk_font_available`），③ 三合任务定位是 app-only 合并不扩功能，④ v0-10b/v0-14 审校已把字体/图标双源记为 open follow-up。因此把 CJK 记为 P1-3（可在合并前用判据修正或暂禁 `L` 低成本止血）、`assets/ui` 记为 P2-4，不把三合卡死在 D46 收口上。

### 把三条「直接合并在 f67303a 上重跑」作为审校前置

合并结果上的 `cargo test` 需要再把 bevy 与全 workspace 编一遍（审计机 20 核仍 ~7 分钟 + 大量磁盘），且 `f67303a` 对 wb_app 无 API 改动、`merge-tree` 已证零冲突；因此本次在分支树上完成实测，把「合并结果上重跑 wb_app 测试/截图与 layering」写进合并动作建议，而不是先合后审。

### 只做静态阅读，不跑测试/二进制定性

静态可确认冲突并集与 D49，但无法证明 136 测试真绿、`state_hash` 与提交 metrics 一致、headless 双跑逐字节一致，也无法实测 `--screenshot-script bogus` 静默通过；故实际编译（no-default 全测 + 默认 features check）、跑 headless 双跑与截图哈希比对，再回收 target。

## Consequences

- **收益**：给主进程一个可直接执行的合并判定——对 `f67303a` 零冲突、136 测试与默认 features 编译实测通过、headless 确定性可复现、main 修复未丢；同时把 D49 门禁红灯、CJK 开关失真、指标污染、报告失实与 CLI 校验回退逐条钉到文件行号，避免合并后才发现 `verify_all arch.layering` 仍 FAIL 或拿污染 metrics 当性能基线。
- **代价与已知上限**：未复跑 workspace 2,264 测试、clippy `-D warnings`、`screenshot_regression --ignored` 与 Bevy 实窗口重录（依赖报告）；未在合并到 `f67303a` 的树上编译（patrol-d-r2/hardening-s-batch-1 可能改 `state_hash`，须合并后重录）；审校中执行 `cargo test` 在分支工作树生成 `saves/slot1.wbsv`，已删除恢复干净。若后续把 D49 口径反转为「默认可玩开 `bevy_view`」，需先同步 `check_layering` LAY-DEP-03 与 `verify_all`，再重访本 Note 的 P1-1。
- **信号**：合并时若 `git merge` 出现非文本冲突（依赖面 API 变化）或合并结果 `wb_app` 测试红灯，说明 `4f5525d` 基线与 `f67303a` 之间存在未识别的语义漂移，须重新审校而非直接合。

## Verification

- 合并干跑：`git -C game merge-tree --write-tree main feat/v0-app-three` → exit 0（tree `75b0454a`）。
- 测试/编译：`CARGO_TARGET_DIR=E:\rust\target-review-app3 cargo test -p wb_app --no-default-features --locked` → 136 passed；`cargo check -p wb_app --all-targets --locked` → exit 0（0 warning）；`bash scripts/check_deps_gate.sh` → PASS。
- 门禁：`node workspace/scripts/check_layering.mjs --path <worktree> --json --no-baseline` → `p0=1`（`LAY-DEP-03`，`crates/wb_app/Cargo.toml:48`）、`warn=70`。
- 确定性：`wb_app --headless --seed 3271 --size 512 --style continent --ticks 30 --shot-set v0_10` 双跑 9 图 sha256 一致、`state_hash=c43379f710bdb35d`；`--headless --seed 3271 --ticks 30`（1024）`state_hash=7c5ecece1a0875d3`；`--headless --screenshot-script hud` `state_hash=6fd747f838c2ffbd`。
- 证据与清理：日志 `E:/rust/review-app3-logs/`；`E:\rust\target-review-app3` 已删除；分支工作树 `git status --porcelain` 空；报告 `synthesis/qa/impl-review-v0-app-three.md` 与 `-SUMMARY.md`。
