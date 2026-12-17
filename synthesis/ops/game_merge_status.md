# game 合并盘点表（game_merge_status）

> 盘点时间：2026-12-17 晚（本轮完成 8 个合并后；分支仍在并行推进，分支头以 `git log -1` 为准）。
> 仓库：`E:/新worldbox项目调查/game`（`main` = `d422a0c`，已推送 `inliver233/new-worldbox-game`，远端核对一致）。
> 规则见 `synthesis/ops/game_merge_runbook.md`（含 U35/D35 强制推送与远端 hash 核对、`impl-<task>-v1` 检查点 tag）；每次合并报告 `synthesis/ops/merge-<branch>-<date>.md`。

## 0. 当前 main 与里程碑

| 项 | 值 |
|---|---|
| main HEAD | `3442e4299777c61fadaa6a8e4e9677cef49ceb3a`（`3442e42`，chore: Cargo.toml repository URL；其下为 `d422a0c` merge feat/i1-wbedit） |
| 上一 main | `d422a0cc6d2750db7ed2b2673801461c4ef0db57`（merge feat/i1-wbedit） |
| 远端 main | `3442e4299777c61fadaa6a8e4e9677cef49ceb3a` ✓ 一致 |
| 本轮合并顺序（8 个） | `5e37b6e` i2-wbdata → `7ccccd7` i1-wbblake3 → `4122a55` i5-wbrender → `ec15ce0` i3-wbnarrative → `5bc164b` i6-audio → `a74f142` i3-wbai → `4d45329` i6-story → `d422a0c` i1-wbedit |
| 本轮前 main | `e557e4f`（merge feat/i6-life）→ `d99793a` → `68ad7c2`(i6-econ) → `e557e4f`(i6-life) |
| 已打 tag | `impl-i0`（里程碑）；检查点 tags：`impl-i2-wbdata-v1`、`impl-i1-wbblake3-v1`、`impl-i5-wbrender-v1`、`impl-i3-wbnarrative-v1`、`impl-i3-wbai-v1`、`impl-i6-audio-v1`、`impl-i6-story-v1`、`impl-i1-wbedit-v1` |
| 最近门禁（d422a0c） | fmt 0 / clippy 0 / test --locked 0：**1155 passed / 0 failed / 5 ignored**（44 个测试二进制） |
| 推送状态 | 每次合并均已用 `workspace/scripts/push_game_github.sh --tags` 推送并 `git ls-remote` 核对远端 main = 本地 |

## 1. 本轮已合并分支（worktree 与分支均已清理）

| 分支 | 分支 commit | 合并 commit | 测试增量 | tag | 报告 |
|---|---|---|---|---|---|
| `feat/i2-wbdata` | `e2a95d6` | `5e37b6e` | wb_data 64+1 doctest；总 744 passed | `impl-i2-wbdata-v1` | `merge-i2-wbdata-2026-12-17.md` |
| `feat/i1-wbblake3` | `af70113` | `7ccccd7` | +15 passed（blake3 13+桥接 2）、+1 ignored；总 759 | `impl-i1-wbblake3-v1` | `merge-i1-wbblake3-2026-12-17.md` |
| `feat/i5-wbrender` | `cce7a1d` | `4122a55`（冲突：Cargo.lock 重生成 + TOOLCHAIN report 并集） | wb_render 94+1 doctest、wb_app 6；总 860 | `impl-i5-wbrender-v1` | `merge-i5-wbrender-2026-12-17.md` |
| `feat/i3-wbnarrative` | `f8c6981` | `ec15ce0` | wb_narrative 28+61=89；总 949 | `impl-i3-wbnarrative-v1` | `merge-i3-wbnarrative-2026-12-17.md` |
| `feat/i6-audio` | `1e0d138` | `5bc164b`（冲突：wb_render/lib.rs 取 i5 版+`pub mod audio;`；amend 修 fmt 顺序） | +39 passed、+1 ignored；总 988 | `impl-i6-audio-v1` | `merge-i6-audio-2026-12-17.md` |
| `feat/i3-wbai` | `b3c929d` | `a74f142`（冲突：wb_sim/lib.rs 并集 econ+life+ai） | ai 60；总 1048 | `impl-i3-wbai-v1` | `merge-i3-wbai-2026-12-17.md` |
| `feat/i6-story` | `284e506` | `4d45329`（wb_sim/lib.rs 自动并集） | story 60 +1 ignored；总 1108 | `impl-i6-story-v1` | `merge-i6-story-2026-12-17.md` |
| `feat/i1-wbedit` | `1fd8e95` | `d422a0c`（wb_world/lib.rs 自动并集） | edit 46；总 1155 | `impl-i1-wbedit-v1` | `merge-i1-wbedit-2026-12-17.md` |

早前已合并：`i6-econ`(68ad7c2)、`i6-life`(e557e4f)、`i4-wbheadless`(d99793a)、`i6-worldgen`(85801d1)、`i4-wbsave`(1736fc8)、`i3-wbpath`(a7c7d46)、`i1-wbelem`(410b7f1)、`i3-wbsim`、`fix-toolchain`、`i1-wbapi`、`i1-wbworld`、`fix/i0-contract` 等（分支 ref 仍在，worktree 多数保留，可按主进程指示清理）。

## 2. 未合并分支快照（15 个，2026-12-17 晚；branch head 动态变化）

| 分支 | 当前 head（快照） | 状态 / 待办 |
|---|---|---|
| `feat/i6-poli` | `46a0b23`（修复 commit；主进程称 `i6-poli-fix` 将另行通知） | 已修 P1-1/P1-2 + P2（待主进程批准合并） |
| `feat/i6-eco` | `6936fdf`（merge main） | 审校/修复推进中（主进程称 `i6-eco-fix` 将另行通知） |
| `feat/i6-wx` | `a8074d7` | 修复/审校推进中（`i6-wx-fix` 将另行通知） |
| `feat/i3-wbnet` | `7d147ac`（merge main） | 修复/审校推进中（`i3-wbnet-fix` 将另行通知） |
| `feat/i2-wbmod` | `1c89032`（merge main） | 适配 wb_data 后待复验；主进程通知后可合 |
| `feat/i1-wbhash` | `749a285`（去重 blake3 副本 → 用 wb_core::blake3） | 重做/审校推进中 |
| `feat/content-batch2` / `feat/content-fix-lab` | `e691d3c`（merge main） | 内容批次 2 + 修复，审校中 |
| `feat/i6-content` | `0f4eb17` | 内容包 batch1（与 content-batch2 关系待主进程确认） |
| `feat/i6-timeline` | `33815e5` | wb_save::timeline，审校中 |
| `feat/i5-atlas` | `6661e8a` | wb_render::atlas，审校中 |
| `feat/i6-realdriver` | `85b060b` | wb_headless RealDriver wiring，审校中 |
| `feat/i6-seedshare-v2` | `df3f7b5` | SeedShare v2，审校中 |
| `feat/i6-pipeline-roundtrip` | `6a2f4dd` | 16 测试；主进程称审校中，通过后另行通知，**暂不合并** |
| `feat/i6-baseline` | `ba33787` | 基线文档（benches pending） |
| `feat/i6-perf-regress` 等 | — | 在飞 worktree（非本轮队列） |

## 3. 待主进程裁决/注意

- **stray `Cargo.toml` 改动（已裁决，2026-12-17）**：主进程裁决提交该 URL 修正。已以 chore 提交 `3442e42`（`chore: fix Cargo.toml repository URL to new-worldbox-game`，`repository = "https://github.com/inliver233/new-worldbox-game.git"`）推送并核对远端 main = `3442e42`；旧 `stash@{0}` 已 drop。此后若再有子进程写入其他 repository 值，以 `new-worldbox-game.git` 为准覆盖并记录（见 runbook §0.7）。
- 当前 main 已前进为 `3442e42`（chore 提交，位于 `d422a0c` 之上）；工作区干净。
- 审校侧复验节：`i3-wbnarrative`、`i6-audio`、`i3-wbai`、`i6-story`、`i1-wbedit` 的 `impl-review-*.md` 均未见对应修复 commit 的复验追加节（以主进程 SendMessage 为准），建议补记。
- 里程碑 `impl-i1` 还差 `i1-wbhash`（重做中）；`impl-i2` 还差 `i2-wbmod`；`impl-i3` 还差 `i3-wbnet`。

## 4. 只读检查命令备忘

```bash
cd "E:/新worldbox项目调查/game"
git worktree list; git branch --merged main; git branch --no-merged main
git log --oneline -15 main; git tag -l
git status --short
```
