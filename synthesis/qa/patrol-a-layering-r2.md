# 架构分层与可维护性巡检 · 第二轮复检（A 线：`patrol-a-layering-r2`）

> **任务**：常设巡检 A 线（架构/分层/依赖）第二轮只读复检；对照首轮基线 `synthesis/qa/arch-layering-u38.md`（`game` main `d422a0c`，评分 6.0/10，P0×6 / P1×14 / P2×9）。
> **审计对象**：`E:/新worldbox项目调查/game`（只读）；**主快照 `main = 53b5d43754561c4b5438702b663fefc77b55fdf3`**（2026-12-17 23:23:34 +0800，`merge(arch): wb_sim::Simulation composition root ... (feat/arch-sim-composition-root)`；`git status` 干净；观测窗口 23:25–23:55 +0800）。
> **审计窗口动态（重要）**：审计期间 `main` 被并发合并进程短暂推进到 `4a61c4c`（23:36:46，`merge(v0): V0-05 session bootstrap ...`），因 `crates/wb_sim/src/session/mod.rs` **add/add 冲突**（组合根 `host/save/systems/tick/view_source` vs `bootstrap` 同时新增该文件，工作区出现 `<<<<<<< HEAD … >>>>>>> feat/v0-05-session-bootstrap` 冲突标记）于 23:38:36 被 `reset --hard 53b5d43` 回退（`git reflog` 可见）；审计落盘时 `HEAD=53b5d43`、`git status` 空、无冲突标记。这是**合并窗口竞态/冲突处理**的实证，列入 §4.5 与 §6。
> **方法**：`node workspace/scripts/check_layering.mjs --path E:/新worldbox项目调查/game --out synthesis/qa/patrol-a-layering-r2-raw.json`（原始 JSON 留档同目录）；`cargo metadata --no-deps --offline`（脚本内部）；`git log/show/diff/ls-tree/reflog/grep` 只读核对 main 与 25 个未合分支；源码人工抽查（`wb_sim::session`、`wb_save::world_hash/blake3`、`wb_render::atlas/anim`、`wb_net::hash`、`wb_data::load/hash`、`wb_mod::patch/sysid`、`wb_world::gen/{progress,seed_share,hash}`、`wb_headless::{real_driver,sim_save,driver}`、`feat/i5-first-screen` 分支文件等）。**未改 game 仓任何文件、未合并、未做 git 写操作**；仅在文档仓新增本报告、`-SUMMARY.md`、原始度量 JSON 与 INBOX 1 条。
> **口径说明**：`check_layering.mjs` 的 `tests` 只统计 `crates/<c>/src` 下（不含 `tests/` 集成测试目录）；LOC 含注释/文档/内嵌测试；首轮报告（`d422a0c`）的度量是人工口径，脚本基线 `workspace/state/arch_metrics_baseline.json` 是 `@1a8754d`（比首轮快照晚 10 次合并）。本报告在两套对比中都给出，并标明来源，避免混口径。

---

## 0. 结论摘要

**总体结论：主链路架构债务出现实质性收敛——首轮 6 个 P0 中 2 个已在 main 大部分修复（组合根 + 哈希/BLAKE3 单源），2 个已有待合修复分支（PassGrid/类型统一、UI 首屏），1 个仍在（`wb_sim::ai` 平行 DSL）；`main` 上 `check_layering` P0=0、无环、无 `unsafe`、无 `wb_script`。但新合入的 9 个模块/分支把「规模、同名类型、双组合根、待合分支越界依赖」推成新的主要风险：LOC 165k→201k（+21.8%，按脚本基线）、跨 crate 同名类型 25→36（重点观察 29）、超大文件 71→89（>1500 行 35 个）、`wb_sim`/`wb_render`/`wb_headless` pub 面 +22%/+33%/+23%；`feat/i5-first-screen` 若按现状合并会引入 `wb_app → wb_world` 越 R0 白名单与**第二套组合根 `wb_app::GameSession`**，`feat/i6-audio-kira` 需扩第三方白名单，`v0-05` 已实测与组合根 add/add 冲突。**

**评分（10 分制）**：依赖方向 9.5｜契约与类型归属 6.5（首轮 5.5）｜接口可替换性 6.5（5.0）｜模块边界与规模 5.2（5.5）｜数据驱动/扩展点 5.8（5.5）｜UI 可维护性 3.2（3.0）｜文档与门禁 5.5（5.5）｜**综合 6.4（首轮 6.0）**。

**首轮 P0 逐项状态（一句话）**：
- **P0-1 契约空转/组合根：部分已修**——`wb_sim::session::SimSession`（别名 `Simulation`）合入 `53b5d43`，7 个跨层 trait 全部有生产实现，`wb_api::sim::SimDriver` 上移 + `wb_headless::RealDriver` 真驱动；余 `wb_app` 未接线、`ToyDriver/DemoWorld/TestSim` 未 feature 化、`SimDriver::state_hash()->u64` 仍为投影。
- **P0-2 哈希/BLAKE3 多源：部分已修**——工作区 BLAKE3 实现唯一（`wb_core::blake3`），`wb_save::blake3`/`wb_world::hash::blake3` 为薄重导出，`HashCadence` 唯一落 `wb_core::hash`，`WBH2` 已合；余 `wb_data` 直依赖外部 `blake3 =1.8.9`、`wb_world::gen::hash::Hasher256` 草案、`wb_net::hash::PlaceholderDigest32` + 本地 `HashCadence`/`HashKind`、`wb_narrative` 仍经 `wb_save::blake3` 链。
- **P0-3 类型多源：待合（main 仍在）**——`fix/arch-passgrid-cell-fix @ f9c6a06`（未合）已统一 `Layer` 六层/`Cell`/`PassGrid`/时间常量；`Phase`/`Q12`/`Command`/`FirstDivergence` 仍双份（该分支未覆盖 Q12/Command/FirstDivergence）。
- **P0-4 `wb_sim::ai` 平行 DSL：仍在**——`rules.rs` 3,303 行自建 `Cmp/CondAtom/Trigger/Intent/Effect/RuleDef/RULES(44)`；`wb_sim` 生产代码对 `wb_data` 仍零引用（`use wb_data as _;`）。
- **P0-5 PassGrid 归属死锁：待合**——`fix/arch-passgrid-cell-fix @ f9c6a06` 实现方案 A（`wb_api::path` + `impl wb_api::PassGrid for wb_world::WorldMap` + `wb_sim::path_bridge`），未合。
- **P0-6 UI 抽象：待合（需改造）**——`feat/i5-first-screen @ e41b7fb` 已实现 `UiBackend/NullUiBackend/UiFrame/Screen/ScreenRegistry/Theme/i18n/InputMap/UiAction/UiState` + 4 屏 + 10 张截图；但存在越层依赖、自建组合根、`UiBackend` 契约过窄与 `TestEntity` 进生产等合并前必须处理的问题。

**计数**：首轮 P0 完全已修 0 / 部分已修 2（P0-1、P0-2）/ 待合 3（P0-3、P0-5、P0-6）/ 仍在 1（P0-4）；**main 新 P0 = 0**（`check_layering` 0 FAIL），**合并前潜在 P0 风险 3 项**（first-screen 越 R0 依赖、audio-kira 第三方白名单、v0-05/v0-01 与组合根的 add/add 与 `PowerHandler::apply` 冲突）；**新 P1 6 项、新 P2 5 项**（见 §6）。

---

## 1. 现状 AS-IS 与度量复跑

### 1.1 快照与仓库状态

| 项 | 值 |
|---|---|
| `game` main HEAD | `53b5d43754561c4b5438702b663fefc77b55fdf3`（2026-12-17 23:23:34 +0800） |
| 未合分支 | 25 行（`git branch --no-merged main`；含 `feat/v0-12-hud-panels` 与 `feat/i5-first-screen` 同 tip `e41b7fb`、`feat/v0-03-save-roundtrip`/`feat/v0-04-content-bundle`/`feat/v0-17-chronicle-feed` 等基于 `45353a2` 演化） |
| linked worktree | 41 行（main + 40 个，含 `_review-*` 临时 detach 与在飞分支） |
| 自脚本基线 `1a8754d` 后的合并 | `bef6e66` pipeline-roundtrip → `096e541` wx → `46f4fda` content-batch2 → `b574f0c` wbnet → `8b3d26e` i5-atlas → `6e43b77` m1-gen-spinup-preview → `3d59423` v0-slice-scenarios → `53b5d43` arch-sim-composition-root（期间另有 `fix/m14-hash-patrol-c` 等已合分支） |
| 审计窗口事件 | `4a61c4c`（v0-05 merge，23:36:46）→ `reset --hard 53b5d43`（23:38:36）；`crates/wb_sim/src/session/mod.rs` add/add 冲突，回退后干净 |
| 脚本结果 | `Status: WARN (P0=0, WARN=71, crates=13, files=261, LOC=201226, pub=10642, unsafe=0, hollow=8, dupTypes=36, oversized=89)`；`--strict` 语义下 exit 0 |

### 1.2 依赖矩阵（声明层，`cargo metadata @ 53b5d43`）

```text
crate         层 内部依赖(声明)                                   第三方                空壳边
wb_core       L0 —                                              —                     -
wb_api        L1 wb_core                                        —                     -
wb_data       L1 wb_api, wb_core                                blake3, ron, serde    -
wb_world      L2 wb_core                                        —                     -
wb_path       L2 wb_core                                        —                     -
wb_mod        L2 wb_data                                        ron, serde            -
wb_sim        L2 wb_api, wb_core, wb_data, wb_path, wb_world    —                     wb_data, wb_path
wb_save       L3 wb_api, wb_core, wb_data, wb_world             —                     wb_data
wb_net        L3 wb_api, wb_core, wb_save                       —                     wb_save
wb_narrative  L3 wb_api, wb_core, wb_save                       —                     -
wb_render     L4 wb_api, wb_core                                —                     wb_core
wb_app        L4 wb_api, wb_core, wb_render                     bevy?（optional）      wb_core
wb_headless   L4 wb_api, wb_core, wb_data, wb_path, wb_save,    —                     wb_data, wb_path
                  wb_sim, wb_world
```

判定：
1. **依赖方向零违规**：所有直接边 ∈ R0 v0.3 §3.1 允许列（脚本 `LAY-DEP-01` 0 命中）；无环（`LAY-DEP-04` 0）；无反向；无 `wb_script`；`bevy` 仅 `wb_app` optional + `feature = "bevy_view"`（默认关，`crates/wb_app/Cargo.toml` `[features] default = []`）；传递闭包禁止项 0 命中（`LAY-DEP-06` 0）。
2. **新依赖边**：相对 `1a8754d` 脚本基线 **0 条新增**（`wb_mod` 的 `serde/ron` 与 `wb_net` 的 `wb_save` 声明边当时已存在）。第三方过渡项仅剩 `wb_data → blake3 =1.8.9`（`LAY-DEP-02` P2 过渡）。
3. **空壳边 15→8**（改善 47%）：`wb_app→wb_core`（declared-unused）、`wb_headless→wb_data`/`wb_path`、`wb_net→wb_save`、`wb_render→wb_core`、`wb_save→wb_data`、`wb_sim→wb_data`/`wb_path`（后 7 条均为 `use wb_x as _;`）。`wb_mod`/`wb_net` 占位期空壳边随实现合入消除；`wb_save→wb_world`、`wb_sim→wb_world`、`wb_headless→wb_sim/wb_save/wb_world/wb_api/wb_core` 已成为**真实使用边**（`wb_sim::session`、`wb_save::world_hash`、`wb_headless::sim_save/real_driver`）。
4. **内核墙钟新增越界**：`wb_world/src/gen/progress.rs:881,1015,1049` `Instant::now()`（3 处，生成任务耗时遥测）——`wb_world` 不在脚本 `CLOCK_ALLOWED`（仅 `wb_headless`/`wb_app`）或 `CLOCK_KNOWN`（`wb_path`）内，报 `LAY-CLK-01` P2「越界」；`wb_path/src/queue.rs` 2 处为已知遥测豁免。
5. **内核 I/O**：`wb_data` 8 处 `std::fs`（`crates/wb_data/src/load.rs:36,395,424,466,472,510,520,642,551`，`read_dir/load_dir`，`LAY-IO-01` P2 过渡期允许）；`wb_headless` 11 处、`wb_mod` 1 处（`manifest.rs:543`）为允许的宿主侧。

### 1.3 度量对比（首轮 `d422a0c` / 脚本基线 `1a8754d` / 本轮 `53b5d43`）

**A. 首轮报告口径（`arch-layering-u38.md §1.2` @ `d422a0c`）→ 本轮脚本口径 @ `53b5d43`**（口径略异，仅作量级对比）

| crate | 首轮 LOC | 本轮 LOC | 变化 | 首轮 pub 行 | 本轮 pub 行 | 本轮 files | 本轮 `#[test]`（src） | 本轮状态 |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| `wb_core` | 7,688 | 7,811 | +1.6% | 259 | 268 | 11 | 135 | 稳定；`blake3` 单源 |
| `wb_api` | 2,106 | 2,394 | +13.7% | 227 | 265 | 8 | 15 | +`sim.rs`（SimDriver） |
| `wb_data` | 12,192 | 12,474 | +2.3% | 823 | 830 | 16 | 19 | 稳定；外部 blake3 仍在 |
| `wb_world` | 26,961 | 37,434 | +38.9% | 1,394 | 1,574 | 50 | 255 | +`hash/`（`d7f7d78`）+`gen/{progress,seed_share}` |
| `wb_path` | 7,014 | 7,176 | +2.3% | 378 | 382 | 8 | 67 | 未变（等 passgrid 分支） |
| `wb_mod` | 19（占位） | 7,874 | 已实现 | 0 | 409 | 12 | 21 | `899a1f5` 合入 |
| `wb_sim` | 38,463 | 58,605 | +52.4% | 2,119 | 3,088 | 60 | 375 | +`poli`/`wx`/`session` |
| `wb_save` | 8,945 | 13,580 | +51.8% | 503 | 679 | 25 | 116 | +`timeline/`、`codec/error` |
| `wb_narrative` | 5,774 | 5,774 | 0% | 421 | 421 | 10 | 28 | 未变 |
| `wb_net` | 17（占位） | 9,385 | 已实现 | 0 | 571 | 13 | 76 | `b574f0c` 合入 |
| `wb_render` | 18,277 | 26,247 | +43.6% | 1,207 | 1,601 | 31 | 186 | +`atlas/` 8,077 行（`8b3d26e`） |
| `wb_app` | 1,113 | 1,113 | 0% | 47 | 46 | 2 | 6 | 未变（首屏分支未合） |
| `wb_headless` | 7,693 | 11,359 | +47.7% | 447 | 508 | 15 | 66 | +`real_driver/sim_save/scenario_runner/gen_progress` |
| **合计** | **136,262** | **201,226** | **+47.7%** | **7,673** | **10,642** | **261** | **1,365** | 13 active crate |

**B. 脚本同口径基线对比（`workspace/state/arch_metrics_baseline.json @ 1a8754d` → `@ 53b5d43`）**

| 指标 | 基线 | 当前 | 变化 |
|---|---:|---:|---|
| LOC | 165,183 | 201,226 | +21.8% |
| pub 行 | 8,887 | 10,642 | +19.7% |
| unsafe | 0 | 0 | 0 |
| 空壳边 | 15 | 8 | −7 |
| 跨 crate 同名类型 | 25 | 36（watchlist 29） | +11 |
| 超大文件（>800） | 71（hard 32） | 89（hard 35） | +18 |
| `#[test]`（src 口径） | 1,207 | 1,365 | +158 |
| TODO / FIXME / HACK | 72 / 0 / 0 | 73 / 0 / 0 | +1 |
| `#[allow]` 全部 / 生产 | 36 / — | 42 / 41 | +6 |
| unwrap / expect / panic / unreachable | 2 / 18 / 2 / — | 10 / 80 / 2 / 5 | 见下注 |
| fs 命中（生产） | 15 | 20 | +5 |
| 时钟命中（生产） | 6 | 13 | +7 |

> **panic 指标口径注（重要）**：本轮 `wb_world` 生产 panic 面 6→75 的暴涨几乎全部是**脚本误计**：`crates/wb_world/src/gen/progress_tests.rs`（59 个 `.expect(` + 6 个 `.unwrap()`）是测试文件，但文件名不匹配脚本 `isTestPath`（仅 `tests.rs`/`bench.rs`/`benches.rs` 或目录 `tests/`），被计入生产代码。剔除 `*_tests.rs` 后，真实生产路径 panic 面为：`wb_core` 1（`blake3.rs:302` 带 `// invariant:` 风格 expect）、`wb_data` 3（`generator.rs:123,157`、`index.rs:1391`）、`wb_mod` 6（`deps.rs:521`、`manager.rs:123`、`manifest.rs:306,309`、`patch.rs:766`、`overlay.rs:1767` unreachable）、`wb_narrative` 4（`value.rs:380,457,482,496` 为 `self.expect(b)` 方法调用非 panic —— 误报）、`wb_path` 2（`flow.rs:408`、`queue.rs:735`）、`wb_render` 1（`atlas/palette.rs:745`）、`wb_save` 2（`fixture.rs:271,483` 测试夹具）、`wb_sim` 3（`ai/rules.rs:2010` 带 `// invariant:`、`ai/step.rs:331 panic!`、`econ/state.rs:77`）、`wb_world` 2（`eco.rs:398`、`elem/layer.rs:238` unreachable）。**真实新增违纪**：`wb_mod` 5 expect + 1 unreachable、`wb_render::atlas` 1 expect、`wb_world` 2 unreachable、`wb_sim` 1 panic（均在已合新模块内）；H-11（生产 unwrap/expect 清理）仍未关闭。建议：`check_layering.mjs` 的 `isTestPath` 增补 `_tests.rs` 后缀，或统一测试文件命名（`gen/progress/tests.rs`），避免后续基线漂移误报。

### 1.4 跨 crate 同名类型（36 个，watchlist 29；新增 11 个）

**新增 11 个（脚本漂移提示）**：
- `HashCadence`：`wb_core/src/hash.rs:154`（enum，权威）vs `wb_net/src/hash.rs:578`（struct，本地重复，**真冲突**）；`HashKind`：`wb_net/src/hash.rs:709` vs `wb_world/src/hash/cadence.rs:252`（同名异义）。
- `IgniteCause`：`wb_sim/src/wx/hazard.rs:357`（`Ember/Lightning/Lava/VolcanoBomb/Meteor`）vs `wb_world/src/elem/bridge.rs:48`（`Elem/Lava/Spark/Hazard/Power`）——**真冲突**，`wx` 调 `HazardSink::ignite(cause)` 的语义与 `elem::bridge` 桥接枚举不一致，需单一 owner（建议 `wb_world::elem::bridge::IgniteCause` 加变体或 `wb_api` 纯类型）。
- `BatchVerdict`（`wb_net/src/peer_buffer.rs:73` vs `wb_sim/src/command.rs:100`）、`CommandEnvelope`（`wb_net/src/command.rs:40` vs `wb_sim/src/command.rs:40`，`wb_net` 为 `Command` 别名，语义近但双定义）、`Role`（`wb_data/src/dsl/atoms.rs:77` vs `wb_net/src/peer.rs:73`，异义同名）、`JsonValue`（`wb_headless/src/json.rs:10` vs `wb_render/src/atlas/json.rs:15`，后者位于私有 `mod json`，未导出，低风险）、`Rect`（`wb_path/src/types.rs:147` vs `wb_render/src/atlas.rs:266`，异义）、`Season`（`wb_data/src/schema/creature.rs:240` vs `wb_render/src/lighting.rs:50`，异义）、`StepReport`（`wb_api/src/sim.rs:73` vs `wb_world/src/gen/progress.rs:543`，异义，前者为驱动步进报告后者为生成步报告）、`Writer`（`wb_net/src/codec.rs:10` vs `wb_save/src/codec.rs:14`）、`CheckResult`（`wb_headless/src/scenario_runner.rs:83` vs `wb_world/src/gen/validate.rs:42`）。
- 未新增但仍在的 watchlist：`Cell`/`Layer`（`wb_api`/`wb_path`/`wb_world`）、`Phase`、`Q12`、`Command`、`FirstDivergence`、`Cmp/Condition/Effect/Intent/RuleDef/Trigger/NeedKind/PeriodicBucket`（`wb_data` vs `wb_sim`）、`GenOutput`（`wb_data::generator` vs `wb_world::gen`）、`Loaded`（`wb_data::load` vs `wb_save::container`）、`PatchOp/PatchList/PatchValue`（`wb_data` vs `wb_mod`）、`Poll`、`Reaction`、`Reader`/`Writer`、`CueKind`、`Value`、`Recently resolved`：`Settlement`（`wb_sim::econ` 与 `poli` 两份，**同 crate 内**）、`LifeEvent`/`LifeEventKind`/`NeedKind`/`Needs`/`HazardKind`/`RelKind`/`ChronicleEntry`（均在 `wb_sim` 同 crate 内双份，跨 crate 脚本不报，人工核对仍在：`econ/settlement.rs:150` vs `poli/settlement.rs:87`；`life/events.rs:37,189` vs `ai/life.rs:77`、`poli/mod.rs:789`；`life/needs.rs:78,269` vs `ai/utility.rs:60,108`；`life/health.rs:148` vs `wx/params.rs:752`；`life/relations.rs:30` vs `story/observer.rs:102`；`story/chronicle.rs:110` vs `poli/mod.rs:774`）。
- 首轮 §1.6 列出的合并前冲突多数已随合并解决（`i5-atlas` 的 `atlas.rs`+`atlas/` 共存合法：Rust 2018 文件模块 + 同名目录；`AnimState/AnimEventKind/AnimPlayer` 单一来源 `wb_render::anim`；`i6-poli`/`i6-story` 的 `RelKind` 等未跨 crate 泄露；`wb_mod::PatchOp` 保留本地闭集但改名未做）。

### 1.5 其它源码级指标

- **`pub use *` 通配 11 处**（首轮 6 处）：`wb_api/src/lib.rs:50,52,53,54,56,57`（6 条，未改）；新增 `wb_sim/src/wx/mod.rs:30,37,38,39`（4 条）与 `wb_world/src/lib.rs:124`（`pub use crate::r#gen::*;`，1 条）。
- **超大文件 >800 行 89 个（>1500 行 35 个）**；Top：`wb_sim/src/story/tests.rs` 5,030（test）、`wb_render/src/audio/table.rs` 4,116、`wb_data/src/validate.rs` 4,060、`wb_world/src/edit/tests.rs` 3,916（test）、`wb_sim/src/wx/tests.rs` 3,704（test）、`wb_sim/src/ai/rules.rs` 3,303、`wb_headless/src/scenario_file.rs` 2,690、`wb_sim/src/poli/tests.rs` 2,433、`wb_mod/src/patch.rs` 2,292、`wb_sim/src/story/event.rs` 2,244、`wb_sim/src/poli/mod.rs` 2,232、`wb_render/src/atlas/atlas_meta.rs` 2,194、`wb_net/src/peer.rs` 2,038、`wb_sim/src/wx/hazard.rs` 2,003、`wb_world/src/gen/seed_share/tests.rs` 1,985、`wb_mod/src/overlay.rs` 1,949、`wb_sim/src/wx/weather.rs` 1,927、`wb_render/src/audio/tests.rs` 1,854。
- **pub 面（脚本 `pub_items`）**：`wb_sim` 58 个 `pub mod`/56 `pub use`/800 `pub fn`/772 `pub const`；`wb_world` 27 `pub mod`/477 `pub fn`；`wb_render` 26 `pub mod`/373 `pub fn`/610 `pub const`；`wb_headless` 12 `pub mod`；`wb_net` 15 `pub mod`（`mod`+`pub mod` 口径见脚本）。
- **`#![warn(missing_docs)]`**：仍仅 `wb_app`、`wb_render`、`wb_save` 三处（`crates/wb_app/src/lib.rs:29`、`wb_render/src/lib.rs:59`、`wb_save/src/lib.rs:67`）。
- **crate README**：0 个；`docs/HOLLOW_EDGES.md`、`docs/API_SURFACE.md`、`docs/ARCH_METRICS.md` 均不存在；`docs/ARCHITECTURE.md` 头部仍写「状态：I0（2026-12-17；fix-i0-contract 修复后）」且依赖图缺 `wb_world→wb_api/data`、`wb_data→wb_api`、`wb_save→wb_world` 等当前事实；`docs/DEV_STANDARDS.md:83` 仍写「当前零第三方依赖」、`wb_data` 表未列 `blake3`、`wb_render` 表仍写允许 bevy。
- **CI**：`.github/workflows/ci.yml` 仍无 `check_layering` job（仅注释提及）；`deps` job 白名单 `normal_third_party` 含 blake3/ron/serde 等（与 `wb_data`/`wb_mod` 匹配），无 `bevy_kira_audio`/`kira` 闭包（`feat/i6-audio-kira` 合并前若启用 feature 构建需扩表）；`verify_all.mjs` 已含 `arch.layering`（main-health-check-r1 实测 WARN 不阻断）。

---

## 2. 首轮 P0 逐项核对

| P0 | 首轮问题 | 现状判定 | 关键证据（`game` 相对路径） |
|---|---|---|---|
| **P0-1** | 契约空转 + 无组合根（7 trait 生产实现=0） | **部分已修（主链路已通）** | 见 §2.1 |
| **P0-2** | 哈希/BLAKE3 多源（M-14） | **部分已修（3 项关闭，4 项余留）** | 见 §2.2 |
| **P0-3** | 类型多源（Layer/Cell/Phase/Q12/Command/FirstDivergence/HashCadence） | **待合（main 仍在；修复分支未合）** | 见 §2.3 |
| **P0-4** | `wb_sim::ai` 平行 DSL | **仍在（无修复分支）** | 见 §2.4 |
| **P0-5** | PassGrid 归属死锁 | **待合（方案 A 已实现于分支）** | 见 §2.5 |
| **P0-6** | UI 抽象缺位 | **待合（分支已实现，需改造）** | 见 §2.6 |

### 2.1 P0-1 契约空转 + 无组合根：**部分已修**

**已落地（合并 `53b5d43`，`feat/arch-sim-composition-root @ 050fb27`）**：
- 组合根：`crates/wb_sim/src/session/host.rs:330` `pub struct SimSession`、`:358` `pub type Simulation = SimSession`（别名）；结构为 `wb_world::WorldMap` + `Scheduler` + `TimingWheel` + `CommandQueue` + `BudgetGuard` + `EditState` + 可插拔 `Vec<Box<dyn SimSystem>>`（`session/systems.rs:75+ trait SimSystem: Send`，内置 `EconSystem/LifeSystem/AiSystem/StorySystem/PoliSystem` 适配器，可整体关闭或替换；`tests/session_root.rs:553,610` 覆盖）。
- **wb_api 7 个跨层 trait 现在全部有生产实现**：
  - `impl WorldView for SimView` —— `crates/wb_sim/src/session/view_source.rs:119`；
  - `impl wb_api::ViewSource for SimSession` —— `view_source.rs:166`；
  - `impl HookHost for SimSession` —— `host.rs:1104`；
  - `impl PowerHandler for SimSession` —— `host.rs:1126`；
  - `impl SnapshotSource for SimSession` —— `host.rs:1164`；
  - `impl SaveSectionProvider for SimSession` —— `host.rs:1179`（段 16 `world_state`，`SECTION_WORLD_STATE`）；
  - `impl SectionWriter for SectionBuffer` —— `session/save.rs:92`。
- 驱动契约上移：`crates/wb_api/src/sim.rs:177` `pub trait SimDriver: Sized`（`SimParams`/`StepReport`/`TraceEvent` 同文件；`wb_headless/src/driver.rs:11` 兼容重导出，`wb_headless` 公共路径不变）。
- 真实驱动：`crates/wb_headless/src/real_driver.rs:109` `impl SimDriver for RealDriver` 包装 `SimSession`；`crates/wb_headless/src/cli.rs:903-905` `scenario --driver sim|real` 走 `RealDriver`（默认 `toy`）；`crates/wb_headless/src/sim_save.rs` 宿主适配层写读 WBSV（含段 16，文件 I/O 只在宿主层，符合 R0）；测试 `crates/wb_headless/tests/sim_driver.rs`（281 行）+ `crates/wb_sim/tests/session_root.rs`（692 行，21 个测试）。
- 确定性/哈希：`host.rs` 的 `state_hash`/`world_hash` 用 `wb_core::blake3`（`host.rs:866,1006-1041`），`STATE_HASH_PERIOD=50`/`WORLD_HASH_PERIOD=400`（`host.rs:62,64`），状态哈希/存档/读档续跑测试（`session_root.rs:118,156,471,511,674`）。

**余项（未闭合）**：
1. `wb_app` 仍未接组合根：`crates/wb_app/src/lib.rs:235` `impl WorldView for DemoWorld` 是唯一视图；`crates/wb_app/Cargo.toml` 仅依赖 `wb_core/wb_api/wb_render`，无 `wb_sim/wb_save`；`main.rs` 仅 `--smoke`/可选 bevy_view 截图。修复在未合分支 `feat/i5-first-screen`（但其实现方式见 §2.6/§4.7，不宜直接合）。
2. 夹具/演示未降级：`wb_headless/src/lib.rs` 仍 `pub use toy::ToyDriver`，且 `cli.rs:958` `bench` 仍固定 `<ToyDriver>`（真实 driver 只接了 scenario）；`wb_save/src/lib.rs:101` 仍 `pub use fixture::TestSim`；`wb_app` 的 `DemoWorld/build_scene/run_smoke` 仍全部 `pub`。
3. `SimDriver::state_hash()->u64` 仍是 8 字节投影（`real_driver.rs` 取 `StateHash.world_hash` 前 8 字节），非 `wb_api::StateHash`（32 B），与 G2/`TYPE-17` 目标形态有差（审校 INBOX 已记 P2）。
4. `SimView` 持 `Arc<RwLock<WorldMap>>` 活视图、`snapshot(_tick)` 忽略 tick（`view_source.rs:46-53,97-116`），尚未达到「按 tick 快照/三缓冲」语义；`PowerHandler` 仍为占位（`host.rs:1126-1162` 仅写 `moist`/双回执），与未合 `v0-01`（删 `apply`）和 `i6-powers-handlers`（`PowerHost`+15 变体）**三方冲突**（INBOX `review-simroot-bootstrap` 已实测合并 v0-01 后 `E0407`）。
5. `wx` 尚未注册为 `SimSystem`/`WeatherSystem`（`systems.rs` 仅 5 个内置适配器），`parts.weather` 恒零；`pop_due` 的 `wheel_out` 被丢弃（`tick.rs:246-248`）。

**结论**：P0-1 的「契约空转/无组合根」主因已在 main 消除（7/7 trait 有生产实现、SimDriver 统一、RealDriver 可用）；余项归 V0-02 收口与首屏改造，故判 **部分已修**。

### 2.2 P0-2 哈希/BLAKE3 多源：**部分已修**

**已关闭**：
- **BLAKE3 实现单源**：唯一实现在 `crates/wb_core/src/blake3.rs`（1,365 行，官方向量 + `Digest32`）；`crates/wb_world/src/hash/blake3.rs:24-29` 为 `Blake3Hasher = wb_core::blake3::Hasher`、`blake3_hash → wb_core::blake3::hash` 薄重导出；`crates/wb_save/src/blake3.rs:17-19` 重导出 `wb_world::hash::{Blake3Hasher, blake3_hash, blake3_hex}`。`find crates -name '*blake3*'` 仅剩 `wb_core/src/blake3.rs` 一处实现文件。
- **`HashCadence` 纯类型唯一**：`crates/wb_core/src/hash.rs:154` `pub enum HashCadence`（`Every(400)/OnSave/OnCommand/OnCheckpoint`），`wb_save/src/world_hash.rs:120` 重导出；`wb_world::hash::HashSchedule` 为调度扩展配置（不进回放头）。首轮「`wb_save` enum vs `wb_world` struct 不兼容」已由 `i1-wbhash` 合并消解。
- **`world_hash` 单源（WBH2）**：`crates/wb_save/src/world_hash.rs:65,368` `WBH2 ‖ domain ‖ clock/ids ‖ "L" ‖ wb_world::hash::world_layer_hash(grid) ‖ "R" 实体 ‖ "F" 事件`；世界层规范化唯一实现在 `wb_world::hash::world_layer_hash`；`wb_world::hash::{ElemLayerPart, ChunksStatePart, world_layer_hash_with_parts}` 已备。
- **`wb_sim::session`** 的 `state_hash/world_hash` 直接使用 `wb_core::blake3`（`session/host.rs:866,1006-1041`）。

**余留（4 项）**：
1. `wb_data` 直依赖外部 crate：`crates/wb_data/Cargo.toml:22 blake3 = "=1.8.9"`；`crates/wb_data/src/hash.rs:53-55 blake3_32()` 调 `blake3::hash`；`wb_mod/src/hash.rs:19` 又经 `wb_data::hash::blake3_32` 间接使用。脚本 `LAY-DEP-02` P2 过渡项仍在（输出与 `wb_core::blake3` 一致，但依赖/许可/编译闭包未收口）。
2. `wb_world::gen::hash::Hasher256` 草案仍在：`crates/wb_world/src/gen/hash.rs:21`（4×u64 非密码学草案），被 `gen/steps_final.rs:107,279,296,412`（`WBHASH256-DATA/CONTENT/WORLD/STEP`）、`gen/progress.rs:428`（`WBHASH256-PREVIEW`）、`gen/seed_share/*`（`gen_content_hash`）使用；`full_stack.rs` 头注也承认「仍为生成期草案 `Hasher256`（非 blake3）」；`GEN_VERSION` 未 bump、金值未重录。
3. `wb_net` 哈希占位与本地类型：`crates/wb_net/src/hash.rs:44` `PlaceholderDigest32`（4 路 `mix64`，**非密码学**）被 `PartsHasher`（:239,:247）、`hash_subset`（:138,:153）用于 `PartsHash`/`SyncRing`/失步诊断；`:578 pub struct HashCadence`（本地周期 struct）与 `:709 pub enum HashKind` 为重复定义（应改用 `wb_core::HashCadence` / `wb_world::hash::HashKind` 或 `wb_api` 纯类型）。
4. `wb_narrative/src/hash.rs:28 digest32()` 仍调 `wb_save::blake3::hash`（虽薄重导出到 `wb_core`，但 L3 `wb_narrative→wb_save` 的耦合仅为此一处；应直连 `wb_core::blake3`）。另 `wb_save::state_hash_light`（`WBL1`）与 `wb_world::hash::LightStateHash`/`StateHashCache` 仍两套「轻量」语义（P2-7 旧账）。

**结论**：首轮最危险的「四份 BLAKE3 + 两套 world_hash 字节流」已消除（单实现 + WBH2）；余留集中在生成期草案哈希（`Hasher256`）、`wb_data` 外部依赖与 `wb_net` 占位/本地类型。判 **部分已修**。

### 2.3 P0-3 类型多源：**待合（main 仍在）**

**main @ 53b5d43 仍存在**：
- `Layer`：`crates/wb_api/src/ids.rs:83` 仍仅 3 变体（`Ground=0/Sky=1/Cave=2`，`TODO(v0.3)`）；`crates/wb_path/src/types.rs:92` 本地 6 层；`crates/wb_world/src/terrain.rs:512` `Layer`（字段分层 Hot/Warm/Cold/Derived）。
- `Cell`：`wb_api/src/ids.rs:122` 与 `wb_path/src/types.rs:44` 双份（且 `wb_path::Cell` derive `Ord` 为列主序，`wb_api::Cell` 手写 `Ord` 为行主序，首轮 B 线已指出对拍会变 golden）；`wb_world/src/elem/bridge.rs:25 CellCoord`、`wb_world/src/edit/op.rs:25 CellPos` 仍是裸坐标。
- `Phase`：`wb_core/src/sys.rs:38` vs `wb_sim/src/phase.rs:49`（`to_core/from_core` 互转）。
- `Q12`：`wb_core/src/fixed.rs:78` vs `wb_data/src/q12.rs:18`。
- `Command`：`wb_api/src/command.rs:52` vs `wb_headless/src/scenario_file.rs:105`（场景 DSL 仍叫 `Command`）。
- `FirstDivergence`：`wb_save/src/world_hash.rs:273`（`tick/part/expected[32]/actual[32]/detail`）vs `wb_headless/src/report.rs:387`（`tick/kind/expected:String/actual:String/observer/action/event/resource_delta`）——字段集不兼容。
- `HashCadence`：`wb_core/src/hash.rs:154` 权威 + `wb_net/src/hash.rs:578` 本地重复（本轮新增的重复项）。

**待合分支 `fix/arch-passgrid-cell-fix @ f9c6a06`（worktree `game-worktrees/arch-passgrid-cell-fix`，未合 main）已备内容**：
- `crates/wb_api/src/ids.rs`：`Layer` 扩 6 层（`Ground=0,Water=1,Bed=2,Air=3,Cave=4,Sky=5`，`Default=Ground`、`COUNT/ALL/index/from_index`），`Cell` 增 `at/idx/layer()`；`wb_api/src/path.rs`（191 行）新增 `PassGrid/Profile/Mode/Adjacency/DIR4/DIR8/C_STRAIGHT/C_DIAG/MIN_STEP_COST`；`wb_api/src/lib.rs` 增加 `pub mod path` 与显式重导出。
- `crates/wb_path/src/types.rs` 删除本地 `Cell/Layer/DIR*/代价常量`，改 `pub use wb_api::ids::{Cell, Layer}` 与 `pub use wb_api::path::{...}`；`wb_path/src/grid.rs` 仅保留 `TestGrid`；`wb_path/Cargo.toml +wb_api`（允许列内）。
- `crates/wb_world/src/passgrid.rs`（396 行）实现 `impl wb_api::PassGrid for WorldMap`；`wb_world/src/terrain.rs` 将 `Layer` 更名 `FieldLayer`（保留 `pub type Layer = FieldLayer;` 兼容别名）；`wb_world/src/lib.rs` 导出；`wb_world/Cargo.toml +wb_api`（允许列内）；`wb_world/src/edit/op.rs:25 CellPos`、`elem/bridge.rs:25 CellCoord` 各 +23/+22 行适配。
- `crates/wb_sim/src/phase.rs` 时间常量改用 `wb_core::TimeConsts`（编译期断言同值，消除 6 处重复时间常量）；`wb_sim/src/lib.rs` 增 `path_bridge`，`wb_save/src/replay.rs`、`wb_render/{anim,lighting}.rs`、`wb_data/src/api.rs` 适配；测试 `crates/wb_sim/tests/arch_passgrid_cell.rs`（402 行）/`docs/ARCH_PASSGRID_CELL_FIX_REPORT.md`。
- **未覆盖**：`wb_sim::phase::Phase` 仍本地（仅时间常量改单一来源，未 re-export `wb_core::Phase`）；`wb_data::Q12`、`wb_headless::scenario_file::Command`、`FirstDivergence`、`wb_world::terrain::Layer` 兼容别名是否保留需评审（G1 要求删除/改名）；`wb_net::HashCadence` 未在该分支处理。
- 另有 `feat/v0-01-wbapi-contracts @ 45353a2`（11 文件 +2,677 行）为 `wb_api` 契约增量（`GameSession/TickReport/SessionEvent`、`ChronicleView`、`ContentSource/Bundle`、`SaveCodec` 端口、`EntityExtView`），属契约层扩展，与类型统一互补、同样未合。

**结论**：**待合**（合并 `fix/arch-passgrid-cell-fix` 后 Layer/Cell/PassGrid/时间常量可关闭；Phase/Q12/Command/FirstDivergence/HashCadence 仍需后继小修或 v0-01/后续批次收口）。

### 2.4 P0-4 `wb_sim::ai` 平行 DSL：**仍在**

- `crates/wb_sim/src/ai/rules.rs` 3,303 行：`:215 Cmp`、`:267 CondAtom`、`:320 CondNode`、`:745 Trigger`、`:784 Intent`、`:904 Effect`、`:932 RuleDef`、`:1018 pub const RULES: &[RuleDef]`（44 条样例规则）；`ai/utility.rs:60/108 NeedKind/Needs`；`ai/life.rs:77 LifeEventKind`；对照 `wb_data/src/dsl/atoms.rs:{31 Cmp,128 Trigger,176 Condition,434 Effect}`、`wb_data/src/schema/rule.rs:21 RuleDef`、`wb_api/src/command.rs:147 Intent`、`wb_sim/src/life/needs.rs:{78 NeedKind,269 Needs}`、`life/events.rs:37 LifeEventKind` —— **同名异义全部仍在**（跨 crate 脚本报 `Cmp/Condition/Effect/Intent/RuleDef/Trigger/NeedKind/PeriodicBucket` 8 项，同 crate 的 `Needs/NeedKind/LifeEventKind` 不被脚本报但仍在）。
- `wb_sim` 生产代码对 `wb_data` 的引用数 = **0**（`crates/wb_sim/src/lib.rs:108 use wb_data as _;`，仅测试/README 提及）；`ai/mod.rs:36` 注释仍写「`wb_data::dsl::atoms` 目前仅在未合并分支 `feat/i2-wbdata` 上」——该注释**已过时**（`wb_data` 早已在 main）。
- `wb_sim::freq`（1,724 行）仍自带 `freq.ron` 极简解析器（`FREQ_RON_DRAFT`/`load_ron`），未迁 `wb_data`。
- 唯一有利变化：待合 `feat/i3-m5-custody-jobs-build` 的 `custody/{sim,works}.rs` 已引用 `wb_data::ContentDefs`（`RecipeRegistry::from_content`，数据驱动编译配方）——说明后续模块可以正确消费 `wb_data`，但 `ai` 仍是平行实现。
- **无在飞修复分支**（`git branch --no-merged main` 中无 ai-dsl 任务）。判 **仍在**（OPEN，H-04 非阻塞但属首轮 P0）。

### 2.5 P0-5 PassGrid 归属死锁：**待合**

- main：`crates/wb_path/src/grid.rs:127` `pub trait PassGrid`，`:242` 仅 `impl PassGrid for TestGrid`；`wb_world` 无实现；`wb_world`/`wb_path` Cargo 依赖均只有 `wb_core`（互不依赖，遵守 R0，但孤儿规则死锁未解）。
- 待合 `fix/arch-passgrid-cell-fix @ f9c6a06`（单 commit，24 文件 +1,716/−370）：方案 A 已完整落地——`wb_api/src/path.rs` 为纯 trait/数据；`wb_world/src/passgrid.rs` `impl wb_api::PassGrid for WorldMap`（地形→通行性映射：`stand/step/occludes/profile/chunk_revision/revision/size`）；`wb_path` 算法只认 `wb_api::PassGrid`；`wb_sim/src/path_bridge.rs`（197 行）提供 `plan_path/profile_of/stand_cost/step_cost` 生产桥接；`wb_sim/tests/arch_passgrid_cell.rs`（402 行）对拍；依赖边仅新增 `wb_path→wb_api`、`wb_world→wb_api`（均在 R0 允许列内，**不破坏分层**）。
- 合并注意：`wb_api::Layer` 判别值由 3 变体改为 6 层（`Sky 1→5`、`Cave 2→4`）是 `[CONTRACT-CHANGE]`，需同步 R0 v0.4 类型登记、金值/`Cell` 排序对拍（`wb_path` 原列主序 → `wb_api` 行主序）；`wb_world::terrain::Layer` 保留兼容别名需按 G1 到期删除。
- 判 **待合**。

### 2.6 P0-6 UI 抽象：**待合（需改造）**

- main：`wb_app` 仍 2 文件（`lib.rs` 33,766 B、`main.rs` 9,394 B；1,113 LOC，46 pub 行，6 测试），无 `ui/`；`wb_render/src/ui.rs` 仍仅布局/度量常量（`UiRect/UiLayout/UiScale/measure_text/UiInstance` 等）；`wb_api::ui` 仍为 `Tool/Pickable/Overlay/PreviewState` 占位。
- 待合 `feat/i5-first-screen @ e41b7fb`（36 文件 +8,654/−139；`feat/v0-12-hud-panels` 与它同 tip）：新增
  - `wb_app/src/ui/{mod,font,i18n,theme}.rs`（715/517/151/113 行）：`pub trait UiBackend { type Output; fn render(&mut self, frame: &UiFrame) -> Self::Output; }`、`NullUiBackend`、`UiFrame`/`DrawOp`/`UiHit`/`hit_test`、`pub trait Screen: Send + Sync`、`ScreenRegistry`（`first_screen()` 注册 4 屏）、`InputAction`/`InputMap`、`Theme`（9 令牌）、`i18n::t`、`UiState`（`MenuVm/NewWorldVm/LoadingVm/WorldHudVm`）、`world_clock`；
  - `screens/mod.rs` 824 行（MainMenu/NewWorld/Loading/WorldHud 四屏，`#[allow(clippy::too_many_arguments)]` 辅助函数）；`state.rs` 747 行（纯逻辑状态机 `AppScreen/AppState/Intent/UiAction/AppRequest`）；`app_shell.rs` 749 行（`AppRuntime` 控制器）；`session.rs` 796 行 + `session/{bridge,tick_clock}.rs`；`input/mod.rs` 160 行；`raster.rs` 585 行（`CpuUiBackend` 软件光栅、PNG 编码、`render_world_rt`）；`headless.rs` 303 行；`atlas.rs` 593 行；`scene.rs` 309 行；`tour.rs` 266 行；`metrics.rs` 216 行；`audio/mod.rs` 99 行（占位 `AudioBackend{emit,drain_log}`，与 `feat/i6-audio-kira` 同路径冲突）；`tests/screenshot_regression.rs` + 10 张截图 + `v0_first_screen_metrics.json`。
- **方向正确之处**：UI 只读 `wb_api::WorldView`（`WorldData` 实现）/`UiState` ViewModel；命中只产 `UiAction`→`AppState::apply_action`→`Intent`；`ScreenRegistry` 可扩展；有 `NullUiBackend` 与 headless 指标；`bevy::*` 仅 `main.rs`（`#[cfg(feature = "bevy_view")]` 区域）。
- **合并前必须处理（架构问题）**：
  1. **越 R0 白名单依赖**：`crates/wb_app/Cargo.toml` 新增 `wb_world`、`wb_sim`、`wb_save`；其中 `wb_app → wb_world` **不在 R0 v0.3 / `check_layering.mjs` 的 `wb_app` 允许列**（脚本会报 `LAY-DEP-01` P0 FAIL）。分支注释自认「R0 v0.3 C-03/CRATE-13 未列 wb_world，建议主进程评估」——合并前必须二选一：改由 `wb_sim::session`/`wb_api` 门面转出生成入口，或走 R0 变更并把 `wb_world` 加入允许列（同时更新 CI 白名单与 `ARCHITECTURE_LAYERING_GUIDELINES §1`）。
  2. **第二套组合根**：`wb_app/src/session.rs` 定义 `GameSession`，直接调用 `wb_sim::life::tick_life`、`econ::step_economy`、`story::tick_story`、`ai::planning_phase_step` 并自建 `Scheduler`/`BudgetGuard`/移动胶水——与 `53b5d43` 合入的 `wb_sim::session::SimSession`（别名 `Simulation`）功能重叠，把「唯一组合根」变成三套（`SimSession`、`wb_app::GameSession`、`v0-05 bootstrap`）。应 rebase 到 `SimSession`，`wb_app` 只做 `SessionBridge`/快照读取/命令上行（G2/G11）。
  3. **夹具进生产**：`wb_app/src/session.rs:22` 使用 `wb_save::{SaveBuilder, SaveReader, TestEntity, WorldMeta}`，`TestEntity` 仍为生产存档实体类型（与 P1-8 同源）；应经 `SimSession` 的 `SaveSectionProvider` + 真实实体段。
  4. **依赖与接口耦合**：`wb_app/src/session.rs:30-31` 直接 `use wb_world::WorldMap`、`wb_world::worldgen::{Pipeline, STEP_COUNT, ...}`（违反 G11「UI 只读 `WorldView`、不 `use wb_world`/`wb_sim` 内部」的精神，虽然 R0 允许 `wb_app→wb_sim` 但不允许直接拼装内部状态机）；`wb_app::input` 只有 `mod.rs` 160 行、无 `InputBackend` trait/脚本化输入（另有 `feat/v0-14-input-script` 在做 `input/{backend,event,keymap,router,state}.rs`，两者会冲突重叠）。
  5. **UiBackend 契约过窄**：`UiBackend` 只有 `render`，无 `hit_test/semantics/resize/wants_pointer`（命中在 `UiFrame::hit_test` 上，可接受但 G11 要求 `UiBackend` 承载 `present/hit_test/semantics/resize`）；无 `PanelRegistry/WidgetRegistry/ToolRegistry/LayerRegistry` 与 RON 派生；`CpuUiBackend` 为自绘软件光栅而非 `bevy_ui 0.20.1`（MVP 可接受，但需主进程对 G11 口径裁决并登记）；无 a11y 语义树/字号缩放/六视口矩阵；`screens/mod.rs` 有 6 个 `.expect(`/`.unwrap()`、`headless.rs` 10 个、`app_shell.rs` 12 个（其中部分应为 `Result`/诊断而非 panic）。
  6. **与 `feat/i6-audio-kira` 的 add/add 冲突**：两边都新增 `crates/wb_app/src/audio/mod.rs`（INBOX `review-i6-audio-kira` P1-3 已记录）——合并顺序需先裁保留 `wb_render::audio::AudioBackend` + `KiraBackend`，删除首屏占位 `audio/mod.rs`。

**结论**：**待合（需改造后合）**；若按建议 rebase 到 `SimSession` + 去 `wb_world` 越层 + 补注册表/契约，可从「3.0 基线」提升到 ~6 分的 UI 架构。

---

## 3. 新合入模块的架构评估

> 下表覆盖自 `d422a0c` 以来合入 `main` 的新模块/包与关键待合分支；评「依赖方向 / 层内边界 / 循环风险 / 同名类型 / pub 面 / 规模 / 结论」。

### 3.1 `wb_sim::session`（组合根，`53b5d43`）——**架构方向正确，需收口**

- 依赖：仅用 `wb_core`/`wb_api`/`wb_world`/`wb_sim` 内部模块（`Cargo.toml` 声明 `wb_data/wb_path` 仍空壳）；不依赖 `wb_save`（存档字节由 `wb_headless::sim_save` 组装，经 `SaveSectionProvider` 取段）——**层边界正确**，符合 L2 不依赖 L3。
- 结构：`session/{mod,host,save,systems,tick,view_source}.rs`（HEAD 中 6 文件 2,744 行：host 1,199 / save 492 / systems 447 / tick 362 / view_source 182 / mod 62）；`SimSystem` 可插拔 + `(phase, order, name)` 全序确定；`SimSession` 提供 `new/submit/step_one/tick/state_hash/world_hash/save_bytes/restore_from_bytes` 等。
- 问题：`SimView` 活视图非快照；`PowerHandler` 占位且与 v0-01/i6-powers 三方冲突；`wx` 未接入；`wheel_out` 丢弃；`host.rs` 1,199 行 + `save.rs` 492 行接近/超 G6 单文件阈值；`session/mod.rs` 与 `v0-05-session-bootstrap` add/add 冲突需并集解决（`pub mod bootstrap;` + 两套 `pub use` 合并）。
- 结论：**核心正向进展**；合并 `v0-05` 时需并集重排 `mod.rs`，并在 V0-02 收口 `GameSession`/`PowerRuntime`/`WeatherSystem`/`SimView` 快照化。

### 3.2 `wb_wx`（`wb_sim::wx`，`096e541`）——**层内合理，但数据双源+同名冲突**

- 规模：`wb_sim/src/wx` 9,633 行（含 `tests.rs` 3,704、`bench.rs`、`hazard.rs` 2,003、`weather.rs` 1,927、`params.rs` 1,313）；`wb_sim` 因此从 46k→52k LOC。
- 依赖：`wb_sim` 内部 + `wb_core`/`wb_api`（`weather/sink` 使用 `wb_api` 类型？未直接依赖 `wb_world`/`wb_data`）；无新 Cargo 边——**循环风险 0**。
- 扩展点：`pub trait WeatherSink`（`weather.rs:1789`）、`pub trait HazardSink`（`hazard.rs:431`）设计良好（宿主/桥接注入），但生产尚无实现（组合根未接）。
- 数据驱动：`WEATHER_DEFS`（13 行，`params.rs:166`）、`CELL_PARAMS`（10 行，:451）、`NATURAL_SPAWN_TABLE`（:587）、`HAZARD_DEFS`（14 行，:920）均为**编译期常量**；而 `content/weather.ron` 与 `content/hazards.ron` 已存在于内容包，`wb_data` 尚无 `WeatherTable/HazardsTable` Rust 类型（`hazards.ron` 头注自认「待 21/I6 落地」）→ **内容/代码双源**，违反 G9 / 铁律 7。
- 同名冲突：`wx/hazard.rs:357 IgniteCause` vs `wb_world/src/elem/bridge.rs:48 IgniteCause`（**真冲突，5 变体 vs 5 变体语义不同**）；`wx/params.rs:752 HazardKind` 与 `life/health.rs:148 HazardKind`（同 crate 双份）；`WeatherKind` 暂居 `wb_sim::wx`（21 章原拟 `wb_core::weather`），跨 crate 若 `wb_render`/内容需用会再复制。
- 其它：`wb_sim::wx/mod.rs:30,37-39` 4 条 `pub use *` 通配（新 P1-10 复发）；`wx/tests.rs` 3,704 行、`hazard.rs` 2,003、`weather.rs` 1,927 超 G6。
- 结论：**层内边界 OK、可插拔 sink 正向；需把内容表迁 `wb_data` schema（weather/hazards.ron）+ 统一 `IgniteCause`/`HazardKind` + 去通配**。

### 3.3 `wb_world::gen::{seed_share, progress}`（`1a8754d` / `6e43b77`）——**自包含但墙钟越界、JSON 第四套**

- `seed_share`：`gen/seed_share/{mod 656, parse 993, pairs 300, json 272, error 270}` + tests 1,985 = 4,476 行；仅依赖 `wb_core`/`gen` 内部（wb_world 只声明 `wb_core`），无新 Cargo 边；`JsonValue`（`json.rs:15`）为 `pub(crate)`、私有 `mod json`（脚本跨 crate 未报，实际未导出）；文档自认 `gen_content_hash` 仍用草案 `Hasher256`（blake3 接入前不硬拒绝）。**问题是 4 套 JSON 实现并存**：`wb_headless::json`、`wb_narrative::value`、`wb_world::gen::seed_share::json`、`wb_render::atlas::json`（P2-3 旧账扩大）；`encode/from_params` 在非法参数时 panic 的便捷函数（文档 `# Panics`）需确认不进生产热点。
- `progress`：`gen/progress.rs` 1,115 行 + `progress_tests.rs` 701 行（被脚本误计为生产测试，见 §1.3 注）；`GenerationJob` 增量生成 + 可取消 + 预览快照；**3 处 `Instant::now()`（:881,:1015,:1049）在 L2 内核 crate**——`wb_world` 不在 `CLOCK_ALLOWED`，违反「内核不读墙钟」G1/R5（虽仅遥测耗时，不进哈希）。应改注入 `Clock`/feature gate 或把墙钟测量收回宿主（`wb_headless::gen_progress`）。
- `gen` 其它：`steps_final.rs` 1,108、`mod.rs` 1,098、`steps_terrain.rs` 863、`bench.rs` 806（bin/example 目标）、`gen/hash.rs` `Hasher256` 仍在；`wb_world` pub 面 1,574 行（+98），`r#gen` + `worldgen` 别名 + 根 `pub use` 三路径仍在（`wb_world/src/lib.rs:124 pub use crate::r#gen::*;` 为新通配）。

### 3.4 内容包 `content/` + `wb_data`（`46f4fda`/`5ca7839`）——**内容到位，加载边界未闭环**

- `content/`：150 文件（19 顶层 + creatures/batch1+batch2 101 + rules 8 + lore + species 等）；`crates/wb_data/tests/content_pack.rs` 用 `read_dir(content/)` + 手动把根级 `biomes.ron/powers.ron/goods.ron/recipes.ron` 映射到子目录桶 + `load_sources` 验证 101 物种 0 error；`temperature` 等扩展域（weather/hazards/buildings/tech/jobs/onboarding/manifest/lore/species）**尚无 Rust schema**，被归入 `other` 仅 `W-UNKNOWN-FILE` 警告（不参与加载）。
- `wb_data`（12,474 行，`validate.rs` 4,060、`load.rs` 1,840、`index.rs` 1,572）：仍直接 `std::fs`（`load.rs:36` + 8 处，`read_dir/load_dir` 读盘），无 `ContentSource` trait（其移交在 `feat/v0-01-wbapi-contracts` 的 `wb_api::content` 端口）；`README.md` 要求 `load_dir` 期望的子目录桶布局，与 `content/` 根级布局不一致（测试里手工映射 = 运行期也会遇到同一问题）；`crates/wb_data/data/` 75 个旧 RON 夹具仍与 `content/` 并存（双数据根）。
- 依赖：`wb_data → wb_core, wb_api, serde, ron, blake3`；无越层；`wb_mod` 依赖 `wb_data`（合法）并用 `wb_data::hash::blake3_32`。
- 结论：**内容生产能力已合入**，但「ContentSource 注入 + 统一内容根 + 扩展域 schema + 去外部 blake3」是下一批必做（P1）。

### 3.5 `wb_headless` 新模块（`3d59423`/`6e43b77`/`53b5d43`）——**宿主层边界正确，仍留占位/双轨**

- 新增 `real_driver.rs`（467 行，`impl wb_api::SimDriver for RealDriver`）、`sim_save.rs`（167 行，仅宿主层 `wb_save` 交互与 `std::fs` 文件读写）、`scenario_runner.rs`/`gen_progress.rs`/`bin/wb_scenario_check.rs`、`tests/{full_stack.rs 2,184, sim_driver.rs 281}`；`driver.rs` 改为重导出 `wb_api::sim::*`（消除重复 `SimDriver`）；`scenario_file::Command` 未改名、`report::FirstDivergence` 未统一（P0-3 余留）。
- 依赖：`wb_headless` 声明 7 个内部 crate；空壳仅剩 `wb_data`、`wb_path`（`lib.rs:106-107 use ... as _;`）；未引入 bevy/`wb_render`/`wb_app`——**符合 L4 约束**。
- 规模：15 文件 11,359 行（+44.5% vs 基线），`scenario_file.rs` 2,690（+764）、`full_stack.rs` 2,184（集成测试，内核管线级 `PipelineSim`，自认不含 AI/经济/生态/生命/天气业务系统，且头注部分描述已过时——仍写「`feat/i1-wbhash` WBH2 统一尚未合入」）。
- 现状定位：`tests/full_stack.rs::PipelineSim` 是 tests-only 夹具，与 `ToyDriver`、`RealDriver` 并存（无生产风险，但文档口径需更新）。

### 3.6 `wb_net`（`b574f0c`，占位→9,385 LOC）——**依赖方向干净、内部与契约双轨**

- 依赖：仅 `wb_core`/`wb_api`/`wb_save`（`wb_save` 为 `use wb_save as _;` 空壳，待快照 cut-over）；不依赖 `wb_sim` 内部（符合 CRATE-11），无第三方；12 个 `pub mod`、571 pub 行、76 个 `#[test]`（src）。
- 契约复用：`command.rs` 复用 `wb_api::{Command, CommandBatch, BatchHeader, Issuer, CommandKind, Intent}` 与 `wb_api::{PartsHash, StateHash}`（`hash.rs:22`）；`NetPeer` trait + `HostPeer`/`ClientPeer` 函数式驱动（`peer.rs` 2,038 行）——边界良好。
- 问题：`hash.rs:44 PlaceholderDigest32`（非密码学）+ `:578 HashCadence`（本地 struct 与 `wb_core::HashCadence` 同名）+ `:709 HashKind`（与 `wb_world::hash::HashKind` 同名）；`BatchVerdict`（`peer_buffer.rs:73`）与 `wb_sim::command::BatchVerdict` 同名；`CommandEnvelope`（`command.rs:40`）与 `wb_sim::command::CommandEnvelope` 同名；`Role`（`peer.rs:73`）与 `wb_data::dsl::Role` 同名；`codec::Reader/Writer` 与 `wb_save::codec`、`wb_mod::moddata` 三套同名读写器；`TimeCommand`/`TimeCtrl` 因 `wb_api::CommandKind` 缺 Pause/Step/Speed 而另开通道（报告自认偏离，待 v0-04/R0 补齐）；`peer.rs` 2,038 行超 G6。
- 结论：**分层合规**，但需在 `wb_api` 统一 `HashCadence/StateHash/PartsHash` 引用并删除占位哈希（M-14），并处理与 `wb_sim` 同名类型；该 crate 非 V0 关键路径（D43 冻结项），不阻塞可玩节拍。

### 3.7 `wb_mod`（`899a1f5`，7,874 LOC）——**分层正确，类型与占位未收口**

- 依赖：`wb_data` + `serde`/`ron`（Cargo 白名单已含 ron/serde；`check_layering` `ALLOWED_THIRD_PARTY.wb_mod` 已登记），无越层；模块划分清晰（manifest/version/deps/patch/overlay/hash/moddata/sysid/reload/manager/diag）。
- 问题：`wb_mod/src/patch.rs:{33 PatchValue,235 PatchOp,356 PatchList}` 与 `wb_data/src/patch.rs:{42,88}`、`wb_data/src/schema/creature.rs:726 PatchOp` 同名异义（G1 要求改名 `ModPatchOp` 或复用 `wb_data::patch`）；`sysid.rs:31 ModSysId` 仍为本地占位（注释自认「待 `wb_core::SystemId`」）；`hash.rs` 经 `wb_data::hash::blake3_32` 间接用外部 blake3；`patch.rs` 2,292 + `overlay.rs` 1,949 行超 G6；`lib.rs` 根 `pub use` 面约 100 符号（409 pub 行）。
- 结论：**不破坏分层**，数据驱动扩展点正向；`PatchOp` 同名与 `ModSysId` 占位列入 P1/P2 收口。

### 3.8 `wb_render`（`8b3d26e` + 既有 audio，26,247 LOC / 1,601 pub 行）——**零引擎依赖保持，但已成 god crate，feature 门控缺失**

- 依赖：仍仅 `wb_core`、`wb_api`（`wb_core` 为空壳 `use wb_core as _;`）；零第三方/Bevy——**R4 合规，可替换性基础未破坏**。
- 规模构成（`wc -l`）：`src/audio` 11,148 行（42%：`table.rs` 4,116、`tests.rs` 1,854、`events_gen.rs` 等）；`src/atlas.rs` + `src/atlas/*` = 8,077 行（31%：`atlas_meta.rs` 2,194、`registry.rs` 1,678、`anim.rs` 1,391、`palette.rs` 1,096、`artdef.rs` 703、`json.rs` 555、`atlas.rs` 460）；其余（camera/tiles/instance/lighting/palette/ui/shaders/vec/layer/quality）≈7,022 行（27%）。
- `atlas` 合并质量：`atlas.rs` 保留原 `AtlasFrame/AtlasBudget/frame_uv`，并以 `pub mod anim/artdef/atlas_meta/registry/palette` 挂 `atlas/` 子模块（Rust 2018 合法，无 E0761）；`AnimState/AnimEventKind/AnimEvent/AnimPlayer/AnimClip` 单一来源在 `crate::anim`，`atlas/anim.rs` 的 `AnimDef/AnimDefPlayer` 明确 `pub use crate::anim::{...}`（重复已消除）；`JsonValue` 在私有 `mod json` 仅 `pub(crate)` 使用（`atlas.rs:204` 只重导出 `JsonError`），无跨 crate 泄露；`atlas.rs:266 Rect` 与 `wb_path::Rect` 同名但仅局部/异义，风险低。
- 问题：**无 feature 门控**（`Cargo.toml` 无 `[features]`，G1 要求 `audio`/`atlas` 可选默认开）；`pub mod` 13 个 + 根平铺 `pub use`（373 pub fn/610 pub const）→ 公共面持续膨胀（+395 pub 行 / +33%）；`audio/cue.rs:17 CueKind` 与 `wb_api::view::CueKind` 同名未改名 `AudioCueKind`；`lighting.rs:50 Season` 与 `wb_data` 同名；`atlas/palette.rs:745` 新增 1 处 `.expect(`（生产）；`audio/table.rs` 4,116 行（const table 可生成/拆分）；仍无 `Renderer`/`RenderPassId` trait（CPU 数据契约 + 后端 trait 缺位）。
- 结论：**仍可替换（零 Bevy/零第三方）、边界未破**；但「god crate + pub 面膨胀 + 无 feature」是 P1-7 未闭合且加剧；建议在 V0 后拆 `audio`/`atlas` 为 feature 或子模块 facade，补 `Renderer` 契约与 `AudioCueKind` 改名。

### 3.9 其它已合模块速评

- `wb_sim::poli`（7,693 行，`poli/mod.rs` 2,232、`tests.rs` 2,433）：层内合理，无新 Cargo 边；但同 crate 内与 `econ::Settlement`、`life::LifeEvent`、`story::ChronicleEntry`、`life::RelKind` 同名双份（首轮 §1.6 列出的冲突**未在合并前全部改名**，只是跨 crate 未泄露）；建议合并后统一（`econ::Settlement` vs `poli::Settlement` 为一或分层命名）。
- `wb_sim::story`（12,352 行，`story/event.rs` 2,244、`sift.rs` 1,772、`tests.rs` 5,030）：内部 1 个大模块目录，`EventKind/RelKind` 与 life 同名；`HistoryEvent` 未入 `wb_api`；`tests.rs` 5,030 行（测试拆分问题）。
- `wb_save::{timeline, codec, error}`（25 文件 13,580 行；`timeline/{keyframe,scrub,view,mod}` 2,514 行）：ly 依赖保持 `wb_core/wb_api/wb_world/wb_data`（`wb_data` 仍空壳）；`FirstDivergence/TestEntity/ReplaySim` 仍在公共 API（P1-8）；`world_hash` 以 `TestEntity/EventRecord` 为入参（生产签名）；`fixture.rs:271,483` expect。
- `wb_data::content` 包：见 §3.4；内容文件 150 个已入 main，但生产加载器未接线（只有测试 `wb_data/tests/content_pack.rs` 读取 `content/`；`wb_headless`/`wb_app` 均无 `load_dir` 生产调用）。
- `wb_sim::session` 之外的 `wb_sim` 规模：除 session 外各模块 LOC：`story` 12,352、`wx` 9,633、`ai` 8,802、`life` 7,928、`poli` 7,693、`econ` 4,174，根文件 5,293（`freq.rs` 1,724、`budget.rs` 895、`command.rs` 820、`timewheel.rs` 761、`schedule.rs` 728）；`wb_sim` 60 文件 58,605 行、3,088 pub 行、13 `pub mod`、`lib.rs` 根 `pub use` 约 90 符号 → **最大 god crate**。
- **`wb_telemetry` / `i6-generate`**：仓库中**不存在** `wb_telemetry` crate（13 crate 冻结）；仅 `wb_path/src/queue.rs` 与 `wb_sim/src/budget.rs` 文档提到 telemetry；`i6-generate` 无对应分支（世界生成入口为 `wb_world::gen` 与 `wb_headless::gen_progress`，见 §3.3）。
- **`wb_sim::custody`**：未合 main，在 `feat/i3-m5-custody-jobs-build @ 256dbb5`（18 文件 +10,471 行：`custody/{sim 3,373, works 1,121, jobs 1,021, items 991, reserve 502, vessel 378, types 299, stockpile 142, bench 100, mod 84, tests 1,884}` + examples/bench + report）。分层评估：只 `use wb_api`/`wb_core`（`Cell/TargetRef/ids/StateHasher/stream/SystemId/Tick`）+ `wb_sim::custody` 内部；仅 `custody/{sim,works}.rs` 引用 `wb_data::ContentDefs`（编译配方，**正向数据驱动**，但仍未真正调用 `wb_data` 运行期注册表以外内容？实为 `RecipeRegistry::from_content`）→ 无越层/无新 Cargo 边；但合并后 `wb_sim` 将达 ~69k LOC、custody 单模块 10k 行，需 `pub mod` facade 与文件拆分；且 `custody/sim.rs` 引用 `wb_sim/lib.rs` 的 `use wb_data as _` 将随真实使用消除一条空壳边（好）。

### 3.10 待合分支的合并前架构预检（更新首轮 §1.6）

| 分支（tip） | 新增/改动 | 架构判定 | 合并前必做 |
|---|---|---|---|
| `feat/i5-first-screen`（`e41b7fb`，同 `feat/v0-12-hud-panels`） | wb_app 新增 24 文件 +8,654 行；`wb_app → wb_world/wb_sim/wb_save` | **合并会触发 `LAY-DEP-01` P0（wb_app→wb_world）**；双组合根；`TestEntity` 进生产；与 audio-kira 的 `audio/mod.rs` 冲突 | ① 去 `wb_world` 直接依赖（走 `SimSession`/门面）或走 R0 变更；② `GameSession` 改为消费 `wb_sim::session::SimSession`；③ 去掉生产 `TestEntity`；④ `UiBackend` 补 `hit_test/semantics/resize`，补 Panel/Widget/Tool/Layer 注册表（或至少登记 MVP 简化）；⑤ `audio/mod.rs` 让位 `i6-audio-kira`；⑥ 清理 `.expect/unwrap` |
| `fix/arch-passgrid-cell-fix`（`f9c6a06`） | `wb_api::path`、`wb_api::Layer` 6 层、`wb_path` re-export、`wb_world::passgrid`、`wb_sim::path_bridge`、时间常量 | 方向正确（仅新增 `→wb_api` 允许边）；契约变更 `[CONTRACT-CHANGE]` | 同步 R0 v0.4 类型/`Layer` 判别值登记；金值/Cell 排序对拍；删 `wb_world::terrain::Layer` 兼容别名到期项 |
| `feat/v0-01-wbapi-contracts`（`45353a2`） | `wb_api` 新增 `chronicle/content/save/session` 端口 + `tests/contract_ports.rs` | wb_api 纯类型层扩张（+2,677 行，pub 面进一步增大）；**与 `SimSession` 的 `PowerHandler::apply` 冲突（E0407）**、`GameSession` 与 `wb_app::GameSession` 重名 | 先删 `SimSession::PowerHandler::apply`/pending 或改 `PowerHost`；明确唯一 `GameSession` 形状；控制 wb_api pub 面与通配 |
| `feat/v0-05-session-bootstrap`（`4efbb70`） | `wb_sim/src/session/bootstrap.rs` 1,598 行 + tests/bench | 层内合理；**与 `SimSession` add/add 冲突**；`std::time::Instant` 进 `wb_sim`（7 处，INBOX 已报） | `mod.rs` 并集；Instant 移 bench/Clock；SettlementId 1 基统一；与 `session_root` 共享 `SimSystem` 注入 |
| `feat/i6-audio-kira`（`88c5648`） | `wb_app` 增 `bevy_kira_audio`（optional `kira-backend`）；`wb_app/src/audio` | optional 第三方未在 `check_layering` 授予表（会报 `LAY-DEP-03` P0）、CI 白名单无 kira 闭包；与 first-screen `audio/mod.rs` add/add | 更新 `ALLOWED_THIRD_PARTY`/`DEV_STANDARDS §2.4`/CI 白名单 + MPL-2.0 许可登记；合并 first-screen 时删其占位 audio |
| `feat/i3-m5-custody-jobs-build`（`256dbb5`） | `wb_sim::custody` 10,471 行 | 分层干净，真实用 `wb_data`（消除 `wb_sim→wb_data` 空壳边） | 控制 `wb_sim` LOC/文件拆分、`pub mod` facade；与 `ai`/`poli` 同名类型巡检 |
| `feat/v0-03-save-roundtrip`/`v0-04-content-bundle`/`v0-17-chronicle-feed`（均基于 `45353a2`） | 含 v0-01 的 `wb_api` 改动 + 各自增量 | 需注意 `wb_api` 改动重复携带；`v0-17` 增 `wb_sim::chronicle` | 合并前 rebase/去重（避免 `wb_api` 重复冲突）；`wb_sim` 继续膨胀需拆分 |
| `feat/v0-14-input-script`（`6257bd1`） | `wb_app/src/input/*` + `session/script/*` | 落在 `wb_app`（L4）合理；与 first-screen 的 `input/mod.rs`、`session.rs` 路径重叠 | 合并顺序：先 first-screen 还是先 v0-14 需裁（都碰 `wb_app/src/session.rs`/`input/`）；统一 `InputBackend`/`ScriptedInput` |
| `feat/i6-eco`（`a4f65de`） | `wb_world/src/ecol/*` + `eco.rs`（7,128 行） | 仅用 `wb_core`，层内合理；`wb_world` 进一步 +7k LOC | `pub mod` facade；与 `wb_sim::wx` 生态/天气边界（ecol 在 wb_world、wx 在 wb_sim，跨层共享 `EcoLayer` 需保持只读接口） |
| `feat/i6-powers-handlers`（`3f8fc36`） | `wb_api` 改 `power/codec/command/view` + `wb_sim::powers/*`（8,653 行） | `wb_api` 契约变更，需与 v0-01/SimSession `PowerHandler` 统一（三方冲突） | 先裁 `PowerHandler` 最终形状（`PowerHost` 版）再合；`wb_sim::powers` 与 custody 的 `PowerRuntime` 命名防撞 |
| `feat/i0-verify-entry`/`fix/patrol-e-ci` | 门禁/verify 脚本 | 非 Cargo 边 | 合入后把 `check_layering`/`cargo doc`/deps 修绿进 CI |

---

## 4. 综合评分（与首轮 6.0 对比）

| 维度 | 首轮 | 本轮 | 变化 | 依据 |
|---|---:|---:|---:|---|
| 依赖方向（R1–R8、无环、无 unsafe、引擎隔离） | 9.5 | **9.5** | 0 | main P0=0、无环、无 unsafe/bevy 泄漏；空壳边 15/18→8；未新增非法边。扣分项：`wb_world::gen::progress` 墙钟越界（P2）、待合 first-screen/audio-kira 有潜在越界边 |
| 契约与类型归属 | 5.5 | **6.5** | +1.0 | 7/7 trait 生产实现、SimDriver 上移、BLAKE3/WBH2/HashCadence 单源、PassGrid 方案 A 已备；仍：Layer/Cell/Phase/Q12/Command/FirstDivergence main 双份，ai 平行 DSL，新同名 11 个 |
| 接口可替换性 | 5.0 | **6.5** | +1.5 | `SimSession`/`SimSystem`/`SimDriver`/`RealDriver`/`SaveSectionProvider`/`SectionBuffer` 链路打通；`NetPeer`、`WeatherSink/HazardSink`、`AudioBackend` 存在；仍缺 `Renderer/UiBackend(主)/ContentSource/SaveCodec/InputBackend` 生产接线；wb_app 仍 DemoWorld |
| 模块边界与规模 | 5.5 | **5.2** | −0.3 | 模块内聚普遍良好（子目录化）；但 LOC +21.8%、pub +19.7%、超大文件 89（35 hard）、`wb_sim`/`wb_render` 两个 god crate 加速膨胀、`wb_render` 无 feature、`wb_headless` +44.5%（口径） |
| 数据驱动/扩展点 | 5.5 | **5.8** | +0.3 | `content/` 150 文件合入、`wb_data` schema 101 物种 0 error、`wb_mod` overlay 可用、`SimSystem` 可插拔、`custody` 待合已用 `ContentDefs`；但 `wb_sim` 仍 0 引用 `wb_data`、wx/econ/life/ai/story 硬编码、wx 与 content 双源、双数据根、`wb_data` 仍 fs |
| UI 可维护性 | 3.0 | **3.2** | +0.2 | main 未变（仍无 UI 模块）；首屏分支提供 `ScreenRegistry/UiBackend/UiState/UiAction/Theme/i18n/InputMap` 与 4 屏，但未合且含越层/双组合根/契约过窄；未合期间不计入主分 |
| 文档与门禁 | 5.5 | **5.5** | 0 | `check_layering.mjs` 已存在并接入 verify_all（arch.layering 实测）；但 ARCHITECTURE/DEV_STANDARDS 仍 I0 漂移、无 crate README/HOLLOW_EDGES/API_SURFACE、CI 无 layering/cargo doc job、`missing_docs` 仅 3 crate、脚本误计 `_tests.rs` |
| **综合** | **6.0** | **6.4** | **+0.4** | 主链路（组合根+哈希单源）与 2 个待合大件（PassGrid、首屏）推高契约/接口分；规模/同名类型/文档门禁拖累；未合分支不计入主分但合并前风险明确 |

---

## 5. 仍存问题清单（Top 8：P0/P1/P2）

> main 新 P0 = 0；以下 Top 8 按「对 V0/长期可维护性的阻塞度」排序，前 3 条归为 P0（main 层或合并前必堵），其余为 P1。

| # | 级别 | 问题 | 证据 | 建议动作 |
|---|---|---|---|---|
| 1 | **P0**（合并前必堵） | `feat/i5-first-screen` 合并将越 R0 白名单（`wb_app → wb_world`）、引入第二套组合根 `wb_app::GameSession`、生产路径用 `wb_save::TestEntity`、`UiBackend` 契约过窄、与 `i6-audio-kira` 的 `audio/mod.rs` 冲突 | 分支 `e41b7fb`：`crates/wb_app/Cargo.toml`（+wb_world/wb_sim/wb_save）、`session.rs:22-31`、`ui/mod.rs:33` | 合并前 rebase 到 `SimSession`；去 `wb_world` 直依（或 R0 裁决）；`GameSession` 移除；`UiBackend` 补 hit_test/semantics/resize；删占位 audio；清理 `.expect` |
| 2 | **P0**（main 仍在） | 类型多源未落地：`Layer`（3/6/字段层）、`Cell`（两份+排序相反）、`Phase`、`Q12`、`Command`、`FirstDivergence`、`HashCadence`（wb_net 新增） | `wb_api/src/ids.rs:83`；`wb_path/src/types.rs:44,92`；`wb_world/src/terrain.rs:512`；`wb_sim/src/phase.rs:49`；`wb_data/src/q12.rs:18`；`wb_headless/src/scenario_file.rs:105`；`wb_headless/src/report.rs:387`；`wb_net/src/hash.rs:578` | 评审并合并 `fix/arch-passgrid-cell-fix`（含 `[CONTRACT-CHANGE]` 登记与金值对拍）；随后小修 `Phase` re-export、`ScenarioCommand` 改名、`FirstDivergence` 统一、`wb_net` 改用 `wb_core::HashCadence` |
| 3 | **P0**（main 仍在） | `wb_sim::ai` 平行 DSL + `wb_sim` 与 `wb_data` 零生产耦合 + 硬编码内容表（`ai::RULES` 44、econ 16 商品/14 配方、life 常量、wx 4 表、story 模式、freq.ron 解析器） | `wb_sim/src/ai/rules.rs:215,745,784,904,932,1018`；`wb_sim/src/lib.rs:108`；`wb_sim/src/wx/params.rs:166,451,587,920`；`wb_sim/src/freq.rs` | 派 `arch-p0-ai-dsl`：`ai::rules` 切 `wb_data::dsl` + `wb_api::Intent`；`Needs/NeedKind/LifeEventKind` 合一；`freq.ron` 解析移 `wb_data`；wx/econ 表先注入只读 struct（默认值放 `wb_data`），再逐步 RON 化 |
| 4 | **P1**（合并前必堵） | 跨 crate 同名类型 36（新增 11：HashCadence/HashKind/IgniteCause/BatchVerdict/CommandEnvelope/Role/JsonValue/Rect/Season/StepReport/Writer/CheckResult）+ 同 crate 内双份（Settlement/LifeEvent/ChronicleEntry/RelKind/HazardKind/NeedKind） | §1.4 表；`wb_sim/src/wx/hazard.rs:357` vs `wb_world/src/elem/bridge.rs:48`；`wb_sim/src/econ/settlement.rs:150` vs `poli/settlement.rs:87` | 单一 owner 原则：契约类型入 `wb_api`/`wb_core`（`HashCadence/FirstDivergence/StateHash/PartsHash`）；跨域枚举统一（`IgniteCause`）；内部 codec 读写器改名 `NetReader/SaveReader/ModReader`；`wb_sim::poli` 与 `econ`/`life`/`story` 合并 owner；合并门禁加 `LAY-TYPE-01` 增量为 P1 阻断 |
| 5 | **P1** | 哈希余项：`wb_data` 外部 `blake3 =1.8.9`；`wb_world::gen::hash::Hasher256`（`WBHASH256-*`）非 BLAKE3；`wb_net::PlaceholderDigest32` 非密码学；`wb_narrative` 经 `wb_save::blake3` | `crates/wb_data/Cargo.toml:22`、`wb_data/src/hash.rs:53-55`；`wb_world/src/gen/hash.rs:21`、`steps_final.rs:107,279,296,412`；`wb_net/src/hash.rs:44,138,239`；`wb_narrative/src/hash.rs:28` | H1/H3/H4 收尾：`wb_data` 改 `wb_core::blake3` 并移除依赖/CI 白名单；`gen` 切 BLAKE3 + `GEN_VERSION` bump + 金值重录；`wb_net` 用 `wb_core::blake3`；`wb_narrative` 直连 `wb_core::blake3` |
| 6 | **P1** | god crate / pub 面 / feature 缺位：`wb_sim` 58,605 行/3,088 pub 行、`wb_render` 26,247 行/1,601 pub 行（audio+atlas 73%，无 `audio`/`atlas` feature）、`wb_headless` 11,359 行（+44.5%）、超大文件 89（35>1500）、`pub use *` 11（新增 wx 4 + wb_world 1） | §1.3–1.5；`wb_render/Cargo.toml` 无 `[features]`；`wb_sim/src/wx/mod.rs:30,37-39`；`wb_world/src/lib.rs:124` | 给 `wb_render` 加 `audio`/`atlas` feature（默认开）；`wb_sim`/`wb_render`/`wb_world` 精选 facade + `pub(crate)` 内部；按职责拆 `validate.rs`/`ai/rules.rs`/`story/event.rs`/`audio/table.rs`/`scenario_file.rs`/`poli/mod.rs`/`wx/{weather,hazard}.rs`；禁止新 `pub use *` |
| 7 | **P1** | 内容数据驱动闭环缺口：`content/` 仅测试加载、`content/` 根级布局与 `wb_data::load_dir` 桶布局不一致（测试手工映射）、`wb_data` 仍 `std::fs` 无 `ContentSource`（在 v0-01 分支）、`content/weather.ron`/`hazards.ron` 等 7 类扩展域无 schema、`wb_data/data` 75 文件双根 | `wb_data/tests/content_pack.rs:29-48`；`wb_data/src/load.rs:36,549,1695,1703`；`content/README.md`；`content/hazards.ron` 头注 | 合 v0-01 的 `ContentSource`+`SaveCodec` 端口；`wb_data::load_sources` 纯化；`load_dir` 多根/桶映射（或内容包布局改为桶布局）；补 `WeatherTable/HazardsTable/Buildings/Tech/Jobs` schema；`wb_headless` 增加 `validate-content` 生产命令接 `content/` |
| 8 | **P1/P2** | 文档/门禁漂移：`docs/ARCHITECTURE.md` 仍 I0、`DEV_STANDARDS.md` 仍「零第三方」；无 crate README/HOLLOW_EDGES/API_SURFACE/ARCH_METRICS；CI 无 `check_layering`/`cargo doc -D warnings`；`missing_docs` 仅 3 crate；`wb_world::gen::progress` 3 处 `Instant`（L2 越界）；新模块真实生产 `unwrap/expect/panic/unreachable`（wb_mod 5+1、wb_world 2、wb_render 1、wb_sim 1 panic）；`check_layering` 误计 `*_tests.rs` | `game/docs/ARCHITECTURE.md` 头部/依赖图；`DEV_STANDARDS.md:83,89,97`；`wb_world/src/gen/progress.rs:881,1015,1049`；`wb_mod/src/{deps.rs:521,manager.rs:123,manifest.rs:306,309,patch.rs:766,overlay.rs:1767}`；`wb_sim/src/ai/step.rs:331`；`wb_render/src/atlas/palette.rs:745`；`wb_world/src/{eco.rs:398,elem/layer.rs:238}` | DOC1/M1/B1/E1：文档按 `53b5d43` 重写或改为脚本生成 `ARCH_METRICS.md`；补 5 个关键 crate README；`check_layering` 加 `--strict` 进 CI（先 warn 后阻断）+ `cargo doc`；`Instant` 改 Clock/feature；清生产 panic 面（`rust-todo` 清单）；脚本 `isTestPath` 加 `_tests.rs` |

**其他新增/存量 P2（摘要）**：`wb_render::audio::CueKind` 未改为 `AudioCueKind`；`wb_api` 6 条 `pub use *` 未收窄；`wb_api` `TODO(v0.3)=41` 未动；`wb_save` 夹具 `TestSim/ReplaySim/world_hash(TestEntity)` 仍入公共 API；`wb_mod::ModSysId` 仍本地占位；`wb_world` 生成哈希三路径；4 套 JSON 实现；`wb_headless::full_stack.rs` 文档描述过时（仍写 WBH2 未合）；worktree/已合分支未清理（41 行）；`01bcad4`/`9820324` 重复 patch（旧账）。

---

## 6. 下半程建议

### 6.1 V0 期间（只守不增，服务可玩闭环）

1. **合并顺序与前置裁决（最高优先）**：按「`v0-01`（先删 `SimSession::PowerHandler::apply` 或改 `PowerHost` 口径）→ `fix/arch-passgrid-cell-fix`（契约变更登记 + 金值）→ `v0-05`（并集 `session/mod.rs`，Instant 移 bench/Clock）→ `i6-powers-handlers`（与 `PowerHandler` 统一形状）→ `i6-realdriver`（以 `53b5d43` 的 `RealDriver` 为准，避免第二套）→ `feat/i5-first-screen`（**先 rebase 到 `SimSession`、去 `wb_app→wb_world` 或走 R0 变更、删 `TestEntity`/占位 `audio/mod.rs`、补 `UiBackend` 契约**）→ `i6-real-assets-a1` → `i6-audio-kira`（同步白名单/许可）→ `i0-verify-entry` + `fix/patrol-e-ci`」推进。`feat/i5-first-screen` 与 `feat/i6-audio-kira` 必须约定 `wb_app/src/audio/mod.rs` 的归属（保留 `wb_render::audio::AudioBackend` 实现）。
2. **唯一组合根裁决（架构红线）**：明确 `wb_api::GameSession`（v0-01）← `wb_sim::session::SimSession` 为唯一模拟宿主；`wb_headless::RealDriver` 与未来 `wb_app::SessionBridge` 都只做适配；删除/降级 `wb_app::GameSession`（first-screen 分支）与 `PipelineSim`（测试内保留但写明 tests-only）；`ToyDriver/DemoWorld/TestSim` 移入 `feature = "fixtures"`/`examples/`（至少 `#[cfg(any(test, feature="fixtures"))]`）。
3. **每合并必跑架构门禁**：`node workspace/scripts/check_layering.mjs --path <game> --strict`（P0=0 才可合；`--since <base>` 阻断增量 P0）、`--out` 留档、`git diff` 审 `Cargo.toml`/`wb_api`/同名类型；新增 P0 禁止；存量 P1 记 hardening；不允许用 `use wb_x as _;` 新增空壳边（现有 8 条登 `docs/HOLLOW_EDGES.md` 并给到期里程碑，V0 后 1–2 轮清完）。
4. **数据驱动守线**：V0 期间不新加硬编码内容表；V0 所需内容（人物/物种/神力/天气）优先从 `content/` + `wb_data` schema 加载（至少 `wb_headless validate-content` 端到端走 `content/`）；`wb_data` 去掉 `std::fs`（合 v0-01 `ContentSource` 后 `wb_data::load_sources` 纯函数，`FsContentSource` 在宿主）。
5. **V0 期间允许暂缓（记 backlog 与到期）**：`wb_sim::ai` 切 `wb_data::dsl`、`econ/life/wx/story` 表迁移、`Hasher256` 切 BLAKE3 与金值重录（若 V0 不依赖 gen `content_hash` 作硬校验可延至 V0 后第一批）、`wb_render` feature 门控与拆文件、`wb_sim::poli` 同名合并、crate README/文档重写。但**不得在 V0 代码中新增第二套哈希/第二套时间常量/第二套 `Layer`/第二套 `Command`/第二套 `WorldHash` 或未经裁决的跨层依赖**。

### 6.2 V0 后（1–2 轮 hardening 波）

1. **类型统一收尾**：`Phase` re-export `wb_core`（`to_core/from_core` 删除）；`Q12` 单一化（`wb_core::Q12` + serde wrapper）；`ScenarioCommand` 改名；`FirstDivergence` 收归 `wb_api` 或 `wb_save`；`wb_net` 删本地 `HashCadence/HashKind`；`wb_world::terrain::Layer` 删除别名；`wb_sim::ai` 平行 DSL 清理；`wb_data`/`wb_world` `Condition/GenOutput/Loaded/StepReport` 等同名异义改名。
2. **数据驱动闭环**：wx/econ/life/story 内容表迁 `wb_data` schema+RON（`weather.ron`/`hazards.ron` 等），`wb_sim` 只消费注入只读表；新增内容 0 行 Rust 验收（R-24）；`freq.ron` 解析迁 `wb_data`。
3. **门禁与文档**：`check_layering` + `cargo doc -D warnings` + `cargo deny/machete` 进 CI；`docs/ARCHITECTURE.md`/`DEV_STANDARDS.md` 改为脚本产出 `ARCH_METRICS.md` 引用；5 个关键 crate（`wb_api/wb_sim/wb_render/wb_save/wb_app`）README；全 crate `#![warn(missing_docs)]`；`ALLOWED_THIRD_PARTY` 与 `DEV_STANDARDS §2.4` 同步（含 `wb_mod` 的 ron/serde、`wb_app` 的 `bevy_kira_audio`）；修 `check_layering` 的 `isTestPath`。
4. **结构拆分**：`wb_render` 加 `audio`/`atlas` feature 并拆 `audio/table.rs`、`atlas/atlas_meta.rs`；`wb_sim` 按 `ai/rules.rs`、`story/event.rs`、`poli/mod.rs`、`wx/{weather,hazard}.rs` 拆；`wb_data/validate.rs` 拆 `validate/{creature,rule,biome,power,goods,recipe,deps}.rs`；`wb_mod/patch.rs`、`overlay.rs` 拆；`wb_headless/scenario_file.rs` 拆；`pub use *` 全部改显式列表；`wb_render` 补 `Renderer/RenderPassId`、`wb_api` 补 `ContentSource`/`SaveCodec`/`UiAction` 契约（如 v0-01 未覆盖）。
5. **性能/稳定延伸**：`Hasher256→blake3` 后重录 `GEN_VERSION` 金值与 `seed_share` 哈希；`wb_path::queue`/`wb_world::gen::progress` 墙钟改 Clock 注入或 feature；复核 `wb_save::state_hash_light` 旧口径退役；MQ 计划——每波合并后跑本报告 §7 的复检指标。

---

## 7. 下一轮复检指标（可执行）

| # | 指标 | 本轮值（`53b5d43`） | 下轮目标/通过标准 | 命令 |
|---:|---|---|---|---|
| 1 | `check_layering` P0 | 0 | 0（含 `--strict`）；未合分支合并前预检 `LAY-DEP-01/03` 0 | `node workspace/scripts/check_layering.mjs --path E:/新worldbox项目调查/game --strict --json` |
| 2 | 依赖环 / 反向依赖 | 0 / 0 | 0 / 0 | 同上 `LAY-DEP-04` |
| 3 | 空壳边 | 8 | ≤8（只减不增）；`HOLLOW_EDGES.md` 落盘并逐条到期 | 脚本 `dependencies.hollow_edges` |
| 4 | 跨 crate 同名类型（watchlist） | 36（29） | 不新增；P0-3 收口后 `Cell/Layer/Phase/Q12/Command/FirstDivergence/HashCadence` 中至少 5 项消失 | 脚本 `metrics.duplicate_types` |
| 5 | `wb_api` 7 trait 生产实现 | 7/7（`SimSession`/`SimView`/`SectionBuffer`） | 7/7 保持；`wb_app` 经 `SimSession`/`SimDriver` 驱动（`wb_app→wb_sim` 且不直接 `use wb_struct`/`wb_world`）；`GameSession` 仅一份 | `grep -rn "impl .* for " crates --include='*.rs' \| grep -E "WorldView\|ViewSource\|PowerHandler\|HookHost\|SaveSectionProvider\|SectionWriter\|SnapshotSource"` |
| 6 | 组合根数量 | 1（`wb_sim::session::SimSession`）+ 测试 `PipelineSim` + `ToyDriver` | 生产组合根 1；`wb_app::GameSession` 删除或仅为 `SimSession` 薄适配；`ToyDriver/DemoWorld/TestSim` feature/examples 化 | `grep -rn "pub struct .*Session\|pub struct .*World\|pub struct Simulation" crates/*/src --include='*.rs'` |
| 7 | BLAKE3 实现数 / `blake3` 外部依赖 | 1 / `wb_data:Cargo.toml` 1 | 1 / 0；`grep -rn "blake3" crates/*/Cargo.toml` 无 `wb_data` 命中；`Hasher256` 引用数 → 0 | `find crates -name '*blake3*'`；`grep -rn "Hasher256\|PlaceholderDigest32" crates --include='*.rs'` |
| 8 | `Layer/Cell/Phase/Q12` 单源 | 未统一（待合） | `wb_path`/`wb_world` 无本地 `Cell/Layer`；`wb_sim::phase::Phase` 为 re-export；`wb_data::Q12` 为包装；`wb_world::terrain::Layer` 别名删除 | `grep -rnE "^\s*pub (enum|struct|type) (Layer\|Cell\|Phase\|Q12)" crates/*/src --include='*.rs'` |
| 9 | LOC / pub 行 / 超大文件 | 201,226 / 10,642 / 89（35 hard） | 新增合并不使 LOC > +15%/波（有说明）；pub 行 ≤ +10%/波；>1500 行文件不新增（拆分还债） | 脚本 `metrics.totals` 与 `comparison.drift` |
| 10 | 生产 panic 面（剔除 `*_tests.rs`） | 26 处（含 unreachable/panic!）+ 脚本口径 10/80/2/5 | 可恢复路径 0 新增；每条不变量 expect 带 `// invariant:`；H-11 关闭 | `check_layering` 修 `isTestPath` 后比对 `panic_hit_details` |
| 11 | 内核墙钟/IO | 墙钟：`wb_world` 3、`wb_path` 2；fs：`wb_data` 8 | `wb_world` 0（Instant 移出或 feature）；`wb_data` lib 无 `std::fs`（`ContentSource` 落地）；`wb_path` 0/豁免不增 | 脚本 `io_clock` |
| 12 | UI 架构（若首屏合入） | main 0；分支有骨架 | `wb_app/src/ui` 含 `UiBackend`（present/hit_test/semantics/resize）+ `ScreenRegistry`+`PanelRegistry`+`UiState`（不进档/哈希）+ 只读 `WorldView`、只发 `Command`/`UiAction`；无 `bevy::ui` 进 screens/panels；`#![warn(missing_docs)]` 0 新增 | `grep -rn "use wb_sim\|use wb_world\|bevy::" crates/wb_app/src/ui crates/wb_app/src/screens --include='*.rs'` |
| 13 | 数据驱动 | `content/` 仅测试；`wb_sim` 0 `wb_data::` | `wb_headless validate-content` 走真实 `content/` 0 error；`wb_sim` 消费 `wb_data`（`grep -c "wb_data::" crates/wb_sim/src` > 0，空壳边消除）；wx 内容表不再硬编码 | `grep -rn "wb_data::" crates/wb_sim/src --include='*.rs' \| grep -v test` |
| 14 | 文档与门禁 | ARCH/DEV I0；CI 无 layering | `ARCHITECTURE.md`/`DEV_STANDARDS.md` 更新至最新 main；5 crate README、`HOLLOW_EDGES.md`、`API_SURFACE.md`、`ARCH_METRICS.md` 存在；CI 跑 `check_layering --strict` + `cargo doc -D warnings` | `ls game/docs`；`grep -n "check_layering\|cargo doc" .github/workflows/ci.yml` |
| 15 | 待合分支预检 | 25 未合；first-screen 越界 | 合并前每分支跑 `check_layering --path <worktree> --strict`；`wb_app→wb_world`/`bevy_kira_audio` 等需有 R0/白名单变更记录；`v0-05` `session/mod.rs` 并集、`Instant` 清零 | 对各 worktree 跑脚本 + `git diff main...<branch> -- '*Cargo.toml'` |

---

## 8. 证据索引与只读声明

- **原始度量**：`synthesis/qa/patrol-a-layering-r2-raw.json`（`check_layering.mjs --out` 全量 JSON：findings 71 条、依赖 matrix/edges/closure、metrics、duplicate_types、hollow_edges、comparison @1a8754d）。
- **game 关键证据文件（相对 `E:/新worldbox项目调查/game`）**：
  - 组合根：`crates/wb_sim/src/session/{host.rs:330,358,1104,1126,1164,1179, save.rs:92, systems.rs:75, view_source.rs:119,166, tick.rs:246-248}`；`crates/wb_sim/tests/session_root.rs`；`crates/wb_api/src/sim.rs:177`；`crates/wb_headless/src/{driver.rs:11, real_driver.rs:109, sim_save.rs, cli.rs:903-905,958}`；`crates/wb_headless/tests/sim_driver.rs`；`docs/ARCH_SIM_COMPOSITION_ROOT_REPORT.md`。
  - 哈希：`crates/wb_core/src/{blake3.rs, hash.rs:154}`；`crates/wb_world/src/hash/{blake3.rs, mod.rs, cadence.rs:252}`；`crates/wb_save/src/{blake3.rs:17, world_hash.rs:65,120,273,368}`；`crates/wb_data/{Cargo.toml:22, src/hash.rs:53}`；`crates/wb_world/src/gen/{hash.rs:21, steps_final.rs:107,279,296,412, progress.rs:428,881,1015,1049}`；`crates/wb_net/src/hash.rs:{44,578,709}`；`crates/wb_narrative/src/hash.rs:28`；`crates/wb_mod/src/hash.rs:19`。
  - 类型：`crates/wb_api/src/ids.rs:{83,122}`；`crates/wb_path/src/{types.rs:44,92, grid.rs:127,242}`；`crates/wb_world/src/{terrain.rs:512, edit/op.rs:25, elem/bridge.rs:25,48}`；`crates/wb_sim/src/{phase.rs:49, ai/rules.rs:215,267,320,745,784,904,932,1018, ai/utility.rs:60,108, ai/life.rs:77, life/needs.rs:78,269, life/events.rs:37,189, life/health.rs:148, life/relations.rs:30, econ/settlement.rs:150, poli/settlement.rs:87, poli/mod.rs:774,789, story/chronicle.rs:110, story/observer.rs:102, wx/params.rs:752, wx/hazard.rs:357}`；`crates/wb_data/src/{q12.rs:18, patch.rs:42,88, schema/creature.rs:726, dsl/atoms.rs:{31,77,128,176,434}}`；`crates/wb_headless/src/{scenario_file.rs:105, report.rs:387}`；`crates/wb_mod/src/{patch.rs:33,235,356, sysid.rs:31}`；`crates/wb_world/src/elem/table.rs:1087` vs `crates/wb_data/src/schema/content.rs:316`。
  - 新模块：`crates/wb_render/src/{atlas.rs:181-186,204,266, anim.rs, audio/cue.rs:17, audio/table.rs}`（`ls crates/wb_render/src`：`anim.rs` 与 `atlas/` 并存）；`crates/wb_sim/src/wx/{mod.rs:30,37-39, params.rs:166,451,587,920, weather.rs:1789, hazard.rs:431}`；`crates/wb_world/src/gen/seed_share/{mod,parse,pairs,json,error}.rs`；`crates/wb_net/src/{lib.rs, hash.rs, peer.rs, command.rs, peer_buffer.rs}`；`crates/wb_mod/src/{lib.rs, patch.rs, overlay.rs, sysid.rs}`；`crates/wb_save/src/{timeline/, fixture.rs}`；`crates/wb_data/{src/load.rs:36,549,1695,1703, tests/content_pack.rs:29-48}`；`content/{README.md, hazards.ron, weather.ron, manifest.ron}`；`crates/wb_headless/tests/full_stack.rs:1-70`；`crates/wb_headless/src/bin/wb_scenario_check.rs`。
  - 门禁/文档：`game/docs/{ARCHITECTURE.md, DEV_STANDARDS.md:81-99}`；`.github/workflows/ci.yml`；`crates/*/Cargo.toml`。
- **分支证据（只读 `git show/diff main...<branch>`）**：`fix/arch-passgrid-cell-fix @ f9c6a06`（`wb_api/src/path.rs`、`wb_world/src/passgrid.rs`、`wb_sim/src/path_bridge.rs`、`wb_path/src/types.rs`、`wb_world/src/terrain.rs:511-528`、`wb_sim/src/phase.rs`、`wb_sim/tests/arch_passgrid_cell.rs`）；`feat/i5-first-screen @ e41b7fb`（`crates/wb_app/src/{ui/mod.rs, screens/mod.rs, state.rs, app_shell.rs, session.rs, session/bridge.rs, session/tick_clock.rs, input/mod.rs, raster.rs, headless.rs, atlas.rs, scene.rs, audio/mod.rs}`、`Cargo.toml` diff、`tests/screenshots/*`）；`feat/v0-01-wbapi-contracts @ 45353a2`；`feat/v0-05-session-bootstrap @ 4efbb70`；`feat/i6-audio-kira @ 88c5648`；`feat/i3-m5-custody-jobs-build @ 256dbb5`；`feat/i6-eco @ a4f65de`；`feat/i6-powers-handlers @ 3f8fc36`；`feat/v0-14-input-script @ 6257bd1`；`feat/v0-17-chronicle-feed @ 78de5c3`。
- **对照文档**：`synthesis/qa/arch-layering-u38.md`（首轮基线）、`synthesis/blueprint/ARCHITECTURE_LAYERING_GUIDELINES.md`、`synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`（H-01…H-41）、`synthesis/ops/game_merge_status.md`、`synthesis/qa/patrol-b-api-interfaces-r1.md`/`-SUMMARY.md`、`synthesis/qa/main-health-check-r1.md`、`synthesis/blueprint/{MVP_SCOPE_TRIAGE.md, V0_PLAYABLE_SLICE.md}`（+`-SUMMARY.md`）、`synthesis/blueprint/INBOX.md`（`review-simroot-bootstrap`/`review-i6-audio-kira`/`patrol-g-requirements-r2` 条目）。
- **只读声明与边界**：未修改 `E:/新worldbox项目调查/game` 任何文件或 git 状态（`git status --short` 空、`HEAD=53b5d43` 未动；仅 `git reflog` 观察到并发合并进程的提交/回退）；未创建 worktree/分支；仅在文档仓写入：`synthesis/qa/patrol-a-layering-r2.md`、`synthesis/qa/patrol-a-layering-r2-SUMMARY.md`、`synthesis/qa/patrol-a-layering-r2-raw.json`、`synthesis/blueprint/INBOX.md`（追加 1 条）。
