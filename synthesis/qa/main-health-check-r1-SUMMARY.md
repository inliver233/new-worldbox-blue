# main-health-check-r1 — SUMMARY

- 任务：main 轻量健康巡检 r1（U39/U42），只读；报告：`synthesis/qa/main-health-check-r1.md`。
- main hash：起始 `096e541`（i6-wx），巡检中途并发推进至 **`46f4fda`**（merge feat/content-batch2，22:45:54）；两轮门禁均已跑。`git status` 两次均干净；无冲突标记/`.orig`/`.rej`；Cargo.lock 一致；worktree 40 行、未合并分支 21 个。
- 门禁（`46f4fda`，增量）：fmt exit 0 (6s)；clippy `-D warnings` exit 0 (6s，无 warning)；`cargo test --workspace --locked --no-fail-fast` exit 0 (92s)：**1478 passed / 0 failed / 10 ignored**（50 binaries）。冷构建 `096e541`：1471 passed / 0 failed / 10 ignored（229s）。无失败，无需归因合并。
- 冒烟：`wb_headless --help/list/version` exit 0，仅 `toy` 占位驱动（无 `--driver real/sim`，`feat/i6-realdriver` 未合）；`scenario toy_smoke` 512²/100t exit 0（data_hash `e5fc11f5…`，content_hash `adb5a19e…`，rule_hash `89241edf…`）；`bench default` exit 0（1024, 5000 rules/150 species, debug）。`wb_app --smoke` exit 0；wb_app 测试 6 passed（截图测试需 bevy_view/GPU 未跑）。`wb_data` 76 passed（含 `content_pack` 3：101 creatures 零错、`registry_auras` 4）；`content/` 已随 `46f4fda` 出现在 main（150 文件，`096e541` 时无）。`wb_render` 133+1 ignored、`wb_save` 115+1 ignored+10+3、`wb_sim` 371+4 ignored+1、`wb_headless` 54+33+16+2 ignored+1。`verify_all --fast --no-write` exit 0：PASS 25 / WARN 1 / SKIP 10 / FAIL 0；唯一 WARN 为 `arch.layering`（P0=0 WARN=65，unwrap=2 expect=18 hollow=14 dupTypes=26 oversized=76，loc=175062）。
- 跟踪核对：抽样 15 个已合并分支在 main 均可定位；cha 合并报告测试数链条自洽（1414→1433→1471=实测；46f4fda=1471+7=1478）。`game/docs/` 内报告为分支时刻历史快照。
- 健康度：**绿（核心门禁/冒烟全绿）/ 黄（台账跟踪滞后）**。
- Top 问题（无 P0）：P1 ① `game_merge_status.md` 停在 `f888a23`（漏 4 次合并，已合并分支仍列未合），`ARCH_HEALTH_PATROL_LEDGER.md` 停在 `1a8754d`；② `46f4fda` 缺 `merge-content-batch2-*.md` 报告；③ `wb_headless` 仍仅 ToyDriver，真实驱动冒烟不可用（U42 缺口）；④ 台账 open 阻塞项未闭（H-10 i5-atlas、H-11 unwrap/expect、H-14 CI）。P2：`01bcad4`/`9820324` 重复 patch 提交；已合并分支 worktree 未清理。
- 建议：补台账/合并报告；尽快合 `feat/i6-realdriver` 并加真实驱动 512²×100t 冒烟；视情况补 wb_app 无头验证；下一轮复核 H-10/H-11/H-14。
- 清理：临时输出目录已删，未改动 game main 工作区；仅写入本报告与 SUMMARY。
