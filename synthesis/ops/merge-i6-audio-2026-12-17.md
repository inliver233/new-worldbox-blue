# 合并报告：feat/i6-audio → main（2026-12-17）

- 指令来源：主进程 SendMessage（`i6-audio` 修复完成：commit `1e0d138`，已 merge main `79070cd`；P1×2 闭合、P2×11 全闭合；测试 39 条；**依赖 `i5-wbrender` 已合入 main 后合并**，`crates/wb_render/src/lib.rs` 取 i5 版并加 `pub mod audio;`）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `ec15ce065d6d392a571eeb7ec6b9811a0eba54e8`（`ec15ce0`，merge feat/i3-wbnarrative） |
| 分支 commit（feat/i6-audio） | `1e0d138`（`fix(I6): close i6-audio review P1x2 + P2x11 (effects token bucket 12->24/s with UI/prio-5 exemptions & high-speed filter, bench steady-state lock, re-retire dedupe, reset clears cooldown, layer mute-keep, single stinger, CueDef.caption, AUD-T matrix); merge main`） |
| 合并提交（merge commit，--no-ff） | `5bc164b356e6871da6bd4a56f3854aafe8815f41`（`5bc164b`） |
| 合并后本地 main | `5bc164b356e6871da6bd4a56f3854aafe8815f41`（`5bc164b`） |
| 远端 main（`git ls-remote` 核对） | `5bc164b356e6871da6bd4a56f3854aafe8815f41` ✓ 一致 |
| tag | `impl-i6-audio-v1` → `5bc164b`（轻量 tag，已推送） |

合并提交信息：`merge(I6): wb_render::audio AudioDirector data model, buses/voices, cue tables, mood FSM, event mapping + review fixes (feat/i6-audio)`

## 2. 预检（pre-flight）

| 检查 | 结果 |
|---|---|
| main 在 main 分支且工作区干净（tracked） | ✓（合并前仅有一处非本次合并产生的 stray `Cargo.toml` 改动，见 §7） |
| `game-worktrees/i6-audio` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `1e0d138` |
| 审校结论 | 初评（`48dcf40`）：有条件通过，P0×0、P1×2、P2×11 级（`synthesis/qa/impl-review-i6-audio.md` / `-SUMMARY.md`）；修复提交 `1e0d138` 闭合 P1-1（effects 令牌桶 12→24/s，UI/prio-5 豁免 + high-speed filter）、P1-2（bench 稳态锁定）+ P2×11；主进程 SendMessage 确认。**备注**：盘上审校文件未见 1e0d138 复验追加节，以主进程指令记录为准。 |
| 预览冲突 | `git merge-tree --write-tree main feat/i6-audio`：1 处冲突 `crates/wb_render/src/lib.rs`（预期） |
| 主进程批准 | ✓ SendMessage 明文（「必须排在 i5-wbrender 合入 main 之后」——满足，main 已含 4122a55） |

## 3. 冲突与解决（`crates/wb_render/src/lib.rs`）

- main 侧（i5 重写后的 lib.rs）：完整模块表（vec/layer/camera/atlas/instance/tiles/palette/quality/lighting/anim/ui/shaders）+ 全量 `pub use` + 依赖边注释；分支侧（基于旧占位 lib.rs）：只有 `pub mod audio;` + 简短头注释。
- 解决方式（并集，以 i5 版为底）：
  1. 标题行合并为 `//! # wb_render — 《新世界盒》表现层渲染契约（I5：CPU 侧核心 + 着色器文本）+ 音频导演数据层（I6）`；
  2. 文档保留 i5 全部正文与快速示例，追加「音频（I6，任务 `i6-audio`）」段（四总线/24 声部/6 循环/6 音乐流/16+10+6+238 cue 表、纯数据零外部依赖、不进 world_hash、后端由 wb_app 接 bevy_kira_audio/kira、禁止依赖 `bevy_*`/`kira`）；
  3. 模块声明保留 i5 全部 13 个 `pub mod` + 追加 `pub mod audio;`（`cargo fmt` 自动调整字母序：anim/atlas/audio/camera/...）；
  4. 保留 i5 全部 `pub use` 与结尾 `use wb_api as _; use wb_core as _;`。
- 首次提交 `8c0b857` 后 `cargo fmt --check` 报 `pub mod audio;` 排序 diff → `cargo fmt --all` 后 `git commit --amend --no-edit`（**尚未推送，amend 安全**），最终合并提交 `5bc164b`。
- 变更统计：17 文件 / +10533 −3 左右（`crates/wb_render/src/audio/*` 12 文件、`crates/wb_render/src/lib.rs`、`results/audio_run{1..3}.txt`、`docs/I6_AUDIO_REPORT.md`）——未改 `Cargo.toml`/`Cargo.lock`。

## 4. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0**（amend 后） |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 2.31s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：44 个测试二进制合计 **988 passed / 0 failed / 3 ignored** |

- `wb_render`：**133 passed / 1 ignored**（lib）+ 1 doctest；较合并前 94 passed 新增 **39 passed + 1 ignored**，与「wb_audio 39 测试」一致。
- 较合并前（949 passed / 2 ignored）合计 +39 passed +1 ignored；无既有测试回归。ignored 3 项 = wb_data bench + wb_core `bench_blake3_throughput` + wb_render audio bench（`#[ignore]`）。

## 5. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`ec15ce0..5bc164b  HEAD -> main`、`* [new tag]  impl-i6-audio-v1 -> impl-i6-audio-v1`、`[push-game] 5bc164b -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `5bc164b356e6871da6bd4a56f3854aafe8815f41` ✓；远端 tags = `impl-i0`、`impl-i1-wbblake3-v1`、`impl-i2-wbdata-v1`、`impl-i3-wbnarrative-v1`、`impl-i5-wbrender-v1`、`impl-i6-audio-v1`。

## 6. 清理

- `git worktree remove ../game-worktrees/i6-audio` ✓；`git branch -d feat/i6-audio` ✓（was 1e0d138）；`git worktree prune` ✓。

## 7. 异常记录（未处理，请主进程裁决）

- 合并前再次出现**未提交的 `Cargo.toml` 改动**（`repository` 由 `new-worldbox-blue` 改为 `new-worldbox-game`，mtime 21:19:54）：非 merge runner 所为，第一次出现时（21:08）已 `git stash push` 为 `stash@{0}`（见 `merge-i5-wbrender-2026-12-17.md` §2），之后又被某并行进程重新写入。**未纳入合并提交**（合并提交中 `repository` 仍为 `new-worldbox-blue`），当前工作区仍有该 1 行未提交改动。请主进程决定：(a) 提交该 URL 修正（需一次额外 commit + 推送）；(b) `git checkout -- Cargo.toml` 丢弃；(c) 保留。`stash@{0}` 仍在（可 `git stash drop` 清理）。
- 审校侧：`impl-review-i6-audio*.md` 缺 `1e0d138` 复验追加节（建议补记）。

## 8. 回滚

- 已推送回退：`git -C game revert -m 1 5bc164b356e6871da6bd4a56f3854aafe8815f41`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard ec15ce065d6d392a571eeb7ec6b9811a0eba54e8`。
