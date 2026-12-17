# 合并列车汇总（merge-train-summary-46f4fda）

> 目的：补齐 `main-health-check-r1` 指出的台账/报告缺口；汇总 `f888a23`（i6-timeline）之后至本轮汇总时的 main 合并列车。
> 方式：只读核对 `git -C E:/新worldbox项目调查/game log`、各 `synthesis/ops/merge-*.md`、`game_merge_status.md`。每条合并的权威细节仍以对应 `merge-*.md` 为准。
> 汇总时间：2026-12-17 深夜（本地）；writes by state steward。

## 1. 合并列车（按 main first-parent 顺序）

| # | 合并 commit | 分支 | 分支 commit | 测试（`cargo test --workspace --locked`） | tag | 报告 | 备注 |
|---:|---|---|---|---|---|---|---|
| 1 | `01bcad4` | `fix/patrol-d-p0` | `9820324` | 1386 passed / 0 failed / 7 ignored（47 binaries，+14） | `fix-patrol-d-p0-v1` | `merge-fix-patrol-d-p0-2026-12-17.md` | patrol-D P0×2（headless 解析深度上限、wb_data pair_cache TOCTOU）+ P1 quick fixes |
| 2 | `1a8754d` | `feat/i6-seedshare-v2` | `4d22782` | 1414 passed / 0 failed / 7 ignored（47 binaries） | `impl-i6-seedshare-v2-v1` | `merge-i6-seedshare-v2-2026-12-17.md` | I-07 P0 SeedShare v2 参数卡 |
| 3 | `bef6e66` | `feat/i6-pipeline-roundtrip` | `c5e5230` | 1433 passed / 0 failed / 9 ignored（48 binaries） | `impl-i6-pipeline-roundtrip-v1` | `merge-i6-pipeline-roundtrip-2026-12-17.md` | gen→world→sim→save/load→replay→hash 全栈集成测试 + world/save 修复 |
| 4 | `096e541` | `feat/i6-wx` | `b8528cd` | 1471 passed / 0 failed / 10 ignored（48 binaries；wx 38+1 ignored） | `impl-i6-wx-v1` | `merge-i6-wx-2026-12-17.md` | wb_sim::wx 天气状态/单元/平流 + 14 类 Hazard FSM |
| 5 | `46f4fda` | `feat/content-batch2`（含 `i6-content` 全内容树 / `content-fix-lab`） | `3652d11` | 1478 passed / 0 failed / 10 ignored（50 binaries；content_pack 3 + registry_auras 4） | `impl-content-batch2-v1` / `impl-i6-content-v1` | `merge-i6-content-2026-12-17.md`（22:51 落盘） | 101 creatures / 163 concrete / 12 recipes / manifest；`content/` 150 文件入 main。**health check 指出的缺口已由该报告补齐**（报告名 `merge-i6-content-*.md`，内容对应 46f4fda） |
| 6 | `b574f0c` | `feat/i3-wbnet` | `93b575b` | 1577 passed / 0 failed / 10 ignored（52 binaries，+99） | `impl-i3-wbnet-v1` | `merge-i3-wbnet-2026-12-17.md` | wb_net 锁步命令编解码/主机排序/peer buffer/epoch/sync ring/RTO |
| 7 | `6e43b77` | `feat/m1-gen-spinup-preview` | （见 merge 报告） | 1652 passed / 0 failed / 10 ignored（52 binaries） | `impl-m1-gen-spinup-preview-v1` | `merge-m1-gen-spinup-preview-2026-12-17.md` | 增量 worldgen job（progress/stage snapshots/cancellable preview）+ headless gen-progress |
| 8 | `8b3d26e` | `feat/i5-atlas` | `89da934` | 1629 passed / 0 failed / 10 ignored（52 binaries） | `impl-i5-atlas-v1` | `merge-i5-atlas-2026-12-17.md` | wb_render::atlas（AtlasMeta/ArtDef/Animation/AnimDefPlayer/palette/icons） |
| 9 | `3d59423` | `feat/v0-slice-scenarios` | （见 merge 报告） | 1664 passed / 0 failed / 10 ignored（54 binaries） | `impl-v0-slice-scenarios-v1` | `merge-v0-slice-scenarios-2026-12-17.md` | V0 slice scenario files（v0_slice、first-minute）+ AssertionKind/assertion runner + wb_scenario_check bin |
| 10 | `53b5d43` | `feat/arch-sim-composition-root` | （见 merge 报告） | 1699 passed / 0 failed / 10 ignored（56 binaries） | `impl-arch-sim-composition-root-v1` | `merge-arch-sim-composition-root-2026-12-17.md` | wb_sim::Simulation composition root 实现 wb_api traits + shared SimDriver in wb_api |
> 合并前锚点：`f888a23`（i6-timeline，1372 passed / 0 failed / 7 ignored；`merge-i6-timeline-2026-12-17.md`）。
> 测试数链条：1372 → 1386（patrol-d +14）→ 1414 → 1433 → 1471 → 1478 → 1577 → 1629 → 1652（m1-gen） → 1664（v0-slice）→ 1699（arch-sim root）；与 `main-health-check-r1` 在 `46f4fda` 实测 1478/0/10 完全一致。

## 2. 报告覆盖核对

- 合并列车 1–9 均有独立 `merge-*.md` 报告与（除 `46f4fda` 双 tag 外）`impl-*-v1` / `fix-*-v1` tag；`46f4fda` 缺报告的 P1 已于 22:51 由 `merge-i6-content-2026-12-17.md` 补齐；#9 `3d59423` 报告已落盘；#10 `53b5d43` 报告已落盘（`merge-arch-sim-composition-root-2026-12-17.md`）。
- 所有已合分支在 main 可定位（见 `main-health-check-r1` §4 抽样 15 个全命中）。
- 提醒：`game/docs/` 内报告测试数为各自分支时刻快照；main 最新口径以本表 + `game_merge_status.md` §0 为准。

## 3. 未合并/在飞（汇总时快照）

见 `game_merge_status.md` §2 与 `workspace/state/queue.md`「在飞与待派」；`main-health-check-r1` 时 `git branch --no-merged main` 21 个，随 `i5-atlas`、`m1-gen-spinup-preview` 合并及新 v0 分支创建动态变化，以 `git branch --no-merged main` 为准。
