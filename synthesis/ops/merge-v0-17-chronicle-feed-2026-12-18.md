# 合并报告：feat/v0-17-chronicle-feed → main（2026-12-18）

- 指令来源：主进程 SendMessage（`v0-17-chronicle-feed` @ `78de5c3`，基于 `feat/v0-01-wbapi-contracts` `45353a2`；`SimChronicle` 实现 `ChronicleView`；`ChronicleRecorder`/`ChronicleEventKind` 28 种/59 模板；22 测试；可合并；依赖 v0-01 先合）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `5d1bc457db2878c9660b2ed8cf425d85bf6601fe`（`5d1bc45`，merge feat/v0-05-session-bootstrap） |
| 分支 commit（feat/v0-17-chronicle-feed） | `78de5c3`（`feat(story): V0-17 chronicle feed ... + tests/benches`） |
| 合并提交（merge，--no-ff；含名称冲突适配 amend） | `b26aa54ad7917ebfd5b9bf0ebe759486a5690b16`（`b26aa54`） |
| 合并后 main | `b26aa54ad7917ebfd5b9bf0ebe759486a5690b16`（`b26aa54`） |
| 远端 main（`git ls-remote` 核对） | `b26aa54ad7917ebfd5b9bf0ebe759486a5690b16` ✓ 一致 |
| tag | `impl-v0-17-chronicle-feed-v1` → `b26aa54`（轻量 tag，已推送） |

合并提交信息：`merge(v0): V0-17 chronicle feed (SimChronicle impl ChronicleView, event producers/mapping, templates, incremental ingest) + tests/benches (feat/v0-17-chronicle-feed)`

## 2. 预检与适配（1 处名称冲突，最小适配）

| 检查 | 结果 |
|---|---|
| main 在 main 分支且干净 | ✓ |
| `game-worktrees/v0-17-chronicle-feed` 干净（合并前） | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `78de5c3` |
| 预览冲突 | `git merge-tree` exit 0 零冲突（`wb_sim/src/lib.rs` 自动合并） |
| 主进程批准 | ✓ SendMessage 明文（「在 v0-01 新 commit 下可能有编译错误——合并它们时做最小适配」） |

- **合并后编译错误（2 处，名称冲突）**：`wb_sim/src/lib.rs` 中 `pub use chronicle::recorder::{... HazardKind, WeatherKind ...}` 与 main 既有 i6-wx 的 `pub use wx::{... HazardKind, WeatherKind ...}` 同名重复定义（`E0252`）。
- **最小适配**（≤10 行）：从 `wb_sim/src/lib.rs` 的 `chronicle::recorder` 根级 re-export 中移除 `WeatherKind, HazardKind` 两个名称（根级 `wb_sim::{WeatherKind, HazardKind}` 保留 `wx` 生产类型；编年史类型经 `wb_sim::chronicle::recorder::{WeatherKind, HazardKind}` 或 `wb_sim::chronicle::{...}` 访问）。`chronicle_feed.rs` 测试本就 `use wb_sim::chronicle::recorder::{...}`，无需改动。已用注释在 lib.rs 记录。
- 变更统计：10 files / +6140：`wb_sim/src/chronicle.rs`（906）、`chronicle/{recorder,templates,bench}.rs`、`wb_sim/src/lib.rs`（+20 + 适配注释）、`wb_sim/tests/chronicle_feed.rs`（2138）、`wb_sim/results/chronicle_run{1..3}.txt`、`docs/V0_17_CHRONICLE_FEED_REPORT.md`。

## 3. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（`Finished dev profile ... in 31.36s`，无 warning） |
| `cargo test --workspace --locked` | **exit 0**：60 个测试二进制合计 **1795 passed / 0 failed / 14 ignored** |

- 较合并前（1773 passed / 12 ignored）新增 22 passed +2 ignored（= 指令「22 测试」+ bench `#[ignore]`）；无既有回归。

## 4. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`5d1bc45..b26aa54  HEAD -> main`、`* [new tag]  impl-v0-17-chronicle-feed-v1 -> impl-v0-17-chronicle-feed-v1`、`[push-game] b26aa54 -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `b26aa54ad7917ebfd5b9bf0ebe759486a5690b16` ✓。

## 5. 清理（保留脏 worktree）

- `git worktree remove ../game-worktrees/v0-17-chronicle-feed` **未执行**：合并后该 worktree 出现未提交改动 `crates/wb_sim/src/chronicle/recorder.rs`（-235/+48，非本合并所改，疑似并行修复子进程正在编辑）。按 runbook §7「脏 worktree 一律保留并回报」保留 worktree 与分支 `feat/v0-17-chronicle-feed`（已合并进 main），未强制删除。请主进程确认该改动来源后决定是否清理。
- 其余清理无。

## 6. 合并后 open（来自指令）

- 分支报告 open：分支无 wx/content、entries 语义、promote_event 等；`wb_sim::chronicle::recorder::{WeatherKind,HazardKind}` 与 `wb_sim::wx::{WeatherKind,HazardKind}` 同名并存（根级只导出 wx 版）。
- 下游 `v0-03`/`v0-04`/`fix/simroot-p1-fix`/`v0-12` 等如与 `wb_sim/src/lib.rs` 交互按并集。

## 7. 回滚

- 已推送回退：`git -C game revert -m 1 b26aa54ad7917ebfd5b9bf0ebe759486a5690b16`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard 5d1bc457db2878c9660b2ed8cf425d85bf6601fe`。
