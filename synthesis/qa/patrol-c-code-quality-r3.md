# 架构/健康度巡检 C 线（第三轮）：代码质量与规范 / 可维护性复检 + 新合入代码审计

> 任务：`patrol-c-code-quality-r3`（常设巡检 C 线第三轮；只读）。
> 巡检对象：`E:/新worldbox项目调查/game`。**全程只读**：未修改游戏仓任何源码、未 commit、未建/改 worktree、未切换分支。
> 快照与时间线：起始时 `main @ 4f5525d` 正处于一次**进行中的合并**（`MERGE_HEAD=2e41d23` = `fix/patrol-d-r2`；`git status` 有 3 个 `UU`：`crates/wb_sim/src/session/host.rs`、`crates/wb_sim/src/session/mod.rs`、`crates/wb_sim/tests/session_root.rs`，以及 18 个已暂存修改/新增文件），按任务书**记录并跳过该次进行中合并**、只以已提交 main 为准。巡检中该合并由 merge runner 完成（03:43:49 提交），`main` 前进至 **`9933317`**（`merge(fix): patrol d r2`）。本轮全部静态/动态度量在 `git archive main` 导出的只读快照 **`E:/rust/patrol-c3-snap/`（= 9933317）** 上完成，`CARGO_TARGET_DIR='E:/rust/target-patrol-c3'`（构建完成后已删除本子进程自建缓存以释放 E 盘空间）。扫描脚本与原始输出在 `E:/rust/patrol-c3-tools/`（`scan3.py` / `scan3.json` / `fnstats` / `deep.py` / `layering.json` / `fmt_out.txt` / `clippy_out.txt` / `doc_out.txt` / `tree_dup.txt` / `churn.txt`）。
> **巡检期间 main 继续前进（不在快照计数内）**：04:16:17 `main` 到 **`f67303a`**，含 `ed70654`（`state_payload_meta` v2 布局 + 修 `wb_sim/src/ai/rules.rs:2006` 私有文档链接）与 `f67303a`（合入 `chore/hardening-s-batch-1`，13 个 `.rs` +344/−22；`.gitignore` 增 `crates/*/results/`）。该增量对快照结论的影响见 §10，不混入 §0–§7 计数。任务书点名但快照时**不在 main** 的：`v0-10b-assets-bind`（99c987f）、`i6-audio-kira`（3510428/88c5648）、`hardening-s-batch-2/3`、`v0-14-input-script`（6257bd1）、`content-registry-addendum`（c5ac439）、`i3-m5-custody`（256dbb5）、`i6-evo-observatory`（536bb49）——这些仍只存在于 worktree；主线实际合入的 v0-01/03/04/05/06/17/18、T1 seg、simroot、passgrid、v0-12、first-screen、real-assets/extra、fonts、lang、content-alignment、powers、perf cache、i6-eco 与 hardening S batch 1（快照后）均已审查/记录。
> 口径：与 r2 一致（LOC 含注释/测试；`#[test]` grep；`pub` 项/字段 grep；生产 panic 用 `scan3.py` 精确口径：剔除 `tests/`/`examples/`/`benches/`/`*tests.rs`/`*_tests.rs`/`*bench.rs`/`build.rs` 与首个 `#[cfg(test)]` 尾段并剥离注释与字符串；但**包含 `src/main.rs`、`src/bin/` 生产二进制目标**——这一点比 `check_layering` 更严格，差异见 §3）。`#[allow]` 统计支持多行属性拼接并识别 `reason = "…"` 或邻近 `// reason:` 注释。

---

## 0. 结论速览

**一句话结论**：r2 的整改落地率高——“存量生产 panic 面被彻底清零”（`unwrap=0 / panic=0 / unreachable=0 / todo!()=0`，r2 仅剩的合规 expect/panic 也被 `fix/patrol-d-r2` 重构清除），`allow` 存量 49/49 带 reason、Q12/CHUNK/mix64 单源、`wb_data` 去 blake3、overflow-checks 补 `wb_mod/wb_net`、cargo doc 65 断链、4 组 wb_net 同名类型、timeline 测试 `//!` 均已修；**但“新增零容忍”红线在 r2 之后再次被击穿**：r2 快照（53b5d43）之后合入的 ~77k 新增 Rust 行带来 **6 处新增生产 `expect`**（`wb_app` 5 处 `expect("checked")` 无 invariant 注释 + `wb_save/session_io/state.rs:178` 夹具构造器）、**13 处新增 `#[allow]` 缺 reason**（其中 `wb_app` 独占 10 处）、**`wb_app` default feature 默认启用 bevy** 使 `check_layering` 出现 **P0=1（LAY-DEP-03）**（与 gate 规则/R0 及 `docs/DECISIONS.md` D-002“默认关”直接冲突），`cargo doc -D warnings` 在快照上因 `patrol-d-r2` 引入的 1 处私有文档链接 **exit 101**（快照后 `ed70654` 已修），体量指标（文件 310→417、LOC 225.5k→300.2k、生产 >800 行文件 47→67、函数 >60 行 209→289、≥8 参 32→40、跨 crate 同名类型 36→40、results 73→85、println 边界 51→77）在高速合入下继续系统性扩张。fmt/clippy（含默认 bevy 构建）0 警告、13/13 crate `#![forbid(unsafe_code)]`、unsafe 0、模块文档 0 缺失、raw 文档覆盖 97.6%、`cargo tree -d` 空、`--no-default-features` 闭包仅 serde/ron——**工程质量底线仍在，但“新增生产 panic=0 + allow 必带 reason + 大文件只减不增”仍只存在于报告里、未变成合并门禁**；本轮新增的关键风险是把 `wb_app`（16.7k 行、默认开 Bevy）纳入后，增量代码完全复制了老问题，且 `check_layering` 因排除 bin 目标漏报了 `wb_app/src/main.rs` 的 2 处生产 expect。

**关键计数对比（r2 @ 53b5d43 → r3 @ 9933317）**：

| 指标 | r2 | r3 | 变化 / 判断 |
|---|---:|---:|---|
| crate / 源文件（`*.rs`，含 tests/examples/benches） | 13 / 310 | 13 / **417** | +107 文件（+34.5%）；新增 wb_app 35、wb_sim 35、wb_world 9、wb_api 7、wb_data 6、wb_save 6、wb_headless 5 |
| 总 LOC（生产 / 测试，scan3 口径） | 225,515（132,588 / 92,927） | **300,174**（174,054 / 126,120） | +74,659（+33.1%）；生产 +31.3%（analyze 口径含 examples 为 177,890，对比 r2 同口径 132,588 为 +34.2%）；测试 +35.7% |
| churn（53b5d43..9933317，`*.rs`） | — | **+77,152 / −2,493，282 文件** | wb_sim +27,829、wb_app +15,873、wb_api +9,999、wb_world +8,133、wb_save +4,827、wb_data +4,113、wb_headless +3,836 |
| `#[test]` / 实际 `#[ignore]` 属性 | 1,689 / 16（全带 reason） | **2,211 / 14**（14/14 带 reason） | +522 测试；测试占比 42.0%（r2 41.2%） |
| 集成测试文件 / 示例 / bench 目标 | 34 / 12 / 8 | **54 / 17 / 8** | 测试组织扩张 |
| `pub` 项 / `pub` 字段 / `pub use` 行 | 6,781 / 3,685 / 228 | **8,615 / 5,012 / 329** | +1,834 / +1,327 / +101 |
| `pub fn` / `pub(crate) fn`（生产 src） | 2,700 / 58 | **3,480 / 121** | 比例 46.5:1 → **28.8:1**（改善）；但 `wb_app` 249:0、`wb_net` 203:1 仍失衡 |
| `pub use` 通配重导出（layering） | 11 | **13** | wb_api 6 未动；新增 `wb_save/session_io.rs:92 pub use wb_api::save::seg::*`、`wb_world/gen/biomes.rs:21`；wx 4、wb_world 2 保留 |
| 生产 `unwrap / expect / panic / unreachable`（精确口径，含 bin） | 2 / 19 行（真实 15 + 4 误报）/ 1 / 5 | **0 / 6 / 0 / 0** | 存量全清（合规 expect 也被重构掉）；**新增 6 处 expect 全为 r2 后合入**——D42 红线未守住 |
| `#[allow(...)]` / 带 reason / 缺 reason | 48 / 8* / 40（*r2 修后 49/49） | **64 / 51 / 13** | 存量全合规；**新增 13 处全缺 reason**（生产 11 + test 1 + example 1），wb_app 占 10 |
| TODO / FIXME / HACK | 71 / 0 / 0 | **65 / 0 / 0** | 略降；`TODO(v0.3)` 41→34；wb_api 34 + wb_sim 30 + wb_net 1 |
| 生产 `println!/eprintln!/print!`（去注释） | 47 / 51（grep） | **48 + 25 + 4 = 77** | 仍在 CLI/命令边界，但 `gen_progress` 9 + `longrun` 1 + wb_app main 16 增长；无 logging/`--log-level` |
| 生产 >800 行文件 / >1200 行 | 47 / 19 | **67 / 34** | +20 / +15；新 god file 见 §5 |
| 函数 >60 / >100 / >200 行 | 209 / 99 / 27 | **289 / 140 / 37** | 全面恶化；最长仍 `validate_creature` 1,079 行 |
| 嵌套 >5 / >7 | 83 / 10 | **113 / 19** | 最深仍 `find_overlay_ops_span` depth 11；新 `process_entry`/`parse_container_body` depth 10 |
| 参数 ≥8 / ≥10 / max | 32 / 8 / 15 | **40 / 9 / 15** | 新 `wb_app::main::drive` 10 参、`button_icon` 10 参、`chronicle::record` 9 参 |
| 文档 raw 覆盖（pub 项+字段） | 97.8%（9,697/9,912） | **97.6%**（12,659/12,976） | 略降；wb_app 95.8% 最低；生产 src `//!` 缺失 0（`timeline/tests` 5 个已补） |
| 跨 crate 同名类型（layering） | 36 | **40** | wb_net 4 组已消；新模块新入 14+（见 §4） |
| 基准/结果产物入库 `crates/*/results/*` | 73 | **85** | +12；快照后 `f67303a` 才把 `crates/*/results/` 加 `.gitignore` |
| `check_layering` 结果 | P0=0，WARN=71 | **P0=1（LAY-DEP-03），WARN=65** | **门禁转红**：wb_app default 启用 bevy；其余指标见 §3.3 |
| 第三方 normal 闭包 / 重复版本 | 15 / 0 | **无 blake3，仅 serde/ron/（bevy 默认 feature）**；`cargo tree -d` 空 | `--no-default-features` 闭包 12 包；`wb_app` 默认 feature 拉入 Bevy（可选设计） |
| `cargo fmt --check` / `clippy -D warnings` / `cargo doc -D warnings` | PASS / PASS / 65 断链已修 | **PASS / PASS / FAIL（1 错误，快照后已修）** | clippy 含 Bevy 默认构建冷跑 3m46s；doc 错误由 2e41d23 引入 |

---

## 1. r2 问题复核（main @ 9933317）

### 1.1 r2 P0（2 条）——**2/2 已修**

| 编号 | r2 内容 | 9933317 状态 | 证据 |
|---|---|---|---|
| C2-01（旧 C-01） | `wb_data/generator.rs:157 serialize_ron` 公共 API `expect`、`index.rs:1391 Q12::from_f64(0.6).unwrap()`、13 处缺 invariant 的 expect | **FIXED** | `wb_data/src/generator.rs:165 pub fn serialize_ron<T: Serialize>(v: &T) -> Result<String, String>`（`map_err`），全部调用改 `?`；`index.rs:97 DEFAULT_HUNGER_Q12` + `:1394` 注释 `0.6 × 4096 = 2457.6 → 2458` 常量；`wb_mod/deps.rs`、`manager.rs`、`manifest.rs`、`patch.rs`、`wb_path/flow.rs`、`queue.rs`、`wb_core/blake3.rs` 等原 expect 全部消除；`wb_save/fixture.rs` 的 TestSim 构造已改 `Result`；`Parser::expect`→`expect_byte`（`wb_narrative/src/value.rs:350`）消除 4 处误报 |
| C2-02（新红线） | `wb_world/src/gen/seed_share/pairs.rs:243 expect("just pushed")` + 2 处 `unreachable!` | **FIXED** | `pairs.rs` 已无 `expect/unwrap/unreachable`（改为 `split_first`/索引写法，含 3 个回归测试）；r2 的全部 18 条实质生产 panic 面现已清零 |

`fix/patrol-d-r2`（2e41d23／9933317）另外重构掉了 r2 视为“合规”的 3 处 expect 与 1 处 panic：`wb_render/atlas/palette.rs` `Ramp::from_codes(...).expect`、`wb_sim/ai/rules.rs` `RuleIndex::build(RULES).expect`、`wb_sim/econ/state.rs` `FREQ_TABLE expect`、`wb_sim/ai/step.rs:331 panic!("AiState::new")`（改 `JobBoard::new_clamped`），并补 `SimConfig` 上下界。当前全仓生产 panic 面只剩 r2 之后新合入的 6 处 expect（§2.1）。**这是本轮最大的正向变化，也意味着“存量解释/白名单”已无必要，门禁应直接以“生产 unwrap/expect/panic/unreachable = 0”为基线。**

### 1.2 r2 P1（12 条）逐条状态

| 编号 | r2 摘要 | 9933317 状态 | 关键证据 |
|---|---|---|---|
| C2-03 | `allow` 缺 reason 40 处；新增 9 处全缺 | **存量已修、增量回潮** | 存量 49 处全部改为多行 `#[allow(..., reason = "…")]`；当前 64 处中 51 带 reason、13 缺（**全为本轮新合入**：wb_app 10、`wb_sim/chronicle/recorder.rs:881`、`wb_save/tests/session_roundtrip.rs:1403`、`wb_world/examples/bench_ecol.rs:150`）；无生产 crate 级 allow（5 处 crate 级全在测试夹具）；`wb_mod/overlay.rs` 5 参冗余 allow 已删；模块级 allow（audio/poli）已消 |
| C2-04 | 多真源：Q12 四套、CHUNK 三处、mix64 两义、JSON 5 套、wb_data RNG | **大部分修复；JSON/双内容树仍在** | `Q12` 算法/类型归一到 `wb_core::fixed::Q12`（`wb_data::q12` 仅 `#[repr(transparent)]` `ContentQ12` serde newtype + `pub use as Q12`，文档明确单一算法）；`Q12_MAX` 由 `life/health.rs` 重导出 `wb_core::Q12_MAX`；`econ/goods.rs:65 Q12 = wb_core::Q12_ONE`；`CHUNK`/`CHUNK_SIZE` 唯一定义 `wb_core/src/grid.rs:12/18`（含 const 断言，wb_render 重导出、wb_world 派生）；`mix64`/`mix64_gamma` 均在 `wb_core::hash`（`wb_data/index.rs:66 pub use wb_core::hash::mix64_gamma`，`generator.rs:10` 改调）；`wb_data` 去 `blake3`；**JSON/Value 解析器仍 5 套**（`wb_headless/json.rs` 650、`wb_narrative/value.rs` 662、`wb_render/atlas/json.rs` 555、`wb_world/seed_share/json.rs` 272 + `pairs.rs` 367）且 `scenario_file.rs 2,747` 自研 lexer/parser 仍独立；`chronicle/templates.rs` 又新增模板 DSL 解析（`parse_container_body` depth 10），`longrun.rs::to_json` 309 行手写 JSON 序列化；`wb_data/generator.rs` 仍有本地 `struct Rng(u64)`（已走 `mix64_gamma`，非模拟 RNG，可接受但仍是生成路径小实现） |
| C2-05 | 双内容树 `content/` 150 vs `wb_data/data/` 75 | **仍在** | 快照 `content/` 153 文件（1.4MB）vs `crates/wb_data/data/` 75 文件；`load.rs` 双路径适配仍在，`content_pack` 映射加载仍存在；未见唯一权威根裁定/一致性测试 |
| C2-06 | 公共 API 面扩张；wb_api 6 glob | **仍在/扩张（比例改善）** | `pub fn 3,480 : pub(crate) fn 121`（28.8:1，r2 46.5:1）；`pub(crate)` 增长主要来自 `wb_api`（29）、`wb_sim`（30）、`wb_world`（57）；但新 `wb_app` **249 pub fn / 0 pub(crate)**、全部子模块公开、`pub mod` 34 个；`wb_net` 203/1 未收口；`wb_api/lib.rs` 6 处 `pub use *` 原样；glob 11→13 |
| C2-07 | 超大文件/函数/深嵌套/宽参系统性超阈 | **恶化** | 生产 >800 行 47→**67**、>1200 19→**34**；函数 >60 209→**289**、>100 99→**140**、>200 27→**37**；depth>5 83→**113**、>7 10→**19**；参数 ≥8 32→**40**、≥10 8→**9**（max 15）；新增 `wb_api/save/seg.rs` 2,963 生产行等 20 个 >800 行新文件（§5） |
| C2-08 | overflow-checks 漏 wb_mod/wb_net；wb_mod 直写 serde/ron | **FIXED** | 根 `Cargo.toml` `[profile.release.package.*]` 现含 `wb_core/api/data/path/world/sim/save/mod/narrative/net` 10 项（wb_render/wb_app/wb_headless 按注释为视图/工具层不开启）；`[workspace.dependencies]` 增 `serde = "=1.0.230"`、`ron = "=0.12.3"`，`wb_data/Cargo.toml` 与 `wb_mod/Cargo.toml` 均 `{ workspace = true }`；`wb_data` 无 `blake3`；`cargo tree --no-default-features -d` 无重复版本、normal 闭包仅 serde/ron 及其传递；`wb_app` 默认 feature 会拉 Bevy（见 P0-02） |
| C2-09 | wb_net 4 组同名类型 + `PlaceholderDigest32` + 空壳边 | **部分修复** | `HashCadence`→`NetHashCadence`、`Reader/Writer`→`NetReader/NetWriter`、`BatchVerdict`→`PeerBatchVerdict` 已改（layering 不再报这 4 组；`codec.rs:10/119` 为 NetWriter/NetReader）；**`PlaceholderDigest32` 仍在**（`wb_net/hash.rs:46/128/140`，非密码学占位）；`lib.rs` 仍 `use wb_save as _;` 空壳边（hollow_edges 8→4，仍有 4 条） |
| C2-10 | 错误类型与夹具泄漏 | **部分修复** | 错误类型：`SaveError`、`LifeAuditError`、`StampError` 均已 impl `Display`+`Error`（`wb_api/command.rs:971/977`、`wb_sim/life/mod.rs:1530/1559`、`wb_world/edit/op.rs:989/995`）；`CondError = &'static str` 仍为别名；`Result<_, String>` 命中 108→**119** 行（新 `wb_save/session_io`、`wb_headless` 等）；夹具：`wb_save/src/lib.rs:103 pub use fixture::TestSim`、`wb_data/index.rs:1374 pub fn try_smoke_scenarios`、`wb_data/lib.rs:65 pub mod generator` 全部仍在 |
| C2-11 | 门禁缺口 / check_layering 误报 | **部分（并有回归）** | 修好：`cargo doc` 历史 65 断链已清零（fix-e-r2）；CI `docs` job 已为阻断阶段（`.github/workflows/ci.yml` 注释与步骤；`verify.mjs --docs` 用 `--no-default-features` + `RUSTDOCFLAGS=-D warnings`）；`verify_all.mjs` 已接 `arch.gate_config`（D44）；`check_layering` 不再把 `progress_tests.rs` 计入生产（wb_world expect=0）；`docs/DECISIONS.md` 已建（轻量 ADR 索引 27 行）。未闭合/回归：**快照 9933317 上 `cargo doc -D warnings` exit 101**（`wb_sim/src/ai/rules.rs:2006` 公共文档链接私有 `RuleIndex::empty`，2e41d23 引入；post-snapshot `ed70654` 修为反引号已解决）；**`check_layering` P0=1（wb_app default bevy）**；仍无 `clippy.toml`/`deny.toml`、无 `verify_code_quality.mjs`/`quality_baseline.json`、无 allow-reason 与生产 panic 新增 ratchet；layering 排除 bin 目标 → 报 expect=4 漏掉 `wb_app/src/main.rs` 2 处 |
| C2-12 | 日志规范未落地；边界 println 增 | **仍在/恶化** | 仍无 `tracing`/`log` 依赖、无 `--log-level`；生产 `println!` 48 + `eprintln!` 25 + `print!` 4 = **77 行**（按文件：`wb_headless/cli.rs` 39、`wb_app/main.rs` 16、`wb_headless/bin/wb_scenario_check.rs` 11、`wb_headless/gen_progress.rs` 9、`wb_app/app_shell.rs` 1、`wb_headless/longrun.rs` 1）；`gen_progress`（库模块）与 `longrun`（库模块）仍直接写 stdout |
| C2-13..23（P2） | 见 r2 报告 | **4 修 / 1 部分 / 6 仍在或恶化** | C2-15（timeline 5 测试 `//!`）已修；C2-18（DECISIONS.md）已建但 D-002 与代码矛盾；C2-19 results 73→85 恶化（快照后 `.gitignore` 已加但 tracked 未清）；C2-22（timeline `//!` + layering 误报）双修；C2-23（palette 合规 expect）随 patrol-d-r2 消除；C2-13 README/Cargo 元数据仍过期；C2-14 TODO 71→65；C2-16 `must_use` 176→184、`non_exhaustive` 22→37（改善）；C2-17 魔数/宽参恶化；C2-20 LICENSE 仍缺；C2-21 `src/gen/bench.rs` bin 仍混放 |

**r2 复核小结**：P0 2/2 已修、P1 2 条完全修复（C2-08 及 C2-04 主体）、5 条部分改善（C2-03/C2-09/C2-10/C2-11 + C2-18）、6 条仍恶化/遗留（C2-05/C2-06/C2-07/C2-12 + P2 若干），并新增 2 个 P0（§6）。**存量修复质量很高；问题集中在新代码增量与门禁自动化缺口。**

---

## 2. 新合入代码质量审计（53b5d43..9933317：+77,152/−2,493，282 `.rs`，107 新 `.rs`）

### 2.1 D42 红线专项：“新增生产 unwrap/expect/panic=0”是否守住？——**未守住（P0）**

对快照 9933317 的生产面精确扫描（`scan3.py`，含 `src/main.rs`/`src/bin`）/ `check_layering`（排除 bin）交叉核对后，全仓生产 panic 构造仅 **6 处 expect**（unwrap/panic/unreachable/todo/unimplemented 均 0），**6 处全部来自 r2 快照之后合入的代码**：

| # | 位置 | 形态 | 前置不变量/文档情况 | 来源 | 判定 |
|---:|---|---|---|---|---|
| 1 | `crates/wb_app/src/app_shell.rs:454` | `self.loading.take().expect("checked Some")` | 上方 `let Some(job) = self.loading.as_mut() else { return false; }` + `if !job.finished { return false; }` 保证 Some；**无 `// invariant:` 注释、无 `# Panics`** | first-screen i5 `e41b7fb`（合 a074593） | **不合规（红线）** |
| 2 | `crates/wb_app/src/app_shell.rs:813` | `self.session.as_ref().expect("checked")` | 上方 `cell_at_rt` 内 `let sess = self.session.as_ref()?;`（:703）已保证 session 为 Some；无 invariant 注释 | v0-12 / first-screen | **不合规（红线）** |
| 3 | `crates/wb_app/src/headless.rs:42` | `session.as_mut().expect("checked")` | 上方 `if rt.state.screen == AppScreen::World && rt.session.is_some()` 已检查；无 invariant 注释 | first-screen / v0-12 | **不合规（红线）** |
| 4 | `crates/wb_app/src/main.rs:557` | `res.rt.session.as_ref().expect("checked")` | 上方 `let is_world = screen == World && session.is_some(); if is_world {` 已检查；无 invariant 注释 | first-screen / v0-12 | **不合规（红线）** |
| 5 | `crates/wb_app/src/main.rs:602` | `res.rt.session.as_ref().expect("checked")` | 位于同一 world 分支且 `scene.use_thumbnail` 内；无 invariant 注释 | first-screen / v0-12 | **不合规（红线）** |
| 6 | `crates/wb_save/src/session_io/state.rs:178` | `WorldMap::new(size, size).expect("fixture size must be a valid map edge")`（`SessionState::new`） | 有 `# Panics` 文档（:174-176）并注明“仅测试/基准夹具”；但为生产库 `pub` API（`wb_save::session_io::SessionState`）、无 `// invariant:`、无 feature gate/测试门控 | V0-03 `e5d3b1e`/`687c0f4`（合 4cf6d20） | **半合规（文档化设计）但违背“生产库零 panic/夹具不泄漏”** |

- 结论：**5 处 wb_app 的 `expect("checked")` 是明确红线破口**（`expect` 依赖上游条件但未按 `DEV_STANDARDS §6` 写 `// invariant:`，且均可无成本改写为 `let Some(...) = ... else { ... }`）；第 6 处是有 `# Panics` 文档的夹具构造器，但仍属“新增生产 expect”，且同时落入 C2-10 夹具泄漏类。若按 D42 字面“新增生产 unwrap/expect/panic=0”，**本轮不达标**。
- 额外风险：`check_layering` 把 bin 目标排除在生产度量外，因此其 `expect=4`（wb_app 3 + wb_save 1）**漏报 `wb_app/src/main.rs` 的 2 处**；只靠 layering 会漏检桌面二进制主循环里的生产 panic。门禁脚本必须包含 `src/main.rs`/`src/bin/*.rs`。
- 正面：新增 ~77k 行中 `unwrap()=0`、`panic!()=0`、`unreachable!()=0`、`todo!()/unimplemented!()=0`、`dbg!()=0`；`unsafe` 0；`wb_sim`/`wb_world`/`wb_api`/`wb_data`/`wb_headless`/`wb_net`/`wb_render` 新增模块均为 0 生产 panic（除 `wb_save` 夹具 1 处与 `wb_app` 5 处）。相比 r2 新增 2 处，本轮新增 6 处，但绝对形态集中在 UI 状态机与一个夹具，**修复成本很低（<40 行）**。

### 2.2 新增 `#[allow]` 缺 reason 专项——**13 处全为新合入**

当前 64 处 `#[allow]`（含 tests 8、example 1）：51 带 `reason = "…"` 或 `// reason:`，**13 处缺**，全部在 r2 之后新增的文件/代码里：

| 文件:行 | 内容 | 备注 |
|---|---|---|
| `wb_app/src/app_shell.rs:1359` | `#[allow(dead_code)] type _AppRequestAlias = AppRequest;` | 上一行有“兼容别名”散文，但无 `reason`；建议直接删除或补 reason |
| `wb_app/src/main.rs:377` | `#[allow(clippy::too_many_arguments)] fn drive(...)` | **10 参数**（`Commands/Cfg/Res/…`），应结构体化 `SystemParam` |
| `wb_app/src/main.rs:935` | `#[allow(dead_code)] fn _keep(_: Entity) {}` | 可删 |
| `wb_app/src/raster.rs:53` | `#[allow(clippy::too_many_arguments)] fn fill_rect(...)` | 8 参（buf,w,h,x0,y0,x1,y1,c）；可改 Rect |
| `wb_app/src/raster.rs:113` | `#[allow(clippy::too_many_arguments)] fn draw_ring(...)` | 同上 |
| `wb_app/src/screens/mod.rs:15` | `#[allow(clippy::too_many_arguments)] fn button(...)` | 8 参（含 3 bool） |
| `wb_app/src/ui/font.rs:472` | `#[allow(clippy::too_many_arguments)] pub fn draw_text(...)` | 8 参 |
| `wb_app/src/ui/font.rs:511` | `#[allow(clippy::too_many_arguments)] pub fn draw_text_centered(...)` | 8 参 |
| `wb_app/src/ui/widgets.rs:10` | `#[allow(clippy::too_many_arguments)] pub fn button(...)` | 8 参（3 bool） |
| `wb_app/src/ui/widgets.rs:34` | `#[allow(clippy::too_many_arguments)] pub fn button_icon(...)` | 10 参（3 bool） |
| `wb_sim/src/chronicle/recorder.rs:881` | `#[allow(clippy::too_many_arguments)] pub fn record(...)` | 9 参（v0-17 新增） |
| `wb_save/tests/session_roundtrip.rs:1403` | `#[allow(dead_code)] fn _type_checks(...)` | 测试文件，低风险 |
| `wb_world/examples/bench_ecol.rs:150` | `#[allow(clippy::too_many_arguments)] fn run_scenario_named(...)` | example，低风险 |

**规律**：13 处中 10 处集中在 `wb_app`（first-screen + v0-12），说明新视图层没有执行“allow 必带 reason + 宽参结构体化”的既有约定；`wb_sim/chronicle/recorder.rs:881` 是 v0-17 唯一漏网。存量 49 处已全部合规，故这是一个清晰的“新代码规范回退”，修复只需补齐 reason 或删冗余并在 CI 加校验。

### 2.3 逐模块新代码审计

- **`wb_app`（新建/扩张到 36 src 文件、16,677 LOC / 11,800 生产、76 测试；r2 时仅 3 文件 1,174 行）**：承担 first-screen（菜单→新世界生成→世界视图/相机/缩放/HUD 骨架）、v0-12 HUD 面板（工具栏/观察者/编年史/存档面板/UI 抽象）、字体/UI 素材绑定。**正面**：所有 36 个 src 文件有 `//!` 模块头；`#![forbid(unsafe_code)]` 在 `lib.rs:31` 与 `main.rs:8`；`#![warn(missing_docs)]`；无 unsafe/dbg/todo；0 unwrap/panic/unreachable；74 内联测试 + `tests/save_roundtrip.rs`（155 行）+ `tests/screenshot_regression.rs`（64 行，GPU `#[ignore]` 带 reason）；存档/加载/神力/语言竞态修复有回归测试。**问题**：5 处生产 expect（§2.1）；10 处 allow 无 reason（§2.2）；**249 `pub fn` 对 0 `pub(crate) fn`**（pub 面大）；`default = ["bevy_view"]` 与门禁/R0/DECISIONS D-002 冲突（P0）；大文件/长函数：`app_shell.rs` 2,036 行（生产 1,361）、`session/mod.rs` 1,354、`state.rs` 1,319、`ui/mod.rs` 1,311、`lib.rs` 1,071、`main.rs` 937、`screens/mod.rs` 912、`ui/i18n.rs` 841；`atlas.rs::generate_first_atlas` 395 行 depth 9、`main.rs::drive` 262 行 depth 8/10 参、`app_shell.rs::ui_state` 191、`panels/chronicle.rs::build` 170、`scene.rs::build_world_scene` 154；文档覆盖率 95.8%（全仓最低，34 项未文档多为 `pub mod`，但 `lib.rs` 头部仍只描述旧 `DemoWorld`/`generate_atlas`，与实际 20+ 模块不符）；`headless.rs:42` 的 `expect` 与多处 `String` 错误（`Result<(), String>`）延续 C-05。
- **`wb_api/src/save/seg.rs`（V0-T1，新 3,484 总 / 2,963 生产行，9 内联测试）**：存档段 5–18 字节布局“单一真源”下沉 `wb_api`，设计动机与字节表文档非常完整（模块头 45 行表格），0 panic、0 allow、0 TODO；但它是本轮最大新 god file（生产 2,963 行，全仓第 3 大生产文件），且把 9 个段编解码（clock/highwater/roster/kin/jobs/facts/world_state/elem/gen_meta）合进一文件，内联测试仅 9 个（主要测试在 `wb_save/tests/session_roundtrip.rs` 1,408 行与 `seg_compat.rs`）；`wb_save/src/session_io.rs:92 pub use wb_api::save::seg::*;` 新增通配重导出（glob 11→13）。`wb_api` 其余新模块：`session.rs` 839、`content.rs` 1,126、`command.rs` 955、`power.rs` 686、`ui.rs` 等，pub fn 由 r2 的 9 增至 157、pub(crate) fn 29（可见性治理改善），但 `lib.rs:98-117` 6 处 `pub use *` 未动；34 处 `TODO(v0.3)` 仍挂在这些契约文件。
- **`wb_save/src/session_io`（V0-03，`session_io.rs` 1,128 + `state.rs` 762 + `store.rs` 488）**：`WbsvCodec`/`SaveStore`/`SaveStore` 内存+文件两实现，原子写（temp+sync+rename）与槽位名白名单（Windows 保留名）文档清晰、错误枚举 `#[non_exhaustive]` + `StoreError` 规范；`SessionIoError` 等有 Display/Error；0 allow、0 TODO；**问题**：`state.rs:178` 夹具 `SessionState::new` 的 `expect`（§2.1 #6）；`state.rs` 头部仍写“V0-02 `wb_sim::session::SimSession` 尚未合并”（现已合并，文档过期）；`wb_save/tests/session_roundtrip.rs:1403` 缺 reason allow；`wb_save` 生产 LOC 8,432→10,167、tests 126→165；`session_io.rs::encode_detailed` 120 行；`wb_save/tests/session_roundtrip.rs` 1,408 行单文件测试。
- **`wb_sim/src/powers`（i6-powers，7 文件 7,003 总 / 4,716 生产；`tests.rs` 2,067 行 + `tests/powers_world_hash.rs`）**：52 条 `PowerMeta`、12 个示范 handler、**40 个 `PowerStatus::Placeholder` 占位 handler**（调用返回 `InvalidParams("power handler not implemented")`，元数据/UI 可列出、预览）；模块头对链路、确定性、UI 接法描述详尽；0 panic、0 allow、0 TODO（仅 2 处 TODO 在 runtime/registry，属说明性）；长函数/大文件：`runtime.rs` 1,731（`execute_resolution` 280 行 depth 8、`apply_command` 159）、`registry.rs` 1,679、`handlers.rs` 880；`PowerRuntime` 自带 `WorldMap + EditState` 与 `SimSession` 并行（V0 集成计划已记录的“双世界/双 EditState”接线债，非本线职责但影响后续）；占位 handler 40/52 应登记 hardening/到期与 UI 禁用状态，不属于代码 panic 风险。
- **`wb_sim/src/session`（simroot + V0-05，8 文件 5,613 生产行：`host.rs` 1,607、`bootstrap.rs` 1,625、`ports.rs`/`tick.rs`/`save.rs`/`systems.rs`/`view_source.rs`/`mod.rs`）**：0 panic、0 allow 缺 reason（2 处已带 reason）、0 TODO；`bootstrap.rs::spawn_one_household` 121 行、`build_inner` 106、`default_fauna_species` 103；`session/host.rs` 1,607 生产行（r2 1,199→继续变长）；`tick.rs::step` 215 行 depth 9；模块文档完整但 5,613 行无内联测试（依赖 `wb_sim/tests/{bootstrap,session_root,behaviors,content_bundle,content_alignment,seg_api}.rs` 6 个集成测试，合计 >7k 行）。
- **`wb_sim/src/fauna`（V0-06，8 文件 3,821 生产行；`state.rs` 1,979 单文件）**：FaunaState 状态机 + 8 物种表 + SimpleHabitat；0 panic、0 allow、0 TODO；`state.rs::process_entry` 354 行 depth 10、`try_step` 122、`state_hash` 108、`species.rs::builtin` 229 行；测试在 `wb_sim/tests/behaviors.rs` 1,716 行；`state.rs` 单文件 1,979 行无内联测试，可拆。
- **`wb_world/src/ecol`（i6-eco，6 文件 6,308 总 / 4,025 生产；`fauna.rs` 1,875 生产行、`species.rs` 1,492、`npp.rs`/`evo.rs`/`mod.rs`；`tests.rs` 2,066）**：0 panic、0 allow 缺 reason、0 TODO；`fauna.rs::step_herbivores` 177、`state_hash` 170、`step_vegetation` 162/depth 9、`step_predators` 121、`slow_region` 107；文档头完整，模块内 `tests.rs` 2,066 行偏大。
- **`wb_sim/src/chronicle`（V0-17，`templates.rs` 1,415 生产行、`recorder.rs` 1,050、`chronicle.rs` 929、`bench.rs` cfg(test)）**：0 panic；`recorder.rs:881 >9 参 record` 缺 reason allow；`templates.rs` 自研模板解析器（`parse_container_body` 88 行 depth 10、`parse_string` 51 行 depth 9）——不属于 JSON 解析器但仍是一套新 DSL 解析逻辑，宜文档化/加测试；`wb_sim/tests/chronicle_feed.rs` 2,535 行（全仓最大集成测试之一）；无内联测试。
- **`wb_headless/src/longrun.rs`（V0-18，2,062 总 / 1,520 生产，14 测试）**：长跑 harness（阈值、JSON 报告、/proc/self/status 读 RSS），`to_json` 309 行手写 JSON 序列化（与 §4 的 5 套 JSON 并列，建议纳入 `wb_core::json` 或明确为报告边界）；`run_longrun_core` 267 行；1 处生产 `println`；0 panic/allow/TODO；`tests/longrun.rs` 675 行 + `scripts/soak.mjs`（Node 汇总器）文档完整。
- **`wb_sim/src/content`（V0-04，3 文件 546 生产行）+ `wb_data/src/{source,projection,loc,onboarding}.rs`**：`source.rs` 677、`projection.rs` 669、`loc.rs` 745；`wb_data` 文档覆盖 97.9%，0 panic；新增 `loc.rs` 走 `ContentSource` 端口，未直接 `std::fs`（`source.rs` 注释明确门控）；`wb_data` 仍保留 75 文件 `data/` 夹具树（C2-05）；`loc.rs` 有 9 个测试（`tests/lang_pack.rs` 880 行，1398 键 zh/en 覆盖由独立审校确认）；`projection.rs::power_view` 129 行。
- **`wb_world/src/passgrid.rs` + `wb_api/src/path.rs` + `wb_core/src/grid.rs`**：passgrid 合并（bbbaabe/78c5320）后 `PassGrid`/`Cell` 排序统一、`CHUNK/CHUNK_SIZE` 单源 `wb_core::grid`、时间常量集中 `wb_core`；`wb_core` 新增 `biome.rs`、`grid.rs` 等 260 行，0 panic/allow；`wb_api/path.rs` 新 395 行（0 panic，`pub use *` 未增）。
- **lang / content-alignment（782161b、b364a6e）**：`content/` 153 文件（含 `lang/zh_cn.ron`/`en.ron`），`wb_data/tests/lang_pack.rs` 880 行 24+ 测试；`wb_sim/tests/content_alignment.rs` 603 行；对齐修复撤回 lang、保留 `NameSource` 端口（独立审校已记 2 处 P1：chron 模板占位符与 2 新 lore key）。本线只从代码质量看：新增内容为数据，无 panic/allow；`wb_data/src/load.rs` 仍 1,907 生产行（未拆）。
- **real-assets / extra / fonts（f90f873、7241d83、767dedc）**：非 Rust 资产：`assets/` 56 文件 14MB（tiles/decor/creatures/icons/fx/palette/atlas meta + fonts Fusion Pixel OFL + UI 9-slice/HUD icons），`assets/fonts/LICENSES` 4 份；`tools/art/{gen_assets.mjs 1,049, validate_assets.mjs 843, lib/}`、`tools/ui_assets/{gen_ui_assets.mjs 1,055, check_ui_assets.mjs 897, gen_bitmap_font.mjs 353, subset_fonts.py 171}` 共 4,368 行、23 文件；有校验脚本（`validate_assets.mjs`/`check_ui_assets.mjs`）与报告（`assets/art/reports`、`assets/ui/reports`），但脚本本身无自动化测试；`tests/screenshots/` 20 个 PNG 共 5.1MB 入库（first-screen 10 张 + v0-12 7 张 + v0/；含 2 个 metrics JSON），属基线截图但体积不小（P2 可考虑 LFS 或 CI 生成）。
- **perf cache（8ac356d）**：`wb_world/hash/cadence.rs` 按 chunk revisions 缓存 terrain digest；`wb_world` 新增 `HashKind`？与 `wb_net/hash.rs` 同名（§4）；0 panic/allow/TODO；在 `wb_world/hash/tests.rs` 有金值测试（测试较大）。
- **hardening S batch 1（f67303a，快照后合入）**：`crates/wb_save/tests/fuzz_style.rs` +231、`wb_save/src/terrain.rs` +41、`wb_save/examples/bench_save.rs` +23、`wb_sim/src/session/save.rs` +12、`wb_sim/tests/session_root.rs` 调整、`docs/HOLLOW_EDGES.md` 新增、`.gitignore` 增 `crates/*/results/`；新增 unwrap/expect 均在测试/example；无新生产 panic，不改变 §2.1 结论（但 tracked results 85 未清）。
- **新增 `Result<_, String>`**：全仓生产命中 108→119 行，主要集中在 `wb_headless`（scenario/runner/longrun 等 CLI 边界，可接受）与 `wb_app` 新模块（`headless.rs` 等 `Result<(), String>`），`wb_save/session_io` 用 `SessionIoError` 规范；建议在 `DEV_STANDARDS §6` 明确“CLI/App 边界可 `String`、库 API 必须枚举”的豁免表，避免口径漂移。

---

## 3. 只读度量运行结果（快照 9933317）

### 3.1 格式化、lint、文档与依赖

| 检查 | 命令 | 结果 |
|---|---|---|
| fmt | `cargo fmt --all -- --check` | **PASS（exit 0，无输出）** |
| clippy（含默认 bevy） | `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | **PASS（exit 0，0 warning，3m46s 含 Bevy 0.20.1 冷编译）** |
| rustdoc | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-default-features --no-deps --locked --offline` | **FAIL（exit 101）**：1 处错误 `public documentation for from_builtin links to private item RuleIndex::empty`（`crates/wb_sim/src/ai/rules.rs:2006:17`，2e41d23 引入）；快照后 `ed70654` 已修为普通代码反引号 |
| 依赖重复 | `cargo tree --workspace --locked --offline --no-default-features -e normal -d` | **无重复版本**（"nothing to print"） |
| 依赖闭包 | 同上 `--prefix none` | `--no-default-features`：仅 `wb_*` + serde/ron(serde_core/serde_derive)；**无 blake3、无 bevy**；默认 features 时 wb_app 拉入完整 Bevy |
| `#![forbid(unsafe_code)]` | grep | **13/13 crate 覆盖**（lib.rs；wb_app lib+main；wb_headless lib+main+bin/build；benches 亦带）；生产 `unsafe` 词元 **0** |
| `dbg!` / `todo!()` / `unimplemented!()` | 精确扫描 | **0 / 0 / 0** |

### 3.2 静态扫描（`scan3.py`，快照 9933317）

- 文件 417（生产 249? / tests+examples+benches 168）、LOC 300,174、生产 174,054、测试 126,120（42.0%）、`#[test]` 2,211、实际 `#[ignore]` 属性 **14（14/14 带 reason）**、集成测试文件 54、examples 17、benches 8。
- `pub` 项 8,615 / 字段 5,012 / `pub use` 329；生产 `pub fn` 3,480 / `pub(crate) fn` 121。
- 生产 panic 构造：unwrap 0 / expect **6** / panic 0 / unreachable 0 / todo 0。
- `#[allow]`：64 总（生产 src 55 + tests 8 + example 1）；有 reason 51、缺 13（生产 11 + test 1 + example 1）；crate 级 5（全测试夹具）；多行属性拼接后 `reason = "…"` 识别 51 处（其中 4 处 `overlay.rs` 用上一行 `// reason:` 计为合规）。
- TODO 65（`TODO(v0.3)` 34）、FIXME 0、HACK 0；生产 `println!` 48、`eprintln!` 25、`print!` 4、`dbg!` 0。
- 文档：生产 src `//!` 缺失 0；raw pub 项/字段覆盖 12,659/12,976 = **97.6%**（未文档 317：wb_sim 82、wb_world 48、wb_app 34、wb_render 28、wb_data 20、wb_save 18、wb_core/wb_path 各 14、wb_api/wb_headless/wb_net 各 13、wb_mod 11、wb_narrative 9；绝大多数是 `pub mod` 声明行，真实 API 项由 `missing_docs=warn` 保证 100%）。
- `#[must_use]` 184（r2 176）；`#[non_exhaustive]` 37（r2 22）。

### 3.3 `check_layering.mjs --json`（`--path E:/rust/patrol-c3-snap --no-baseline`）

- **summary：status FAIL，P0 = 1，WARN = 65，findings_total 66**；13 crate / 343 文件（layering 口径，不含 tests/examples/benches/bin 等非库目标）/ loc 260,205 / prod_loc 219,699 / pub_lines 13,902 / unsafe 0 / unwrap 0 / expect 4 / panic 0 / unreachable 0 / allow_attr 57（prod 54）/ todo_comments 67（v0.3 34）/ tests 1,652 / ignored 15 / glob_reexports 13 / fs_hits 48 / clock_hits 26 / hollow_edges 4 / duplicate_type_names 40 / oversized_files 118（hard 47）。
- **唯一 P0**：`LAY-DEP-03` `wb_app 的 default feature 启用了 bevy（必须默认关闭）`（`crates/wb_app/Cargo.toml:48 default = ["bevy_view"]`；建议 `default = []`）。
- WARN 分布：`LAY-TYPE-01` 40、`LAY-PUB-01` 13、`LAY-HOLLOW-01` 4、`LAY-CLK-01` 2、`LAY-PANIC-01` 2、`LAY-SIZE-01`/`LAY-ALLOW-01`/`LAY-IO-01`/`LAY-TODO-01`/`LAY-DEP-03`（P1 feature 命名项？）各若干。
- 与 `scan3.py` 差异说明：① layering 排除 `src/main.rs`/`src/bin`/examples/benches → 其 `expect=4`（wb_app app_shell/headless 3 + wb_save 1）**漏掉 `wb_app/src/main.rs:557/602` 2 处**；② layering 的 allow_attr 57 不含 tests/example/build.rs；③ layering 文件的 343 vs scan3 417（测试/示例/bench 被归为非生产库文件或未计）。**建议把 `scan3.py` 的生产 panic 规则（含 bin）并入 `check_layering` 或独立 `verify_code_quality.mjs`。**
- 正向确认：r2 的 `progress_tests.rs` 误报已修（wb_world expect=0，tests=324）；`arch.gate_config`（D44 三套门禁一致性）已入 `verify_all.mjs`。

---

## 4. 多真源 / 重复 / 常量清单（对比 r2）

| 概念 | r2 状态 | r3 @9933317 状态 | 证据/说明 |
|---|---|---|---|
| **Q12** | 4 套 + `Q12_MAX` 重复 | **已收口** | 唯一算法/类型 `wb_core::fixed::Q12`（lib.rs:85 重导出 `Q12/Q12_MAX/Q12_ONE`）；`wb_data::q12::ContentQ12` 是 `#[repr(transparent)]` 的 serde 投影 newtype 并以 `pub use ContentQ12 as Q12` 兼容旧路径；`wb_sim::ai` 仍保留 `q12_from_permille/q12_mul/q12_div` 纯 i32 助手（`ai/mod.rs:78-110`），`ai/rules.rs:997 q12_permille` 为私有助手，属算法重复但不另立类型；`econ/goods.rs:65 Q12 = wb_core::Q12_ONE` 别名 |
| **CHUNK 尺寸** | 3 处（world/render/wx） | **已收口** | `wb_core/src/grid.rs:12 CHUNK: usize=32`、`:18 CHUNK_SIZE: u32 = CHUNK as u32` + `const _: () = assert!(...)`；`wb_render/tiles.rs:24 pub use wb_core::grid::CHUNK_SIZE`；`wb_world/chunk.rs` 重导出；`wb_sim/wx/params.rs` 派生不再写字面量；`CHUNK_SHIFT/CHUNK_CELLS` 同源 |
| **mix64** | `wb_core::mix64`（无 GAMMA）vs `wb_data::index::mix64`（带 GAMMA）同名异义 | **已收口** | `wb_core/hash.rs:49 mix64` 与 `:65 mix64_gamma`；`wb_data/index.rs:66 pub use wb_core::hash::mix64_gamma`（保留旧名注释）；`generator.rs:10` 改调；无同名异义 |
| **生成器 RNG** | `wb_data/generator.rs:101 Rng` | 仍在（小型本地 `struct Rng(u64)`，调 `mix64_gamma`，非模拟 RNG；文档已说明） | 可接受 |
| **JSON / Value 解析器** | 5 套 | **仍 5 套 JSON + 1 套 scenario lexer + 1 套模板 DSL + longrun 手写 JSON** | `wb_headless/json.rs` 650、`wb_narrative/value.rs` 662（`expect_byte` 已改名）、`wb_render/atlas/json.rs` 555、`wb_world/seed_share/json.rs` 272 + `pairs.rs` 367、`wb_headless/scenario_file.rs` 2,747（自研 lexer/parser）、`wb_sim/chronicle/templates.rs` 1,415（`parse_container_body`/`parse_string`）、`wb_headless/longrun.rs::to_json` 309；未抽 `wb_core::json` |
| **双内容树** | `content/` 150 vs `wb_data/data/` 75 | **仍在**（153 vs 75） | 缺唯一权威根裁定；`load.rs` 1,907 行双路径；建议纳入 hardening 并加等价性测试 |
| **BLAKE3 / 32B 哈希** | wb_data 直连第三方 blake3；wb_net PlaceholderDigest32 | **wb_data 已去第三方**；`wb_net::hash::PlaceholderDigest32` 仍在（`hash.rs:46/128`，非密码学占位，`HashReport` 使用） | `cargo tree` 无 blake3；`wb_net` 占位待切 `wb_core::blake3`（会改 .wbd 金值，需重录） |
| **跨 crate 同名类型** | 36 组 | **40 组**（wb_net 4 组已消，但新模块 +14） | 新增：`CueKind`(wb_api↔wb_render audio)、`AudioBackend`/`AudioEvent`(wb_app↔wb_render)、`Intent`(wb_api↔wb_app)、`GameSession`/`TickClock`(wb_api↔wb_app)、`PowerCategory`/`PowerDef`(wb_app↔wb_sim/wb_data)、`HazardRecord`/`WeatherCell`(wb_api/save/seg↔wb_sim/powers/wx)、`PlayerOp`(wb_api↔wb_net)、`ChronicleFilter`(wb_api↔wb_sim)、`EventView`(wb_api↔wb_narrative)、`StepReport`(wb_api↔wb_world/ecol)、`Diet`(wb_data↔wb_sim/fauna)、`HashKind`(wb_net↔wb_world/hash) 等；旧 `Layer/Cell/Phase/Q12` 已通过 alias 统一（layering 40 中仍有历史项如 `RuleDef/Cmp/Condition/Effect/Trigger/Value/JsonValue/Season/Rect/CheckResult/Reader` 等） |
| **通配重导出** | 11 | **13** | `wb_api/lib.rs` 6 未动；`wb_sim/wx` 4；新增 `wb_save/session_io.rs:92 pub use wb_api::save::seg::*;`、`wb_world/gen/biomes.rs:21 pub use wb_core::biome::ids::*;`、`wb_world/lib.rs:139 pub use crate::r#gen::*;` |
| **基准/结果入库** | 73 文件 | **85 文件**（wb_world 25、wb_sim 25、wb_render 9、wb_save 9、wb_data/wb_headless/wb_mod/wb_narrative/wb_net 各 3、wb_core/wb_path 各 1） | 快照后 `f67303a` 才把 `crates/*/results/` 纳入 `.gitignore`，已跟踪 85 文件仍需 `git rm --cached` 清理 |
| **错误类型 / `Result<_,String>`** | 3 旧类型未 impl Error；108 行 | **Display+Error 已补**（SaveError/LifeAuditError/StampError）；`CondError` 仍别名；`Result<_,String>` **119 行** | 规范错误类型在新模块（SegError/NetError/SessionIoError/StoreError/TimelineError/SeedShareError/AtlasParseError 等）普遍具备 `Display+Error` + `#[non_exhaustive]`；String 错误集中在 CLI/App 边界 |
| **空壳边 / fs / clock** | hollow 8→7，fs 20，clock 13 | hollow **4**、fs **48**、clock **26** | 新 fs 主要在 `wb_save/session_io/store.rs`（合法 IO crate）与 `wb_headless/longrun.rs`（`/proc/self/status`、mkdir）；clock 增在 wb_app（UI 帧计时/生成耗时）与 wb_save store 临时文件名等，需确认非模拟层；`wb_net` 仍 `use wb_save as _` |

---

## 5. 函数/文件体量 Top 15 与超阈统计（快照 9933317）

**生产行数 Top 15**：

| 生产行 | 总行 | 文件 | 备注 |
|---:|---:|---|---|
| 4,116 | 4,116 | `crates/wb_render/src/audio/table.rs` | 表（未变） |
| 4,006 | 4,084 | `crates/wb_data/src/validate.rs` | god module（未拆） |
| **2,963** | **3,484** | `crates/wb_api/src/save/seg.rs` | **新（V0-T1）** 段编解码单文件 |
| 2,525 | 3,313 | `crates/wb_sim/src/ai/rules.rs` | 未拆 |
| 2,376 | 2,747 | `crates/wb_headless/src/scenario_file.rs` | 自研 lexer/parser（+406） |
| 2,096 | 2,244 | `crates/wb_sim/src/story/event.rs` | 未拆 |
| 2,011 | 2,315 | `crates/wb_mod/src/patch.rs` | 未拆 |
| 2,006 | 2,006 | `crates/wb_sim/src/wx/hazard.rs` | 新（r2） |
| **1,979** | **1,979** | `crates/wb_sim/src/fauna/state.rs` | **新（V0-06）** 单文件 |
| 1,933 | 1,975 | `crates/wb_mod/src/overlay.rs` | 未拆 |
| 1,907 | 1,907 | `crates/wb_data/src/load.rs` | +67 |
| **1,875** | **1,875** | `crates/wb_world/src/ecol/fauna.rs` | **新（i6-eco）** |
| 1,774 | 1,774 | `crates/wb_sim/src/story/sift.rs` | 未拆 |
| **1,731** | **1,731** | `crates/wb_sim/src/powers/runtime.rs` | **新（i6-powers）** |
| **1,679** | **1,679** | `crates/wb_sim/src/powers/registry.rs` | **新（i6-powers）** |

**其他新增大文件（生产行）**：`wb_sim/session/bootstrap.rs` 1,625、`wb_sim/session/host.rs` 1,607、`wb_sim/chronicle/templates.rs` 1,415、`wb_app/src/app_shell.rs` 1,361（总 2,036）、`wb_sim/wx/params.rs` 1,317、`wb_net/wire.rs` 1,271、`wb_world/ecol/species.rs` 1,454、`wb_headless/longrun.rs` 1,520、`wb_save/session_io.rs` 1,128、`wb_app/session/mod.rs` 1,354、`wb_app/state.rs` 1,319、`wb_app/ui/mod.rs` 1,311、`wb_api/content.rs` 1,031+、`wb_net/peer.rs` 1,233、`wb_sim/chronicle/recorder.rs` 1,050、`wb_render/audio/events_gen.rs` 1,096（表）等；**生产 >800 行 67 个（r2 47）、>1200 行 34 个（r2 19）**。

**函数/嵌套/宽参**：总函数 6,058（r2 未比）；>60 行 289、>100 行 140、>200 行 37；depth>5 113、depth>7 19；≥8 参 40、≥10 参 9、max 15（`wb_mod/overlay.rs:1431 apply_inner`）；bool 参数 ≥1 共 82、≥2 共 8。**新增长函数 Top**：`wb_app/atlas.rs:94 generate_first_atlas` 395 行 depth 9；`wb_sim/fauna/state.rs:1571 process_entry` 354 行 depth 10；`wb_headless/longrun.rs:784 to_json` 309 行；`wb_sim/powers/runtime.rs:1169 execute_resolution` 280 行 depth 8；`longrun.rs:1242 run_longrun_core` 267；`wb_app/main.rs:378 drive` 262 行 depth 8 / **10 参**；`fauna/species.rs:244 builtin` 229；`wb_save/session_io/state.rs:177 new` 219；`wb_app/app_shell.rs:1029 ui_state` 191；`wb_world/ecol/fauna.rs:867 step_herbivores` 177；`wb_app/panels/chronicle.rs:225 build` 170；`ecol/fauna.rs:1700 state_hash` 170；`wb_app/main.rs:730 process_tour` 165；`ecol/fauna.rs:1175 step_vegetation` 162 depth 9；`powers/runtime.rs:853 apply_command` 159；`wb_app/state.rs:402 apply_action` 155；`wb_app/scene.rs:57 build_world_scene` 154；`wb_api/save/seg.rs:1780 decode` 143；`session_io/state.rs:411 step_once` 141；`wb_app/hud/bottom_bar.rs:23 build` 139；`screens/mod.rs:148 build` 138；`wb_app/tour.rs:95 build_tour` 133；`wb_data/projection.rs:341 power_view` 129；`wb_app/main.rs:205 setup` 124；`fauna/state.rs:1448 try_step` 122；`bootstrap.rs:1059 spawn_one_household` 121；`ecol/fauna.rs:1047 step_predators` 121；`session_io.rs:508 encode_detailed` 120；`panels/inspector.rs:26 build` 119；`app_shell.rs:907 build_inspector_vm` 115；`headless.rs:79 run_sync_step` 111；`wb_app/lib.rs:617 build_scene_with_atlas` 109；`fauna/state.rs:1055 state_hash` 108；`ecol/fauna.rs:712 slow_region` 107；`seg.rs:1043 decode` 106；`bootstrap.rs:1507 build_inner` 106；`bootstrap.rs:412 default_fauna_species` 103；`panels/save_load.rs:25 build` 101；`ecol/fauna.rs:605 step_slow_layers` 101。

**测试文件体量（Top 新）**：`wb_sim/src/story/tests.rs` 5,030（旧）、`wb_world/src/edit/tests.rs` 3,916（旧）、`wb_sim/src/wx/tests.rs` 3,713（r2）、`wb_sim/tests/chronicle_feed.rs` **2,535（新）**、`wb_sim/src/powers/tests.rs` **2,067（新）**、`wb_world/src/ecol/tests.rs` **2,066（新）**、`wb_headless/tests/full_stack.rs` 2,184、`wb_headless/src/longrun.rs` 内联 14 测试（总 2,062，其中测试尾 ~542）、`wb_sim/tests/behaviors.rs` **1,716（新）**、`wb_save/tests/session_roundtrip.rs` **1,408（新）**、`wb_sim/tests/content_bundle.rs` **1,266（新）**、`wb_sim/tests/bootstrap.rs` **923（新）**、`wb_data/tests/lang_pack.rs` **880（新）**、`wb_headless/tests/longrun.rs` **675（新）**、`wb_sim/tests/content_alignment.rs` **603（新）**。

---

## 6. 问题清单（P0 / P1 / P2）

> 分级沿用 r2：**P0** 违反红线/阻断门禁；**P1** 影响可维护性/后续大量修改；**P2** 规范整洁度。

### P0（2 条，均为本轮新增/回归）

**R3-P0-01 [D42 红线破口] 新增生产 `expect` 6 处（wb_app 5 + wb_save 1），且门禁漏检 bin 目标**
- 证据：§2.1 全量表（`wb_app/src/app_shell.rs:454/813`、`wb_app/src/headless.rs:42`、`wb_app/src/main.rs:557/602` 均 `expect("checked")` 无 `// invariant:`；`wb_save/src/session_io/state.rs:178 SessionState::new` 有 `# Panics` 但为生产夹具）。全部由 r2 后合入的 first-screen/v0-12 与 V0-03 引入；r2 存量 panic 面已清零为 0。
- 影响：D42“新增生产 unwrap/expect/panic=0”不达标；`check_layering` 排除 bin 目标只报 expect=4，漏掉 `wb_app/src/main.rs` 2 处，若只依赖 layering 会继续漏检。
- 最小修法：① 5 处 wb_app 全部改 `let Some(x) = ... else { ... }`（`cell_at_rt` 已保证 session Some；`is_world`/`session.is_some()` 分支已保证，改动 <15 行）；② `SessionState::new` 改 `Result<Self, ...>` 或 `#[cfg(any(test, feature="fixtures"))]` 门控/迁 `wb_testkit`（至少加 `// invariant:`+feature 门控）；③ 把 `scan3.py` 的生产 panic 规则（含 `src/main.rs`/`src/bin`）移入 `workspace/scripts/verify_code_quality.mjs` 并接入 CI/verify_all（基线 0）。

**R3-P0-02 [门禁 P0 回归] `wb_app` default feature 启用 bevy → `check_layering` P0=1（LAY-DEP-03），与 R0/DECISIONS D-002 矛盾**
- 证据：`crates/wb_app/Cargo.toml:48 default = ["bevy_view"]`（注释 :25-26 称“默认开启可玩构建”）；`check_layering.mjs:623-624` 规定 `default` 启用 bevy → P0；`docs/DECISIONS.md` D-002 仍写“bevy 仅 wb_app 可选 bevy_view（默认关）”；`README.md:61` 也写“默认关”。`verify_all.mjs` 对 layering P0 记 **FAIL**（`verify_all` 文档说 P0=FAIL）。
- 影响：主线架构门禁转红（任何跑 verify_all 的人会得到 arch.layering FAIL）；三套门禁/文档口径不一致；`verify.mjs`/CI 用 `--no-default-features` 规避了 Bevy 依赖闭包，但 layering 是独立检查，无法绕过。
- 最小修法（需主进程裁决，二选一）：① 按门禁改 `default = []`（双击可玩改由脚本/快捷方式传 `--features bevy_view` 或默认构建入口方案）；② 若坚持“可执行默认可玩”，则正式改 R0 契约/ARCHITECTURE_LAYERING_GUIDELINES/`check_layering.mjs` LAY-DEP-03 规则（区分“默认开可玩”的例外并同步 verify.config.json/deps gate/DECISIONS D-002/README），同时确保 `--no-default-features` 的 CI 闭包仍有保障。**在裁决前不应保留红态 main。**

### P1（8 条）

**R3-P1-01 [旧 C2-03 回潮] 新增 `#[allow]` 13 处缺 reason（wb_app 10 处）**
- 证据：§2.2 全量表；13 处全部在 r2 之后新合入；当前 64 处中 51 合规（79.7%），r2 修复后为 49/49（100%）。`wb_app` 10 处含 8 处 `too_many_arguments`、2 处 `dead_code`；`wb_sim/chronicle/recorder.rs:881`（9 参 `record`）是核心模拟 crate 唯一漏网。
- 最小修法：全部补 `reason = "…"` 或删除（`_AppRequestAlias`/`_keep` 删；`drive`/`button*`/`draw_text*` 改结构体/参数对象）；CI 增加“`#[allow]` 100% reason、新增 0、禁 crate 级（测试夹具白名单）”校验。

**R3-P1-02 [旧 C2-07 恶化] 超大文件/长函数/深嵌套/宽参系统性继续增长**
- 证据：§5；>800 生产行 47→67、>1200 19→34；函数 >60/100/200 209→289、99→140、27→37；depth>5/7 83→113、10→19；≥8 参 32→40、≥10 8→9（`drive` 10、`button_icon` 10、`record` 9）。
- 最小修法：先建 `quality_baseline.json` + PR 级 ratchet（只阻断新增/变大，HB-041）；优先拆 `wb_api/save/seg.rs`（按 5/7/8/11/14/16/18C/18D 段拆子模块）、`wb_sim/fauna/state.rs`（按状态机/转移/哈希拆）、`wb_world/ecol/fauna.rs`（按 herbivore/predator/vegetation/slow 拆）、`wb_sim/powers/{runtime,registry}.rs`（按执行/撤销/元数据表拆）、`wb_sim/session/bootstrap.rs`、`wb_headless/longrun.rs`（报告序列化单出）、`wb_app/app_shell.rs`（UI 状态与动作分文件）、`wb_sim/chronicle/templates.rs`。

**R3-P1-03 [旧 C2-06] 公共 API 面继续扩张，`wb_app` 新 crate 级全公开、`wb_net` 未收口**
- 证据：§0/§7 表；`pub fn` 2,700→3,480、`pub(crate) fn` 58→121（比例改善但绝对值增）；`pub` 项 6,781→8,615、字段 3,685→5,012、`pub use` 228→329；wb_app 249:0（36 src 文件由 `lib.rs` 全 `pub mod` 导出）、wb_net 203:1、wb_sim 961:30、wb_world 442:57、wb_api 157:29；glob 11→13（wb_api 6 未动 + 新增 `session_io::seg::*`、`biomes::*`）；layering pub_lines 10,642→13,902（+30.6%）。
- 最小修法：对 wb_app 内部模块（hud/panels/screens/ui/raster/state 等）批量 `pub(crate)`/私有，只在 lib.rs 暴露 app 入口；wb_net 内部步骤降级；`wb_api` glob 显式清单；CI 增 `unreachable_pub` 或 pub 增长预算。

**R3-P1-04 [旧 C2-04/C2-05 遗留] JSON/解析器多真源未收口 + 双内容树仍在**
- 证据：§4；5 套 JSON（~2,500 行）+ `scenario_file.rs` 2,747 自研 lexer + `chronicle/templates.rs` 1,415 模板解析 + `longrun.rs::to_json` 309 手写序列化；`content/` 153 vs `wb_data/data/` 75，`load.rs` 1,907 行双路径；无 `wb_core::json`、无等价性测试。
- 最小修法：抽零依赖 `wb_core::json`（或 `wb_core::text` 小模块）先替 `wb_world/seed_share/json.rs`、`wb_render/atlas/json.rs`（同构度最高）；`longrun::to_json` 复用或迁出到 `wb_headless/report_json`；为 5 套解析器写 `docs/JSON_PARSERS.md` 白名单；主进程裁定唯一内容根并把 `wb_data/data` 迁 `tests/fixtures`（加同 id 集/hash 一致性测试）。

**R3-P1-05 [旧 C2-09 部分] 跨 crate 同名类型反弹至 40 组；`PlaceholderDigest32` 未切；空壳边残余**
- 证据：§4；wb_net 4 组已改名；新模块带来 `CueKind/AudioBackend/AudioEvent/Intent/GameSession/TickClock/PowerCategory/PowerDef/HazardRecord/WeatherCell/PlayerOp/ChronicleFilter/EventView/StepReport/Diet/HashKind` 等新同名；`wb_net/hash.rs:46 PlaceholderDigest32`（非密码学）仍用于 `HashReport`；`wb_net/lib.rs use wb_save as _;`；hollow_edges 4。
- 最小修法：新类型按 owner 重命名/复用（wb_app 的 UI 镜像类型加 `Ui` 前缀或改投影；`wb_api/save/seg` 的 `HazardRecord/WeatherCell` 与 wb_sim 共享或改名）；`PlaceholderDigest32`→`wb_core::blake3` 并重录 `.wbd` 金值（单 worktree）；空壳边登记 `docs/HOLLOW_EDGES.md`（hardening batch 1 已新建该文件，快照后）；layering 同名清单设“只减不增”基线。

**R3-P1-06 [旧 C2-10] 错误类型口径未一统 + 测试夹具仍泄漏生产库（新增 SessionState 夹具）**
- 证据：`Result<_, String>` 108→119 行；`CondError=&'static str` 仍在；`wb_save/src/lib.rs:103 pub use fixture::TestSim`、`wb_data/index.rs:1374 try_smoke_scenarios`、`wb_data/lib.rs:65 pub mod generator` 仍在；新增 `wb_save::session_io::SessionState`（生产库 762 行夹具/参考实现，内含 expect，模块文档误称“V0-02 SimSession 尚未合并”）。
- 最小修法：在 `DEV_STANDARDS §6` 落“库 API 零 String 错误（CLI/App 边界豁免）”；把 TestSim/try_smoke_scenarios/generator 迁 `wb_testkit` 或 `#[cfg(any(test, feature="fixtures"))]`；`SessionState` 加 feature 门控/改 `Result` 并更新其模块头文档。

**R3-P1-07 [旧 C2-11 部分/回归] 质量门禁仍缺自动 ratchet；`cargo doc` 快照回归；layering 漏 bin**
- 证据：① 快照 `cargo doc -D warnings` exit 101（`wb_sim/ai/rules.rs:2006` 私有链接，patrol-d-r2 2e41d23 引入；post-snapshot ed70654 已修）——说明“CI docs job 已存在”仍未能阻止合入回归（或合并路径绕过/未跑全量 CI）；② `verify_code_quality.mjs`、`quality_baseline.json` 仍不存在；无 clippy.toml/deny.toml；无 allow reason/生产 panic/大文件 ratchet；③ `check_layering` 排 bin 导致 expect=4 漏 2 处；④ `verify_all` 已接 layering/gate_config，但当前 main 的 layering 因 P0-02 会 FAIL。
- 最小修法：新增 `workspace/scripts/verify_code_quality.mjs`（复用 `scan3.py` 口径：生产 unwrap/expect/panic/unreachable=0 含 bin、allow 100% reason、大文件/长函数/宽参/同名类型基线只减不增、results 入库=0）；接入 `verify_all.mjs` 与 `.github/workflows/ci.yml`；在 CI 加 `cargo doc --workspace --no-default-features --no-deps --locked`（已具 docs job，确认阻断）；修 `check_layering` 生产文件集含 bin 或与 verify_code_quality 去重。

**R3-P1-08 [旧 C2-12] 日志规范未落地；边界输出 47→77 行**
- 证据：无 tracing/log/`--log-level`；生产 println/eprintln/print = 48/25/4（77 行），按文件：`wb_headless/cli.rs` 39、`wb_app/main.rs` 16、`wb_headless/bin/wb_scenario_check.rs` 11、`wb_headless/gen_progress.rs` 9（库模块）、`wb_app/app_shell.rs` 1、`wb_headless/longrun.rs` 1（库模块）；`wb_app` 新增 16 处输出在二进制 main（可接受但增）。
- 最小修法：二选一（零依赖 `wb_core::log` trait + `wb_headless --log-level`，或 `DEV_STANDARDS §7` 明示零依赖豁免与边界清单）；把 `gen_progress`/`longrun` 的打印改为注入 `&mut dyn Write` 或返回字符串，由 cli/bin 输出；CI 禁库 crate 直接 println。

**R3-P1-09 [新] 新模块结构债与占位：powers 40/52 handler 占位 + 6 个新 god file + wb_app 代码/文档一致性**
- 证据：`wb_sim/powers/registry.rs` 52 条神力中 12 实现、**40 个 `PowerStatus::Placeholder`**（调用返回 `InvalidParams("power handler not implemented")`；未在 hardening/backlog 登记到期）；`PowerRuntime` 自带 `WorldMap+EditState` 与 `SimSession` 双世界/双 EditState（V0 集成计划已记但尚无到期）；`wb_api/save/seg.rs` 2,963 生产行、`fauna/state.rs` 1,979、`ecol/fauna.rs` 1,875、`powers/runtime.rs` 1,731、`registry.rs` 1,679、`session/bootstrap.rs` 1,625、`host.rs` 1,607、`longrun.rs` 1,520、`chronicle/templates.rs` 1,415、`app_shell.rs` 1,361 均无拆分计划；`wb_app/lib.rs` 头部模块说明过期、`wb_save/session_io/state.rs` 头部“V0-02 未合”过期。
- 最小修法：在 `HARDENING_BACKLOG.md` 为 40 个 placeholder + PowerRuntime 双世界 + 上述 10 个 god file 各立条目/到期；wb_app 拆 `app_shell`/`state`、更新 lib.rs 模块表；文档头纳入 PR 检查（头注引用的类型/状态存在性由 verify 检查，尤其“尚未合并”类陈述）。

### P2（10 条）

| 编号 | 摘要 | 证据/建议 |
|---|---|---|
| R3-P2-01 | 旧 C2-14 TODO 预算：65 TODO（wb_api 34、wb_sim 30、wb_net 1；`TODO(v0.3)` 34），无预算机制 | 建 TODO 预算只减不增；`TODO(v0.3)` 改当前契约版本或指向 tasks.csv |
| R3-P2-02 | 旧 C2-15 测试组织：新增超大测试 `chronicle_feed.rs` 2,535、`powers/tests.rs` 2,067、`ecol/tests.rs` 2,066、`behaviors.rs` 1,716、`session_roundtrip.rs` 1,408；42% 测试占比正面；14/14 `#[ignore]` 带 reason；timeline `//!` 已修 | 按场景拆测试目录；`TESTING.md` 写命名/组织；保留 reason 约定 |
| R3-P2-03 | 旧 C2-21 bench bin 仍混放 `src/gen/bench.rs`（806 行）与 `src/gen/seedshare_bench.rs`（`wb_world/Cargo.toml [[bin]] path=...`） | 迁 `examples/`/`benches/`/`src/bin/`，避免污染生产 LOC/可见性统计 |
| R3-P2-04 | 旧 C2-19 基准结果入库 73→85 文件（快照）；post-snapshot f67303a 已把 `crates/*/results/` 加 `.gitignore` 但 tracked 未清 | `git rm --cached` 批量清 85 文件；bench 默认输出移 `CARGO_TARGET_DIR/bench-results` |
| R3-P2-05 | 旧 C2-13 文档/元数据过期：`README.md:6/61/68-80` 仍写 I0 脚手架、wb_net 占位、bevy_view 默认关；`wb_headless/Cargo.toml:3` 不列 longrun/soak；`wb_narrative/Cargo.toml:3` 描述过期；`wb_app/lib.rs` 旧 DemoWorld 模块说明；`session_io/state.rs` “V0-02 未合” | 1 个小文档任务统一刷新；与 R3-P0-02 一并改 DECISIONS D-002 |
| R3-P2-06 | 旧 C2-16 `#[must_use]` 184（+8）、`#[non_exhaustive]` 37（+15，改善） | 继续对公共错误/状态枚举/查询函数补齐 |
| R3-P2-07 | 旧 C2-17 魔数与宽参：max 15 仍 `apply_inner`；新增 10 参 `drive`/`button_icon`、9 参 `record`/`make_creature`/`gas_step`/`generate_tornado_path` 等 | 结合 R3-P1-02 结构体化 |
| R3-P2-08 | 旧 C2-20 根目录仍无 `LICENSE*`；README:90 与根 Cargo 注释仍写 TBD（license 字段 MIT OR Apache-2.0） | 主进程裁许可并落盘 `LICENSE-MIT`/`LICENSE-APACHE` |
| R3-P2-09 | 新：资产/截图体积入库：`assets/` 56 文件 14MB、`tests/screenshots/` 20 PNG 5.1MB、`content/` 153 文件 1.4MB；`tools/` 23 文件 4,368 行（校验脚本有，脚本自测无） | 截图基线可迁 Git LFS/CI 生成；tools 加最小 selftest；保留 `assets/*/LICENSES`（Fusion Pixel OFL 已带） |
| R3-P2-10 | 快照漂移/并发：measure 期间 main 4f5525d(merge 中 UU×3)→9933317→f67303a；任务书列出的 v0-10b/audio-kira/hardening 2/3/v0-14 等不在快照 main；worktree 40+ 仍挂 | 合并完成后立刻复跑 `verify_code_quality`；worktree 清理归 merge runner；后续巡检先固定 SHA 再采集 |

### 6.1 生产 panic 构造全量清单（快照 9933317，精确口径含 bin）

| # | 位置 | 形态 | 分类/处置 |
|---:|---|---|---|
| 1 | `wb_app/src/app_shell.rs:454` | `.expect("checked Some")` | **不合规（P0-01）**；前置 `let Some(job)` + `!finished` 保证，改 `let Some(job) = self.loading.take() else { return false; }` |
| 2 | `wb_app/src/app_shell.rs:813` | `.expect("checked")` | **不合规**；`cell_at_rt` 已 `self.session.as_ref()?`，改 `let Some(sess)=... else { return false; }` |
| 3 | `wb_app/src/headless.rs:42` | `.expect("checked")` | **不合规**；`session.is_some()` 已查，改 `let Some(sess) = session.as_mut() else { return Err(...) }` |
| 4 | `wb_app/src/main.rs:557` | `.expect("checked")` | **不合规**；`is_world` 已查，改 let-else |
| 5 | `wb_app/src/main.rs:602` | `.expect("checked")` | **不合规**；同 world 分支，改 let-else |
| 6 | `wb_save/src/session_io/state.rs:178` | `.expect("fixture size must be a valid map edge")` | 有 `# Panics` 文档 + 夹具定位；改 `Result` 或 `#[cfg(any(test, feature="fixtures"))]`；补 `// invariant:` 若不改 |
| — | 全仓 `unwrap()` / `unreachable!()` / `panic!()` / `todo!()` / `unimplemented!()` | 0 / 0 / 0 / 0 / 0 | 已清零（r2 存量全部消除） |

---

## 7. 复检指标表（每 crate，快照 9933317；`scan3.py` 精确口径）

> 口径：文件数含 tests/examples/benches；LOC 总/生产/测试中生产剔除 tests/examples/benches/build.rs 与首个 `#[cfg(test)]` 尾段（与 r2 表“analyze 口径”略有差异：此处生产 LOC 不含 examples，r2 含；总 LOC 与 `#[test]` 口径一致）。`pub` 项/字段为整文件 grep（含测试内联）；`pub fn`/`pub(crate) fn` 仅生产 src；生产 panic 列顺序为 `unwrap/expect/panic/unreachable`；allow 为 `总(带reason/缺reason)`，含测试/示例文件；文档覆盖为 raw pub 项+字段。

| crate | 文件数 | LOC（总 / 生产） | `#[test]` | pub 项 | pub 字段 | `pub fn` / `pub(crate) fn` | 生产 unwrap/expect/panic/unreach | allow（ok/bad） | TODO | 文档覆盖 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `wb_api` | 16 | 12,360 / 9,043 | 54 | 587 | 521 | 157 / 29 | 0 / 0 / 0 / 0 | 1 (1/0) | 34 | 98.8% |
| `wb_app` | 38 | 16,896 / 11,800 | 76 | 441 | 375 | 249 / 0 | **0 / 5 / 0 / 0** | **10 (0/10)** | 0 | 95.8% |
| `wb_core` | 23 | 9,935 / 4,463 | 154 | 298 | 13 | 75 / 0 | 0 / 0 / 0 / 0 | 2 (2/0) | 0 | 95.5% |
| `wb_data` | 29 | 19,782 / 14,146 | 117 | 460 | 511 | 217 / 0 | 0 / 0 / 0 / 0 | 4 (4/0) | 0 | 97.9% |
| `wb_headless` | 25 | 20,428 / 11,176 | 171 | 217 | 480 | 112 / 1 | 0 / 0 / 0 / 0 | 0 (0/0) | 0 | 98.0% |
| `wb_mod` | 17 | 9,852 / 7,037 | 76 | 267 | 144 | 149 / 0 | 0 / 0 / 0 / 0 | 8 (8/0) | 0 | 97.2% |
| `wb_narrative` | 12 | 8,318 / 5,279 | 93 | 312 | 102 | 131 / 0 | 0 / 0 / 0 / 0 | 1 (1/0) | 0 | 97.8% |
| `wb_net` | 17 | 12,705 / 6,677 | 104 | 400 | 174 | 203 / 1 | 0 / 0 / 0 / 0 | 1 (1/0) | 1 | 97.7% |
| `wb_path` | 9 | 7,849 / 4,366 | 72 | 259 | 76 | 163 / 0 | 0 / 0 / 0 / 0 | 8 (8/0) | 0 | 95.8% |
| `wb_render` | 34 | 27,553 / 18,730 | 194 | 1,159 | 409 | 373 / 0 | 0 / 0 / 0 / 0 | 2 (2/0) | 0 | 98.2% |
| `wb_save` | 33 | 19,271 / 10,167 | 165 | 491 | 242 | 248 / 3 | **0 / 1 / 0 / 0** | **1 (0/1)** | 0 | 97.5% |
| `wb_sim` | 100 | 88,103 / 46,269 | 593 | 2,492 | 1,348 | 961 / 30 | 0 / 0 / 0 / 0 | **15 (14/1)** | 30 | 97.7% |
| `wb_world` | 64 | 47,122 / 24,901 | 342 | 1,232 | 617 | 442 / 57 | 0 / 0 / 0 / 0 | **11 (10/1)** | 0 | 97.0% |
| **合计** | **417** | **300,174 / 174,054** | **2,211** | **8,615** | **5,012** | **3,480 / 121** | **0 / 6 / 0 / 0** | **64 (51/13)**（生产缺 11） | **65** | **97.6%** |

注：`wb_save` 的 1 处缺 reason 在 `tests/session_roundtrip.rs:1403`；`wb_world` 的 1 处缺 reason 在 `examples/bench_ecol.rs:150`；`wb_sim` 的 1 处在 `src/chronicle/recorder.rs:881`；`wb_app` 10 处全在生产 src。`#[ignore]` 实际属性 14 处全部带 reason（测试总数口径 `#[test]` 2,211）。`check_layering` 同快照另报：files 343、loc 260,205、prod_loc 219,699、pub_lines 13,902、unwrap 0/expect 4/panic 0、allow_attr 57(prod 54)、hollow 4、fs 48、clock 26、dup 40、glob 13、oversized 118(hard 47)。

---

## 8. 自动可检查项增补与现状（接 r2 §8）

| # | 检查项 | r2 建议 | r3 现状（9933317） | 本轮建议 |
|---:|---|---|---|---|
| 6a | allow `reason` 校验 | 48 基线、新增 0 | **未落地**；新增 13 处缺（本轮 6 处/51 合规） | `verify_code_quality.mjs`：每处 `#[allow]` 须 `reason =` 或 `// reason:`；禁用 crate 级（测试夹具白名单）；计数 64 为基线，只减不增 |
| 7a | 生产 unwrap/expect/panic 新增阻断 | 白名单/新增 fail | **未落地**；存量虽清零但新增 6 处 | 基线 **0**；扫描含 `src/main.rs`/`src/bin`；非零即 FAIL；同步修正 `check_layering` 生产文件集 |
| 10a | 文件/函数阈值 ratchet | `quality_baseline.json` | **未落地**；67/289/40/113 全部增长 | 建立基线 JSON；PR 级只阻断新增/变大；先冻结 wb_app/seg/powers/fauna/ecol/longrun 新目录 |
| 11a | 类型/常量唯一性 | CHUNK/JSON/同名类型 | Q12/CHUNK/mix64 已修；JSON 5 套、同名类型 40 | 抽 `wb_core::json`；同名类型清单基线 40 只减不增；新类型评审 |
| 12a | 依赖/配置集中 | workspace deps、overflow-checks | **已达成**（serde/ron workspace；overflow 10 项；wb_data 去 blake3） | 保持；可考虑把 `wb_render` 也纳入 overflow 评估 |
| 17 | 基准产物入库 | `results/*` = 0 | **仍 85**（post-snapshot .gitignore 已加） | `git rm --cached` 清理 85 文件；CI 检查 `git ls-files 'crates/*/results/*'` 为空 |
| 18 | layering 误报修正 | progress_tests 识别 | **已修**（wb_world expect 0） | 保留；另修 bin 目标漏计 |
| 19 | `bevy_view`/rustdoc 门禁 | CI docs job | doc job 已配但快照回归 1 处；默认 bevy P0 门禁转红 | 修复 R3-P0-02；CI 强制 `cargo doc -D warnings` + `--no-default-features`；增加“默认 feature 不改契约”检查（或正式裁决豁免） |
| 20（新） | 新代码 `Result<_, String>` / 夹具在库 | C-05/C-09 | 119 行；TestSim/try_smoke/generator 仍在 | 豁免表入 DEV_STANDARDS；fixtures feature 门控并列表 |

---

## 9. Top 5 最值得马上做的质量整改（本轮）

1. **清 6 处新增生产 `expect` 并把“生产 panic=0（含 bin）”做成 CI 硬门禁（R3-P0-01 / R3-P1-07）**：wb_app 5 处改 let-else（<15 行）；`SessionState::new` 改 Result 或 feature gate；把 `scan3.py` 规则移入 `workspace/scripts/verify_code_quality.mjs` 并接入 `verify_all.mjs`/CI，同时修 `check_layering` 不漏 `src/main.rs`。这是恢复 D42 红线的最低成本项。
2. **裁决并消除 `wb_app` default bevy 的 LAY-DEP-03 P0（R3-P0-02）**：二选一并同步三套门禁/R0/DECISIONS/README——要么 `default = []`（可玩构建改脚本传 `--features bevy_view`），要么正式修订 LAY-DEP-03 与契约并改名注释/文档；恢复 `verify_all arch.layering` PASS；同时确认 CI docs job 能阻断 `cargo doc -D warnings` 回归（快照中 1 处链接已由 ed70654 修）。
3. **`#[allow]` reason 回潮治理（R3-P1-01）**：13 处补齐/删除（wb_app 10 处 + chronicle record + 2 test/example）；CI 校验 100% reason；顺手把 `drive`/`button*`/`draw_text*`/`record` 宽参结构体化。
4. **体量 ratchet + 第一批 god file 拆分计划（R3-P1-02/R3-P1-09）**：先落 `quality_baseline.json`（>800 文件 67、>60 函数 289、≥8 参 40、depth>5 113、同名类型 40），PR 只减不增；排期拆 `wb_api/save/seg.rs`、`wb_sim/fauna/state.rs`、`wb_world/ecol/fauna.rs`、`wb_sim/powers/{runtime,registry}.rs`、`wb_sim/session/bootstrap.rs`、`wb_headless/longrun.rs`、`wb_app/app_shell.rs`、`wb_sim/chronicle/templates.rs`；为 40 个神力占位与 PowerRuntime 双世界立 hardening 条目。
5. **多真源与夹具收口（R3-P1-04/05/06）**：抽 `wb_core::json` 先替 2 套 JSON + `longrun::to_json`；裁定唯一内容根（`content/`）并给旧 `wb_data/data/` 迁移期限；清 TestSim/try_smoke_scenarios/generator/`SessionState` 夹具；`PlaceholderDigest32` 切 `wb_core::blake3`（重录金值）；同名类型新类型按 owner 改名，glob 重导出 13→≤6（wb_api 显式清单）。

---

## 10. 附：趋势、风险提示与快照漂移

- **趋势判断（r2 → r3）**：**“存量修复优秀、增量守线失败”**。r2 提出的 P0 2/2 关闭、存量生产 panic 面被彻底清空（18→0）、allow 存量 49/49、Q12/CHUNK/mix64/overflow-checks/wb_data-blake3/timeline 文档、layering 误报与 doc 65 断链均落地，且新模块 0 unsafe/dbg/todo、模块头 100%、文档 97.6%、fmt/clippy 0 警告（含 Bevy 默认构建 3m46s）——说明工程基础能力在提升。但 r2 后 ~77k 行新增把 r2 的“老问题模板”完整复制：生产 expect 6 处（全新增，D42 红线破）、allow 缺 reason 13 处（全新增，wb_app 10）、>800 行文件 47→67、函数 >60 行 209→289、≥8 参 32→40、同名类型 36→40、pub 项 +1,834、println 47→77、results 73→85；同时 `wb_app` default bevy 让 layering 出现首个 P0，`cargo doc` 因 patrol-d-r2 一个私有链接在快照上红（post-snapshot 已修）。根因与 r2 相同：**质量规则没有进入合并前自动门禁**，只靠子进程自觉与审校目测——在 32+ 并发高速合入下必然回潮。建议把“生产 panic=0（含 bin）/allow reason 100%/大文件函数只减不增/结果不入库”四件事自动化后再继续高节拍合并。
- **快照漂移与 post-snapshot 增量（必须记录）**：起始 `main@4f5525d` 处于 merge（UU×3，MERGE_HEAD=2e41d23）→ 03:43:49 `9933317`（本报告快照，已含 patrol-d-r2 合并完成）→ 04:16:17 `f67303a`（`ed70654` 修 `rules.rs:2006` 文档链接 + `f67303a` hardening S batch 1，13 `.rs` +344/−22，新增 `.gitignore crates/*/results/`、`wb_save/tests/fuzz_style.rs` 等；新增 unwrap/expect 均在 tests/examples，无新生产 panic/allow）。因此：**`cargo doc` 失败在当前最新 main 上已被 ed70654 消除**（本轮未在其上重跑，仅按 diff 确认）；`results` 85 文件 tracked 未清、allow 13/expect 6、wb_app default bevy P0 在 f67303a 仍未变（除非后续合并改动）。行号一律以 9933317 为准，修复任务请先 rebase 再按“文件+符号”定位。
- **工作区风险**：巡检期间 main 有并发合并（4f5525d→9933317→f67303a）且 docs 仓 INBOX 也在被其他子进程同时追加；本报告只写 `synthesis/qa/patrol-c-code-quality-r3{,-SUMMARY}.md` 与 INBOX 一条，未触碰 game 仓/分支/worktree 任何文件；本子进程创建的 `E:/rust/target-patrol-c3` 已删（E 盘曾一度 0 剩余，释放后 ~25G）。只读快照 `E:/rust/patrol-c3-snap` 与工具 `E:/rust/patrol-c3-tools` 保留供复检。
- **与其它线交点**：R3-P0-01/R3-P1-08 与 D 线稳定性（panic 面/日志）同清单；R3-P0-02/R3-P1-07 与 A 线分层/E 线门禁直接交叉（三套门禁一致性与 CI）；R3-P1-04/05 与 B 线类型/接口（同名类型、glob、JSON 类型）与 F 线文档一致性交叉；`check_layering` 漏 bin 与 D42 红线统计口径须由 E 线/A 线同步修正。
- **复检命令（只读）**：`git archive main | tar -x -C <snap>`；`PYTHONIOENCODING=utf-8 python E:/rust/patrol-c3-tools/scan3.py`（需先更新 ROOT）；`node workspace/scripts/check_layering.mjs --path <snap> --json --no-baseline --out <json>`；`cargo fmt --all -- --check`；`cargo clippy --workspace --all-targets --locked --offline -- -D warnings`；`RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-default-features --no-deps --locked --offline`；`cargo tree --workspace --locked --offline --no-default-features -e normal -d`。

---

*报告结束。原始扫描：`E:/rust/patrol-c3-tools/{scan3.py,scan3.json,scan3.txt,table.txt,out.txt,fn_out.txt,deep_out.txt,layering.json,layering_stdout.txt,fmt_out.txt,clippy_out.txt,doc_out.txt,tree_dup.txt,tree_norm.txt,churn.txt}`；只读快照：`E:/rust/patrol-c3-snap/`（= main@9933317）。*
