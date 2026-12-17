# game 合并盘点表（game_merge_status）

> 盘点时间：2026-12-17（合并 `feat/i6-econ` 后）。仓库：`E:/新worldbox项目调查/game`（`main` = `68ad7c2`，已推送至 `inliver233/new-worldbox-game`）。
> 规则见 `synthesis/ops/game_merge_runbook.md`；每次合并报告见 `synthesis/ops/merge-<branch>-<date>.md`。
> 审校依据：`synthesis/qa/impl-review-*.md` 与 `-SUMMARY.md`；任务表：`workspace/state/impl_tasks.csv`。

## 0. 当前 main 与里程碑

| 项 | 值 |
|---|---|
| main HEAD | `68ad7c23e3112400e2a6de12580451c68b61dd2f`（`68ad7c2`，merge feat/i6-econ） |
| 上一 main（回滚锚点） | `d99793a1db62b77173bc3c13837ae4f1d98eb6cf`（`d99793a`，merge feat/i4-wbheadless） |
| 最近合并顺序 | `b210788`(toolchain) → `410b7f1`(i1-wbelem) → i3-wbpath `a7c7d46` → i4-wbsave `1736fc8` → i6-worldgen `85801d1` → i4-wbheadless `d99793a` → i6-econ `68ad7c2` |
| 已打 tag | `impl-i0`（唯一）。`impl-i1`/`impl-i2`/… 尚未打（I1 仍缺 i1-wbedit / i1-wbhash 等，见下） |
| 本次合并后门禁 | fmt 0 / clippy 0 / test --locked 0（631 passed / 1 ignored / 0 failed，37 个测试二进制） |
| 推送状态 | 已推送：`d99793a..68ad7c2 HEAD -> main` |

## 1. 未合并分支（可继续推进的候选池，共 12 个）

| 分支 / worktree | 最新 commit | 已合并 main? | 审校状态 | P1 状态 | 下一步所需动作 |
|---|---|---|---|---|---|
| `feat/i6-econ`（worktree 已删） | `814c5bf` → merge `68ad7c2` | ✅ 已合并（68ad7c2） | 有条件通过 8.5/10（P1×2 已修） | 已修并复验 | 无（已推送、worktree/branch 已清理） |
| `feat/i1-wbedit` / `i1-wbedit` | `ad0a891` | ❌ | **未审**（无 impl-review 文件） | — | 待派审校；worktree 干净 |
| `feat/i1-wbhash` / `i1-wbhash` | `c063d99` | ❌ | **未审**（无 impl-review 文件） | — | 待派审校；worktree 干净 |
| `feat/i2-wbdata` / `i2-wbdata` | `acef8b6`（merge main） | ❌ | 有条件通过 8.0/10（审校对象 `5c713d1`） | **未修**（P1×5；csv 标 fixing） | 等待修复（worktree 24 处未提交改动，修复进行中）→ 复核 → 提请主进程 |
| `feat/i2-wbmod` / `i2-wbmod` | `f16f1d5` | ❌ | **未审** | — | 待派审校；worktree 干净 |
| `feat/i3-wbai` / `i3-wbai` | `49e7f87` | ❌ | 有条件通过 8.1/10 | **未修**（P1-1 基准无 overflow-checks profile、P1-2 本地 derive_seed 未切 wb_core） | 等待修复/主进程裁决（含合并后 main profile 重测基准）；注意与 `wb_sim/src/lib.rs` 冲突（取并集） |
| `feat/i3-wbnarrative` / `i3-wbnarrative` | `3d7b3cf` | ❌ | 有条件通过 7.5/10 | **未修**（P1×4：LlmTaskKind 判别值、段21字段、ExternalInput、重试不扣预算） | 等待修复；worktree 干净 |
| `feat/i5-wbrender` / `i5-wbrender` | `cdc9501`（merge main） | ❌ | 有条件通过 8.3/10（审校对象 `fb3d3e9`） | **未修**（P1×2：SeasonTint 色偏、bevy 依赖位置/授予表） | 等待修复（worktree 脏：`Cargo.toml`、`wb_app/Cargo.toml` 改动中） |
| `feat/i6-audio` / `i6-audio` | `48dcf40` | ❌ | **未审** | — | 待派审校；worktree 干净 |
| `feat/i6-content` / `i6-content` | `0f4eb17` | ❌ | **未审** | — | 待派审校；worktree 干净 |
| `feat/i6-eco` / `i6-eco` | `db24436` | ❌ | **未审**（csv: dispatched） | — | 待审校回执；worktree 干净 |
| `feat/i6-life` / `i6-life` | `795c18b` | ❌ | 有条件通过 8.3/10 | **未修**（P1-1 非户主死亡触发继承、P1-2 LIFE_EVENT 评估上限 64 无游标） | 等待修复 + 回归测试；`wb_sim/src/lib.rs` 冲突取并集（保留 econ/life 导出） |
| `feat/i6-poli` / `i6-poli` | `5fd73ee` | ❌ | 有条件通过 8.5/10 | **未修**（P1-1 `cycle_war` 复活已结算战争；P1-2 合并后 profile 复测） | 等待修复 P1-1 + 回归测试；`wb_sim/src/lib.rs` 冲突取并集（保留 econ/poli 导出） |

统计（未合并 12）：**未审 6**（i1-wbedit、i1-wbhash、i2-wbmod、i6-audio、i6-content、i6-eco）＋ **待修 6**（i2-wbdata、i3-wbai、i3-wbnarrative、i5-wbrender、i6-life、i6-poli）。

## 2. 当前可提请主进程确认合并的候选

**暂无。** 条件 = 审校通过/复验通过（P0=0、P1 已修或有主进程认可的处理记录）且分支干净。逐项核验：

- 未审的 6 个分支不满足「审校通过」；
- 6 个审校「有条件通过」的分支均有未闭合 P1（life/poli/i3-wbai/narrative/wbrender/wbdata）；
- 本次 `feat/i6-econ` 已由主进程批准并合并（`68ad7c2`），已出池。

> 待办提示：`i6-life`、`i6-poli` 的 P1 为小改（约 3–5 行 + 2 条测试），修复回执到达后即可成为下一批候选；`i6-audio`/`i6-content`/`i6-eco`/`i1-wbedit`/`i1-wbhash`/`i2-wbmod` 需先派审校。

## 3. 已合并进 main 的分支（18 个，含 worktree 现状）

| 分支 | 最新 commit | 合并状态 | 审校状态 | worktree 现状 / 清理建议 |
|---|---|---|---|---|
| `fix/i0-contract` | `96c0a52` | ✅（已入 main 历史） | 有条件通过（P1×1） | 干净；已合并 → 可清理 |
| `fix/toolchain-docs` | `1b555aa` | ✅（main 历史 `b210788`） | **通过**（可快进） | 干净；已合并 → 可清理 |
| `feat/i1-wbapi` | `7550a77` | ✅ | 有条件通过 8.8（P1×2 已在 7550a77 修） | 干净；已合并 → 可清理 |
| `feat/i1-wbworld` | `d795002` | ✅ | **通过**（复验） | 干净；已合并 → 可清理 |
| `feat/i1-wbelem` | `43dca04` | ✅（`410b7f1`） | **通过**（复验） | 干净；已合并 → 可清理 |
| `feat/i3-wbsim` | `5988ad2` | ✅ | 有条件通过 8.4（P1×2 已在 5988ad2 修） | 干净；已合并 → 可清理 |
| `feat/i3-wbpath` | `e5deeba` | ✅（`a7c7d46`） | 有条件通过 7.6（v0.3 对齐修复 e5deeba） | 干净；已合并 → 可清理 |
| `feat/i4-wbsave` | `2ddd284` | ✅（`1736fc8`） | **通过**（复验 8.9） | 干净；已合并 → 可清理 |
| `feat/i4-wbheadless` | `51b1103` | ✅（`d99793a`） | 有条件通过 8.2（P1×4 已在 51b1103 修） | 干净；已合并 → 可清理 |
| `feat/i6-worldgen` | `572a37c` | ✅（`85801d1`） | 有条件通过（P1 复测已做 572a37c） | 干净；已合并 → 可清理 |
| `feat/i5-atlas` | `1736fc8`（= main 祖先） | ✅ | 无独立审校（占位/复用分支） | 干净；无独有提交 → 可弃用删除 |
| `feat/i6-pipeline-roundtrip` | `d99793a`（= 旧 main） | ✅ | 无独立审校（占位分支） | 干净；分支无独有提交 → 可弃用删除 |
| `feat/i6-baseline` | `d99793a`（= 旧 main） | ✅ | 无独立审校（占位分支） | 有未跟踪产物 `docs/benchmarks/` → **保留**或人工确认后清理 |
| `feat/i1-wbblake3` | `1736fc8`（= main 祖先） | ✅ 分支已入 main | 无独立审校 | **脏**：`wb_core/src/{hash.rs,lib.rs}` 改 + 新 `blake3.rs`（WIP）→ **保留** |
| `feat/i3-wbnet` | `b210788`（= main 历史） | ✅ 分支头已入 main | 无独立审校 | **脏**：`wb_net/**` 新 codec/examples/results（WIP）→ **保留** |
| `feat/i6-story` | `b210788`（= main 历史） | ✅ 分支头已入 main | 无独立审校 | **脏**：`wb_sim/src/story/` + lib.rs（WIP）→ **保留** |
| `feat/i6-timeline` | `1736fc8`（= main 祖先） | ✅ 分支头已入 main | 无独立审校 | **脏**：`wb_save/src/timeline/`（WIP）→ **保留** |
| `feat/i6-wx` | `5362bc0`（= main 历史） | ✅ 分支头已入 main | 无独立审校 | **脏**：`wb_sim/src/wx/` + lib.rs（WIP）→ **保留** |

> 注：`feat/i1-wbblake3`、`feat/i3-wbnet`、`feat/i6-story`、`feat/i6-timeline`、`feat/i6-wx` 的分支 ref 仍指向已入 main 的提交，但对应 worktree 内有**未提交 WIP**（正在进行的任务），不得删除；待其完成后由主进程提交/合并/清理。`i6-baseline` 的未跟踪目录为基准产物。

## 4. worktree 统计

- 现有 worktree：30 个（1 主仓库 + 29 个 `game-worktrees/*`；`i6-econ` 已移除）。
- 脏 worktree（8 个）：`i1-wbblake3`、`i2-wbdata`、`i3-wbnet`、`i5-wbrender`、`i6-baseline`、`i6-story`、`i6-timeline`、`i6-wx`。
- 干净 worktree（21 个）：其余（含主仓库 `game`）。

## 5. 合并顺序建议（供主进程参考，非裁决）

1. **优先修复类**：`feat/i6-poli`、`feat/i6-life`（P1 小改）→ 修复回执 + 复核后即可提请合并；随后 `feat/i3-wbai`、`feat/i3-wbnarrative`、`feat/i5-wbrender`、`feat/i2-wbdata`。
2. **审校补位**：`feat/i6-audio`、`feat/i6-content`、`feat/i6-eco`、`feat/i1-wbedit`、`feat/i1-wbhash`、`feat/i2-wbmod` 需先派审校子进程。
3. **lib.rs 冲突预告**：`i3-wbai`/`i6-life`/`i6-poli` 都会改 `crates/wb_sim/src/lib.rs`，按 runbook §4 取并集（保留 `econ` 及各自模块导出），合并后全量门禁。
4. **里程碑 tag**：`impl-i1` 需 wait `i1-wbedit`/`i1-wbhash` 等合入；`impl-i2` 需 `i2-wbdata`/`i2-wbmod`；`impl-i3` 需 `i3-wbai`/`i3-wbnarrative`/`i3-wbnet`(WIP)；由主进程指示后再打。

## 6. 只读检查命令备忘

```bash
cd "E:/新worldbox项目调查/game"
git worktree list
git branch --merged main
git branch --no-merged main
git log --oneline -15 main
for d in ../game-worktrees/*; do echo "--- $(basename "$d")"; git -C "$d" status --short | head -5; git -C "$d" log --oneline -1; done
```
