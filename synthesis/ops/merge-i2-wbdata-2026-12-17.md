# 合并报告：feat/i2-wbdata → main（2026-12-17）

- 指令来源：主进程 SendMessage（复审通过，P1×5 全部闭合、无 P1 遗留，剩余 5 项为非阻塞 P2；要求合并、门禁、wb_data 基准、推送、tag、清理、报告）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35 推送与远端 main hash 核对）执行。
- 仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `e557e4f4f5b94f6878a1baae80dae967dbd43f4d`（`e557e4f`，merge feat/i6-life） |
| 分支 commit（feat/i2-wbdata） | `e2a95d6`（`fix(I2): close wb_data review P1s (patch after resolve, ron 0.12.3/serde pins + CI deps, single-pass content_hash, ch.20 atoms/RecipeDef, wb_api bridge) + merge main`；审校初评对象 `5c713d1`，复验对象 `e2a95d6`） |
| 合并提交（merge commit，--no-ff） | `5e37b6ef50c94e863fe03b1d7eb67a6f0a8df13f`（`5e37b6e`） |
| 合并后本地 main | `5e37b6ef50c94e863fe03b1d7eb67a6f0a8df13f`（`5e37b6e`） |
| 远端 main（`git ls-remote` 核对） | `5e37b6ef50c94e863fe03b1d7eb67a6f0a8df13f` ✓ 一致 |
| tag | `impl-i2-wbdata-v1` → `5e37b6e`（轻量 tag，已推送；远端可见 `refs/tags/impl-i2-wbdata-v1`） |

合并提交信息：
`merge(I2): wb_data content schema/DSL atoms/RON load/diagnostics/index/content_hash + review fixes (feat/i2-wbdata)`

## 2. 预检（pre-flight）

| 检查 | 结果 |
|---|---|
| main 在 main 分支且工作区干净 | ✓ |
| `game-worktrees/i2-wbdata` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `e2a95d6`（≥ `5c713d1`，含审校 P1 修复 + merge main） |
| 审校结论 | 复验 `e2a95d6`：**通过**，建议合并；P1×5 全部闭合；剩余 5 项非阻塞 P2（`impl-review-i2-wbdata-SUMMARY.md` 复验节） |
| 预览冲突 | `git merge-tree --write-tree main feat/i2-wbdata` exit 0，零冲突；与 main 重叠文件仅 `Cargo.lock` |
| 主进程批准 | ✓ SendMessage 明文 |

## 3. 冲突与解决

- `git merge --no-ff feat/i2-wbdata`：**ort 自动合并成功，零冲突**（`Auto-merging Cargo.lock` 自动完成，无需人工解决；无手工改动）。
- 变更统计：104 files changed, 17549 insertions(+), 29 deletions(-)（`crates/wb_data/**`：源码 9 模块 + 75 个 RON 数据/夹具 + 4 个集成测试 + `examples/bench_wbdata.rs` + `results/run1..3.txt`；`crates/wb_data/Cargo.toml`；`Cargo.lock` +174；`.github/workflows/ci.yml`；`docs/I2_WBDATA_REPORT.md`；`docs/TOOLCHAIN_COMPLIANCE_REPORT.md`）。
- 依赖变化：`serde=1.0.230`、`ron=0.12.3`、`blake3=1.8.9`（精确锁，CI 白名单同步），`Cargo.lock` 自动合并后 `--locked` 门禁通过。

## 4. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 12.26s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：41 个测试二进制合计 **744 passed / 0 failed / 1 ignored** |

- `wb_data` 测试：**64 + 1 doctest = 65**（lib 19 + `hash_and_dsl` 9 + `index_match` 11 + `patch_and_content` 8 + `pipeline` 17 + doctest 1），全过。
- 较合并前（679 passed）新增 65 项，与 wb_data 测试数吻合；无既有测试回归。ignored 1 项为 release 性能基准 `#[ignore]`。

## 5. wb_data 基准复核（`cargo run --release --locked -p wb_data --example bench_wbdata`）

本机（`CARGO_TARGET_DIR=E:\rust\target-merge`，release，共享机负载；exit 0）：

| 场景 | total_load | query median | 备注 |
|---|---|---|---|
| small 53 creatures / 29 rules | 30.02 ms（io 24.63 + parse 1.94 + resolve 0.89 + validate 0.47 + hash 2.00） | **1.10 µs**（p95 1.70） | data_hash `2aa619d8b6b60b52…`，errors=0 warnings=7 |
| 500 / 5000 ProtoMix | 104.46 ms（parse 49.73 + validate 15.67 + hash 28.93） | **6.90 µs**（mean 11.05，p95 28.30） | ev=91.0 tick=101.3 after_bitset=190.7 matched=13.3；errors=0 |
| 1000 / 20000 ProtoMix | 413.31 ms（parse 178.99 + validate 78.60 + hash 120.74） | **33.20 µs**（mean 60.72，p95 179.10） | ev=356.9 tick=406.7 matched=55.3；errors=0 |
| 1000 / 20000 TagNormalized | 416.23 ms | **8.00 µs**（mean 14.36，p95 54.10） | wildcard=0、tag_postings=30660、warnings=0；errors=0 |
| reconcile（真实 load 路径） | `load_sources` 4.63 ms；`finish_parsed` 4.01 ms | — | hashes match: data=true source=true rule=true；errors=0 |

- 与复验报告（500/5000 7.50 µs、20k 27.3 µs、TagNorm 5.90 µs；loads 100.3/349.9 ms）同量级（本机共享负载下 +0–22%）；500/5000/20k/TagNorm 四档均正常完成、无错误诊断。
- 注：§7.6「单次查询 ≤5 µs」未达已在报告与审校中如实披露；TagNormalized 8.00 µs ≈ 原型量级。

## 6. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本从 `.secrets/gh_token.txt` 读取，未打印、未落盘）。
- 输出：`e557e4f..5e37b6e  HEAD -> main`、`* [new tag]  impl-i2-wbdata-v1 -> impl-i2-wbdata-v1`、`[push-game] 5e37b6e -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `5e37b6ef50c94e863fe03b1d7eb67a6f0a8df13f`（=本地）；远端 tags = `refs/tags/impl-i0`、`refs/tags/impl-i2-wbdata-v1` ✓。
- tag 规则说明：此前仅有里程碑 tag `impl-i0`；本次按主进程指示新增每次合并的检查点 tag，命名 `impl-<task>-v1`（轻量 tag 指向合并提交）。

## 7. 清理

- `git worktree remove ../game-worktrees/i2-wbdata` ✓
- `git branch -d feat/i2-wbdata` ✓（`Deleted branch feat/i2-wbdata (was e2a95d6)`）
- `git worktree prune` ✓；主仓库 `git status --short` 为空。

## 8. 合并后待办 / 遗留（非阻断 P2，来自复验）

- `lib.rs` 文档仍写 47+40 原子（实为 51+51）；加载/告警性能回归（ron 0.12.3 更慢、16.8k 告警）已在报告披露；`libc` 仅 arm64 runner 会触发白名单；`match_event` 的 `salt` 实为 seed；事件 kind 匹配提示。
- `wb_mod` 适配：`feat/i2-wbmod` 需基于新 main rebase/修复（`TraversalLayer`/`RecipeDef`/`QueryCtx`/`roll_q12` 变更 + ron 0.12.3），审校报告已列 3 处编译点。
- 其他后续合并者（`i1-wbblake3` 等）以 merge `5e37b6e` 后 main 为基线。

## 9. 回滚

- 已推送回退：`git -C game revert -m 1 5e37b6ef50c94e863fe03b1d7eb67a6f0a8df13f`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地未推送回退（历史锚点）：`git -C game reset --hard e557e4f4f5b94f6878a1baae80dae967dbd43f4d`。
