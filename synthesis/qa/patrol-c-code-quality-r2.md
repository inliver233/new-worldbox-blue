# 架构/健康度巡检 C 线（第二轮）：代码质量与规范 / 可维护性复检 + 新代码审计

> 任务：`patrol-c-code-quality-r2`（常设巡检 C 线第二轮；只读）。
> 巡检对象：`E:/新worldbox项目调查/game`。**全程只读**：未改任何源码、未 commit、未建/改 worktree。
> 快照：**`main @ 53b5d43754561c4b5438702b663fefc77b55fdf3`**（2026-12-17 23:23 +0800，`merge(arch): wb_sim::Simulation composition root …`），相对首轮冻结快照 `f888a23` 前进 9 个合并提交（content-batch2、wx、pipeline-roundtrip、net、atlas、seedshare、gen-spinup、v0-slice-scenarios、sim-composition-root 等）。
> **重要环境事实**：测量时 `git status` 显示该仓正处于一次**进行中的合并**（`Unmerged paths: both added crates/wb_sim/src/session/mod.rs`；已暂存 `session/bootstrap.rs`、`examples/bootstrap_bench.rs`、`tests/bootstrap.rs`、`docs/V0_05_SESSION_BOOTSTRAP_REPORT.md`，对应 `feat/v0-05-session-bootstrap` / powers 合并），工作区不是可编译的干净树。为保证只读与口径一致，本报告全部静态/动态度量均在**用 `git archive HEAD` 导出的只读快照** `E:/rust/patrol-c2-snap/`（= 53b5d43 已提交内容）上完成；`CARGO_TARGET_DIR='E:\\rust\\target-patrol-c2'`、`--offline --locked`。正在进行中的 session bootstrap 代码**不在本快照计数内**，合并后须以新 HEAD 复测。
> 工具：沿用首轮脚本（`analyze.py` / `fnstats.py` / `deep.py`）复制到 `E:/rust/patrol-c2-tools/` 并指向快照；新增 `scan_prod.py`（精确生产 `unwrap/expect/panic/todo/unreachable` 扫描：剔除 `tests/`、`examples/`、`benches/`、`*tests.rs`/`*_tests.rs`/`bench.rs`/`build.rs`、`#[cfg(test)]` 尾段与注释）。另有 `check_layering.mjs --path E:/rust/patrol-c2-snap --json --out E:/rust/patrol-c2-tools/layering.json`；格式化/clippy 在快照上实跑。
> 口径与首轮完全一致（LOC 含注释/测试；生产 LOC 在首个 `#[cfg(test)]` 截断；`#[test]` grep 口径；pub 项/字段 grep；文档覆盖 raw grep 回溯 `///`/`#[doc`），以便逐列对比。

---

## 0. 结论速览

**一句话结论**：门禁底线仍然守住——`cargo fmt --check` 与 `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` 在 53b5d43 上**均 0 警告通过**（clippy 冷跑 17.91s），13/13 crate 仍 `#![forbid(unsafe_code)]`（含全部 bin 目标）、源码 `unsafe` 0、`dbg!` 0、`todo!()/unimplemented!()` 0、无重复依赖版本；**但首轮唯一的 P0 一条未修，且首轮的 10 条 P1 中 8 条“仍在”或“恶化”，新增代码又在同一批老问题上叠加**：生产 `expect` 新增 1 处**不合规**（`wb_world/gen/seed_share/pairs.rs:243`，无 `// invariant:`）直接击穿“新增零容忍”红线；`#[allow]` 治理从 31 处缺 reason 变为 **40 处缺 reason**（新增 9 处全部无 reason）；多真源从“Q12 四套 + CHUNK 两处 + min 3 套 JSON 解析器”变为 **CHUNK 三处、JSON/Value 解析器 5 套约 5,000 行、跨 crate 同名类型 26→36**；体量进一步膨胀（文件 254→310、LOC 176k→225.5k、生产 >800 行文件 35→47、函数 >60 行 162→209）；公共 API 面继续扩张（`pub fn` 2,300→2,700，`pub(crate) fn` 37→58，新增 `wb_net` 一个 crate 就贡献 202 个 `pub fn` 仅 1 个 `pub(crate) fn`）；基准产物入库 55→73 个。正面变化是：`wb_narrative` 已纳入 release `overflow-checks`、空壳依赖边由 14 降至 8、新模块（`wb_net`/`wb_save::timeline`/`wb_world::gen::seed_share`/`wb_sim::wx`/`wb_sim::session`/`wb_render::atlas`）普遍具备完整 `//!` 模块头、高 `///` 覆盖（97.8%）、规范 Display+Error 错误类型与 0 生产 panic（除 1 处文档化 invariant），`fix-m14-hash-patrol-c` worktree 在飞且已覆盖首轮大部分 P0/P1——**关键动作是把该 worktree 审校合入，并给新增 9 处 allow / 1 处 expect / 5 套解析器套上 ratchet 门禁**。

**关键计数对比（r1 @ f888a23 → r2 @ 53b5d43）**：

| 指标 | r1 | r2 | 变化 / 判断 |
|---|---:|---:|---|
| crate / 源文件（`*.rs`） | 13 / 254 | 13 / 310 | +56 文件（+22.0%） |
| 总 LOC（生产 / 测试） | 176,144（107,090 / 69,054） | **225,515**（132,588 / 92,927） | +49,371（+28.0%）；生产 +23.8%、测试 +34.6% |
| `#[test]` / `#[ignore]`（真实属性） | 1,361 / 6 | **1,689 / 16** | +328 测试；16 个 ignore 全部带 `reason = "…"` |
| 集成测试文件 / 示例 / bench 目标 | 20 / 10 / 6 | 34 / 12 / 8 | 测试组织扩张 |
| `pub` 项 / `pub` 字段 | 5,651 / 3,035 | **6,781 / 3,685** | +1,130 / +650；`wb_sim` 1,938 项居首 |
| `pub fn` / `pub(crate) fn` | 2,300 / 37 | **2,700 / 58** | 比例 62:1 → 46.5:1；新 crate `wb_net` 202:1、`wb_render` 373:0 |
| `pub use` 行 / 通配重导出 | 185 / 6 | 228 / **11**（layering） | `wb_api` 6 处未改；`wb_sim::wx` 新增 4 处 `pub use *` |
| 生产 `unwrap/expect/panic`（实质） | 16（2+13+1） | **18（2+15+1）** | +2：`wb_render/atlas/palette.rs:745`（有 invariant，合规）、**`wb_world/gen/seed_share/pairs.rs:243`（无标注，红线）** |
| 生产 `unreachable!` | 未统计 | 5（`mod` 1、`world` 4） | 新文件 `seed_share/pairs.rs` 占 3 处（2 处无 invariant 注释） |
| `#[allow(...)]` / 带 reason | 39 / 8 | **48 / 8** | **缺 reason 31→40（生产缺 27→36）**，新增 9 处全部无 reason |
| TODO / FIXME / HACK / XXX | 70 / 0 / 0 / 2* | **71 / 0 / 0 / 3*** | `wb_api 42` + `wb_sim 28` + `wb_net 1`（散文引用）；XXX 均 `\uXXXX` 误报 |
| `println!/eprintln!/print!`（边界） | 33（app 10 + cli 23） | **51 grep / 47 去注释**（app 10 + cli 23/24 + gen_progress 8/9 + bin 6/8） | 新增均在 CLI/二进制边界与 `gen_progress` 命令函数 |
| 生产 >800 行文件 / >1200 行 | 35 / 14 | **47 / 19** | +12 / +5；新增 wx/hazard 2003、wx/params 1313、atlas_meta 1422、net/peer 1227 等 |
| 函数 >60 / >100 / >200 行 | 162 / 77 / 21 | **209 / 99 / 27** | 最大仍 `validate_creature` 1,076 行 |
| 嵌套 >5 / >7 | 62 / 8 | **83 / 10** | 最深仍 `find_overlay_ops_span` depth 11 |
| 参数 ≥8 / ≥10 / max | 27 / 6 / 15 | **32 / 8 / 15** | 新 `wb_net/time.rs:224 encode` 11 参数、`gen_progress.rs:369` 12 参数 |
| 文档注释 raw grep 覆盖 | 97.8% | **97.8%**（9,697/9,912） | 编译器口径仍 100%（`clippy -D warnings` 通过）；`//!` 生产源文件 0 缺失 |
| 跨 crate 同名类型（layering） | 26 | **36** | 新增 `HashCadence`、`Reader/Writer`、`JsonValue`、`BatchVerdict` 等 |
| 基准产物入库 `crates/*/results/*` | 55 文件 | **73 文件**（wb_world 22、wb_sim 19、wb_render 9…） | 恶化 |
| `check_layering` 结果 | —（46f4fda: P0=0 WARN=65） | **P0=0，WARN=71**（13 crate / 261 src 文件 / loc 201,226 / allow 42 / todo 73 / hollow 8 / fs 20 / clock 13） | 见 §3.3 关于其 `progress_tests.rs` 误报说明 |
| 第三方 normal 闭包 / 重复版本 | 15 / 0 | 15 / 0 | `cargo tree -d` 空；`wb_data` 仍直连 `blake3 =1.8.9`；`wb_mod` 新增 `serde/ron` 直连 |

---

## 1. 首轮 P0/P1 复核（已修 / 部分 / 仍在）

### 1.1 先看 `fix-m14-hash-patrol-c`（在飞，**未合 main**）

- 分支 `fix/m14-hash-patrol-c` 的 worktree 位于 `E:/新worldbox项目调查/game-worktrees/fix-m14-hash-patrol-c`，HEAD 停在 `01bcad4`，**87 个文件有未提交改动**（`git diff --stat`：85 files changed, +1321/−591 级别），`git merge-base --is-ancestor fix/m14-hash-patrol-c HEAD` = no ⇒ **main @53b5d43 未包含任何其一**。
- 从 worktree diff 可见其已实际覆盖首轮多项：`wb_data/src/generator.rs` `serialize_ron -> Result<String, String>` + `# Errors`、`q(v)` 改 `unwrap_or(Q12::ZERO)`、`generate/generate_with -> Result`；`wb_data/src/index.rs` `Q12::from_f64(0.6).unwrap()` → `Q12(2458)` + 命名常量 `DEFAULT_HUNGER_Q12/ENERGY/AGE`；`mix64` → `mix64_gamma` + 生成器 `Rng` 注释“非模拟 RNG”；`wb_data` 去 `blake3` 依赖并改调 `wb_core::hash::hash_bytes`（+单测 `t0_blake3_32_delegates_to_wb_core_single_source`），`serde/ron` 改 `workspace = true`；`wb_world/src/chunk.rs` `pub use wb_core::grid::{CHUNK, CHUNK_CELLS, CHUNK_SHIFT}`；多处 `#[allow(..., reason = "…")]`；`wb_world/gen/hash.rs` 切 `wb_core::blake3` 并重录 gen 结果。
- **注意两点**：① 该 worktree 未提交、未跑完审校，合并前必须按本报告 §2/§3 复核其新增的 `Result<_, String>`（与 C-05 “库公共 API 禁 String 错误”的待裁决政策一致，建议顺手改枚举或明文豁免）；② 它只覆盖 `wb_data/wb_world/wb_mod/wb_path/…`，**不覆盖本轮新合并模块（wx/net/atlas/seedshare/session/gen-progress/timeline）的新增 9 处 allow、`pairs.rs` expect、wx 的第三份 `CHUNK_SIZE`、5 套 JSON 解析器**——合并后不能把 r2 新项当“已修”。按台账口径：**main 上 H-11/H-32 仍未关闭**，worktree 为 FIXING。

### 1.2 首轮 C-01…C-21 逐条状态（main @53b5d43）

| 原编号 | 级别 | r1 摘要 | main 53b5d43 状态 | 证据（本快照） |
|---|---|---|---|---|
| **C-01** | P0 | 生产 `unwrap/expect` 违纪（`serialize_ron` 公共 API `expect`、`try_smoke_scenarios` 承诺不 panic 却 `.unwrap()`、13 处不变量缺标注） | **仍在（P0 未闭）** | `wb_data/generator.rs:157` `expect("serialize")` 原样；`index.rs:1391` `Q12::from_f64(0.6).unwrap()` 原样；`wb_mod/deps.rs:521`、`manager.rs:123`、`manifest.rs:306/309`、`patch.rs:766`、`wb_path/flow.rs:408`、`queue.rs:735`、`wb_save/fixture.rs:271/483`、`wb_core/blake3.rs:302` 均未补 `// invariant:`；**新增** `wb_world/gen/seed_share/pairs.rs:243` 无标注 `expect("just pushed")`（见 C2-02） |
| C-02 | P1 | `#[allow]` 治理（39 处 / 8 有 reason；1 冗余、2 模块级、3 测试重复） | **恶化** | 48 处 / 仍仅 8 有 reason（缺 40）；`wb_mod/overlay.rs:1147` 仍挂在 **5 参数** `register_base_content` 上（确定冗余）；`wb_render/audio/mod.rs:39`、`wb_sim/poli/mod.rs:35` 模块级 allow 无 reason；`wb_mod/tests/*` 3 处 crate 级 allow 未动；**新增 9 处全部无 reason**（见 §2） |
| C-03 | P1 | 多真源：Q12 四套、CHUNK 双定义、mix64 同名异义、3 套 JSON/Value 解析器、wb_data 本地 RNG | **仍在并加重** | Q12 仍是 `wb_core/fixed.rs:78`、`wb_data/q12.rs:18`、`wb_sim/ai/mod.rs:72-108`、`wb_sim/econ/goods.rs:64` 四套；`Q12_MAX` 仍重复 `life/health.rs:16` + `life/needs.rs:14`；**CHUNK 增至三处**：`wb_world/chunk.rs:35`、`wb_render/tiles.rs:24`、**新增 `wb_sim/wx/params.rs:722 CHUNK_SIZE: u32 = 32`**；`mix64` 仍两义（`wb_core/hash.rs:49` vs `wb_data/index.rs:64`）；**JSON/Value 解析器 3→5 套**（新增 `wb_world/gen/seed_share/{json,pairs}.rs`、`wb_render/atlas/json.rs`，合计 ~5,000 行）；`wb_data/generator.rs:101 Rng` 仍在 |
| C-04 | P1 | 公共 API 暴露面未最小化（2,300:37；wb_api 6 处 glob） | **恶化** | `pub fn` 2,700 : `pub(crate) fn` 58；pub 字段 3,685；`wb_api` 6 处 `pub use *` 原样；`wb_sim/wx/mod.rs:30/37/38/39` 新增 4 处 `pub use *`（glob 总数 11）；新 crate `wb_net` 202 pub fn / 1 pub(crate) fn；`wb_render` 373 pub fn / 0 pub(crate) fn |
| C-05 | P1 | 错误类型风格不统一、`Result<_, String>`、DEV_STANDARDS §6 thiserror 冲突 | **部分改善** | 新模块错误类型规范：`wb_net::NetError` Display+Error（`error.rs:135/171`）、`wb_save::timeline::TimelineError`（`mod.rs:170/221`）、`wb_world::gen::seed_share::SeedShareError`（`error.rs:129/198`）、`wb_render::atlas::AtlasParseError/PaletteError/IconIdError`；但 `wb_api::SaveError(&'static str)`、`wb_world::StampError`、`wb_sim::LifeAuditError`、`CondError=&'static str` 未动；`Result<…,String>` 命中仍 108 行（`wb_headless 7 文件`、`wb_world 4`、`wb_data 3`、`wb_mod 3`）；`#[non_exhaustive]` 17→22（`wb_net` 新增 1 处） |
| C-06 | P1 | 13 条占位依赖 + workspace 配置漂移 + overflow-checks 漏 wb_mod/wb_narrative | **部分改善** | layering `hollow_edges` 14→8（`wb_sim→wb_data/wb_path`、`wb_headless→wb_data/wb_path`、`wb_net→wb_save`、`wb_render→wb_core`、`wb_save→wb_data`、`wb_app→wb_core`）；**overflow-checks 补了 `wb_narrative`，但仍缺 `wb_mod` 与 `wb_net`**（另 `wb_render/wb_app/wb_headless` 未列，其中 `wb_mod`/`wb_net` 含整数/序号算术，属关键）；`[workspace.dependencies]` 仍只有 `bevy`，且 **`wb_mod/Cargo.toml` 现在直接写死 `serde =1.0.230`/`ron =0.12.3`**（第三处非集中声明） |
| C-07 | P1 | `wb_data` 仍直连第三方 `blake3`，与“只有一份 BLAKE3”矛盾 | **仍在 main**（worktree 已改） | `wb_data/Cargo.toml:22 blake3 = "=1.8.9"`、`src/hash.rs:46 *blake3::hash(data).as_bytes()`、`:20-21` 过期注释原样；第三方闭包仍含 `blake3` 及 `constant_time_eq/cpufeatures/arrayvec` |
| C-08 | P1 | 超大文件/超长函数/深嵌套/宽参系统性超阈 | **恶化** | 47 个生产文件 >800 行（r1 35）、19 个 >1200（r1 14）；209 函数 >60 行（r1 162）、99 >100、27 >200；depth>5 83（r1 62）、>7 10；参数 ≥8 32（r1 27），max 15 仍 `wb_mod/overlay.rs:1411 apply_inner`；新增长函数 `validate_card` 296、`scrub_with` 247、`evaluate_assertions` 245（depth 10）、`evaluate_check` 244、`run_gen_progress_command` 212 |
| C-09 | P1 | 测试夹具/烟测/生成器泄漏生产库 | **仍在** | `wb_save/src/lib.rs` 仍 `pub mod fixture; pub use fixture::TestSim;`；`wb_data/src/index.rs:1371 try_smoke_scenarios`（84 行）仍 `pub` 且硬编码 `"wolf_grey"/"bison"`；`wb_data/src/generator.rs`（1,145 行）仍 `pub mod generator`；**另新增双内容根**：仓库根 `content/`（150 文件，新）与 `crates/wb_data/data/`（75 文件，旧）并存 |
| C-10 | P1 | 日志规范未落地（无 tracing/log、无 `--log-level`） | **仍在** | 无 tracing/log 依赖、无 `--log-level`（`wb_headless/src/cli.rs` 未增）；边界 println 33→47/51 行；`wb_render/src/audio/bench.rs`、`wb_core/src/blake3.rs` 测试段内 println（cfg(test) 内，可接受） |
| C-11 | P1 | 门禁缺口（clippy.toml、bevy_view、cargo doc、自动扫描） | **部分** | `verify_all.mjs` 已接 `check_layering.mjs`（main-health 证实）；`.github/workflows/ci.yml` 仍无 `--all-features`/`bevy_view` job、无 `cargo doc -D warnings`；根仍无 `clippy.toml`/`deny.toml`；无 allow reason / 生产 unwrap 新增 / 大文件 ratchet 门禁——所以本轮新增 9 处无 reason allow 与 `pairs.rs` expect 全部漏过 |
| C-12 | P2 | README/Cargo 描述/头注过期 | **仍在** | `README.md:6/61/68-80` 仍写“I0 脚手架/占位”；`wb_narrative/Cargo.toml:3` 仍带“占位”；`wb_headless/Cargo.toml` 命令表仍未对齐（`cli.rs` 已含 `scenario/bench/gen-progress/list/version/help` 等） |
| C-13 | P2 | TODO 台账 | **持平** | 71 TODO（`wb_api 42`、`wb_sim 28`、`wb_net 1` 散文）；`TODO(v0.3)` 41 未随 R0 演进更新 |
| C-14 | P2 | `wb_app` `OnceLock` 图集缓存 | **仍在**（未变） | `wb_app/src/lib.rs` 未变（1,174 行） |
| C-15 | P2 | 测试组织/命名/超大测试文件 | **恶化** | 新超大测试：`wb_sim/wx/tests.rs 3,704`、`wb_headless/tests/full_stack.rs 2,184`、`wb_world/gen/seed_share/tests.rs 1,985`、`wb_headless/tests/cli.rs 1,763`、`wb_sim/src/session` 测试并入 `tests/session_root.rs`；`wb_save/timeline/tests/{branch,events,keyframe,scrub,view}.rs` 5 个测试文件无 `//!`（测试文件，低）；`#[test]` 1,689、`#[ignore]` 16 全部带 reason |
| C-16 | P2 | `must_use` / `non_exhaustive` 覆盖不均 | **持平** | `#[must_use]` 176（与 r1 相同，几乎未补）；`#[non_exhaustive]` 17→22 |
| C-17 | P2 | 魔数/单位常量散落 | **仍在** | 非 const 生产行 ≥16 字面量：`32×324`、`16×209`、`1000×171`、`4096×154`、`40×127`、`64×123`、`2048×57`、`1024×52`、`65536×3`（`wb_path/queue.rs:546`、`wb_mod/sysid.rs:189`、`wb_sim/econ/goods.rs:83`）；正面：`wb_sim/wx/params.rs` 把大量参数命名为 `pub const`（但 `CHUNK_SIZE` 又复制一份） |
| C-18 | P2 | ADR/决策记录耦合弱 | **仍在**（本轮未核查变更） | `game/docs/` 仍无 `adr/`/`DECISIONS.md`；新增 `docs/V0_05_SESSION_BOOTSTRAP_REPORT.md` 等报告；本轮未新增核查 |
| C-19 | P2 | `wb_net` 仍 17 行占位 | **已关闭（实现）** | `wb_net` 现 16 文件 / 12,087 LOC / 6,458 生产 / 99 测试 / 13 模块；但带来新 P1 项（见 C2-06/C2-09） |
| C-20 | P2 | 基准产物入库 55 文件 167 KB | **恶化** | **73 个 tracked**（+18；wb_world 22、wb_sim 19、wb_render 9、wb_save 6、wb_data/wb_headless/wb_mod/wb_narrative/wb_net 各 3、wb_core/wb_path 各 1）；`.gitignore` 未加 `crates/*/results/` |
| C-21 | P2 | 根目录缺 LICENSE、license 占位 | **仍在** | 快照根无 `LICENSE*`；`Cargo.toml`/`README.md:90` 仍写 TBD |

**小结**：首轮 1 个 P0 → 0 已修/1 仍在；10 个 P1 → 0 完全修复、2 部分改善（C-05/C-06/C-11 中的 C-11 算部分）、8 仍在/恶化；10 个 P2 → C-19 因实现而关闭，其余 9 条仍在、其中 C-15/C-20 恶化。**首轮整改清单实际落地率很低，主要是 `fix-m14-hash-patrol-c` 尚未合并。**

---

## 2. 新代码质量审计（自 f888a23 起合入的 ~70.9k 增行 / 56 个新 `.rs`）

变更 churn（`git diff --numstat f888a23..53b5d43 -- '*.rs'`）：`wb_sim +13,136`、`wb_net +12,080`、`wb_render +8,250`、`wb_headless +7,581`、`wb_world +7,239`、`wb_data +919`、`wb_api +288`、`wb_path +193`、`wb_save +160`；新增 `.rs` 文件 56 个（wb_net 15、wb_sim 14、wb_world 9、wb_headless 8、wb_render 7、wb_data 2、wb_api 1）。**未出现在 main 53b5d43 的在飞分支**：`feat/i5-first-screen`（e41b7fb，+8,654 行/36 文件，wb_app 23 文件 + 10 张截图基线）、`feat/i3-m5-custody-jobs-build`（256dbb5）、`feat/i6-realdriver`（06f570d）、`feat/v0-06-fauna-behavior`、`feat/v0-18-soak-longrun`、`feat/i6-eco` —— 任务书点名的 **custody/fauna/longrun 与 first-screen 均不在本快照内**，故未计入；其中 first-screen 合并时须按本报告口径重新扫（`wb_app` 从 1.1k 行涨到 ~9k 行、新增 UI/session/i18n 模块，历史教训表明新 UI 代码最容易引入无标注 `expect`）。

### 2.1 `wb_net`（新实现；12,087 LOC / 6,458 生产 / 13 src 模块 / 99 测试）

- **规范面（好）**：`src/lib.rs:1-131` 有完整职责/允许禁止依赖/模块表/关键语义/未实现 open 清单；`error.rs` `NetError` 零分配 + `code()` 稳定错误码 + `Display` + `std::error::Error`（`:135/:171`）；13 个模块头均有 `//!`；文档覆盖 raw 97.8%；**生产 `unwrap/expect/panic` = 0**；无 `dbg!`/`todo!()`；测试 99 个（含 `tests/lockstep_sim.rs`、`tests/wire_codec.rs` 集成测试）。
- **问题**：① **pub 面极宽**：202 个 `pub fn` 对 1 个 `pub(crate) fn`，pub 项 384 / 字段 174，`order.rs`、`peer.rs`、`peer_buffer.rs`、`reliable.rs` 的几乎所有内部步骤函数都公开；② **1 处 allow 无 reason**：`wire.rs:222 #[allow(clippy::large_enum_variant)]`（上方有散文说明“有意取舍”，但未写 `// reason:`，且未登记白名单）；③ `lib.rs:77 use wb_save as _;` 仍为占位依赖边（已在 lib 文档声明“当前未使用 wb_save 类型”），layering hollow edge 1 条；④ **新增 4 个跨 crate 同名类型**：`HashCadence`（`wb_net/hash.rs:578` vs `wb_core/hash.rs:154`）、`Reader`/`Writer`（`wb_net/codec.rs:10/119` vs `wb_save/codec.rs:14/120`）、`BatchVerdict`（`wb_net/peer_buffer.rs:73` vs `wb_sim/command.rs:100`）、`Command`（`wb_net/command.rs:40` 复用 `wb_api::Command` 再导出？layering 报与 `wb_sim/command.rs` 同名）；⑤ `hash.rs` 用 `PlaceholderDigest32`（自述“非密码学占位”，待切 `wb_core::blake3`）——文档诚实，但属于“已合 main 的占位实现”清单，应登记到期；⑥ `time.rs:224 pub fn encode` **11 参数**且未加 allow？clippy 通过说明 clippy 默认阈值 7 只对自由函数/方法？不管怎样是宽参；`peer.rs:579 step` 207 行 depth 7、`order.rs` 847 生产行、`wire.rs` 1,148 生产行。

### 2.2 `wb_sim::wx`（天气/灾害；7 文件 + 测试 3,704 行）

- **规范面**：`wx/mod.rs:1-48` 模块头明确 21 章对应、已知简化（`HazardKind::Wildfire` 最小实现、`Blight` 保留、`SnowPack` 暂存 `Weather::snow_pack`）、确定性声明；生产 `unwrap/expect/panic` = **0**；无 TODO；`params.rs`（1,313 行）把大量常量命名为 `pub const` 并注明章节来源（正面范式）；`weather.rs`/`hazard.rs` 固定预算与 `#[cfg(test)]` benchmark 隔离（`Instant` 仅测试）；`wx/tests.rs` 3,704 行。
- **问题**：① **新增 3 处 `too_many_arguments` allow 全部无 reason**：`wx/hazard.rs:651`（`spawn_inner` 8 参数）、`wx/weather.rs:349`、`wx/weather.rs:1630`；② **第三份 `CHUNK_SIZE: u32 = 32`**（`wx/params.rs:722`），与 `wb_world::chunk::CHUNK`、`wb_render::tiles::CHUNK_SIZE` 三足鼎立；③ `wx/mod.rs:30/37/38/39` 4 处 `pub use module::*` 通配重导出；④ 宽参/长函数：`hazard.rs:1750 generate_tornado_path` 9 参数、`hazard.rs:1231 active_tornado` 96 行/depth 7、`weather.rs:349` 等；⑤ `wx/mod.rs` 声明“类型定义暂驻 `wb_sim::wx`（21 章原拟 `wb_core`/`wb_world`），后续可按名迁入”——登记了迁移债但尚无到期任务；`hazard.rs` 2,003 生产行单文件。

### 2.3 `wb_world::gen::seed_share`（SeedShare v2；6 文件 + 测试 1,985 行）

- **规范面**：独立 `SeedShareError`/`SeedShareWarning` 带 `code`/`Display`/`Error`；`mod.rs` 文档完整；生产 `unwrap/expect` 仅 `pairs.rs:243` 一处（见下）；测试充分（1,985 行 tests）。
- **问题（新 P0）**：① `crates/wb_world/src/gen/seed_share/pairs.rs:243` `obj.last_mut().expect("just pushed")` —— 私有 helper `insert_json` 内对刚 push 的元素取 last_mut，**无 `// invariant:` 注释、无 `# Panics` 文档、无“单测钉住”声明**，是生产库 `expect`；虽物理上恒不失败，但直接违反 `DEV_STANDARDS §6` 与首轮 C-01 同一口径，**属“新增零容忍”红线**。建议 `let Some(last) = obj.last_mut() else { return; }` 或 `let pushed = obj.len()-1;` / `if let Some(...)`；② 同函数 `:239`、`:245` 两处 `unreachable!` 无 invariant 注释；③ **新增 2 个 JSON 解析器/序列化器**（`json.rs` 272 行 + `pairs.rs` 300 行）与已有 3 套重复（见 §4）；④ `parse.rs` 993 行、`validate_card` 296 行。

### 2.4 `wb_headless` 新模块（`real_driver.rs` 467、`scenario_runner.rs` 1,204、`gen_progress.rs` 780、`sim_save.rs` 167、`bin/wb_scenario_check.rs`、测试 `full_stack.rs` 2,184 / `v0_scenarios.rs` 1,107 / `sim_driver.rs`）

- **规范面**：生产 `unwrap/expect/panic` = 0；无 `dbg!`；`bin/wb_scenario_check.rs` 与 `main.rs` 均有 `#![forbid(unsafe_code)]`；`//!` 模块头齐全（deep 统计示例只列 bench 文件但未列入 src 缺失）；新增测试 135（wb_headless 从 80→135）；`evaluate_assertions`/`evaluate_check` 等断言引擎结构清晰。
- **问题**：① **新增 allow** `gen_progress.rs:368 #[allow(clippy::too_many_arguments)]`——`build_report_json` **12 参数**且无 reason（应改结构体或 `reason=`）；② println/eprintln 边界输出增加：`cli.rs` 23→24、`gen_progress.rs` 8→9、`bin/wb_scenario_check.rs` 6→8（合计 51 grep 行，均在 CLI/命令处理/二进制边界；`gen_progress.rs` 作为 `pub mod` 库模块直接打印 stdout，建议移到 bin/cli 层或统一 writer 注入）；③ 体量与嵌套：`runner.rs` 增至 1,111 行、`evaluate_assertions` 245 行 depth 10、`evaluate_check` 244 行、`run_gen_progress_command` 212 行 depth 7、`scenario_file.rs` 2,690 行（+764）、`report.rs` 1,649 行；④ `scenario_file::{Value,Command}` 与 `json::JsonValue`、`wb_narrative::value::Value`、`report::FirstDivergence` vs `wb_save::world_hash::FirstDivergence` 仍同名异构（跨 crate 同名类型清单中 wb_headless 占 4 项）；⑤ 新增 `print!` 1 行（`gen_progress.rs:575`）。

### 2.5 `wb_sim::session`（组合根 `Simulation`/`SimSession`；6 文件）

- **规范面**：`session/mod.rs:1-48` 文档极详（实现的 7 个 `wb_api` trait 对照表、与 V0-01/V0-02 对应、未合端口说明）；生产 `unwrap/expect/panic` = 0；无 TODO；`host.rs` 1,199 行、`save.rs` 492、`systems.rs` 447、`tick.rs` 362、`view_source.rs` 182；tests `tests/session_root.rs`。
- **问题**：① `host.rs:1198 #[allow(dead_code)]` 挂在 `_assert_sim_driver_bound<D: SimDriver>()` 编译期断言上且无 reason（应改 `const _: () = { fn assert... };` 或 `const _: fn() = || { … }`；`wb_api/src/sim.rs:200` 的 `_assert_command_type` 同样问题）；② 纯新增 5 个 `pub mod`+大量 `pub fn`（`wb_sim` pub fn 647→714），`session` 内部很可能大量可降 `pub(crate)`；③ `host.rs` 1,199 行新文件直逼 1,200 阈值、`from_world_inner` 72 行；④ `mod.rs` 声明待 V0-01 `GameSession` 合入后做适配——属合法登记；⑤ `docs/V0_05_SESSION_BOOTSTRAP_REPORT.md` 正在进行的 session bootstrap 合并会再改此目录，**合并后必须复测**。

### 2.6 `wb_render::atlas` 与 `audio` 增量（`wb_render` 总 26,918 LOC / 19,133 生产 / 186 测试）

- 新 `atlas/` 6 文件：`atlas_meta.rs` 2,194（生产 1,422）、`registry.rs` 1,678（1,004）、`anim.rs` 1,391（752）、`palette.rs` 1,096（791）、`json.rs` 555、`artdef.rs` 703；`audio/events_gen.rs` 1,096 行新生成表；`atlas.json.rs` 新增第 5 套 JSON 解析器（`JsonValue` 与 `wb_headless::json::JsonValue` 同名、`JsonError` Display+Error）；`palette.rs:745` `Ramp::from_codes(...).expect(...)` **有前置 `// invariant:` 注释 + 单测 `t0_palette_builtin_ramps_valid` 钉住**（合规，但按 r1 口径仍计入生产 expect 行）；`palette.rs:111 #[allow(non_camel_case_types)]` 无 reason（新）；`atlas/registry.rs:239 from_art_defs_with` 88 行、`atlas_meta.rs:509 issues` 215 行；`wb_render` 新增 7 个 `*.rs`，pub fn 238→373、pub 项 903→1,160、字段 282→409；`atlas.rs` 顶层与 `atlas/` 子目录并存（合法模块布局，但 `atlas.rs:266` 的 `Rect` 与 `wb_path/types.rs:147` 同名）；`Season` 在 `wb_data/schema/creature.rs:240` 与 `wb_render/lighting.rs:50` 同名（新入清单）。`audio/table.rs` 4,116 行、`audio/director.rs` 1,493 行未拆。

### 2.7 `wb_save::timeline` 与 `16C` 相关

- `timeline/` 拆为 `mod/branch/events/keyframe/scrub/view/bench` + `tests/{mod,branch,events,keyframe,scrub,view}.rs`（**测试拆分到子目录是正面项**）；生产 `unwrap/expect/panic` = 0（原 2 处 `fixture.rs` 仍在）；`TimelineError` Display+Error（`mod.rs:170/221`）；`allow` 0；文档覆盖 97.7%；`scrub.rs` 516 行、`scrub_with` 247 行 depth 7、`branch.rs:196 decode` 65 行。不足：5 个 `timeline/tests/*.rs` 无 `//!` 模块头（罕见漏网，测试文件）；`wb_save` 总 27 文件/14,650 LOC，`timeline/bench.rs` 440 行在 `#[cfg(test)]` 内（正确 gating）；`wb_save` 的 `results/` 6 个文件入库。

### 2.8 `wb_data`（内容包加载/content loader）与 `wb_api::sim`

- `wb_data` +919 行：`load.rs` 1,559→1,840（`read_dir`/`load_sources`、`read_ron_dir`、`resolve_creatures` 264 行、`finish_parsed_observed` 87 行），`tests/content_pack.rs` 3 个测试、`tests/registry_auras.rs` 4 个测试；**无新增生产 unwrap/expect**；仍 8 处 `std::fs`、仍 `blake3` 直依赖、仍 3 套生产 unwrap/expect；**新仓库根 `content/`（150 文件）与 `crates/wb_data/data/`（75 文件）双内容树并存**，`content_pack.rs` 通过 `content/README.md §6` 的映射把根文件→子目录桶适配加载——说明两套布局/两套加载路径并存，改名/加字段时需双份维护，属新多真源（见 C2-05）。
- `wb_api::sim`（新 285 行）：`SimDriver` 等共享 trait 上移；`pub use sim::{SimDriver, SimParams, StepReport, TraceEvent};` 为显式清单（好）；`sim.rs:200 #[allow(dead_code)] fn _assert_command_type` 无 reason；`wb_api` 仍 6 处 `pub use *`（`lib.rs:50-57`）；`#[non_exhaustive]` 7 处；`WB_API_VERSION` 仍 1。

### 2.9 新代码上的“规范正向项”汇总

1. 新模块 100% 有 `//!` 模块头（生产 src 文件 0 缺失；仅 `wb_save/timeline/tests/*.rs` 5 个测试文件缺）。
2. 文档 raw 覆盖保持 97.8%（9,697/9,912），编译器口径（`missing_docs=warn` + `clippy -D warnings`）导出项 100% 无缺失；新增模块错误类型 8 个全部 `Display + std::error::Error`。
3. 新增代码生产 `unwrap/expect/panic` 只有 2 处 `expect`（1 合规 + 1 红线）与 0 `panic!`；`wb_net`/`wx`/`session`/`timeline`/`headless 新模块` 均为 0。
4. 确定性友好：新代码 0 `HashMap` 迭代序、0 全局 RNG、0 墙钟（`clock_hits` 13 处均为已知豁免/bench/test，layering LAY-CLK-01 仅报 2 条已知项：`wb_path/queue.rs:25` 遥测、`wb_world/gen/progress.rs:881`）；`wx` 明确“无浮点、无全局 RNG”。
5. 新 `#[ignore]` 全部使用 `#[ignore = "…原因与运行命令…"]` 字符串形式（16/16）。

---

## 3. 只读度量运行结果

### 3.1 格式化与 lint（快照 53b5d43，`--offline --locked`）

```text
$ rustc --version                                   # rustc 1.100.1 (20ddd0171 2026-11-25)
$ cargo fmt --all -- --check                        # exit 0，无输出（PASS）
$ cargo clippy --workspace --all-targets --locked --offline -- -D warnings
    Finished `dev` profile [optimized + debuginfo] target(s) in 17.91s   # exit 0；grep -cE '^(warning|error)' = 0（PASS）
$ cargo tree --locked --offline --workspace -e normal -d    # warning: nothing to print.（无重复版本）
$ 第三方 normal 闭包（15 包）: arrayvec bitflags blake3 cfg-if constant_time_eq cpufeatures
    proc-macro2 quote ron serde serde_core serde_derive syn typeid unicode-ident
```

- 与首轮一致，fmt/clippy 全绿；clippy 冷跑 17.91s（首轮 22.64s，差异来自依赖缓存/规模变化，未做严格对照）。
- 注意：未运行 `cargo test`（D 线/健康巡检职责）与 `--features bevy_view`（CI 同样未覆盖，属 C-11 遗留）；未修改仓库，`target` 全写 `E:\rust\target-patrol-c2`。

### 3.2 `#![forbid(unsafe_code)]` 覆盖

- 13/13 `crates/*/src/lib.rs` 含 `#![forbid(unsafe_code)]`；额外核对 bin 目标：`wb_headless/src/main.rs:3`、`src/bin/wb_scenario_check.rs:8`、`wb_app/src/main.rs:4`、`wb_world/src/gen/bench.rs:15`、`src/gen/seedshare_bench.rs:9` 均显式 `#![forbid(unsafe_code)]`。根 `[workspace.lints.rust]` 仍 `unsafe_code = "forbid"`、全部成员 `[lints] workspace = true`（未逐一重核，clippy 通过即依赖成立）。
- 源码 `unsafe` 词命中仅 3 处注释（`wb_core/rng.rs:5`、`wb_render/audio/director.rs:3`、`wb_sim/ai/mod.rs:20`）；layering unsafe=0；无新 crate，所有新模块位于已 forbid 的 crate 内。

### 3.3 `check_layering.mjs --json`（`--path E:/rust/patrol-c2-snap`）

- 汇总（`layering.json` `metrics.totals`）：`crates=13, files=261, loc=201226, prod_loc=166649, pub_lines=10642, unsafe=0, unwrap=10, expect=80, panic=2, todo_macro=0, unimplemented=0, unreachable=5, allow_attr=42(prod 41), todo_comments=73(todo_v03=41), tests=1365, ignored=12, glob_reexports=11, fs_hits=20, clock_hits=13, hollow_edges=8, undeclared=0, duplicate_type_names=36, oversized_files=89(hard 35), findings_p0=0, findings_warn=71`；findings 分布：`LAY-TYPE-01 36、LAY-PUB-01 11、LAY-PANIC-01 9、LAY-HOLLOW-01 8、LAY-CLK-01 2、LAY-SIZE-01 1、LAY-ALLOW-01 1、LAY-DEP-02 1、LAY-IO-01 1、LAY-TODO-01 1`。
- **工具口径问题（新发现，建议修脚本）**：其 `unwrap=10/expect=80/panic=2` 与 `LAY-PANIC-01` 的 wb_world 详情（62 expect + 8 unwrap）中 **38/40 条来自 `crates/wb_world/src/gen/progress_tests.rs`**——该文件通过 `progress.rs:1114 #[path = "progress_tests.rs"] mod progress_tests;` 在 `#[cfg(test)]` 下引入，文件名不以 `tests.rs` 结尾故未被识作测试文件。若按真实生产扫描（`scan_prod.py`）：**unwrap 2、expect 15（real）+ 4（`Parser::expect` 误报）、panic 1、unreachable 5**。建议 layering 把 `#[path="…tests…"]`/`#[cfg(test)] mod` 引用的文件与 `*_tests.rs` 识别为测试，或在报告输出里拆分“测试模块命中”，否则后续巡检会把测试代码当生产 panic 面误报。另外 `game_head=unknown` 因快照非 git 仓，报告引用时以 53b5d43 人工标注。

### 3.4 静态扫描（`analyze.py` / `fnstats.py` / `deep.py` / `scan_prod.py`，均为快照 53b5d43）

- 体量：310 个 `.rs`（其中 34 集成测试、12 示例、8 bench、若干 bin `main`/`build.rs`）；总 LOC 225,515 / 生产 132,588 / 测试 92,927（测试占 41.2%，r1 39.2%）；`#[test]` 1,689、`#[ignore]` 16（全部带说明）、`tests/` 集成测试 34 文件、`examples/` 12、`benches/` 8；`t0_/t1_` 前缀约定未文档化的问题仍在（本轮未重复统计）。
- 命名：非 snake_case 生产函数 **0**；动词前缀 `is_` 189、`from_` 115、`as_` 103、`parse_` 102、`with_` 99、`set_` 89、`to_` 53、`apply_` 32、`has_` 18、`compute_` 16、`step_` 14、`generate_` 10、`try_` 6、`can_` 6、`new_` 4、`command_` 2、`gen_` 1；缩写 token 最多 `len`、`tick`、`op`、`def`、`params`、`vec`、`ctx` 2、`idx` 1（总体克制）。
- 重复函数名（跨文件）Top：`new ×121`、`default ×58`、`fmt ×55`、`is_empty ×43`、`len ×40`、`as_str ×33`、`get ×33`、`name ×20`、`validate ×19`、`index ×18`、`step ×16`、`state_hash ×11`（r1 8，增至 11：`wb_headless/real_driver.rs`、`toy.rs`、`wb_save/fixture.rs`、`replay.rs`、`wb_sim/ai/claim.rs`、`ai/life.rs`、`story/*`、`econ/*`、`wb_world/hash/state.rs` 等，口径未登记）。
- 魔数（生产非 const 行）：Top 见 §0/§1 表；关键 `4096×154`、`1024×52`、`2048×57` 仍集中在 `wb_data/generator.rs`、`wb_data/index.rs`、`wb_headless/cli.rs`；`65536` 3 处；新增 `wb_sim/wx/params.rs` 为正面命名范式。
- 文档：raw 覆盖 97.8%（9,912 项 / 9,697 有文档；各 crate 95.7%–100%，见 §7）；未覆盖样本仍以 `pub mod x;`、宏模板行、跨行属性漏判与 `pub(crate)` 字段为主；生产 src 文件 `//!` 缺失 0（仅 `wb_save/timeline/tests/*.rs` 5 个测试文件缺失）。
- TODO/FIXME/HACK：TODO 71 行（`wb_api 42`、`wb_sim 28`、`wb_net 1`）、FIXME 0、HACK 0、`todo!()` 0、`unimplemented!()` 0；XXX 3 行均为 `\uXXXX` 转义注释误报（`wb_headless/scenario_file.rs:857`、`wb_narrative/value.rs:406`、`wb_render/atlas/json.rs:3`）。
- 调试残留：`dbg!` 0；`println!/eprintln!/print!`（去注释口径）47 行：`wb_app/main.rs 10`、`wb_headless/cli.rs 23`、`gen_progress.rs 8`、`bin/wb_scenario_check.rs 6`；其余库 crate 仅 `#[cfg(test)]` bench 内（`wb_core/blake3.rs:1320-1362`、`wb_render/audio/bench.rs:335-367` 等）与文档示例（`wb_data/lib.rs:31/34`）。无调试残留泄漏进内核库。

---

## 4. 多真源 / 重复 / 常量清单（对比首轮）

| 概念 | 当前所有定义（快照 53b5d43） | 与 r1 对比 | 影响与建议 |
|---|---|---|---|
| **Q12** | ① `wb_core/fixed.rs:78 pub struct Q12(i32)` ② `wb_data/q12.rs:18 pub struct Q12(pub i32)` ③ `wb_sim/ai/mod.rs:72 Q12_ONE`、`:76 q12_from_permille`、`:86 need_to_q12`、`:96 q12_mul`、`:108 q12_div` ④ `wb_sim/econ/goods.rs:64 pub const Q12: i64 = 4096` ⑤ `Q12_MAX`：`wb_sim/life/health.rs:16` 与 `needs.rs:14` | **未变**（worktree 未动 Q12，仅 m14 改了常量命名） | 同 r1：统一 `wb_core::Q12`，删自算助手/常量；先改 `Q12_MAX` 重复（低风险） |
| **CHUNK 尺寸** | ① `wb_world/chunk.rs:35 CHUNK: usize = 32`（`CHUNK_SHIFT`/`CHUNK_CELLS`） ② `wb_render/tiles.rs:24 CHUNK_SIZE: u32 = 32` ③ **`wb_sim/wx/params.rs:722 CHUNK_SIZE: u32 = 32`（新）** | **2→3 处，恶化**（m14 worktree 已上收 `wb_core::grid` 但未合） | 3 处 u32/usize 不一致；必须上收 `wb_core`/`wb_api` 并在 `check_layering` 加常量定义数=1 检查 |
| **mix64** | `wb_core/hash.rs:49`（无 GAMMA） vs `wb_data/index.rs:64`（带 GAMMA，`generator.rs:5 use crate::index::mix64`） | **未变**（worktree 改名 `mix64_gamma` + 补 `wb_core::hash::mix64_gamma`） | 同名异义仍在；建议合 m14 |
| **JSON / Value 解析器** | ① `wb_headless/json.rs` 650 行 ② `wb_narrative/value.rs` 560 行 ③ `wb_headless/scenario_file.rs` 2,690 行（自定 Value/Lexer/Parser） ④ **`wb_world/gen/seed_share/{json.rs 272 + pairs.rs 300}`** ⑤ **`wb_render/atlas/json.rs` 555 行** | **3 套 → 5 套（~5,000 行），恶化**；新增两套均带 `JsonValue` 同名类型、各自 `MAX_DEPTH`/转义/错误 | 每加一字段/转义规则改五处；建议提取零依赖 `wb_core::json`（或 `wb_api` 旁路小模块）后逐套替换；短期至少在 docs 登记“允许解析器清单 + 边界” |
| **BLAKE3 / 32B 哈希** | `wb_core/blake3.rs` 唯一实现；`wb_world/hash/blake3.rs`、`wb_save/blake3.rs` 薄重导出；`wb_narrative/hash.rs` 走 `wb_save::blake3`；**`wb_data/hash.rs:46` 仍用第三方 `blake3 =1.8.9`**；`wb_world/gen/hash.rs Hasher256` 草案（worktree 切）；**新 `wb_net/hash.rs PlaceholderDigest32`（非密码学占位，自述待切）** | 多了一个占位实现；wb_data 未合 m14 | 按 HB-049/050/051 + `wb_net` 占位登记一起收口；m14 合入后验收 `cargo tree` 无 `blake3` 第三方 |
| **`state_hash` 同名** | 11 个文件（r1 8） | +3：`wb_headless/real_driver.rs` 等 | 在 docs 登记各子系统口径表/改名 |
| **跨 crate 同名类型** | layering 报 36 组（r1 26）；新增 `HashCadence`（wb_core↔wb_net）、`Reader`/`Writer`（wb_save↔wb_net）、`JsonValue`（wb_headless↔wb_render）、`BatchVerdict`（wb_sim↔wb_net）、`Season`（wb_data↔wb_render）、`Rect`（wb_path↔wb_render/atlas）、`CheckResult`（wb_headless↔wb_world）、`Layer` 仍 3 处、`Q12` 2、`Phase` 2、`RuleDef/Trigger/Effect/Intent/Cmp/RuleDef` 等 | 恶化 | 按 HB-001/002/022 + 新模块 owner 收敛；合并前对新 crate 做类型清单评审 |
| **双内容树** | 新 `content/`（150 文件，仓库根） vs `crates/wb_data/data/`（75 文件） | **新增** | 两套布局/两套加载路径（`content_pack.rs` 做布局映射）；建议明确唯一权威根 + 迁移旧树，或至少加测试保证两树等价/可弃 |
| **错误 Display/Error** | 新模块均规范；旧 3 个未 impl `Error`（`SaveError`、`StampError`、`LifeAuditError`）与 `CondError=&'static str` 仍在；`Result<_,String>` 108 行命中 | 部分改善 | 按 C-05 裁决落地（零依赖手写枚举政策写入 DEV_STANDARDS §6） |
| **基准/结果入库** | `crates/*/results/*` 73 文件 | **55→73，恶化** | `.gitignore` 增 `crates/*/results/`，bench 输出改 `target/bench-results/`（HB-039） |

---

## 5. 函数/文件体量 Top 15（快照 53b5d43）

**总行数 Top 15**：

| 行数 | 生产行 | 文件 | 备注 |
|---:|---:|---|---|
| 5,030 | 0 | `crates/wb_sim/src/story/tests.rs` | 测试（未变） |
| 4,116 | 4,116 | `crates/wb_render/src/audio/table.rs` | 大表（未变） |
| 4,060 | 3,982 | `crates/wb_data/src/validate.rs` | god module（未变） |
| 3,916 | 0 | `crates/wb_world/src/edit/tests.rs` | 测试 |
| 3,704 | 0 | `crates/wb_sim/src/wx/tests.rs` | **新**（测试 3.7k 行） |
| 3,303 | 2,515 | `crates/wb_sim/src/ai/rules.rs` | 未拆 |
| 2,690 | 2,341 | `crates/wb_headless/src/scenario_file.rs` | 自写 lexer/parser 膨胀 |
| 2,433 | 0 | `crates/wb_sim/src/poli/tests.rs` | 测试 |
| 2,292 | 2,008 | `crates/wb_mod/src/patch.rs` | 未拆 |
| 2,244 | 2,096 | `crates/wb_sim/src/story/event.rs` | 未拆 |
| 2,232 | 55 | `crates/wb_sim/src/poli/mod.rs` | 内联测试 |
| 2,194 | 1,422 | `crates/wb_render/src/atlas/atlas_meta.rs` | **新**（atlas 元数据 god file） |
| 2,184 | 0 | `crates/wb_headless/tests/full_stack.rs` | **新**（集成测试） |
| 2,156 | 0 | `crates/wb_narrative/tests/narrative.rs` | 测试 |
| 2,038 | 1,227 | `crates/wb_net/src/peer.rs` | **新**（联机 peer 状态机） |

**生产行 Top 15**：`audio/table.rs 4116` → `wb_data/validate.rs 3982` → `ai/rules.rs 2515` → `headless/scenario_file.rs 2341` → `story/event.rs 2096` → `wb_mod/patch.rs 2008` → **`wb_sim/wx/hazard.rs 2003`** → `wb_mod/overlay.rs 1907` → **`wb_data/load.rs 1840`** → `story/sift.rs 1771` → `life/events.rs 1569` → `wb_world/elem/table.rs 1544` → `headless/report.rs 1525` → `wb_data/index.rs 1521` → `render/audio/director.rs 1493`。

**生产 >800 行新增文件（本轮）**：`wb_sim/wx/hazard.rs 2003`、`wb_sim/wx/params.rs 1313`、`wb_render/atlas/atlas_meta.rs 1422`、`wb_net/peer.rs 1227`、`wb_headless/scenario_runner.rs 1204`、`wb_sim/session/host.rs 1199`、`wb_net/wire.rs 1148`、`wb_world/gen/progress.rs 1112`、`wb_world/gen/steps_final.rs 1108`、`wb_net/order.rs 847`、`wb_world/gen/seed_share/parse.rs 993`、`wb_world/gen/steps_terrain.rs 863`、`wb_render/audio/events_gen.rs 1096`（表）、`wb_world/hash/cadence.rs` 等。

**函数 Top**：最长仍 `validate_creature` 1,076（`wb_data/validate.rs:964`）、`prepare_overlay` 529、`validate_effect` 528、`make_creature` 527、`creature_set` 448、`prepare_op` 313、**`validate_card` 296（新）**、`validate_condition` 276、`generate_live` 269、`resolve_creatures` 264、`write_outputs` 262、**`scrub_with` 247（新）**、**`evaluate_assertions` 245（新，depth 10）**、**`evaluate_check` 244（新）**、`validate_recipe` 243、`migrate_v0_to_v1` 242、`creature_get` 241、**`adjudicate` 236**、`resolve`（wb_mod deps）234、`validate_rule` 227、`step15_finalize` 227、`build_card` 217、`build`（index）215、`issues`（atlas_meta）215、**`run_gen_progress_command` 212（新）**。

**深嵌套 Top**：`find_overlay_ops_span` depth 11（`wb_mod/patch.rs:1893`）、`prepare_overlay` depth 10、**`evaluate_assertions` depth 10（新）**、`step13_resource` depth 10、`prepare_op` 8、`resolve_creatures` 8、`admit_new` 8、**`render/atlas/json.rs:330 parse_string` 8（新）**、`narrative/value.rs parse_string` 8、`ai/rules.rs build` 8。

**宽参数 Top**：`wb_mod/overlay.rs:1411 apply_inner` 15、`overlay.rs:1334 apply_list` 13、**`wb_headless/gen_progress.rs:369 build_report_json` 12（新）**、`wb_world/edit/log.rs:71 from_parts` 12、**`wb_net/time.rs:224 encode` 11（新）**、`wb_path/region.rs:397 compute_partition` 10、`wb_data/validate.rs:444 check_in` 10、`wb_world/elem/table.rs:1327 rx` 10、`wb_data/generator.rs:405 make_creature` 9、`wb_sim/wx/hazard.rs:1750 generate_tornado_path` 9（新）、其余 8 参含 **`wb_sim/wx/hazard.rs:652 spawn_inner`（新）**、`register_mod_content`、`apply_reaction`、`for_each_in_rect`、`validate_header_body`、`schedule_event_with_origin`、`consume_spec`、`blob_mask`（8×bool）、`liquid_step`、`conduct_pair`、`powder_step`、`PathQueue::new`、`build_step`、`rect_sorted`、`make_spec`。

---

## 6. 问题清单（P0 / P1 / P2；新编号 C2-xx 与旧项引用）

> 分级沿用 r1：**P0** 违反红线（公共/生产库可 panic 或规范红线、明显质量问题）；**P1** 影响可维护性/后续大量修改；**P2** 规范整洁度。旧项未变者用「旧 C-xx」引用，不重复展开。

### P0（2 条：1 条遗留 + 1 条新增）

**C2-01 [P0｜旧 C-01 遗留] 生产库 `unwrap/expect` 违纪在 main 一条未修，红线仍未清零**
- 证据：`wb_data/src/generator.rs:157` `pub fn serialize_ron` 仍 `expect("serialize")`（无 `# Panics`、无 `Result`）；`wb_data/src/index.rs:1391` `Q12::from_f64(0.6).unwrap()`（文档承诺“不 panic”）；13 处不变量 expect 全部未补 `// invariant:`（清单见 §6.1）。仅 `wb_render/atlas/palette.rs:745` 与 `wb_world/eco.rs:398` 带 `// invariant:` 注释（合格）；`wb_sim/ai/rules.rs:2010`、`ai/step.rs:331`、`econ/state.rs:77` 仍合规。
- 影响：与 r1 相同；且首轮后已过 ~9 次合并仍未合入修复，期间新增代码继续引用这些语义；`fix-m14-hash-patrol-c` 未提交，风险是 worktree 长期悬空与冲突扩大。
- 最小修法：审校合入 `fix/m14-hash-patrol-c`（其已改好 `serialize_ron -> Result`、`q()`、`index.rs` 常量、13 处中的多数），合入前把 `Result<_, String>` 改为枚举或记录豁免；合并在 CI 加“生产 unwrap/expect 新增 = 0”检查（见 §8）。

**C2-02 [P0｜新增红线] 新代码 `wb_world::gen::seed_share` 引入无标注生产 `expect`（+ 2 处无 invariant 的 `unreachable!`）**
- 证据：`crates/wb_world/src/gen/seed_share/pairs.rs:243` `match &mut obj.last_mut().expect("just pushed").1 {`——位于新合并的 SeedShare v2 JSON 序列化 helper，**没有任何 `// invariant:` 注释、`# Panics` 文档或单测钉住**；同函数 `:239`、`:245` 两处 `unreachable!("…")` 也无 `// invariant:` 注释。对照 `DEV_STANDARDS §6/§11 #2` 与首轮 C-01 口径（“`expect` 仅用于不变量且写 `// invariant:`”），以及主进程“存量冻结、新增零容忍”的分诊。
- 影响：新增生产 panic 面违反红线，且示范效应会让后续子进程认为新模块可随意写 `expect`；当前 `check_layering`/CI 不阻断（仅 WARN），已被漏过。
- 最小修法：`let Some(last) = obj.last_mut() else { return; };` 或 `let idx = obj.len() - 1; let obj_ref = &mut obj[idx];` 消除 `expect`；两处 `unreachable!` 改为 `if let JsonValue::Object(children) = … { children } else { return; }` 或加 `// invariant:`；在 CI 加“新增生产 unwrap/expect/panic = 0”（§8 #7）。工作量 <30 行，可由小 worktree 完成并加 1 个回归测试。

### P1（12 条：10 条旧项遗留/恶化 + 2 条新项）

- **C2-03 [P1｜旧 C-02 恶化] `#[allow]` 48 处仅 8 带 reason（缺 40，生产缺 36）；新增 9 处全缺；`wb_mod/overlay.rs:1147` 仍挂在 5 参数函数上**
  - 证据：§1.3 全量（本快照 48 处；新增 9 处：`wb_api/sim.rs:200` `dead_code` 在 `_assert_command_type`；`wb_headless/gen_progress.rs:368`（12 参数）；`wb_net/wire.rs:222` `large_enum_variant`；`wb_render/atlas/palette.rs:111` `non_camel_case_types`；`wb_sim/session/host.rs:1198` `dead_code` 在 `_assert_sim_driver_bound`；`wb_sim/wx/hazard.rs:651`、`wx/weather.rs:349/1630`；`wb_world/gen/bench.rs:508`）。模块级 allow 2 处（`wb_render/audio/mod.rs:39`、`wb_sim/poli/mod.rs:35`）与 wb_mod 测试 4 处仍未动。
  - 最小修法：① 全部改用 Rust 1.100 支持的 `#[allow(lint, reason = "…")]`（m14 worktree 已示范）；② 删除确定冗余（overlay.rs:1147）与 4 处疑似冗余；③ crate/module 级 allow 局部化/白名单；④ 两个 `_assert_*` 改 `const _: () = { … };` 消除 `dead_code`；⑤ CI allow 校验（reason 100%、禁 crate 级、计数不增）。
- **C2-04 [P1｜旧 C-03 恶化] 多真源：Q12 四套 + CHUNK 三处（新增 wx 第三份）+ mix64 同名异义 + JSON/Value 解析器 5 套（~5,000 行）+ 生成器 RNG**
  - 证据：§4 表。新增 `wb_sim/wx/params.rs:722 CHUNK_SIZE: u32 = 32`；新增 `wb_world/gen/seed_share/json.rs`、`pairs.rs`、`wb_render/atlas/json.rs` 三处 JSON/Value 模型；其余见 §4。
  - 最小修法：合入 m14 的 `wb_core::grid`/`mix64_gamma`；`wb_sim/wx` 改引用 `wb_core::grid::CHUNK`；抽 `wb_core::json` 或明确统一计划；为 `Q12_MAX`/`Q12_ONE`/`Q12` 去重建 1 个小 worktree（改前重录金值）。
- **C2-05 [P1｜新增] 双内容树（根 `content/` 150 文件 vs `crates/wb_data/data/` 75 文件）与内容加载器适配分叉**
  - 证据：`content/` 新增（biomes/buildings/goods/hazards/jobs/lore/recipes/rules/species/tech/weather/onboarding/powers/manifest.ron 等 150 文件）；`wb_data/data/` 75 文件；`tests/content_pack.rs:28` “按 `content/README.md §6` 映射加载（根文件 → 子目录桶；扩展域留在 other）”，`load.rs` 同时保留旧 `read_dir`/`load_dir` 路径与新增 `load_sources`/`resolve_creatures`（1,840 行）。
  - 影响：内容改名/加字段需双树同步，两套布局的“未读字段审计/校验/哈希”口径易漂移；新测试只覆盖 content_pack 的映射路径，旧 `data/` 仍是 75 个夹具也是测试依赖，长期会形成“两套内容树、两套真源”。
  - 最小修法：裁定唯一权威内容根（建议根 `content/`），把 `wb_data/data` 迁为 `tests/fixtures/` 或生成脚本产物并加一致性测试（同 id 集/同 hash）；在 `wb_data` 文档写清两个根的地位与弃用期限。
- **C2-06 [P1｜旧 C-04 恶化] 公共 API 面继续扩张（`pub fn` 2,700 : `pub(crate) fn` 58；pub 项 6,781；字段 3,685；`wb_net` 202:1；`wb_sim/wx` 新增 4 处 glob；`wb_api` 6 处 glob 原样）**
  - 证据：§0/§1 表；`wb_api/src/lib.rs:50-57`；`wb_sim/src/wx/mod.rs:30/37/38/39`。
  - 最小修法：对 `wb_net`（尤其 `order.rs`/`peer_buffer.rs`/`reliable.rs`/`wire.rs`/`wbd.rs` 内部步骤）、`wb_sim/wx`、`wb_sim/session`、`wb_render/atlas` 做“模块级可见性审计”，把只被本 crate 用的 `fn/struct` 改 `pub(crate)`/私有；`wb_api` glob 显式清单；CI 加 `unreachable_pub`/pub 增长预算（先基线后 ratchet）。
- **C2-07 [P1｜旧 C-08 恶化] 超大文件/超长函数/深嵌套/宽参数系统性超阈，新模块继续复制同模式**
  - 证据：§5；新增 >800 行生产文件 12+ 个；新增 200+ 行函数 5 个、depth>7 3 个、≥9 参 2 个。正面：`timeline` 把测试拆子目录、`wx` 拆分模块，但单文件仍 2k 行。
  - 最小修法：先做“基线冻结 + 新增 ratchet”（HB-041）：生成 `quality_baseline.json`，PR 级只阻断新增/变大；按收益拆 `wx/hazard.rs`（按 6 类灾害拆子模块）、`atlas/atlas_meta.rs`（按 meta/issue/parse 拆）、`headless/scenario_runner.rs`（按 eval/assert/legacy 拆）；宽参结构体化（`gen_progress` 的 12 参数、`net/time.rs encode` 11 参数）。
- **C2-08 [P1｜旧 C-06 遗留（部分）] `overflow-checks` 仍漏 `wb_mod` 与 `wb_net`；依赖声明仍未集中（`wb_mod` 直写 serde/ron）**
  - 证据：根 `Cargo.toml` `[profile.release.package.*]` 现 8 项（core/api/data/path/world/sim/save/narrative）；缺 `wb_mod`（7,169 生产行，Mod hash/补丁）、`wb_net`（6,458 生产行，序号/长度算术、`Overflow` 错误变体），亦缺 `wb_render`/`wb_headless`/`wb_app`；`wb_mod/Cargo.toml` `serde = "=1.0.230"`、`ron = "=0.12.3"` 直写，根 `[workspace.dependencies]` 仍仅 `bevy`。
  - 最小修法：补 `wb_mod`、`wb_net`（建议一并考虑 `wb_render`）；`wb_mod` 改 `{ workspace = true }` 并把 serde/ron 移入根 `[workspace.dependencies]`（m14 worktree 已做一半）。
- **C2-09 [P1｜新（wb_net 引入）] 新 crate 带来 4 组跨 crate 同名类型 + 非密码学哈希占位进入 main**
  - 证据：`wb_net/hash.rs:578 HashCadence` vs `wb_core/hash.rs:154`；`wb_net/codec.rs:10/119 Reader/Writer` vs `wb_save/codec.rs:14/120`；`wb_net/peer_buffer.rs:73 BatchVerdict` vs `wb_sim/command.rs:100`；`wb_net/command.rs:40 Command` 与 `wb_sim::command` 同名；`wb_net/hash.rs` `PlaceholderDigest32`（非密码学，lib.rs 自述“待一行替换 `wb_core::blake3`”，但未登记到期任务）；`lib.rs:77 use wb_save as _;` 空壳边。
  - 影响：类型同名是跨 crate 误用与 API 混乱源（layering 报 36 组，r1 26 组）；占位哈希若被误当安全哈希/内容哈希会破坏“单一 BLAKE3”承诺。
  - 最小修法：`wb_net::hash::HashCadence` 直接重导出 `wb_core::hash::HashCadence`；`Reader/Writer` 改名 `NetReader/NetWriter` 或复用 `wb_save::codec`；`BatchVerdict` 改名 `PeerBatchVerdict`；`PlaceholderDigest32` 改调 `wb_core::blake3`（m14 已统一 wb_core，工作量小）；空壳边登记 `HOLLOW_EDGES.md` 或实接 `wb_save`。
- **C2-10 [P1｜旧 C-05 部分/旧 C-09 遗留] 错误类型与夹具泄漏：旧 3 个错误类未补 + `TestSim`/`try_smoke_scenarios`/`generator` 仍在生产库**
  - 证据：§1.2 C-05/C-09；`wb_data/index.rs:1371` 84 行烟测场景仍在生产 `index.rs`（硬编码 wolf_grey/bison/fire/pine 等）；`wb_save::fixture::TestSim` 仍 `pub` 导出；`wb_data::generator`（1,145 行）仍 `pub`。
  - 最小修法：旧 C-09 方案（迁 `wb_testkit` 或 `#[cfg(any(test, feature="fixtures"))]`；先用 feature 门控更便宜）；补 `StampError/LifeAuditError` Display+Error 与 `SaveError` 结构/`Display`，并在 `DEV_STANDARDS §6` 回写零依赖手写枚举政策。
- **C2-11 [P1｜旧 C-11 / 新增门禁缺口] 自动门禁仍缺 allow reason / 生产 unwrap 新增 / 大文件 ratchet / `check_layering` 误报测试模块**
  - 证据：CI 仍只有 fmt/clippy/test/deps/unsafe 文本扫描；无 `clippy.toml`、`cargo doc -D warnings`、`bevy_view` job；`check_layering` 把 `progress_tests.rs` 38 条计入生产 panic 面（`layering.json` wb_world 详情），且其 `LAY-ALLOW-01` 只报计数不校验 reason。
  - 最小修法：修 `check_layering` 测试文件识别（`*_tests.rs`、`#[path="…tests…"]`、`#[cfg(test)] mod`），新增 `verify_code_quality.mjs`（§8 清单 #6/#7/#10）先 warn 后 ratchet；CI 加可选 `cargo check -p wb_app --features bevy_view` 与 `cargo doc -D warnings` job。
- **C2-12 [P1｜旧 C-10 遗留] 日志规范仍未落地，边界 println 反增（33→47/51）**
  - 证据：同上 §1.2 C-10；新 `gen_progress.rs`（库模块）直接 `print!/println!/eprintln!` 9 行；`bin/wb_scenario_check.rs` 8 行。
  - 最小修法：二选一（零依赖 `wb_core::log` trait + `wb_headless --log-level`，或修订 `DEV_STANDARDS §7` 明示零依赖豁免）；`gen_progress` 的打印改为接收 `&mut dyn Write`/返回字符串，由 cli/bin 负责输出；CI 禁库 crate println。

### P2（10 条，含旧项）

| 编号 | 摘要 | 证据/建议 |
|---|---|---|
| C2-13 | 旧 C-12 文档/元数据过期仍在 | `README.md:6/61/68-80`、`wb_narrative/Cargo.toml:3`、`wb_headless/Cargo.toml` 命令表；1 个小文档任务统一刷新 |
| C2-14 | 旧 C-13 TODO 预算未建（71 TODO，41 `TODO(v0.3)` 未更新，`TODO(merge)` 28 在 wb_sim ai） | 建 TODO 预算只减不增；`TODO(v0.3)` 改当前 R0 版本或指向 `tasks.csv` |
| C2-15 | 旧 C-15 测试组织：3,704 行 `wx/tests.rs`、2,184 `full_stack.rs`、1,985 `seed_share/tests.rs`、1,763 `cli.rs`；`t0_/t1_` 前缀约定未文档化；5 个 timeline 测试文件缺 `//!` | 按子场景拆测试目录；`TESTING.md` 写命名/组织规范 |
| C2-16 | 旧 C-16 `#[must_use]` 仍 176（未补）、`#[non_exhaustive]` 17→22；公共错误/状态枚举多数仍无 `non_exhaustive` | 先对 Result-like/查询函数补 `must_use`，公共错误/状态枚举补 `non_exhaustive` |
| C2-17 | 旧 C-17 魔数与裸 `65536`/`4096`；`wb_net/time.rs:224 encode` 11 参数、`wb_headless/gen_progress.rs:369 build_report_json` 12 参数、`wb_world/gen/bench.rs:508` allow | 结合 C2-07 结构体化/常量化 |
| C2-18 | 旧 C-18 ADR 弱（本轮未复查；新报告 `docs/V0_05_SESSION_BOOTSTRAP_REPORT.md` 在脏工作区） | `docs/DECISIONS.md` 索引 + 头注 docs 引用存在性检查 |
| C2-19 | 旧 C-20 基准产物入库 55→73 文件 | `.gitignore` 增 `crates/*/results/`，bench 输出改 `target/bench-results/` |
| C2-20 | 旧 C-21 无 LICENSE、license TBD | 主进程裁许可并落盘 `LICENSE-MIT`/`LICENSE-APACHE` |
| C2-21 | 新：`bench` 二进制入口混放 `src/gen/bench.rs` / `src/gen/seedshare_bench.rs`（`wb_world/Cargo.toml [[bin]] path="src/gen/bench.rs"`），且 `src/gen/bench.rs` 806 行在仓库 src 树内、含 `#[allow]` 无 reason 与 `[[bin]] test=false` | 移到 `examples/` 或 `benches/` 或 `src/bin/`，与库代码分离，避免被生产 LOC/公开面审计误计 |
| C2-22 | 新：`wb_save/src/timeline/tests/*.rs` 5 个测试文件无 `//!`；`wb_world/gen/progress_tests.rs` 是 `#[cfg(test)]` 文件但被 layering 当生产文件统计 | 测试文件统一 `//!` 或豁免；修 layering 识别（见 C2-11） |
| C2-23 | 新：`wb_render/src/atlas/palette.rs:745` 合规 expect 依赖单测 `t0_palette_builtin_ramps_valid` 钉住，但若该单测误删即回归 | 可保留；建议加 `debug_assert!`/`const` 表构建期校验或在 `#[allow]`/文档中标注；与 C2-02 一并纳入生产 panic 基线白名单（`file:line + reason`） |

### 6.1 生产 `unwrap/expect/panic/unreachable` 全量清单（快照 53b5d43，精确口径）

| # | 位置 | 形态 | 分类/处置 |
|---:|---|---|---|
| 1 | `wb_data/src/generator.rs:123` | `Q12::from_f64(v).expect("valid Q12")`（私有 `q`） | 不合规（无 invariant）；m14 已改 `unwrap_or(Q12::ZERO)` |
| 2 | `wb_data/src/generator.rs:157` | `serialize_ron` 内 `expect("serialize")` | **P0（唯一公共 API 无 `# Panics` expect）**；m14 已改 `Result<String,String>` |
| 3 | `wb_data/src/index.rs:1391` | `Q12::from_f64(0.6).unwrap()` | **P0**（文档承诺不 panic）；m14 已改 `Q12(2458)` |
| 4 | `wb_core/src/blake3.rs:302` | `.expect("while 条件保证 input.len() > BLOCK_LEN")` | 不合规（缺 `// invariant:`） |
| 5 | `wb_mod/src/deps.rs:521` | `.expect("non-empty remaining")` | 不合规（缺 invariant） |
| 6 | `wb_mod/src/manager.rs:123` | `.expect("pack set above")` | 不合规 |
| 7 | `wb_mod/src/manifest.rs:306` | `RangeExpr::parse("^1.0").expect("static range")` | 不合规（宜常量/OnceLock） |
| 8 | `wb_mod/src/manifest.rs:309` | `RangeExpr::parse("^0.1").expect("static range")` | 同上 |
| 9 | `wb_mod/src/patch.rs:766` | `m.iter().next().expect("len==1")` | 不合规（缺 invariant） |
| 10 | `wb_path/src/flow.rs:408` | `region.local_index(g).unwrap()` | 不合规；改 `let Some(i)=… else { continue }` |
| 11 | `wb_path/src/queue.rs:735` | `self.slots.get_mut(&entity).expect("picked entity exists")` | 不合规（缺 invariant） |
| 12 | `wb_save/src/fixture.rs:271` | `expect("invariant: TestSim dimensions …")` | 有 invariant 字样但无 `# Panics`；且夹具在生产库（C2-10） |
| 13 | `wb_save/src/fixture.rs:483` | `expect("invariant: TestSim state is always encodable")` | 同上 |
| 14 | `wb_render/src/atlas/palette.rs:745` | `Ramp::from_codes(id, codes).expect("builtin ramp codes …")` | **新（合入 8b3d26e）**；前置 `// invariant:` + 单测钉住 → **合规**（入白名单） |
| 15 | `wb_world/src/gen/seed_share/pairs.rs:243` | `obj.last_mut().expect("just pushed")` | **新（P0，C2-02）**；无 invariant、无 `# Panics`、无单测声明 → 不合规 |
| 16 | `wb_sim/src/ai/rules.rs:2010` | `Self::build(RULES).expect(...)` | 合规（`# Panics` + invariant + 单测） |
| 17 | `wb_sim/src/econ/state.rs:77` | `.expect("FREQ_TABLE 缺少 …")` | 合规（`# Panics`） |
| 18 | `wb_sim/src/ai/step.rs:331` | `panic!("AiState::new: {err}（…）")` | 合规（`# Panics` 文档化编程错误；建议补 `try_new`） |
| F1–F4 | `wb_narrative/src/value.rs:380/457/482/496` | `self.expect(b'…')?` | **误报**（Parser 方法名）；建议按 HB-047 改名 `expect_byte` |
| U1 | `wb_mod/src/overlay.rs:1767` | `unreachable!("When 由 apply_inner 处理")` | 无 `// invariant:` 注释（消息自解释；建议补） |
| U2 | `wb_world/src/eco.rs:398` | `unreachable!("ensure_block invariant")` | 有前置 `// invariant:`（合规） |
| U3 | `wb_world/src/elem/layer.rs:238` | `unreachable!("ensure_block invariant")` | **无**前置 `// invariant:`（仅消息）→ 建议补 |
| U4–U5 | `wb_world/src/gen/seed_share/pairs.rs:239/245` | `unreachable!("group node is always an object")` / `unreachable!("just pushed object")` | 新；无 `// invariant:` |

**计数**：生产 `unwrap=2`、`expect=19` 行（其中 4 行 `Parser::expect` 误报 → **15 真实 expect**）、`panic!=1`、`unreachable!=5`。真实 unwrap/expect/panic 合计 **18**（r1 16）：合规 4（#12/#13 有 invariant 字样但缺 `# Panics` 算半合规、#14、#16、#17、#18；按 r1 口径把 #12/#13 视作待补文档），需处置/补注 13 处 + 新增 #14（合规）与 #15（红线）。

---

## 7. 复检指标表（每 crate，快照 53b5d43；与 r1 @f888a23 并列对比）

> 口径同 r1：文件数含 tests/examples/benches；LOC 总/生产含注释与内联测试；测试数 grep `#[test]`；pub 项/字段 grep（含内联测试）；生产 unwrap/expect/panic 以 `scan_prod.py` 精确口径；`pub fn`/`pub(crate) fn` 仅生产 src；allow 统计含测试文件（测试 4 处单独说明）；文档覆盖率为 raw grep 回溯 `///`。

| crate | 文件数 | LOC（总 / 生产） | `#[test]` | pub 项 | pub 字段 | `pub fn` / `pub(crate) fn` | 生产 unwrap / expect / panic | allow（有 reason） | TODO | 文档覆盖 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `wb_api` | 9 | 2,445 / 1,606 | 16 | 119 | 138 | 9 / 0 | 0 / 0 / 0 | 1 (0) | 42 | 96.9% |
| `wb_app` | 3 | 1,174 / 865 | 7 | 27 | 20 | 13 / 0 | 0 / 0 / 0 | 0 (0) | 0 | 100% |
| `wb_core` | 21 | 9,503 / 4,148 | 149 | 245 | 13 | 74 / 0 | 0 / 1 / 0 | 2 (0) | 0 | 95.7% |
| `wb_data` | 23 | 15,912 / 12,760 | 75 | 383 | 435 | 172 / 0 | 1 / 2 / 0 | 3 (0) | 0 | 98.0% |
| `wb_headless` | 20 | 16,734 / 9,279 | 135 | 171 | 362 | 95 / 1 | 0 / 0 / 0 | 1 (0) | 0 | 97.6% |
| `wb_mod` | 17 | 9,736 / 7,169 | 73 | 266 | 143 | 148 / 0 | 0 / 5 / 0 | 9 (0) | 0 | 97.2% |
| `wb_narrative` | 12 | 8,214 / 5,237 | 89 | 310 | 102 | 131 / 0 | 0 / 4* / 0 | 1 (0) | 0 | 97.8% |
| `wb_net`（旧占位→实现） | 16 | 12,087 / 6,458 | 99 | 384 | 174 | 202 / 1 | 0 / 0 / 0 | 1 (0) | 1* | 97.8% |
| `wb_path` | 9 | 7,975 / 4,605 | 67 | 281 | 93 | 163 / 0 | 1 / 1 / 0 | 8 (0) | 0 | 98.1% |
| `wb_render` | 33 | 26,918 / 19,133 | 186 | 1,160 | 409 | 373 / 0 | 0 / 1 / 0 | 3 (1) | 0 | 98.3% |
| `wb_save` | 27 | 14,650 / 8,432 | 126 | 442 | 220 | 214 / 3 | 0 / 2 / 0 | 0 (0) | 0 | 97.7% |
| `wb_sim` | 65 | 60,714 / 31,609 | 397 | 1,938 | 1,094 | 714 / 10 | 0 / 2 / 1 | 9 (1) | 28 | 98.3% |
| `wb_world` | 55 | 39,453 / 21,287 | 270 | 1,055 | 482 | 392 / 43 | 1 / 1 / 0 | 10 (6) | 0 | 96.8% |
| **合计** | **310** | **225,515 / 132,588** | **1,689** | **6,781** | **3,685** | **2,700 / 58** | **2 / 19**（真实 15 + 4 误报）/ **1** | **48 (8)** | **71**（+3 XXX 误报） | **97.8%** |

口径注：
- `*` `wb_narrative` 的 4 处 `expect` 仍是 `Parser::expect(b'…')` 自定义方法（非 `Option::expect`）；`wb_net` 的 1 个 TODO 是模块文档散文中“其注释 TODO：…”引用，非代码标记。
- 生产 `unreachable!` 5 处（§6.1 U1–U5）；`wb_world` 另有 `progress_tests.rs`（`#[cfg(test)]` 模块）内 54 处 unwrap/expect，被 `check_layering` 误计入生产（见 §3.3），本表不计。
- allow 48 = 生产 src 44 + `wb_mod/tests` 4 处 crate 级；带 reason 的 8 处全部在生产（`wb_render/tiles.rs:591`、`wb_sim/freq.rs:317`、`wb_world/elem/step.rs:298/376/668/700/738`、`wb_world/elem/table.rs:1326`）。
- 对比 r1：`wb_net` 由 1 文件 17 行占位变为 16 文件 12,087 行；`wb_data` 文件 21→23（新增 tests）、LOC 15,068→15,912；`wb_headless` 12→20 文件、9,350→16,734；`wb_render` 26→33、18,673→26,918；`wb_sim` 51→65、47,580→60,714；`wb_world` 46→55、32,312→39,453；`wb_save` 27→27、14,550→14,650。
- 复检命令（只读）：`PYTHONIOENCODING=utf-8 python E:/rust/patrol-c2-tools/analyze.py`、`fnstats.py`、`deep.py`、`scan_prod.py`（作用于 `E:/rust/patrol-c2-snap`；下轮用新 `git archive HEAD` 重建快照并更新 SHA）；`node workspace/scripts/check_layering.mjs --path <snap> --json --out <file>`；`cargo fmt --all -- --check`；`cargo clippy --workspace --all-targets --locked --offline -- -D warnings`；`cargo tree --locked --offline --workspace -e normal -d`。

---

## 8. 自动可检查项增补（在 r1 §5.2 16 项基础上）

| # | 检查项 | 规则（先基线后 ratchet） | 本轮为何必要 |
|---:|---|---|---|
| 6a | allow `reason` 校验 | 每处 `#!?[allow` 必须含 `reason = "…"` 或同行 `// reason:`；禁 crate 级（白名单除外）；计数 48 为基线、新增 0 | 本轮新增 9 处全缺 reason，总量 31→40 |
| 7a | 生产 `unwrap/expect/panic` 新增阻断 | 基线 = 本轮快照白名单（file:line + 合规理由：`palette.rs:745`、`rules.rs:2010`、`ai/step.rs:331`、`econ/state.rs:77`、`fixture.rs:271/483` 待迁）；**新增不合规 = fail**；`scan_prod.py` 逻辑移植到 `workspace/scripts/verify_code_quality.mjs` | `pairs.rs:243` 新 expect 漏过即红线 |
| 10a | 文件/函数阈值 ratchet | `quality_baseline.json` 记录 >800 行文件（47）/ >60 行函数（209）/ ≥8 参（32）/ depth>5（83）；PR 级只阻断新增/变大；优先对 `wb_*` 新目录 | 本轮新增 12 个 >800 行文件、47 个 >60 行函数 |
| 11a | 类型/常量唯一性 | `pub struct Q12` 定义数 ≤2（暂）且 `Q12_MAX` 定义=1；`CHUNK_SIZE/CHUNK` 定义=1（现 3）；JSON 解析器清单白名单（现 5）；跨 crate 同名类型清单比对本轮 36 不增 | CHUNK 3 处、JSON 5 套、同名类型 36 |
| 12a | 依赖/配置 | 根 `[workspace.dependencies]` 覆盖所有第三方；`wb_data`/`wb_mod` 不得直写版本；`[profile.release.package]` 必须含 `wb_mod`、`wb_net`（含交互/算术 crate） | C2-08 |
| 17 | 基准产物入库 | `git ls-files 'crates/*/results/*' \| wc -l == 0`（或仅允许摘要 .md） | 55→73 |
| 18 | layering 误报修正 | `check_layering` 识别 `*_tests.rs`、`#[path="…tests…"]`、`#[cfg(test)] mod` 引入文件为测试，输出拆分生产/测试计数 | wb_world 38/40 命中来自 progress_tests.rs |
| 19 | `bevy_view`/rustdoc 门禁 | CI 或可选 job：`cargo check -p wb_app --features bevy_view`、`RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps --locked` | C-11 遗留；first-screen 合并后 `wb_app` 将达 ~9k 行 |

---

## 9. Top 5 最值得马上做的质量整改（本轮）

1. **审校合入 `fix-m14-hash-patrol-c`（C2-01 / C-07 / C-03 大部分 / C-02 部分）**：这是单笔收益最大动作——main 上 P0 与 4 条 P1 都压在这一个 87 文件未提交 worktree 上。合入前：`git pull --rebase` 到最新 main、把 `serialize_ron` 的 `Result<String, String>` 改成枚举或明文豁免、补齐它没覆盖的 `wb_mod/overlay.rs:1147` 冗余 allow、重跑 fmt/clippy/全量测试；合入后立刻跑本报告 `scan_prod.py` + `analyze.py` 复测并把白名单基线落盘。
2. **C2-02 新红线清零 + C2-11 门禁**：`pairs.rs:243` 改无 pan ic 写法（<30 行 + 回归测试）；同时在 `verify_all.mjs`/CI 加“生产 unwrap/expect/panic 新增=0、allow 必带 reason、大文件/函数只减不增”三项基线检查——否则每轮新合并都会像本轮一样把 9 个无 reason allow 和 1 个 expect 带进来。
3. **C2-04 多真源止血**：① `wb_sim/wx/params.rs:722` 改引用 `wb_core::grid::CHUNK`（或等 m14 的 `wb_core::grid`）删第三份；② `wb_data/index.rs` `mix64` 改 `mix64_gamma`；③ 为 5 套 JSON/Value 解析器写一页 `docs/JSON_PARSERS.md` 清单（归属/边界/depth），再排期抽 `wb_core::json`；④ 删 `Q12_MAX` 重复、`Q12` 常量遮蔽。
4. **C2-06 API 收口（针对新 crate）**：先审 `wb_net`（202 pub fn / 1 pub(crate)）与 `wb_sim::{wx,session}`、`wb_render::atlas`，把内部步骤函数降 `pub(crate)`/私有；`wb_api` 6 处 glob 改显式清单（HB-012）；`wb_sim/wx` 4 处 glob 同步；CI 加 `pub(crate) fn` 与 `pub` 项增长预算。
5. **C2-05/C2-07 结构性债**：裁定唯一内容根（`content/` vs `wb_data/data`）并给旧树迁移/弃用期限；给 `wx/hazard.rs 2003`、`atlas/atlas_meta.rs 1422`、`headless/scenario_runner.rs 1204`、`sim/session/host.rs 1199`、`net/peer.rs 1227` 排一批“按子模块拆分 + 宽参结构体化”，配合“新增超阈阻断”ratchet（HB-041）。

> 并列第 6：`C2-09`（wb_net 4 组同名类型 + `PlaceholderDigest32` 切 `wb_core::blake3` + 空壳边登记）与 `C2-19`（results 入库清零）都是 S 级机械任务，可并入 m14 后第一批。

---

## 10. 附：给主进程的结论与风险提示

- **趋势判断**：本轮 ~70.9k 新增 Rust 行在功能与测试密度上质量不错（新模块 0 panic、0 unsafe、0 dbg、文档 97.8%、错误类型规范），但**首轮指出的结构化问题没有被“新增零容忍”挡住**：allow 31→40 缺 reason、JSON 解析器 3→5、CHUNK 2→3、同名类型 26→36、>800 行文件 35→47、pub fn 2,300→2,700、results 55→73。根因仍是 C-11：质量规则只在报告里，不在 CI/合并门禁里，且 `fix-m14-hash-patrol-c` 迟迟未合。
- **工作区风险（非本线职责但必须提示）**：测量时 `game` 仓处于**未完成合并（`both added crates/wb_sim/src/session/mod.rs`）且工作区脏**的状态；任何人在此状态上跑全量构建/测试会得到冲突/混淆结果；请 merge runner 先完成或中止该合并、确保 main 干净后再让巡检/健康检查以 `git archive HEAD` 取快照。另 `game-worktrees/` 仍挂大量已合并/在飞 worktree（40+），`feat/i5-first-screen`（+8.6k 行 wb_app）尚未合入且未在本轮审计范围，合并前应单独做一次 C 线微审计。
- **与 A/B/D/E 线的交点**：C2-05/C2-09/C2-18 对应 B 线类型/接口与 F 线文档一致性；C2-01/C2-02 与 D 线 panic 面同一清单（本报告按规范口径列出全部 25 行 + 分类）；`check_layering` 的 `progress_tests.rs` 误报会直接影响 E 线门禁统计，建议 E 线同步修正。
- **快照/行号漂移**：本报告所有行号以 `53b5d43` 为准；主线仍在合并，修复任务请先 rebase 再按“文件 + 符号名”定位。

---

*报告结束。原始扫描数据：`E:/rust/patrol-c2-tools/{report.json,report2.json,layering.json,out.txt,fn_out.txt,deep_out.txt,clippy_out.txt,fmt_out.txt}`；只读快照：`E:/rust/patrol-c2-snap/`。*
