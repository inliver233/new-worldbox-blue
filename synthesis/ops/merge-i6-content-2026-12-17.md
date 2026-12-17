# 合并报告：feat/content-batch2（含 i6-content 全内容树）→ main（2026-12-17）

- 指令来源：主进程 SendMessage（`i6-content` + `content-batch2` 整包复验通过、可合并；分支 `feat/content-batch2` @ `3652d11`，含 `5ca7839` 修复 + `9ae3a22` fix-lab + 合并 `5ca7839`；**队首优先**，合并后立即回报 main hash；`feat/content-fix-lab` 与 `feat/content-batch2` 同指 `3652d11` 无需单独合并）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `096e54143d2baecda30bb7ded2664072faa8634e`（`096e541`，merge feat/i6-wx） |
| 分支 commit（feat/content-batch2 = feat/content-fix-lab） | `3652d11`（`merge: feat/content-batch2 (5ca7839) into feat/content-fix-lab; reconcile prey_of, registry, manifest, check_content`） |
| 合并提交（merge commit，--no-ff） | `46f4fda84368a19813523b12174926c3b2d66095`（`46f4fda`） |
| 合并后本地 main | `46f4fda84368a19813523b12174926c3b2d66095`（`46f4fda`） |
| 远端 main（`git ls-remote` 核对） | `46f4fda84368a19813523b12174926c3b2d66095` ✓ 一致 |
| tag | `impl-i6-content-v1` → `46f4fda`；`impl-content-batch2-v1` → `46f4fda`（轻量 tag，均已推送） |

合并提交信息：`merge(I6): content batch1+batch2 pack (101 creatures, 163 concrete, 12 recipes, rules/lore/goods/buildings/tech/weather/hazards/powers/biomes/lineage, manifest) + content-lab fixes (feat/content-batch2)`

## 2. 预检与冲突

| 检查 | 结果 |
|---|---|
| main 在 main 分支且干净 | ✓ |
| `game-worktrees/content-batch2` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `3652d11` |
| 复验结论 | 整包复验通过：P0 2/2、P1 2/2、P2 8/9 闭合；残余仅 27 条规则索引警告（C1）/R-nn 重排（C1）/文档小瑕疵；真实 `wb_data` 加载 errors=0、warnings=44；101 物种/163 concrete/12 配方；fmt/clippy/test 全绿；主进程 SendMessage 确认。 |
| 预览冲突 | `git merge-tree --write-tree main(096e541) feat/content-batch2` exit 0 零冲突 |
| 主进程批准 | ✓ SendMessage 明文 |

- `git merge --no-ff feat/content-batch2`：**ort 自动合并成功，零冲突**（`wb_data/src/validate.rs` 自动合并）。
- 变更统计：161 files / +17097 −2：`content/` 全树（101 物种 = batch1 41 + batch2 60、`rules/` 8 文件、`lore/` 14、`goods/recipes/buildings/tech/jobs/biomes/weather/hazards/powers/onboarding/registry/manifest/schema/species`）、`content/tools/**`（author + check 脚本）、`crates/wb_data/src/{hash,schema/content,validate}.rs` 小改、`crates/wb_data/tests/{content_pack,registry_auras}.rs`、`docs/{I6_CONTENT_REPORT,CONTENT_BATCH2_REPORT,CONTENT_FIX_REPORT,CONTENT_LAB_FIX_REPORT,CONTENT_LAB_FIX_EVIDENCE.json,SCHEMA_CREATURE_RULES_DRAFT}.md`。
- `content/` 目录已进入 main ✓（`ls content`：README.md、biomes.ron、buildings.ron、creatures/{batch1,batch2}、goods.ron、hazards.ron、jobs.ron、lore/、manifest.ron、onboarding.ron、powers.ron、recipes.ron、registry.ron、rules/、schema.ron、species/、tech.ron、tools/、weather.ron）。

## 3. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 15.58s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：50 个测试二进制合计 **1478 passed / 0 failed / 10 ignored** |

- `wb_data`：lib 19、**`content_pack` 3 passed**、`hash_and_dsl` 9、`index_match` 12、`patch_and_content` 8、`pipeline` 20、**`registry_auras` 4 passed**、doctest 1 —— content_pack / registry_auras 均通过。
- 较合并前（1471 passed / 10 ignored）新增 7 passed（content_pack 3 + registry_auras 4）；无既有回归。

## 4. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`096e541..46f4fda  HEAD -> main`、`* [new tag] impl-i6-content-v1`、`* [new tag] impl-content-batch2-v1`、`[push-game] 46f4fda -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `46f4fda84368a19813523b12174926c3b2d66095` ✓。
- **下游提示**：`v0-04 content bundle` 可基于 main `46f4fda` 推进。

## 5. 清理

- 移除 worktree：`content-batch2`、`content-fix-lab`、`i6-content`（均干净）；删除已合并分支 `feat/content-batch2`（was 3652d11）、`feat/content-fix-lab`（was 3652d11）、`feat/i6-content`（was 0f4eb17）；`git worktree prune` ✓。`v0-04-content-bundle` 等其它在飞 worktree 未动。

## 6. 合并后 open（记账）

- 残余 27 条规则索引警告（C1）/R-nn 重排（C1）/文档小瑕疵（复验结论：不阻塞）。
- 审校侧复验报告已在 `synthesis/qa/`（内容整包复验记录）。

## 7. 回滚

- 已推送回退：`git -C game revert -m 1 46f4fda84368a19813523b12174926c3b2d66095`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard 096e54143d2baecda30bb7ded2664072faa8634e`。
