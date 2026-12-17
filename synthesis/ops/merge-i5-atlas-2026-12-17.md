# 合并报告：feat/i5-atlas → main（2026-12-17）

- 指令来源：主进程 SendMessage（`i5-atlas` 修复完成：分支 `feat/i5-atlas`，commit `89da934`，已合并 main `d7f7d78`；P1×4 全修、P2 10 项；`wb_render` 185 passed（atlas 54、audio 40、1 ignored）；排在队列之后）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `b574f0c25edfef445d442eb14e01d9ca4858b740`（`b574f0c`，merge feat/i3-wbnet） |
| 分支 commit（feat/i5-atlas） | `89da934`（`fix(I5): wb_atlas P1×4, merge main resolving atlas module & anim/palette duplicates + P2 quick fixes`） |
| 合并提交（merge commit，--no-ff） | `8b3d26e963975bae7a643ee9f55a888c417e3a07`（`8b3d26e`） |
| 合并后本地 main | `8b3d26e963975bae7a643ee9f55a888c417e3a07`（`8b3d26e`） |
| 远端 main（`git ls-remote` 核对） | `8b3d26e963975bae7a643ee9f55a888c417e3a07` ✓ 一致 |
| tag | `impl-i5-atlas-v1` → `8b3d26e`（轻量 tag，已推送） |

合并提交信息：`merge(I5): wb_render::atlas AtlasMeta/ArtDef/Animation/AnimDefPlayer/palette/icons registries + review fixes (feat/i5-atlas)`

## 2. 预检与冲突

| 检查 | 结果 |
|---|---|
| main 在 main 分支且干净 | ✓ |
| `game-worktrees/i5-atlas` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `89da934` |
| 审校/修复结论 | 初评 P1×4 + P2；修复 `89da934` 全修 P1×4、P2 10 项（P2-3/5/6/7/9/11/13/14/15/17）；冲突解决保留 main `src/atlas.rs` 模块入口 + 子模块 `atlas/*.rs`；`AnimState/AnimEventKind/AnimEvent` 仅 `crate::anim` 一份、64 色盘仅 `crate::palette::PALETTE` 一份；atlas 播放器更名 `AnimDefPlayer`，main `AnimPlayer` 保留；主进程 SendMessage 确认。 |
| 预览冲突 | `git merge-tree --write-tree main(b574f0c) feat/i5-atlas` exit 0 零冲突（`wb_render/src/lib.rs`、`anim.rs` 自动合并） |
| 主进程批准 | ✓ SendMessage 明文 |

- `git merge --no-ff feat/i5-atlas`：**ort 自动合并成功，零冲突**。
- 变更统计：15 files / +8514 −5：`crates/wb_render/src/atlas.rs`（模块入口）+ `src/atlas/{anim,artdef,atlas_meta,json,palette,registry}.rs`、`src/anim.rs`（+115）、`src/lib.rs`（+4/−?）、`crates/wb_render/Cargo.toml`（`[[bench]] atlas_bench`）、`benches/atlas_bench.rs`、`results/atlas_run1..3.txt`、`docs/I5_ATLAS_REPORT.md`。

## 3. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 4.54s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：52 个测试二进制合计 **1629 passed / 0 failed / 10 ignored** |

- `wb_render`：**185 passed / 1 ignored**（+ 1 doctest），与指令一致；`wb_app` 6 passed。
- 较合并前（1577 passed）新增 52 passed；无既有回归（`full_stack` 16/0/2 复跑亦通过）。
- 特别说明：合并完成后主进程曾转来「main 红色警告」，经复核为 `feat/v0-14-input-script` 继承旧合并提交 `f5fba43`（WBH1 金值）所致，**main 本身绿色**；已回报主进程确认后推送。

## 4. atlas 基准复核（`cargo bench -p wb_render --bench atlas_bench --locked`）

exit 0（release，每项 3 次中位）：查找 **19.3 ns/次**（19.6/19.2/19.3 ns，命中 10000/10000）；动画 tick `walk` 90.9 µs/10k（9.1 ns/tick）、`attack` 71.1 µs/10k、`apply_indices` 152.2 ns/帧、`apply_indices_in_place` 95.4 ns/帧。量级与报告 §一致。

## 5. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`b574f0c..8b3d26e  HEAD -> main`、`* [new tag]  impl-i5-atlas-v1 -> impl-i5-atlas-v1`、`[push-game] 8b3d26e -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `8b3d26e963975bae7a643ee9f55a888c417e3a07` ✓。

## 6. 清理

- `git worktree remove ../game-worktrees/i5-atlas` ✓；`git branch -d feat/i5-atlas` ✓（was 89da934）；`git worktree prune` ✓。

## 7. 合并后 open（记账）

- `open`（来自分支报告）：atlas 播放器 `AnimDefPlayer`、`AnimPlayer` 并存；`wb_render` 185 测 / 1 ignored；后续 `i6-real-assets-a1` 将新增资产解析测试。
- 审校侧 `impl-review-i5-atlas*.md` 可补记 `89da934` 复验节。

## 8. 回滚

- 已推送回退：`git -C game revert -m 1 8b3d26e963975bae7a643ee9f55a888c417e3a07`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard b574f0c25edfef445d442eb14e01d9ca4858b740`。
