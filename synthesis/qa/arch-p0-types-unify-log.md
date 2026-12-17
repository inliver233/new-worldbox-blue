# arch-p0-types-unify — 执行记录（QA log）

- **任务**：`arch-p0-types-unify`（P0-3 T1/T2；D45 C-03 · C-04 · C-05 · C-06 · C-22；patrol-b r2 重复类型清单）
- **工作树**：`E:/新worldbox项目调查/game-worktrees/arch-p0-types-unify`（分支 `feat/arch-p0-types-unify`）
- **基线**：worktree 建于 `main` `959afe4`；执行中 main 前进到 `b26aa54`（V0-17 修复 `wb_sim/src/lib.rs` 的 `HazardKind/WeatherKind` 重复 re-export），已 `git merge main` 合入本分支（commit `97d5de2`）。未 push、未 merge 到 main。
- **日期**：2026-12-18
- **产出报告**：`game-worktree:/docs/ARCH_TYPES_UNIFY_REPORT.md`

## 1. 入口核对

- `arch-layering-u38.md` P0-3：Phase/Q12/Command/FirstDivergence/Cell/Layer 多源清单。
- `master-rulings-r0-v04.md`：C-03（HashCadence 单源，wb_api 重导出，wb_net 删副本）、C-04（六层 Layer / FieldLayer / 读端复核）、C-05（Phase 唯一 `wb_core::sys::Phase`，wb_sim 改 pub use/别名）、C-06（`wb_data::q12::Q12` 改为 `wb_core::Q12` serde newtype；social raw Q12 整数）、C-22（DetL/LOD 旧名仅别名）。
- `patrol-b-api-interfaces-r2.md`：哈希实现已单源；`HashCadence` 已 `wb_api` 重导出、`wb_net` 已改名 `NetHashCadence`；`StateHash` 唯一 `wb_api`；`Phase`/`Q12`/`Command`/`FirstDivergence` 仍双份；`fix/arch-passgrid-cell-fix`（`f9c6a06`）待合 main（含六层 Layer、Cell 行主序、TimeConsts、FieldLayer）。
- 基线 `check_layering`：`duplicate_type_names=34`、`duplicate_types_watchlist=27`、`findings_warn=62`、`findings_p0=0`。

## 2. 改动

1. **Phase（C-05）**：`wb_core::sys::Phase` 增 `number/index/from_number/as_str/is_parallel_allowed/is_serial_writer/to_core/from_core`（恒等）兼容方法；`wb_sim/src/phase.rs` 删除本地枚举改 `pub use wb_core::sys::Phase;`；保留 `PHASE_COUNT`/时间常量（待 passgrid 合后指 `TimeConsts`）。`Display` 统一为 `Name(n)`（仅断言消息）。
2. **Q12（C-06）**：`wb_data/src/q12.rs` 改为 `ContentQ12(pub wb_core::Q12)`（`#[repr(transparent)]`，委托 `wb_core::Q12` 算法）+ `pub use ContentQ12 as Q12;`；serde 线格式逐字节保持（整数 ×4096、浮点 half-away、序列化 4 位小数 f64）；更新 `wb_data` 内/测试中 `Q12(raw)` → `Q12::from_bits(raw)`、Q12 `.0` 读取 → `.to_bits()`。
3. **Command/CommandKind/CommandEnvelope**：`wb_api` 单源（wb_net/wb_sim 已 `pub use`）；`wb_sim`/`wb_net` 的 `pub type CommandEnvelope = Command` → `#[deprecated] pub use wb_api::Command as CommandEnvelope;`；`wb_headless::scenario_file::Command` → `ScenarioCommand` + `pub use ScenarioCommand as Command;`（映射至 `wb_api::Command` 不变）。
4. **FirstDivergence**：`wb_headless::report::FirstDivergence` → `DivergenceReport` + `pub use DivergenceReport as FirstDivergence;`；`to_line` 文本前缀 `FirstDivergence{...}` 保持 CLI 契约；`wb_save::FirstDivergence`（哈希分歧）保持唯一。
5. **Layer/Cell/FieldLayer/TimeConsts/CellCoord/CellPos（T1）**：postponed — `fix/arch-passgrid-cell-fix`（`f9c6a06`）已完整实现，合 main 时统一（见派生任务）。
6. **DetL/LOD（C-22）**：核对代码无旧名类型/重复定义；注释已用 `DetL1` / `LOD0–LOD3`；`LodClass` 与 `LodTier` 为不同领域类型 → 无改动。
7. **HashCadence / StateHash / PartsHash**：核对已单源（`wb_core::hash::HashCadence` + `wb_api` `pub use` 重导出 + `wb_net::NetHashCadence`；`wb_api::{StateHash,PartsHash}` 唯一）→ 无改动。

## 3. 门禁与证据

```bash
export PATH="/e/rust/cargo/bin:$PATH" CARGO_HOME='E:\rust\cargo' RUSTUP_HOME='E:\rust\rustup' CARGO_TARGET_DIR='E:\rust\target-types'
cargo fmt --check                         # pass
cargo clippy --workspace --all-targets --locked -- -D warnings   # pass (0 warnings)
cargo test --workspace --locked           # pass: 1796 passed / 0 failed / 14 ignored (60 result lines incl doctests)
node 参考项目/workspace/scripts/check_layering.mjs --path <worktree> --json --no-baseline
```

- 关键测试：`wb_data` `t0_q12_rounding_and_boundaries` / `t0_q12_core_roundtrip_and_ron` / `t0_q12_is_wb_core_q12_newtype` / `content_pack::t6_content_pack_social_fields_are_raw_q12_integers`；`wb_core::sys::tests::phase_enum_discriminants_and_roundtrip`；`wb_sim::phase::tests::t0_phase_is_single_source_wb_core_phase`；`wb_headless` CLI/场景全套。
- 金值：无变化、无重录。
- `check_layering`：`duplicate_type_names` **34 → 29**，`duplicate_types_watchlist` **27 → 23**，`findings_warn` 62 → 57，`findings_p0` 0；消除 `Command / CommandEnvelope / FirstDivergence / Phase / Q12`；无新增同名类型。快照文件：`E:/新worldbox项目调查/.tmp-types-unify/{before,after}.json`（临时，可删）。

## 4. 派生任务

1. `arch-p0-passgrid-merge`：合并 `fix/arch-passgrid-cell-fix`（`f9c6a06`）并解决 2 处文本冲突（`wb_save/src/replay.rs`、`wb_sim/src/lib.rs`；本分支 `wb_sim/phase.rs` 亦有小冲突可能），重录 A* golden，复核 `wb_save`/`wb_net` 读端；可顺带把 `wb_world::terrain::Layer` 兼容别名改 `pub use FieldLayer as Layer`、处理 `CellCoord`/`CellPos`。
2. `arch-p0-ai-dsl`（P0-4）：`wb_sim::ai` 平行 DSL（`Cmp/Condition/Effect/Trigger/RuleDef/Intent/NeedKind/PeriodicBucket`）。
3. `i2-wbmod` 合并窗口：`PatchOp/PatchList/PatchValue`；其余同名（`CueKind/JsonValue/Value/Reader/Poll/GenOutput/Loaded/Reaction/Season/IgniteCause`）随各自 owner 任务。
4. 可选：`wb_save::FirstDivergence` 纯类型上移 `wb_api`（P0-2/H2 后置）。

## 5. 备注

- 编辑期间发现 Python 文本模式写盘会把 LF 变 CRLF；已统一将改动文件规范化为 LF（`cargo fmt --check` 通过，diff 无整文件换行噪声）。
- `wb_sim/src/lib.rs` 在 959afe4 上存在 main 已修复的 `HazardKind/WeatherKind` 重复 re-export；通过 `git merge main`（`b26aa54`）解决，未修改该文件。
