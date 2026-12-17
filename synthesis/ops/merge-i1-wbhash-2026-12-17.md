# 合并报告：feat/i1-wbhash → main（2026-12-17）

- 指令来源：主进程 SendMessage（`i1-wbhash` 复验「有条件通过、可合并」；对象分支 `feat/i1-wbhash`，复验 HEAD `5285b25`（含修复 `cbce11c`/`749a285`，已合并 main `d422a0c`）；P1 5/5 闭合、残留 P1=0、残留 P2×6；排在 `i2-wbmod`、`i6-poli` 之后；附主进程 M-14 口径裁决）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `6164961599703cb0ccc2e85d624c30e496b875ae`（`6164961`，merge feat/i6-poli） |
| 分支 commit（feat/i1-wbhash） | `5285b25`（`merge latest main (d422a0c, incl. wb_world::edit) into feat/i1-wbhash; resolve lib.rs module table conflict`；修复提交 `cbce11c`、`749a285`） |
| 合并提交（merge commit，--no-ff） | `d7f7d78a7aa737e0d269ba9b4266cd11fa577d90`（`d7f7d78`） |
| 合并后本地 main | `d7f7d78a7aa737e0d269ba9b4266cd11fa577d90`（`d7f7d78`） |
| 远端 main（`git ls-remote` 核对） | `d7f7d78a7aa737e0d269ba9b4266cd11fa577d90` ✓ 一致 |
| tag | `impl-i1-wbhash-v1` → `d7f7d78`（轻量 tag，已推送） |

合并提交信息：`merge(I1): wb_world::hash canonical world_layer_hash, LightStateHash incremental StateHash, HashSchedule + WBH2 unified world_hash + review fixes (feat/i1-wbhash)`

## 2. 预检与冲突

| 检查 | 结果 |
|---|---|
| main 在 main 分支且干净 | ✓ |
| `game-worktrees/i1-wbhash` 干净 | ✓（0 changes） |
| 分支 commit 与审校对象一致 | ✓ 复验 HEAD `5285b25`（`impl-review-i1-wbhash-recheck.md` 首段列明；`git log` 确认 5285b25 为分支头） |
| 审校/复验结论 | 原审校（`c063d99`）有条件通过 7.8/10，P0×0/P1×5/P2×12；复验 `5285b25`：**有条件通过（Conditional Pass）、代码可合并**；P1 闭合 5/5、残留 P1=0；残留 P2/文档 6 条；`impl-review-i1-wbhash-recheck.md` + 主进程 SendMessage 确认。 |
| 预览冲突 | `git merge-tree --write-tree main(6164961) feat/i1-wbhash` exit 0 零冲突 |
| 主进程批准 | ✓ SendMessage 明文 |

- `git merge --no-ff feat/i1-wbhash`：**ort 自动合并成功，零冲突**；`crates/wb_world/src/lib.rs` 自动并集（`pub mod hash;` 与 `edit`/`gen`/`elem`/… 全部保留；`pub use hash::{…}` 与旧导出并存）；`Cargo.toml` 保持 main 的 `repository = "https://github.com/inliver233/new-worldbox-game.git"`（分支相对 merge-base 未改 `Cargo.toml`）。
- 变更统计：22 files / +4363 −654：`wb_core/src/{hash.rs,lib.rs}`（`HashCadence` + `STATE_HASH_INTERVAL`/`DEFAULT_WORLD_HASH_INTERVAL` + `lib.rs` 导出）、`wb_world/src/hash/{mod,cadence,canonical,state,world,blake3,tests}.rs`、`wb_world/src/{eco,grid,lib}.rs`、`wb_world/examples/bench_hash.rs`、`wb_world/results/hash_run1..3.txt`、`wb_save/src/{blake3,terrain,world_hash}.rs`、`wb_save/tests/save_contract.rs`、`docs/I1_WBHASH_REPORT.md`、`docs/I4_WBSAVE_REPORT.md`。

## 3. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 10.76s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：47 个测试二进制合计 **1311 passed / 0 failed / 6 ignored** |

- 较合并前（1276 passed / 6 ignored）新增 35 passed（= 复验报告相对 `3442e42` 的 1190 → 本轮 main 基线差异后净增 35；wb_world hash 子系统新增测试 + `save_contract` 金样更新均通过）；无既有回归。
- ignored 6 项 = wb_data bench、wb_core blake3 bench、wb_render audio bench、wb_sim econ/story bench、wb_world edit bench（+ timeline 加入后后续再增）。

## 4. 基准复核（`cargo run --release --locked -p wb_world --example bench_hash`）

exit 0（release；摘要前缀与报告逐项一致）：

| 指标 | 本机复核值 | 摘要前缀 |
|---|---|---|
| `world_layer_hash` 1024² | 23.108 ms（22.04 ns/cell） | `6b758a27` |
| `world_layer_hash_chunked` 1024² | 22.487 ms | — |
| `LightStateHash` 全量 1024² | 3.326 ms | `0a0ac4dd` |
| `LightStateHash` dirty 1 chunk / 1024² | 3.70 µs（recomputed=1） | `7de4` |
| `world_layer_hash` 2048² | 100.467 ms（23.95 ns/cell） | `792139d3` |
| `LightStateHash` 全量 2048² | 14.790 ms | `89c7585c` |
| `chunk_state_hash` 100k | 294.798 ms（2948.0 ns/call） | — |
| `hash_cadence` should_state / should_world | 1.038 ns / 1.940 ns | — |
| `hash_scheduler` 1200 ticks | 3200 ns（25 state / 4 world） | — |
| scalar blake3 16 MiB | 21.209 ms（754.4 MiB/s） | `7280` |

- 与复验/报告数（1024² 23.107 ms、2048² 95.027 ms、Light 2.753/12.773 ms、cadence 0.635/0.715 ns、scheduler 1500 ns）同量级，摘要前缀 4 项完全一致；hash 基准不写 results 文件（运行后工作区干净）。

## 5. WBH2 生效对既有存档/回放兼容的结论（主进程要求）

- **`WBH2` 已生效**：`wb_save::world_hash` 的字节流由 `WBH1` 改为 `WBH2`（`"WBH2"‖domain‖clock/ids‖"L"‖wb_world::hash::world_layer_hash(grid)‖"R"‖实体‖"F"‖事件`）；golden `t0_golden_world_hash_and_container_bytes` 更新 `world_hash=badb0a67…8a61`、`light.world_hash=778b52dc…bda8`；`file_hash=c392dd61…2174` 不变、`bytes.len()==34265` `save_contract` 10 项通过。
- **存档（WBSV）兼容：无影响**。`SaveHeader`/段表/容器布局只存 `section_hash` 与 `file_hash`，**不存 `world_hash`/`StateHash`**；`WBH2` 不改变容器字节（`file_hash` 与 `bytes.len()` 不变），旧 WBSV 存档可正常读取/迁移。
- **回放（NWRP v1）兼容：预发布期不兼容（需后续处理）**。NWRP v1 头无 `world_hash` 算法版本/tag，记录 `StateHash(kind 2)`/`Keyframe(kind 6)`/`End(kind 5)` 的 `world_hash`/`parts` 在新构建上按 WBH2 重算比对；旧 WBH1 录制回放验证会以 `ReplayError::Diverge` 失败，而**非**显式「旧哈希版本」拒绝（`NWRP_VERSION` 仍为 1）。结论：预发布期可接受，但需后续 `NRWP_VERSION` 升 2 或头加 `world_hash_tag`，或在文档/测试中显式声明旧预发布回放作废。
- BLAKE3 单源：`wb_world::hash::blake3` / `wb_save::blake3` 均为 `wb_core::blake3` 薄重导出；仍存两处下游后续：`wb_data` 直依赖 crates.io `blake3=1.8.9`、`wb_world::gen::hash::Hasher256` 草案哈希（`i1-hash-unify`/后续任务跟踪，不阻塞）。

## 6. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`6164961..d7f7d78  HEAD -> main`、`* [new tag]  impl-i1-wbhash-v1 -> impl-i1-wbhash-v1`、`[push-game] d7f7d78 -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `d7f7d78a7aa737e0d269ba9b4266cd11fa577d90` ✓。

## 7. 清理

- `git worktree remove ../game-worktrees/i1-wbhash` ✓；`git branch -d feat/i1-wbhash` ✓（was 5285b25）；`git worktree prune` ✓。

## 8. 合并后 open（记录，不阻塞；含主进程 M-14 口径裁决）

- **主进程裁决（M-14 口径澄清）**：`wb_core::hash::HashCadence` 为唯一规范类型；`wb_api` 应 `pub use` 重导出为 `wb_api::HashCadence`（保持 M-14 的 `wb_api` 路径可达）。分支当前**未**在 `wb_api` 重导出 → 记为后续小修 **open: `wb_api re-export HashCadence`**。
- **open: `WBH2 旧回放显式拒绝`**（见 §5；`NRWP_VERSION` 升 2 或头加 `world_hash_tag` 或在文档/测试显式声明旧预发布回放作废）。
- **open: 文档旧名/旧基准数据清理**：`wb_world/src/hash/{mod,world}.rs` 仍写「过渡唯一副本/待 i1-wbblake3 合并后改重导出」；`docs/I1_WBHASH_REPORT.md` 正文仍用旧名（`world_hash`/`StateHash`/`HashCadence`/`FirstDivergence`）与旧 `HashCadence` 结构体示意；`results/hash_run{1,2,3}.txt`（高负载重跑）与报告 §8 旧表并存不一致。
- 其余残留 P2（复验 §6）：`WBH2` 未折入 elements/`chunks_state`（已诚实标注，待接入后升 `WBH3`/更新金样）、`state.rs:471` u32 乘法卫生、`SHARED_CONTEXT` HASH/eco dirty 单一消费者约定、`FirstDivergence` 仍在 `wb_save`。

## 9. 回滚

- 已推送回退：`git -C game revert -m 1 d7f7d78a7aa737e0d269ba9b4266cd11fa577d90`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard 6164961599703cb0ccc2e85d624c30e496b875ae`。
