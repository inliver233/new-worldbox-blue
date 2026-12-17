# 合并报告：fix/arch-passgrid-cell-fix → main（2026-12-18）

- 指令来源：主进程 SendMessage（`fix/arch-passgrid-cell-fix` @ `f9c6a06`；方案 A：`PassGrid/Mode/Profile/Adjacency/DIR/代价常量` 上移 `wb_api::path`；`wb_world::passgrid` 实现 `PassGrid for WorldMap`；`wb_path` 仅依赖 `wb_api`；`wb_sim::path_bridge` 生产桥接；`wb_path::{Cell,Layer}` 统一为 `wb_api` 六层（Ord 行主序 `(y,x,layer)`）；`CellPos/CellCoord` 增 `to_cell/from_cell`；`terrain::Layer→FieldLayer` 留别名；`wb_data` 六层无损映射；时间常量上收 `wb_core::TimeConsts`；新增 21 测试；主进程提示冲突按并集，无法自动解决则停并回报）。
- 按 `synthesis/ops/game_merge_runbook.md`（含 U35/D35）执行。仓库：`E:/新worldbox项目调查/game`，分支 `main`。

## 1. 哈希

| 项 | 值 |
|---|---|
| 合并前 main（prev / 回滚锚点） | `b26aa54ad7917ebfd5b9bf0ebe759486a5690b16`（`b26aa54`，merge feat/v0-17-chronicle-feed） |
| 分支 commit（fix/arch-passgrid-cell-fix） | `f9c6a06`（`fix(arch): resolve PassGrid ownership deadlock, unify Cell ordering with wb_api, centralize time constants in wb_core + tests`；基线 `d7f7d78`） |
| 合并提交（merge，--no-ff） | `bbbaabebd834ca724597b65215c53ee28815763b`（`bbbaabe`） |
| 合并后 main | `bbbaabebd834ca724597b65215c53ee28815763b`（`bbbaabe`） |
| 远端 main（`git ls-remote` 核对） | `bbbaabebd834ca724597b65215c53ee28815763b` ✓ 一致 |
| tag | `impl-arch-passgrid-cell-fix-v1` → `bbbaabe`（轻量 tag，已推送） |

合并提交信息：`fix(arch): resolve PassGrid ownership deadlock, unify Cell ordering with wb_api, centralize time constants in wb_core + tests`

## 2. 预检与冲突解决（3 处并集 + 3 处测试适配）

| 检查 | 结果 |
|---|---|
| main 在 main 分支且干净 | ✓ |
| `game-worktrees/arch-passgrid-cell-fix` 干净 | ✓（0 changes） |
| 分支 commit 与指令一致 | ✓ `f9c6a06` |
| 主进程批准 | ✓ SendMessage 明文 |

冲突解决（runbook §4 并集，保留双方语义）：

1. **`crates/wb_api/src/lib.rs`**（模块文档表）：保留 main（v0-01）完整文档；追加 `[path]` 模块行（分支新增 `pub mod path;` 与 `pub use path::{Adjacency, C_DIAG, C_STRAIGHT, DIR4, DIR8, MIN_STEP_COST, Mode, PassGrid, Profile};` 已自动合入）。
2. **`crates/wb_save/src/replay.rs`**：
   - 导入并集：`use wb_core::{SplitMix64, Tick, TimeConsts};` + `use wb_world::WorldMap;`；
   - 常量并集：保留 main 的 `NWRP_VERSION = 2`（v2 WBH2）与 `NWRP_VERSION_LEGACY_WBH1 = 1`；采用分支的 `TICK_HZ / DT_MS / TICKS_PER_YEAR`（改由 `TimeConsts` 单一来源 + 3 条 `const _: () = assert!(...)`）。删除分支带入的重复 `NWRP_VERSION = 1`。
3. **`crates/wb_sim/src/lib.rs`**：保留 main 的 `wx::{…}` 导出块；依赖边注释与 `use` 取分支（`wb_core`/`wb_data`；`wb_path` 由 `path_bridge` 真实使用无需 `as _`）。

合并后编译错误的最小测试适配（≤10 行，语义不变）：

- `crates/wb_path/src/types.rs`（main 侧 `rect_contains_handles_overflowing_bounds` 测试仍用旧本地 `Cell::new(x,y,Layer)` 签名）：4 处改为 `Cell::at(…, Layer::Ground)`（`wb_api::Cell::at` 取 `u32`）。
- `crates/wb_sim/tests/arch_passgrid_cell.rs`（分支测试按旧 `FlowField::build -> Self` 写）：`FlowField::build(…).expect("FlowField::build")`（main 的 `build` 返回 `Result<FlowField, FlowRegionError>`）。
- `crates/wb_api/src/lib.rs` 文档表行前补 `//!` 空行（clippy `doc_lazy_continuation`）。
- 变更统计：24 files / +1716 −370：`wb_api/src/{path.rs(新增),lib.rs,ids.rs}`、`wb_world/src/passgrid.rs` + `wb_world/src/{lib,terrain,edit/op,elem/bridge}.rs` + `Cargo.toml`、`wb_path/src/**`（`grid/types/flow/queue/region/spatial`）、`wb_sim/src/path_bridge.rs` + `{lib,phase,life/roster}.rs`、`wb_save/src/replay.rs`、`wb_render/src/{anim,lighting}.rs`、`wb_data/src/api.rs`、`wb_sim/tests/arch_passgrid_cell.rs`、`docs/ARCH_PASSGRID_CELL_FIX_REPORT.md`。

## 3. 门禁（合并后、推送前）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-merge`。

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**（无 warning） |
| `cargo test --workspace --locked` | **exit 0**：61 个测试二进制合计 **1816 passed / 0 failed / 14 ignored** |

- 较合并前（1795 passed / 14 ignored）新增 21 passed（= 分支「新增 21 测试」）；无既有回归（Cell Ord / TimeConsts / PassGrid 语义变更对既有测试无破坏）。
- 备注：因别人并行占锁、测试期间共享机负载高，首轮 clippy 于 `wb_api` 文档 lint 失败后修复重跑通过。

## 4. 推送与 tag（U35/D35）

- 命令：`cd E:/新worldbox项目调查/参考项目 && bash workspace/scripts/push_game_github.sh --tags`（token 由脚本读 `.secrets/gh_token.txt`，未打印）。
- 输出：`b26aa54..bbbaabe  HEAD -> main`、`* [new tag]  impl-arch-passgrid-cell-fix-v1 -> impl-arch-passgrid-cell-fix-v1`、`[push-game] bbbaabe -> inliver233/new-worldbox-game main`；**exit 0**。
- 远端核对：main = `bbbaabebd834ca724597b65215c53ee28815763b` ✓。

## 5. 清理

- `git worktree remove ../game-worktrees/arch-passgrid-cell-fix` ✓；`git branch -d fix/arch-passgrid-cell-fix` ✓（was f9c6a06）；`git worktree prune` ✓。

## 6. 合并后注意

- `wb_api::path`（`PassGrid`/`Profile`/`Mode`/`Adjacency`/`DIR4`/`DIR8`/`C_*`/`MIN_STEP_COST`）、`wb_api::{Cell, Layer}` 六层（Ord 行主序 `(y,x,layer)`）、`wb_world::passgrid`、`wb_core::TimeConsts` 已进 main。
- `v0-06-fauna-behavior`（修复版 `7b059d7`）此前以结构字面量兼容旧 `Cell` 构造，合并到含 passgrid 的 main 时需按新 `Cell::new`/`Cell::at` 签名适配（主进程已告知）。
- R0 v0.4 候选：`wb_api::path` 模块、Layer 六层、Cell 方法、`to_api_layer→Layer`、`FieldLayer/CellPos/CellCoord` 适配；open：通行性最小模型、`revision()` 非单调、`wb_headless` 空壳边。

## 7. 回滚

- 已推送回退：`git -C game revert -m 1 bbbaabebd834ca724597b65215c53ee28815763b`（保留历史，门禁通过后再推；tag 需主进程批准再删）。
- 本地历史锚点：`git -C game reset --hard b26aa54ad7917ebfd5b9bf0ebe759486a5690b16`。
