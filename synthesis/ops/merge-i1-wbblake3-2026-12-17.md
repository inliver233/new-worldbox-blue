# 合并报告：feat/i1-wbblake3 → main（2026-12-17）

- 指令来源：主进程 SendMessage（审校通过 Pass 9.2/10，P0=0/P1=0/P2×10，105 官方向量一致；合并、门禁、blake3 基准、推送、tag、清理、报告）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35 推送与远端 main hash 核对）执行。
- 仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `5e37b6ef50c94e863fe03b1d7eb67a6f0a8df13f`（`5e37b6e`，merge feat/i2-wbdata） |
| 分支 commit（feat/i1-wbblake3） | `af70113dc7ca33e625b32708d1eb61449af58708`（`af70113`，合并基 `1736fc8`） |
| 合并提交（merge commit，--no-ff） | `7ccccd75ed0fb5cff02ba3b40d8344d2b3a4a5f2`（`7ccccd7`） |
| 合并后本地 main | `7ccccd75ed0fb5cff02ba3b40d8344d2b3a4a5f2`（`7ccccd7`） |
| 远端 main（`git ls-remote` 核对） | `7ccccd75ed0fb5cff02ba3b40d8344d2b3a4a5f2` ✓ 一致 |
| tag | `impl-i1-wbblake3-v1` → `7ccccd7`（轻量 tag，已推送） |

合并提交信息：
`merge(I1): wb_core pure-Rust BLAKE3 (official vectors), Digest32 bridge + bench (feat/i1-wbblake3)`

## 2. 预检（pre-flight）

| 检查 | 结果 |
|---|---|
| main 在 main 分支且工作区干净 | ✓（合并前 0 changes） |
| `game-worktrees/i1-wbblake3` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `af70113`（`git log --all --oneline | grep -i blake3` 确认） |
| 审校结论 | **通过（Pass）** 9.2/10；P0×0 / P1×0 / P2×10（`synthesis/qa/impl-review-i1-wbblake3-SUMMARY.md`） |
| 预览冲突 | `git merge-tree --write-tree main feat/i1-wbblake3` exit 0 零冲突（main 自 `1736fc8` 后对 `wb_core` 零改动） |
| 主进程批准 | ✓ SendMessage 明文 |

## 3. 冲突与解决

- `git merge --no-ff feat/i1-wbblake3`：**ort 自动合并成功，零冲突**。
- 变更统计：5 files changed, 1693 insertions(+), 19 deletions(-)：`crates/wb_core/src/blake3.rs`（+1365）、`crates/wb_core/src/hash.rs`（+164/−19，Digest32 桥接/`hash_bytes`/`StateHasher::{write_digest32,finish_digest32}`）、`crates/wb_core/src/lib.rs`（+9：`pub mod blake3` + 导出）、`crates/wb_core/results/blake3_run1.txt`、`docs/I1_WBBLAKE3_REPORT.md`。未改依赖/`Cargo.lock`/其他 crate。

## 4. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 5.77s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：41 个测试二进制合计 **759 passed / 0 failed / 2 ignored** |

- 较合并前（744 passed / 1 ignored）新增 15 passed + 1 ignored（= blake3 新增常规测试 13 + 桥接 2 + 基准 `#[ignore]` 1）；无既有测试回归。
- ignored 2 项 = wb_data release bench + wb_core `bench_blake3_throughput`（均为 `#[ignore]` 性能基准）。

## 5. blake3 基准复核（`cargo test -p wb_core --release --lib bench_blake3 --locked -- --ignored --nocapture`）

exit 0（`CARGO_TARGET_DIR=E:\rust\target-merge`，单线程一次性 `hash()`，3 次取中位）：

| 档位 | 各次 | 中位耗时 | 中位吞吐 | 摘要校验 |
|---|---|---|---|---|
| 1 MiB | 1.122 / 1.111 / 1.111 ms | **1.111 ms** | **899.9 MiB/s**（943.6 MB/s） | `74cb441f…43` 与预期一致 |
| 16 MiB | 17.906 / 20.233 / 21.013 ms | **20.233 ms** | **790.8 MiB/s**（829.2 MB/s） | `869b1292…79` 与预期一致 |

- 量级 ~0.88–0.90 GiB/s（1 MiB）、~0.79–0.89 GiB/s（16 MiB），与报告/审校的 ~880 MiB/s 结论一致（16 MiB 后两次受共享负载影响略低，首跑 893.6 MiB/s）。纯 Rust 标量实现，无 SIMD（报告已注明约为官方 crate 3729 MiB/s 的 1/4.2）。

## 6. BLAKE3 单源规则（M-14）现状记录（仅记录，未改动）

- `wb_core::blake3` 已合入 main（唯一实现目标）。
- `wb_save/src/blake3.rs` 仍为独立副本（469 行，`wb_save` 内多处/测试使用）→ 待专门任务改为 `wb_core::blake3` 薄封装。
- `wb_world` 当前在 main 仅含 `gen/`（`wb_world::gen::hash::Hasher256` 为草案哈希），`wb_world::hash`（带第三份 BLAKE3 副本的 `feat/i1-wbhash`，未合并）尚未入 main → 按主进程指示只记录不擅自改；后续 `i1-wbhash` 合并/重做时删除副本并切 `wb_core::blake3`，`wb_world::gen` 切换另开任务（bump `GEN_VERSION` 2→3 重录金值）。
- 审校 P2 提醒：历史文档仍写「blake3 待引入/占位」（`ARCHITECTURE.md`、`DEV_STANDARDS.md`、TOOLCHAIN D-18）→ 后续文档同步任务更新。

## 7. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`5e37b6e..7ccccd7  HEAD -> main`、`* [new tag]  impl-i1-wbblake3-v1 -> impl-i1-wbblake3-v1`、`[push-game] 7ccccd7 -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `7ccccd75ed0fb5cff02ba3b40d8344d2b3a4a5f2` ✓；远端 tags = `impl-i0`、`impl-i1-wbblake3-v1`、`impl-i2-wbdata-v1`。

## 8. 清理

- `git worktree remove ../game-worktrees/i1-wbblake3` ✓
- `git branch -d feat/i1-wbblake3` ✓（`Deleted branch feat/i1-wbblake3 (was af70113)`）
- `git worktree prune` ✓。

## 9. 发现/异常（未处理，报告主进程）

- 合并完成并清理后，主仓库工作区出现**未提交改动** `Cargo.toml`（`repository` 从 `new-worldbox-blue` 改为 `new-worldbox-game`，mtime 21:08）——**非本次合并产生**（合并后 `git status` 曾为 0），疑似其他并行子进程直接改了主仓库 `game/Cargo.toml`。按 runbook 未擅自提交/回滚；请主进程决定是否提交该 URL 修正（若提交会再产生一个 main 提交，届时需推送并更新记录）。

## 10. 回滚

- 已推送回退：`git -C game revert -m 1 7ccccd75ed0fb5cff02ba3b40d8344d2b3a4a5f2`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地未推送回退（历史锚点）：`git -C game reset --hard 5e37b6ef50c94e863fe03b1d7eb67a6f0a8df13f`。
