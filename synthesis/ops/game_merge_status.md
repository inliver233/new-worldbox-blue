# game 合并盘点表（game_merge_status）

> **2026-12-21 恢复轮刷新（r3，见文末 §5）**：`game` main 写时 = **`01bda43`**（2026-12-21 02:50 `merge(sim): V0-T2 SimSession real section save/restore + WBH2 world_hash (feat/v0-integ-t2)`）；截至写时自 `f67303a` 起新增已合 `9dc0e00`/`785dd4d`/`968c43b`/`cd4809f`/`e8ee520`/`01bda43`；`git branch --no-merged main` = **45**（03:14 实测）；**⚠ `01bda43` 合并后 `cargo test --workspace --locked` 写时 4 target/12 测试 FAIL（`E-SAVE-SIM-SYSTEM-UNKNOWN`，16E 解码缺 `powers` 臂）+ 工作区有 `crates/wb_sim/src/session/v0_save.rs` 未提交修复（+22/−2）**。**以下 §0–§4 为 2026-12-17/18 历史盘点（停在 `53b5d43`），最新状态以 §5 为准**；细分见 `synthesis/blueprint/V0_ACCEPTANCE_CHECKLIST.md` 顶部「r3 刷新」节与 `synthesis/ops/v0-closure-plan-2026-12-21.md`。

> 盘点时间：2026-12-17 深夜（本轮累计完成 22 个合并后；分支仍在并行推进，分支头与 main 以 `git log -1` 为准）。
> 仓库：`E:/新worldbox项目调查/game`（`main` = `53b5d43`，merge(arch): wb_sim::Simulation composition root implementing wb_api traits + shared SimDriver in wb_api + tests (feat/arch-sim-composition-root)；已推送 `inliver233/new-worldbox-game`——各 `merge-*.md` 记录 push 后 `ls-remote` 核对一致；本轮台账同步未操作远端）。
> 规则见 `synthesis/ops/game_merge_runbook.md`（含 U35/D35 强制推送与远端 hash 核对、`impl-<task>-v1` 检查点 tag、Cargo.toml repository 口径）；每条合并报告 `synthesis/ops/merge-<branch>-<date>.md`；合并列车汇总 `synthesis/ops/merge-train-summary-46f4fda.md`。
> 台账刷新（2026-12-18 深夜，state steward）：按 `main-health-check-r1` 建议把本表推进到 `53b5d43`（观测于 2026-12-17T23:23:34+08:00）；main 仍在快速推进，最新以 `git -C E:/新worldbox项目调查/game log --oneline -1` 为准。

## 0. 当前 main 与里程碑

| 项 | 值 |
|---|---|
| main HEAD | `53b5d43754561c4b5438702b663fefc77b55fdf3`（`53b5d43`，merge(arch): wb_sim::Simulation composition root implementing wb_api traits + shared SimDriver in wb_api + tests (feat/arch-sim-composition-root)；写时 2026-12-17T23:23:34+08:00） |
| 远端 main | 已推送（各 merge 报告记录 push + `ls-remote` 一致；本轮未重跑远端核对） |
| 本轮合并顺序（23 个） | `5e37b6e` i2-wbdata → `7ccccd7` i1-wbblake3 → `4122a55` i5-wbrender → `ec15ce0` i3-wbnarrative → `5bc164b` i6-audio → `a74f142` i3-wbai → `4d45329` i6-story → `d422a0c` i1-wbedit → `3442e42` chore Cargo.toml URL → `899a1f5` i2-wbmod → `6164961` i6-poli → `d7f7d78` i1-wbhash → `f888a23` i6-timeline → `01bcad4` patrol-D P0 fix → `1a8754d` i6-seedshare-v2 → `bef6e66` i6-pipeline-roundtrip → `096e541` i6-wx → `46f4fda` content-batch2(i6-content) → `b574f0c` i3-wbnet → `8b3d26e` i5-atlas → `6e43b77` m1-gen-spinup-preview → `3d59423` v0-slice-scenarios → `53b5d43` arch-sim-composition-root |
| 已打 tag | `fix-patrol-d-p0-v1`、`impl-arch-sim-composition-root-v1`、`impl-content-batch2-v1`、`impl-i0`、`impl-i1-wbblake3-v1`、`impl-i1-wbedit-v1`、`impl-i1-wbhash-v1`、`impl-i2-wbdata-v1`、`impl-i2-wbmod-v1`、`impl-i3-wbai-v1`、`impl-i3-wbnarrative-v1`、`impl-i3-wbnet-v1`、`impl-i5-atlas-v1`、`impl-i5-wbrender-v1`、`impl-i6-audio-v1`、`impl-i6-content-v1`、`impl-i6-pipeline-roundtrip-v1`、`impl-i6-poli-v1`、`impl-i6-seedshare-v2-v1`、`impl-i6-story-v1`、`impl-i6-timeline-v1`、`impl-i6-wx-v1`、`impl-m1-gen-spinup-preview-v1`、`impl-v0-slice-scenarios-v1` |
| 最近有报告门禁（53b5d43，merge-arch-sim-composition-root 报告） | fmt 0 / clippy 0 / test --locked 0：**1699 passed / 0 failed / 10 ignored**（56 个测试二进制）；链条 1372→1386→1414→1433→1471→1478→1577→1629→1652→1664→1699 |
| 最近健康巡检（46f4fda，main-health-check-r1） | fmt 0 / clippy 0 / test --locked 0：**1478 passed / 0 failed / 10 ignored**（50 binaries）；`wb_app --smoke` exit 0；`verify_all --fast` 0 FAIL；结论**绿（核心）/ 黄（台账）** |
| 8b3d26e（i5-atlas）/ 3d59423（v0-slice-scenarios） | i5-atlas 报告：1629 passed / 0 failed / 10 ignored（52 binaries，`merge-i5-atlas-2026-12-17.md`，tag `impl-i5-atlas-v1`）；m1-gen 报告：1652/0/10（`merge-m1-gen-spinup-preview-2026-12-17.md`，tag `impl-m1-gen-spinup-preview-v1`）；v0-slice-scenarios 报告/测试数待 merge runner 落盘 |
| 推送状态 | 每次均 `push_game_github.sh [--tags]` 推送并 `git ls-remote` 核对远端 main = 本地 |

## 1. 本轮新增合并（worktree 与分支均已清理；详见各报告）

| 分支 | 分支 commit | 合并 commit | 关键测试 | tag | 报告 |
|---|---|---|---|---|---|
| `feat/i2-wbdata` | `e2a95d6` | `5e37b6e` | wb_data 64+1；总 744 | `impl-i2-wbdata-v1` | `merge-i2-wbdata-2026-12-17.md` |
| `feat/i1-wbblake3` | `af70113` | `7ccccd7` | +15；总 759；bench 899.9/790.8 MiB/s | `impl-i1-wbblake3-v1` | `merge-i1-wbblake3-2026-12-17.md` |
| `feat/i5-wbrender` | `cce7a1d` | `4122a55` | wb_render 94+1、wb_app 6；总 860；截图 sha256 `38e4545b…62dfd` | `impl-i5-wbrender-v1` | `merge-i5-wbrender-2026-12-17.md` |
| `feat/i3-wbnarrative` | `f8c6981` | `ec15ce0` | 89；总 949 | `impl-i3-wbnarrative-v1` | `merge-i3-wbnarrative-2026-12-17.md` |
| `feat/i6-audio` | `1e0d138` | `5bc164b` | +39；总 988 | `impl-i6-audio-v1` | `merge-i6-audio-2026-12-17.md` |
| `feat/i3-wbai` | `b3c929d` | `a74f142` | ai 60；总 1048 | `impl-i3-wbai-v1` | `merge-i3-wbai-2026-12-17.md` |
| `feat/i6-story` | `284e506` | `4d45329` | story 60；总 1108 | `impl-i6-story-v1` | `merge-i6-story-2026-12-17.md` |
| `feat/i1-wbedit` | `1fd8e95` | `d422a0c` | edit 46；总 1155 | `impl-i1-wbedit-v1` | `merge-i1-wbedit-2026-12-17.md` |
| chore | — | `3442e42` | Cargo.toml repository → `new-worldbox-game.git`（主进程裁决） | — | 本表 §3 |
| `feat/i2-wbmod` | `1c89032` | `899a1f5` | wb_mod 73；总 1228 | `impl-i2-wbmod-v1` | `merge-i2-wbmod-2026-12-17.md` |
| `feat/i6-poli` | `46a0b23` | `6164961` | poli 48；总 1276；bench 469/金哈希 `0xd2a0f65683986e8c` | `impl-i6-poli-v1` | `merge-i6-poli-2026-12-17.md` |
| `feat/i1-wbhash` | `5285b25` | `d7f7d78` | +35；总 1311；WBH2 生效；bench 前缀 6b758a27/792139d3/0a0ac4dd/89c7585c | `impl-i1-wbhash-v1` | `merge-i1-wbhash-2026-12-17.md` |
| `feat/i6-timeline` | `87557f6` | `f888a23` | +61；总 1372；wb_save 113+1 ignored | `impl-i6-timeline-v1` | `merge-i6-timeline-2026-12-17.md` |
| `fix/patrol-d-p0` | `9820324` | `01bcad4` | +14；总 1386 passed / 0 failed / 7 ignored（47 binaries） | `fix-patrol-d-p0-v1` | `merge-fix-patrol-d-p0-2026-12-17.md` |
| `feat/i6-seedshare-v2` | `4d22782` | `1a8754d` | 总 1414 passed / 0 failed / 7 ignored（47 binaries） | `impl-i6-seedshare-v2-v1` | `merge-i6-seedshare-v2-2026-12-17.md` |
| `feat/i6-pipeline-roundtrip` | `c5e5230` | `bef6e66` | 总 1433 passed / 0 failed / 9 ignored（48 binaries） | `impl-i6-pipeline-roundtrip-v1` | `merge-i6-pipeline-roundtrip-2026-12-17.md` |
| `feat/i6-wx` | `b8528cd` | `096e541` | 总 1471 passed / 0 failed / 10 ignored（48 binaries）；wx 38+1 ignored | `impl-i6-wx-v1` | `merge-i6-wx-2026-12-17.md` |
| `feat/content-batch2`（含 i6-content 全内容树 / content-fix-lab） | `3652d11` | `46f4fda` | 总 1478 passed / 0 failed / 10 ignored（50 binaries）；content_pack 3 + registry_auras 4 | `impl-content-batch2-v1` / `impl-i6-content-v1` | `merge-i6-content-2026-12-17.md` |
| `feat/i3-wbnet` | `93b575b` | `b574f0c` | +99；总 1577 passed / 0 failed / 10 ignored（52 binaries） | `impl-i3-wbnet-v1` | `merge-i3-wbnet-2026-12-17.md` |
| `feat/i5-atlas` | `89da934` | `8b3d26e` | 合并报告待 merge runner 落盘（见 `merge-train-summary-46f4fda.md`） | 待打（`impl-i5-atlas-v1`） | 待补（汇总表登记） |
| `feat/v0-slice-scenarios` | 见 merge 报告 | `3d59423` | 见 merge 报告 / 待 health 复核 | `impl-v0-slice-scenarios-v1` | `merge-v0-slice-scenarios-2026-12-17.md`（或汇总表） |
| `feat/m1-gen-spinup-preview` | 见 merge 报告 | `6e43b77` | 见 merge 报告 / 待 health 复核 | `impl-m1-gen-spinup-preview-v1` | `merge-m1-gen-spinup-preview-2026-12-17.md`（或汇总表） |
| `feat/arch-sim-composition-root` | 见 merge 报告 | `53b5d43` | 见 merge 报告 / 待 health 复核 | `impl-arch-sim-composition-root-v1` | `merge-arch-sim-composition-root-2026-12-17.md`（或汇总表） |

早前已合并：`i6-econ`(68ad7c2)、`i6-life`(e557e4f)、`i4-wbheadless`(d99793a)、`i6-worldgen`(85801d1)、`i4-wbsave`(1736fc8)、`i3-wbpath`(a7c7d46)、`i1-wbelem`(410b7f1)、`i3-wbsim`、`fix-toolchain`、`i1-wbapi`、`i1-wbworld`、`fix/i0-contract` 等。

### 2. 未合并分支快照（24 个，2026-12-17 深夜；head 动态变化）

| 分支 | 当前 head（快照） | 状态 / 待办 |
|---|---|---|
| `feat/content-registry-addendum` | `c5ac439` | 在飞/待合（见 `workspace/state/queue.md` 与 `impl_tasks.csv`） |
| `feat/i0-verify-entry` | `a4889f6` | 在飞/待合（见 `workspace/state/queue.md` 与 `impl_tasks.csv`） |
| `feat/i3-m5-custody-jobs-build` | `256dbb5` | 在飞/待合（见 `workspace/state/queue.md` 与 `impl_tasks.csv`） |
| `feat/i5-first-screen` | `e41b7fb` | 在飞/待合（见 `workspace/state/queue.md` 与 `impl_tasks.csv`） |
| `feat/i6-audio-kira` | `88c5648` | 在飞/待合（见 `workspace/state/queue.md` 与 `impl_tasks.csv`） |
| `feat/i6-baseline` | `ba33787` | 在飞/待合（见 `workspace/state/queue.md` 与 `impl_tasks.csv`） |
| `feat/i6-eco` | `a4f65de` | 在飞/待合（见 `workspace/state/queue.md` 与 `impl_tasks.csv`） |
| `feat/i6-evo-observatory-p0` | `536bb49` | 在飞/待合（见 `workspace/state/queue.md` 与 `impl_tasks.csv`） |
| `feat/i6-perf-regress` | `036b4bd` | 在飞/待合（见 `workspace/state/queue.md` 与 `impl_tasks.csv`） |
| `feat/i6-powers-handlers` | `b65b427` | 在飞/待合（见 `workspace/state/queue.md` 与 `impl_tasks.csv`） |
| `feat/i6-real-assets-a1` | `9061d24` | 在飞/待合（见 `workspace/state/queue.md` 与 `impl_tasks.csv`） |
| `feat/i6-real-assets-a1-extra` | `01f73cb` | 在飞/待合（见 `workspace/state/queue.md` 与 `impl_tasks.csv`） |
| `feat/i6-realdriver` | `06f570d` | 在飞/待合（见 `workspace/state/queue.md` 与 `impl_tasks.csv`） |
| `feat/v0-01-wbapi-contracts` | `45353a2` | 在飞/待合（见 `workspace/state/queue.md` 与 `impl_tasks.csv`） |
| `feat/v0-03-save-roundtrip` | `45353a2` | 在飞/待合（见 `workspace/state/queue.md` 与 `impl_tasks.csv`） |
| `feat/v0-04-content-bundle` | `0ff9303` | 在飞/待合（见 `workspace/state/queue.md` 与 `impl_tasks.csv`） |
| `feat/v0-05-session-bootstrap` | `4efbb70` | 在飞/待合（见 `workspace/state/queue.md` 与 `impl_tasks.csv`） |
| `feat/v0-06-fauna-behavior` | `45d87ab` | 在飞/待合（见 `workspace/state/queue.md` 与 `impl_tasks.csv`） |
| `feat/v0-12-hud-panels` | `e41b7fb` | 在飞/待合（见 `workspace/state/queue.md` 与 `impl_tasks.csv`） |
| `feat/v0-14-input-script` | `6257bd1` | 在飞/待合（见 `workspace/state/queue.md` 与 `impl_tasks.csv`） |
| `feat/v0-17-chronicle-feed` | `78de5c3` | 在飞/待合（见 `workspace/state/queue.md` 与 `impl_tasks.csv`） |
| `feat/v0-18-soak-longrun` | `5c7db0e` | 在飞/待合（见 `workspace/state/queue.md` 与 `impl_tasks.csv`） |
| `fix/arch-passgrid-cell-fix` | `f9c6a06` | 在飞/待合（见 `workspace/state/queue.md` 与 `impl_tasks.csv`） |
| `fix/patrol-e-ci` | `4527786` | 在飞/待合（见 `workspace/state/queue.md` 与 `impl_tasks.csv`） |
- worktree 列表 40 行（含 main + 在飞 worktree；已合并分支 worktree 部分未清理，见 §3 P2）。
- 其他在飞队列：见 `workspace/state/queue.md`「在飞与待派」与 `impl_tasks.csv`。

## 3. 待主进程裁决/注意

- **Cargo.toml repository 口径（已裁决并落地）**：正确值 `https://github.com/inliver233/new-worldbox-game.git`；已 chore `3442e42` 落地（原未提交改动已随合并提交）。
- **i1-wbhash 合并后 open（主进程 M-14 裁决）**：`wb_api` 应 `pub use` 重导出 `wb_core::hash::HashCadence` 为 `wb_api::HashCadence`（后续小修）；`WBH2 旧回放显式拒绝`（NWRP v1 头无 hash 版本标签，旧 WBH1 回放报 `Diverge` 而非显式拒绝）；文档旧名/旧基准数据清理。详见 `merge-i1-wbhash-2026-12-17.md` §5/§8。
- **main-health-check-r1（46f4fda，绿核心/黄台账）遗留**：
  - 台账滞后（本表/ARCH_HEALTH_PATROL_LEDGER 停在旧 main）→ **本轮已刷新至 `8b3d26e`**；`46f4fda` 的报告缺口已由 `merge-i6-content-2026-12-17.md`（22:51 落盘）+ `merge-train-summary-46f4fda.md` 补齐。
  - `wb_headless` 仍仅 ToyDriver（`feat/i6-realdriver` @ `44a8742` 未合）→ 真实驱动 512²×100t 冒烟待合入；U42 可玩 build 的真实内核 CLI 验证仍缺。
  - 台账 open：H-11 生产 `unwrap/expect`（layering 报 unwrap=2/expect=18）仍 OPEN；H-14 CI 依赖门禁红对应 `fix/patrol-e-ci` @ `4527786` 仍未合；H-10（i5-atlas 分支冲突）已随 `8b3d26e` 合并 **FIXED**（待复验）。
  - P2：`01bcad4` 与 `9820324` 为重复 patch 提交（patrol-D P0 fix，历史整洁度）；`game/docs/` 内报告测试数为各自分支时刻快照，应以本表最新口径为准；已合并分支 worktree 部分未清理；`feat/i5-atlas` tag/报告待补。
- 审校侧复验节：`i3-wbnarrative`、`i6-audio`、`i3-wbai`、`i6-story`、`i1-wbedit`、`i6-timeline` 的 `impl-review-*.md` 未见对应修复 commit 的复验追加节（以主进程 SendMessage 为准），建议补记。
- 里程碑 `impl-i1` / `impl-i2` 分支已齐；`impl-i3` 已含 `i3-wbnet`，可待主进程指示打里程碑 tag。

## 4. 只读检查命令备忘

```bash
cd "E:/新worldbox项目调查/game"
git worktree list; git branch --merged main; git branch --no-merged main
git log --oneline -15 main; git tag -l; git status --short
```

---

## 5. 2026-12-21 恢复轮刷新（r3；写时 03:14 实测，main 高速推进以 `git log -1 main` 为准）

> 刷新子进程 `docs-checklist-r3`｜2026-12-21｜只读 git 查询 + 写本文档；未 git commit/push。**§0–§4 停在 2026-12-17 深夜 `53b5d43`，本节取代其「当前」状态**；节点/分支细分见 `synthesis/ops/v0-closure-plan-2026-12-21.md`（N01–N24）、`synthesis/ops/recovery-baseline-2026-12-21.md`、`synthesis/ops/branch-triage-2026-12-21.md`、`synthesis/blueprint/V0_ACCEPTANCE_CHECKLIST.md` 顶部「r3 刷新」节。

### 5.1 当前 main 与写时异常

| 项 | 值（2026-12-21 03:14 +0800 只读观测） |
|---|---|
| main HEAD | **`01bda43`**（`merge(sim): V0-T2 SimSession real section save/restore + WBH2 world_hash (feat/v0-integ-t2)`，2026-12-21 02:50:08 +0800，`--no-ff`，父 `e8ee520` + `29e2389`）；**无 tag、无合并报告、无 `TRAIN-wave1` 记录** |
| main 工作区 | **不干净**：`M crates/wb_sim/src/session/v0_save.rs`（+22/−2 未提交；`decode_sim_systems` 加 `"fauna"`/`"powers"` 解码臂 + `seed/size` 参数；写时 03:14 观测，属并行修复子进程，未计入已合） |
| ⚠ 合并后门禁红灯（写时） | `tmp/recovery/train-w1-test-t2.log`（02:59 落盘）显示 `cargo test --workspace --locked` **FAIL：4 个 target / 12 个测试失败**：`wb_headless --test session_codec_roundtrip`（2：`sim_session_encodes_and_restores_through_wbsv_codec`、`sim_session_1024_save_bytes_within_8_mib_through_wbsv_codec`）、`wb_sim --lib`（1：`session::v0_save::tests::restore_from_loaded_does_not_replay_command_log`）、`wb_sim --test save_v0_roundtrip`（8：`restore_from_loaded_matches_saved_state_without_replay`、`restore_repeatedly_is_idempotent_and_deterministic`、`crosscheck_mismatch_and_world_hash_tamper_are_rejected`、`save_load_continue_matches_continuous_run_with_commands`、`terrain_18a_18b_section_matches_terrain_plane_and_restores_world`、`corrupt_or_truncated_sections_are_rejected`、`save_load_continue_across_cadence_boundaries`、`large_1024_map_saves_within_8_mib`）、`wb_sim --test session_root`（1：`session_save_source_and_restore_via_loaded_session`）。根因：`01bda43:crates/wb_sim/src/session/v0_save.rs:547-590` 的 `decode_sim_systems` 仅 6 臂 `econ/life/poli/ai/story/weather`、`_ => Err(E-SAVE-SIM-SYSTEM-UNKNOWN)`，而 `e8ee520` 起 main 的 `SimSession` 已注册第 7 个 `PowerSystem` → 所有 `restore_session`/`restore_from_loaded` 报 `SaveError("E-SAVE-SIM-SYSTEM-UNKNOWN")`（T2 审校 P1-1「16E 解码硬编码 6 系统」在 T6a 合入后暴露）。`fix/t56-audit-fixes @ 4fd6e71`、`feat/v0-integ-t2-fix @ 7452b7f` 均未修 `v0_save.rs` 16E 解码臂。**处置建议**：主进程/merge runner 收下工作区未提交修复（或 `revert -m 1 01bda43`）后重跑全量测试并补合并报告/tag/推送 |
| `git branch --no-merged main` | **45**（03:14；02:38 为 34、02:47 为 43、03:03 为 44、03:14 为 45；动态） |
| `git worktree list` | 67 行（含 main + 在飞 + detached 审校/试玩树） |
| 最近 tag（12-21 新增） | `impl-i6-evo-observatory-p0-v1` → `9dc0e00`；`impl-fix-bevy-default-v1` → `785dd4d`；`impl-content-registry-addendum-v1` → `cd4809f`；`impl-v0-integ-t56-v1` → `e8ee520`；（`01bda43` 尚无 tag） |
| 推送 | 各合并报告记录 `env -u GH_TOKEN bash workspace/scripts/push_game_github.sh --tags` 已推（`785dd4d`/`cd4809f`/`e8ee520`）；`01bda43` 未推送核对（写时无报告） |
| 前序 main 锚点 | `f67303a`（12-18 04:16 hardening-s-batch-1，tag `impl-hardening-s-batch-1-v1`；`9933317` 12-18 03:43 patrol-d-r2 之后）；`ed70654`（12-18 04:05 patrol-d-r2 合并适配） |

### 5.2 2026-12-21 已合 main（自 `f67303a` 起，first-parent；新增 6 个提交 = 上表 5 行，`785dd4d`+`968c43b` 合为一行）

| # | 分支 | 分支 tip | 合并 commit | 时间 | 门禁/测试 | tag | 报告 | 备注 |
|---:|---|---|---|---|---|---|---|---|
| 1 | `feat/i6-evo-observatory-p0` | `44bfee2` | **`9dc0e00`** | 01:44:18 | fmt 0 / clippy 0 / test **2262 passed / 0 failed / 16 ignored**（77 组；含 observatory 39 + `observatory_content` 2）/ `full_stack --ignored` 2/0 / deps 0 / unsafe 0 / verify.mjs --only deps 0 / doc 0 / check 0 | `impl-i6-evo-observatory-p0-v1` | `merge-i6-evo-observatory-p0-2026-12-21.md` | 非 V0（+7,914 行，改 `wb_sim/src/lib.rs`）；D43 仅登记不扩展。**`verify_v0` 实测基线 = 本 commit**（`tmp/recovery/VERIFY-baseline.md`） |
| 2 | `fix/bevy-default-gate` | `201ecf5` + `15332f8` | **`785dd4d`**（D49）+ **`968c43b`**（agent note） | 02:12:13 / 02:24:23 | fmt 0 / clippy 0（不编 bevy）/ test **2262 passed / 0 failed / 15 ignored** / deps 0 / unsafe 0 | `impl-fix-bevy-default-v1` | `merge-fix-bevy-default-2026-12-21.md` | D49：`wb_app default=[]`、`bevy_view` opt-in、`build_playable.sh`；解 `LAY-DEP-03` P0 |
| 3 | `feat/content-registry-addendum` | `13b9df9`（`c5ac439`+`13b9df9`） | **`cd4809f`** | 02:26:23 | fmt 0 / clippy 0 / test **2263 passed / 0 failed / 15 ignored** / deps 0 / unsafe 0 | `impl-content-registry-addendum-v1` | `merge-content-registry-addendum-2026-12-21.md` | 非 V0（registry/jobs/buildings/物种/规则增补；`content_bundle` 计数 20/13；扩展域运行时接线延后 V1） |
| 4 | `feat/v0-integ-t56`（T5 fauna save view + T6a PowerRuntime borrow） | `0643417`（`5873c69` T6a + `0bbecbd` T5 + note） | **`e8ee520`** | 02:36:18 | fmt 0 / clippy 0 / test **2293 passed / 0 failed / 15 ignored**（+30）/ deps 0 / unsafe 0 | `impl-v0-integ-t56-v1` | `merge-v0-integ-t56-2026-12-21.md` | **V0 集成**：内置系统 6→7（`weather, ai, econ, life, poli, powers, story`）；`FaunaSystem` 自动注册待 N01/T3；`PowerSystem::encode_state/decode_state` 仍空实现；`PowerUsed/PowerRefused`/PowerState 入档/Undo/`drain_due_into` 留 T6/T2 收尾；`verify_v0` 未在 `e8ee520` 复跑 |
| 5 | `feat/v0-integ-t2`（T2 真实段存档 + WBH2） | `29e2389` | **`01bda43`** | 02:50:08 | **写时 FAIL：4 target / 12 测试失败**（`train-w1-test-t2.log` @02:59，见 §5.1）；76 组 1790 passed / 0 failed | **无** | **无** | **V0 集成**；段 5/6/7/8/11/14/16/18 + WBH2 `world_hash` + 不重放恢复；按审校 P1-1 预期在 T6a 后暴露 16E 解码缺 `powers` 臂；工作区已有未提交 `v0_save.rs` 修复 |

> 说明：`f67303a`（12-18 04:16 `merge(chore): hardening S batch 1`，tag `impl-hardening-s-batch-1-v1`，commit `455ef23`）已在 12-18 合入（`9933317` → `ed70654` → `f67303a`），为 12-18 收尾观测值；`9933317`（patrol-d-r2）与 `4f5525d`（passgrid）见 §0–§1 及 r2 清单。12-21 01:44 前另有 `ed70654`（`fix(sim): state_payload_meta reads v2 payload layout`，patrol-d-r2 合并适配）。

### 5.3 未合分支当前清单（`git -C game branch --no-merged main` 实测 **45** 条，写时 03:14；含 tips 与一句话去向）

> 来源：`git branch -v --no-merged main`（03:14）+ `synthesis/ops/branch-triage-2026-12-21.md`（处置建议：A 直接合 / B 修后合 / D 归档）+ `v0-closure-plan-2026-12-21.md`（N 节点）。tip 动态变化，以 `git` 实际为准；`feat/*` 列中 `738d719` 同指 `feat/v0-app-three`。

**A. V0 主线集成/在飞（N01–N16；未合，未计入已满足）**

| 分支 | tip（03:14） | 去向/节点 | 备注 |
|---|---|---|---|
| `feat/v0-integ-t34` | `8f6313b` | N01 T3+T4 并集（`INTEG-t34.md`；A-P1-1 WSIM v3、B-P1-1 裁 a、7 系统） | 待审合；合入后系统数 7→8（+fauna） |
| `feat/v0-T6b-powers` | `08c68c6` | N12 神力端到端（02:48 merge main `e8ee520`） | `PowerState` 入档/8 神力收敛/`RealDriver` 修正 |
| `feat/v0-T7-port` | `96a2af8` | N13 T7 真实场景收编（03:13 merge main；`review-t7port-test*.log`） | WIP 转正；`v0_slice` 19/19、`first-minute` 13/13 |
| `feat/v0-T7-real-scenario` | `cc9d50e` | N13 WIP 保全（旧脏树留档） | 蓝本；不单独合 |
| `feat/v0-T8d-app-bridge` | `260f236` | N14 T8d app 会话桥（`wip(app): session bridge onto SimSession/GameSession + entity_ext + TickClock/LocBundle`） | 待续 |
| `feat/v0-app-three`（=`feat/app-assets-wire`=`feat/art-pack-swap`=`feat/onboarding-v0-min`=`feat/v0-flow-script`） | `738d719` | N04 app 三合（v0-10b 资产绑定 + v0-14 输入/脚本 + v0-12 HUD；审校 7.8 有条件通过） | 六别名同指；佐 `i6-art-polish-r2` 之后合 |
| `feat/app-soak` | `e958fb0` | N15 `wb_app --soak <secs> [--soak-dual] --metrics`（`APP-soak.md`） | 已提交，未审合 |
| `feat/shots-baseline-v0` | `b8f2e08` | N16 `--screenshot-script v0` + `tests/screenshots/v0/` 10 张基线 PNG（`SHOTS-baseline-v0.md`） | 已提交，未审合；main 仍 0 张 |
| `feat/app-menu-v0` | `8450667` | app 主菜单 v0（新分支，02:30） | 待审 |
| `feat/daynight-tint` | `fb74a48` | N10 四时段 tint + 雨视觉（03:12 agent note；`DAYNIGHT-tint.md`） | 未合 |
| `feat/cjk-font-render` | `2fc8d2f` | N10 纯 Rust CJK 字形图集 | 未合 |
| `fix/content-balance-v0` | `3cc7ae8` | N10 fire/meteor 生命周期 + V0 神力参数（WIP） | 未合 |
| `fix/life-births` | `bd99430` | N09 生命平衡（觅食入粮 + 火种长辈/孕期 + 事件桥；`LIFE-births.md`） | 未合 |
| `fix/life-names` | `010f34b` | N09 确定性姓名（V0-P07 NAME） | 未合 |
| `fix/perf-spike` | `2b9dbc0` | N08 长跑尖峰（terrain cache scratch buffers + chunk-row stream fill） | 未合 |
| `fix/verify-v0-calibration` | `c643064` | N11 `verify_v0` 校准（E capture probing / F soak substitute / G perf gating） | 未合 |
| `fix/hardening-r3` | `d69d02e` | N05 D-36 restore tick bound / D-37 Drag clip / 生产 expect=0（03:07 agent note） | 未合 |
| `fix/t56-audit-fixes` | `4fd6e71` | T5/T6a 审校修复（Fauna snapshot 解码加固 + `host.rs` FaunaSystem 注册；**未含 16E 解码修复**） | 未合；worktree 有 `host.rs` 未提交 |
| `feat/v0-integ-t2-fix` | `7452b7f` | T2 rebase 到含 T5+T6a 的 main（02:39） | 已被 `01bda43` 合入取代（旧 `feat/v0-integ-t2` 已合并删） |
| `feat/ci-workflow` | `8926384` | CI 接入 fmt/clippy/test/deps/unsafe/`verify_v0` + 本地 runner（02:57） | 未合 |
| `feat/i6-perf-regress-port` | `55dedbe` | N06 perf regression harness + `thresholds.json` 移植（02:56） | 未合；原 `feat/i6-perf-regress @036b4bd` 同列 B 类 |

**B. V0 支撑分支（N06/N07；旧 V0 收尾；`branch-triage` 处置）**

| 分支 | tip | 去向 | 备注 |
|---|---|---|---|
| `feat/i6-perf-regress` | `036b4bd` | N06（B：修审校 P1×4 + rebase） | 未合 |
| `feat/i6-headless-validate-content` | `f0ad109` | N07（B：先独立审校 + rebase） | 未合 |
| `feat/validate-content-port` | `16f8242` | N07 移植（`PORT-validate-content.md`，未审） | 未合 |
| `feat/v0-08-slice-run` | `c9acc18` | D 归档（T7-port 蓝本；15 PASS/4 PENDING 实测在案） | 已被取代 |
| `feat/v0-10b-assets-bind` | `99c987f` | D 归档（已含于 `feat/v0-app-three`） | — |
| `feat/v0-14-input-script` | `6257bd1` | D 归档（已吸收进 `feat/v0-app-three`） | — |
| `feat/v0-16-verify-scaffold` | `e1e2367` | D 归档（main `bff651d` 升级版已合） | — |
| `feat/v0-T2-session-save` | `202fa68` | D 归档（已被 `feat/v0-integ-t2` → `01bda43` 取代） | — |
| `feat/v0-T3-content-bootstrap-driver` | `1cc7f9f` | D 归档（并入 `feat/v0-integ-t34`） | — |
| `feat/v0-T4-chronicle-producers` | `86c62de` | D 归档（并入 `feat/v0-integ-t34`） | — |

**C. 非 V0 收尾（D43 冻结：照常合入收尾后入 backlog/V1，不新派；`branch-triage-2026-12-21` 处置）**

| 分支 | tip | 处置 | 备注 |
|---|---|---|---|
| `feat/i6-art-polish-r2` | `099a732` | **A 直接合**（artqa 实测零冲突；N18 P1①；须在 `v0-app-three` 前） | 未合 |
| `feat/i3-m5-custody-jobs-build` | `35cec72` | **A**（rebase 解 `wb_sim/src/lib.rs` 单冲突后合） | 未合 |
| `chore/hardening-s-batch-2` | `f8c8c7d` | **B**（rebase 解 17 文件重叠 + 复跑门禁 + 补审校） | 未合 |
| `chore/hardening-s-batch-3` | `49ac7d8` | **B**（rebase 低冲突 + 复跑门禁 + 独立审校） | 未合 |
| `feat/i6-audio-kira` | `3510428` | **B**（rebase 解 Cargo.lock/main.rs/audio 冲突；V1 音频） | 未合 |
| `feat/i6-audio-assets-mvp` | `5551636` | **B**（无审校 + 二进制体量；V1） | 未合 |
| `feat/arch-ai-dsl-unify` | `66ef19a` | **B**（rebase + Q12 适配；V1 次批） | 未合 |
| `feat/i0-verify-entry` | `a4889f6` | **D 归档**（已被 main 吸收） | — |
| `feat/i6-baseline` | `ba33787` | **D 归档**（过时数字，被 thresholds 取代） | — |
| `feat/i6-realdriver` | `06f570d` | **D 归档**（被 T7-port 承接） | — |

> 计数核对：A 组 21 行（其中 `feat/v0-app-three` 1 行合并列出 5 个同指 `738d719` 的别名分支 `feat/app-assets-wire`/`feat/art-pack-swap`/`feat/onboarding-v0-min`/`feat/v0-flow-script`/`feat/v0-app-three` → 25 个分支）+ B 组 10 行（10 分支）+ C 组 10 行（10 分支）= **45 个分支**，与 `git -C game branch --no-merged main | wc -l` = 45 一致（全名单见 §5.4）。写时 03:14 后 main/分支仍在变（写时 03:14 `01bda43`）；以 `git` 实际为准。另：`feat/v0-integ-t2`、`fix/bevy-default-gate`、`feat/content-registry-addendum`、`feat/i6-evo-observatory-p0`、`feat/v0-integ-t56` 已合 main 并从分支列表删除。

### 5.4 只读检查命令与写时快照

```bash
cd "E:/新worldbox项目调查/game"
git log --first-parent --format='%h|%ci|%s' f67303a..main   # 12-21 已合：9dc0e00/785dd4d/968c43b/cd4809f/e8ee520/01bda43
git branch -v --no-merged main                               # 45 条（03:14）
git worktree list                                            # 67 行
git status --short                                           # M crates/wb_sim/src/session/v0_save.rs（未提交修复）
```

写时 03:14 `git branch --no-merged main` 全名单（45）：`chore/hardening-s-batch-2`、`chore/hardening-s-batch-3`、`feat/app-assets-wire`、`feat/app-menu-v0`、`feat/app-soak`、`feat/arch-ai-dsl-unify`、`feat/art-pack-swap`、`feat/ci-workflow`、`feat/cjk-font-render`、`feat/daynight-tint`、`feat/i0-verify-entry`、`feat/i3-m5-custody-jobs-build`、`feat/i6-art-polish-r2`、`feat/i6-audio-assets-mvp`、`feat/i6-audio-kira`、`feat/i6-baseline`、`feat/i6-headless-validate-content`、`feat/i6-perf-regress`、`feat/i6-perf-regress-port`、`feat/i6-realdriver`、`feat/onboarding-v0-min`、`feat/shots-baseline-v0`、`feat/v0-08-slice-run`、`feat/v0-10b-assets-bind`、`feat/v0-14-input-script`、`feat/v0-16-verify-scaffold`、`feat/v0-T2-session-save`、`feat/v0-T3-content-bootstrap-driver`、`feat/v0-T4-chronicle-producers`、`feat/v0-T6b-powers`、`feat/v0-T7-port`、`feat/v0-T7-real-scenario`、`feat/v0-T8d-app-bridge`、`feat/v0-app-three`、`feat/v0-flow-script`、`feat/v0-integ-t2-fix`、`feat/v0-integ-t34`、`feat/validate-content-port`、`fix/content-balance-v0`、`fix/hardening-r3`、`fix/life-births`、`fix/life-names`、`fix/perf-spike`、`fix/t56-audit-fixes`、`fix/verify-v0-calibration`。

### 5.5 写时风险/待办（交主进程 / merge runner / state steward）

1. **`01bda43` 红灯处置**：收下工作区 `v0_save.rs` 修复（16E 解码加 `fauna`/`powers` 臂）或 `revert -m 1 01bda43`；复跑 `cargo test --workspace --locked`（期望 ≥2293 passed / 0 failed）；补合并报告、tag、`TRAIN-wave1` 记录与推送核对。
2. **`e8ee520`（T5+T6a）后金值漂移**：内置系统 6→7、`state_hash`/`world_hash` 金值变化；`session_root`/`bootstrap` 等测试已适配（2293/0/15）；`verify_v0` 尚未在其上复跑；`T7/T9` 需重录。
3. **`verify_v0` 基线报告**：`tmp/recovery/VERIFY-baseline.md` @`9dc0e00`（`--skip-cargo` FAIL：PASS 4/FAIL 2/PENDING 11/SKIP 3；全量 PASS 7/FAIL 2/PENDING 11；A.test 2262/0/16）为本轮实测口径，`01bda43` 之后未复跑。
4. **§0–§4 旧内容**：`53b5d43` 时代的「未合并分支快照（24 个）」已过时（多数已合/归档），保留作历史留档；最新清单以 §5.3/§5.4 为准。
5. **未提交/未审分支**：`fix/t56-audit-fixes` 等 worktree 有未提交改动；`v0-T7-port`、`v0-T8d-app-bridge`、`daynight-tint`、`shots-baseline-v0` 等持续更新中；合并前须审校与全量门禁。
6. **本文档写入范围**：本任务唯一写入 = 本文（顶部提示 + §5）、`V0_ACCEPTANCE_CHECKLIST.md`（顶部 r3 节 + 变更记录 v3.0）、`V0_ACCEPTANCE_CHECKLIST-SUMMARY.md`、`tmp/recovery/DOCS-checklist-r3.md`；未 git commit/push。
