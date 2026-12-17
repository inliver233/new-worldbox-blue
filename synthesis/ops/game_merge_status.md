# game 合并盘点表（game_merge_status）

> 盘点时间：2026-12-17 深夜（本轮累计完成 13 个合并后；分支仍在并行推进，分支头以 `git log -1` 为准）。
> 仓库：`E:/新worldbox项目调查/game`（`main` = `f888a23`，已推送 `inliver233/new-worldbox-game`，远端核对一致）。
> 规则见 `synthesis/ops/game_merge_runbook.md`（含 U35/D35 强制推送与远端 hash 核对、`impl-<task>-v1` 检查点 tag、Cargo.toml repository 口径）；每条合并报告 `synthesis/ops/merge-<branch>-<date>.md`。

## 0. 当前 main 与里程碑

| 项 | 值 |
|---|---|
| main HEAD | `f888a23f166ed78c6e1eebcc2edf731df9b5a3c4`（`f888a23`，merge feat/i6-timeline） |
| 远端 main | `f888a23f166ed78c6e1eebcc2edf731df9b5a3c4` ✓ 一致 |
| 本轮合并顺序（13 个） | `5e37b6e` i2-wbdata → `7ccccd7` i1-wbblake3 → `4122a55` i5-wbrender → `ec15ce0` i3-wbnarrative → `5bc164b` i6-audio → `a74f142` i3-wbai → `4d45329` i6-story → `d422a0c` i1-wbedit → `3442e42` chore Cargo.toml URL → `899a1f5` i2-wbmod → `6164961` i6-poli → `d7f7d78` i1-wbhash → `f888a23` i6-timeline |
| 已打 tag | 里程碑 `impl-i0`；检查点 `impl-i2-wbdata-v1`、`impl-i1-wbblake3-v1`、`impl-i5-wbrender-v1`、`impl-i3-wbnarrative-v1`、`impl-i6-audio-v1`、`impl-i3-wbai-v1`、`impl-i6-story-v1`、`impl-i1-wbedit-v1`、`impl-i2-wbmod-v1`、`impl-i6-poli-v1`、`impl-i1-wbhash-v1`、`impl-i6-timeline-v1` |
| 最近门禁（f888a23） | fmt 0 / clippy 0 / test --locked 0：**1372 passed / 0 failed / 7 ignored**（47 个测试二进制）；wb_save lib 113+1 ignored、save_contract 10、doctest 3 |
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

早前已合并：`i6-econ`(68ad7c2)、`i6-life`(e557e4f)、`i4-wbheadless`(d99793a)、`i6-worldgen`(85801d1)、`i4-wbsave`(1736fc8)、`i3-wbpath`(a7c7d46)、`i1-wbelem`(410b7f1)、`i3-wbsim`、`fix-toolchain`、`i1-wbapi`、`i1-wbworld`、`fix/i0-contract` 等。

## 2. 未合并分支快照（12 个，2026-12-17 深夜；head 动态变化）

| 分支 | 当前 head（快照） | 状态 / 待办 |
|---|---|---|
| `feat/i6-eco` | `da48f27` | WIP 修复中（`i6-eco-fix` 待主进程通知） |
| `feat/i6-wx` | `6312a81` | 修复中（`i6-wx-fix` 待通知） |
| `feat/i3-wbnet` | `7d147ac` | 修复/审校中（`i3-wbnet-fix` 待通知） |
| `feat/i6-pipeline-roundtrip` | `03d6a00` | 审校/修复中，待通知 |
| `feat/i6-realdriver` | `f963a40` | 审校中，待通知 |
| `feat/i6-seedshare-v2` | `2e9a049` | 修复/审校中，待通知 |
| `feat/i5-atlas` | `6661e8a` | 修复中（`i5-atlas-fix` 待通知） |
| `feat/i6-perf-regress` | `943909c` | 审校中，待通知 |
| `feat/content-batch2` / `feat/content-fix-lab` | `4a60c5f` / `e691d3c` | 内容批次，审校/修复中 |
| `feat/i6-content` | `0f4eb17` | 内容包 batch1（与 content-batch2 关系待主进程确认） |
| `feat/i6-baseline` | `ba33787` | 基线文档（benches pending） |

其他在飞队列（主进程点名待通知）：`fix-patrol-d-p0`、`i6-pipeline-fix`、`content-batch2-fix` 等。

## 3. 待主进程裁决/注意

- **Cargo.toml repository 口径（已裁决并落地）**：正确值 `https://github.com/inliver233/new-worldbox-game.git`；已以 chore `3442e42` 提交推送；旧 `stash@{0}` 已 drop；此后若再出现其他值以该值为准覆盖并记录（runbook §0.7）。
- **i1-wbhash 合并后 open（主进程 M-14 裁决）**：`wb_api` 应 `pub use` 重导出 `wb_core::hash::HashCadence` 为 `wb_api::HashCadence`（后续小修）；`WBH2 旧回放显式拒绝`（NWRP v1 头无 hash 版本标签，旧 WBH1 回放报 `Diverge` 而非显式拒绝）；文档旧名/旧基准数据清理。详见 `merge-i1-wbhash-2026-12-17.md` §5/§8。
- 审校侧复验节：`i3-wbnarrative`、`i6-audio`、`i3-wbai`、`i6-story`、`i1-wbedit`、`i6-timeline` 的 `impl-review-*.md` 未见对应修复 commit 的复验追加节（以主进程 SendMessage 为准），建议补记。
- 里程碑 `impl-i1`（含 wbblake3/wbedit/wbhash/wbapi/wbworld/wbelem）与 `impl-i2`（wbdata/wbmod）分支已齐，可待主进程指示打里程碑 tag；`impl-i3` 还差 `i3-wbnet`。

## 4. 只读检查命令备忘

```bash
cd "E:/新worldbox项目调查/game"
git worktree list; git branch --merged main; git branch --no-merged main
git log --oneline -15 main; git tag -l; git status --short
```
