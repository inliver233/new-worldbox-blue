# game 合并盘点表（game_merge_status）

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
