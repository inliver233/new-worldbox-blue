# patrol-a-layering-r2 SUMMARY（A 线第二轮：架构/分层/依赖复检）

- 快照：`game` main **`53b5d43`**（2026-12-17 23:23:34 +0800，merge `feat/arch-sim-composition-root`；`git status` 干净）。审计窗口内 main 一度被并发推到 `4a61c4c`（v0-05 merge）又因 `crates/wb_sim/src/session/mod.rs` add/add 冲突 `reset` 回 `53b5d43`（reflog 可见）。
- 只读：未改 game 仓/未 git 写；产物：`synthesis/qa/patrol-a-layering-r2.md`（约 6.2 万字符、6,978 汉字）、本 SUMMARY、`synthesis/qa/patrol-a-layering-r2-raw.json`、INBOX 1 条。
- 度量（`check_layering.mjs --path game`）：**P0=0**、WARN=71；13 crate、261 文件、LOC **201,226**（脚本基线 `1a8754d` 165,183，**+21.8%**；首轮 `d422a0c` 报告 136,262）、pub 行 **10,642**（+19.7%）、unsafe 0、**空壳边 15→8**、**跨 crate 同名类型 25→36（watchlist 29，新增 11）**、超大文件 71→89（>1500 行 32→35）、`#[test]` 1,365（src 口径）、TODO 73（TODO(v0.3)=41）、allow 42、fs 20、clock 13、脚本 panic 面 unwrap 10/expect 80/panic 2/unreachable 5（其中 wb_world 约 65/70 来自未被脚本识别为测试的 `gen/progress_tests.rs`，真实生产新增 panic 约 9 处）。
- 新问题：main 新 P0=0；新 P1 6 项、新 P2 5 项。新增依赖边 0；第三方过渡项仅 `wb_data→blake3`。新越界：`wb_world/src/gen/progress.rs:881,1015,1049` `Instant::now()`（L2 内核墙钟）。

## 首轮 P0 逐项现状
| P0 | 状态 | 证据 |
|---|---|---|
| P0-1 契约空转/无组合根 | **部分已修** | `wb_sim::session::SimSession`（别名 `Simulation`）合入 `53b5d43`；7 trait 全生产实现（`SimView:WorldView`、`SimSession:{ViewSource,HookHost,PowerHandler,SnapshotSource,SaveSectionProvider}`、`SectionBuffer:SectionWriter`）；`wb_api::sim::SimDriver` 上移 + `wb_headless::RealDriver`（`--driver sim`，默认仍 toy）；余 `wb_app` 仍 DemoWorld、`ToyDriver/DemoWorld/TestSim` 未 feature 化、`state_hash` 为 u64 投影、`SimView` 活视图、`PowerHandler` 占位与 v0-01/i6-powers 冲突 |
| P0-2 哈希/BLAKE3 多源 | **部分已修** | BLAKE3 实现唯一（`wb_core::blake3`；`wb_world/src/hash/blake3.rs`、`wb_save/src/blake3.rs` 薄重导出）；`HashCadence` 唯一在 `wb_core::hash`；WBH2 已合。余：`wb_data/Cargo.toml:22 blake3=1.8.9` + `hash.rs:53`；`wb_world::gen::hash::Hasher256`（steps_final/progress/seed_share）；`wb_net::hash::{PlaceholderDigest32, HashCadence, HashKind}`；`wb_narrative/src/hash.rs:28` 经 `wb_save::blake3` |
| P0-3 类型多源 | **待合** | main 仍在（Layer 3/6/字段层、Cell×2、Phase×2、Q12×2、Command×2、FirstDivergence×2、wb_net 新 HashCadence）；`fix/arch-passgrid-cell-fix @ f9c6a06` 未合（已改 Layer 六层/Cell/PassGrid/时间常量；未覆盖 Phase/Q12/Command/FirstDivergence） |
| P0-4 `wb_sim::ai` 平行 DSL | **仍在** | `ai/rules.rs` 3,303 行自建 Cmp/CondAtom/Trigger/Intent/Effect/RuleDef/RULES(44)；`wb_sim` 生产 `wb_data::` 引用 0（`lib.rs:108 use wb_data as _;`）；无修复分支 |
| P0-5 PassGrid 死锁 | **待合** | main 仅 TestGrid；`fix/arch-passgrid-cell-fix @ f9c6a06` 实现方案 A：`wb_api::path`、`wb_world/src/passgrid.rs` `impl wb_api::PassGrid for WorldMap`、`wb_sim/src/path_bridge.rs`；未合 |
| P0-6 UI 抽象 | **待合（需改造）** | `feat/i5-first-screen @ e41b7fb`（+8,654 行）有 UiBackend/NullUiBackend/UiFrame/Screen/ScreenRegistry/Theme/i18n/InputMap/UiState + 4 屏 + 10 截图；但加 `wb_app→wb_world`（越 R0，合并即 LAY-DEP-01 P0）、自建 `GameSession` 第二组合根、生产用 `wb_save::TestEntity`、UiBackend 仅 render 无 hit_test/semantics/resize、与 `i6-audio-kira` 的 `audio/mod.rs` add/add 冲突 |

## 新合入模块速评
- `wb_sim::session`（2,744 行，HEAD）：分层正确、组合根 + SimSystem 可插拔；余 SimView 活视图、PowerHandler 占位、wx 未接、wheel_out 丢弃；与 v0-05 `session/mod.rs` add/add。
- `wb_sim::wx`（9,633 行）：`WeatherSink/HazardSink` 正向；但 `WEATHER_DEFS/CELL_PARAMS/HAZARD_DEFS` 硬编码且与 `content/{weather,hazards}.ron`（wb_data 无 schema）双源；`IgniteCause` 与 `wb_world::elem::bridge::IgniteCause` 真冲突；4 条 `pub use *`。
- `wb_world::gen::{seed_share,progress}`：仅依赖 wb_core；`json.rs` 为第 4 套 JSON；`progress.rs` 3 处 `Instant::now()` 进 L2 内核；`wb_world` 增 `pub use crate::r#gen::*` 通配。
- `content/`（150 文件）+ `wb_data`：101 物种 0 error 但仅测试加载；`load_dir` 桶布局与 content 根级布局不一致（测试手工映射）；`wb_data` 仍 8 处 `std::fs`、无 `ContentSource`（在 v0-01 分支）；`data/` 75 旧 RON 双根；weather/hazards/buildings/tech/jobs/onboarding 无 schema。
- `wb_net`（9,385 行）：依赖干净（wb_core/wb_api + wb_save 空壳）、复用 wb_api Command/StateHash；但 PlaceholderDigest32 非密码学、本地 HashCadence/HashKind、与 wb_sim 同名 BatchVerdict/CommandEnvelope、Role/Reader/Writer 撞名。
- `wb_render`（26,247 行，pub 1,601 +33%）：仍零第三方/无 Bevy；audio 11,148（42%）+ atlas 8,077（31%）；`atlas.rs`+`atlas/` 合法、Anim* 单一来源、JsonValue 私有；但无 `audio`/`atlas` feature、god crate、CueKind 未改名、`atlas/palette.rs:745` expect。
- `wb_mod`（7,874 行）：分层正确；PatchOp/PatchList/PatchValue 与 wb_data 撞名、ModSysId 本地占位、patch.rs 2,292/overlay.rs 1,949 行。
- `wb_headless`（11,359 行，+44.5%）：RealDriver/sim_save 宿主层正确；仍默认 ToyDriver、bench 用 ToyDriver、scenario `Command`/`FirstDivergence` 未统一、full_stack.rs 文档过时。
- `wb_sim::custody`（未合，+10,471 行）：分层干净并真实用 `wb_data::ContentDefs`（正向），但并入后 wb_sim ~69k LOC 需拆分。`wb_telemetry`/`i6-generate` 不存在。
- 其它待合：`feat/v0-01`（wb_api +2,677 行，与 SimSession PowerHandler E0407 冲突）；`feat/i6-audio-kira`（bevy_kira_audio 需扩白名单/许可）；`feat/v0-14` 与 first-screen 路径重叠；`feat/i6-eco`（wb_world::ecol +7k）；`feat/i6-powers-handlers`（wb_sim::powers +8.6k，PowerHandler 冲突）。

## 评分（10 分制，首轮→本轮）
依赖方向 9.5→**9.5**｜契约与类型归属 5.5→**6.5**｜接口可替换性 5.0→**6.5**｜模块边界与规模 5.5→**5.2**｜数据驱动/扩展点 5.5→**5.8**｜UI 可维护性 3.0→**3.2**｜文档与门禁 5.5→**5.5**｜**综合 6.0→6.4（+0.4）**。

## Top 8 仍存问题
1. **P0（合并前）** first-screen 越 R0（wb_app→wb_world）+ 第二组合根 `wb_app::GameSession` + TestEntity 生产 + UiBackend 过窄 + audio/mod.rs 冲突。
2. **P0** 类型多源（Layer/Cell/Phase/Q12/Command/FirstDivergence/HashCadence；passgrid 分支待评审合并 + 余项小修）。
3. **P0** `wb_sim::ai` 平行 DSL + `wb_sim` 零消费 `wb_data` + econ/life/wx/story/freq 硬编码。
4. **P1** 同名类型激增（36/29 watchlist；新增 11；同 crate 内 Settlement/LifeEvent/ChronicleEntry/RelKind/HazardKind/NeedKind 双份）。
5. **P1** 哈希余项（wb_data 外部 blake3、Hasher256、PlaceholderDigest32、wb_narrative 链接）。
6. **P1** god crate/pub 面/无 feature（wb_sim 58.6k/3,088；wb_render 26.2k/1,601；超大文件 89/35；`pub use *` 11）。
7. **P1** 数据驱动闭环（content 仅测试、布局不一致、无 ContentSource、扩展域无 schema、双数据根）。
8. **P1/P2** 文档/门禁漂移（ARCH/DEV 仍 I0；无 README/HOLLOW_EDGES/API_SURFACE；CI 无 layering/cargo doc；missing_docs 仅 3 crate；wb_world Instant 3；新增生产 panic 面 ~9；脚本误计 `*_tests.rs`）。

## 建议（摘要）
- V0 期间：锁定合并顺序（v0-01 先裁 PowerHandler → passgrid → v0-05 并集 mod.rs → i6-powers-handlers → i6-realdriver → first-screen 改造后合 → real-assets → audio-kira → verify/CI）；唯一组合根 `wb_api::GameSession ← wb_sim::Session::SimSession`；合前每分支 `check_layering --strict`；不新增强制内容表/第二套类型/第二套哈希；`use as _` 不再新增并登 HOLLOW_EDGES。
- V0 后：类型统一收尾、wx/econ/life/story 表迁 wb_data、check_layering+cargo doc 进 CI、文档按脚本生成、拆 god crate/超大文件、Hasher256→blake3 重录金值。
- 下轮复检 15 项指标见报告 §7（P0=0、空壳≤8、同名类型不新增、7/7 trait、组合根=1、BLAKE3 实现=1/外部依赖 0、Layer/Cell/Phase/Q12 单源、LOC/pub 漂移、panic 面、内核墙钟/IO、UI 边界、数据驱动、文档门禁、分支预检）。
