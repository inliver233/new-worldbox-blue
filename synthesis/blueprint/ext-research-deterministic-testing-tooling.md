# 扩展来源调研：确定性测试 / 回放 / 渲染截图 / 基准工具链（Rust + Bevy 0.20.1）

> 调研日期：**2026-12-17**。调研方向：deterministic-testing-tooling（为实现阶段 I1–I6 的确定性、测试、回放、渲染截图、基准与 CI 选型）。
> 服务蓝图：`14-测试与验证策略`（主）、`02-技术栈与架构`、`12-确定性存档与重放`、`13-性能工程与基准`、`10-渲染与像素美术`、`20-内容与规则 DSL`、`23-Mod 与脚本`，以及种子文档 `IMPLEMENTATION_PHASE_PLAN.md`（I0–I6）、`CONTRACTS-R0.md`（C-04/GATE-*）、`PERF_BUDGET.md`、`DEMO_VALIDATION_PLAN.md`（T0–T9 与 D1–D9）。
> 资料落盘：`web_refs/ext-dettest/`（`raw/*.json` 158 个 crate 的 crates.io API 原件、`raw/_summary.txt`、`raw/gh_meta.json` 65 个 GitHub 仓库、`raw/atoms/*.atom`、`pages/` 69 份 README/CHANGELOG/源码、`SOURCES.md` 来源台账、`_scripts/` 抓取脚本）。
> 编号约定：**新增** `DT-01…DT-40`（可采纳清单）、`Q-DT-01…Q-DT-12`（开放问题）；不重排既有编号（`RD-*`、`SF-*`、`EV-P*`、`GATE-*`、`T*`/`D1–D9`、`L-*`、`K-*`）。
> 证据约定：版本号、许可证、发布日期、MSRV、下载量、★ 数、最近提交日期均为 **2026-12-17 当日**实测抓取（见 `SOURCES.md`）；`[实证]` 为直接抓到的元数据/源码/README 原文；`[推断]` 为由实证推出但未编译运行；`[待验证]` 为需原型或二次核对。本文与 `ext-research-sim-foundations.md`（下称 [X-SF]）、`ext-research-rendering-animation.md`（下称 [X-RA]）有少量重叠，重叠处只给结论与差异，不重复论证。

---

## 0. 结论速览与选型表

### 0.1 一句话总判断

**确定性不靠单一工具，而靠“三条门禁 + 一套可复现夹具”：① 提交级（<5 min）由 `cargo-nextest` + `insta`（`INSTA_UPDATE=no`）+ `proptest`（小样本）+ 自研 `wb_headless replay --verify` 逐 tick/逐阶段 `world_hash` 对照构成；② 夜间由 `proptest` 大样本、`cargo-mutants`、`cargo-fuzz`（仅 Linux）、`gungraun`（取代已 EOL 的 `iai-callgrind`）、全量截图矩阵构成；③ 所有“快/慢、本地/CI、轻哈希/全哈希”口径严格分离。** 外部 crate 只选“稳定、边界清晰、可被删除”的位置：测试/基准一律 `dev-dependencies`，渲染辅助一律 `dev` feature 并且不进入发布构建；`turmoil`/`madsim` 绑定 tokio 异步运行时，**只借鉴“单线程确定性世界 + 种子化故障注入 + 可检查在途状态”的模式，不作为依赖**；回放/锁步只借鉴 GGRS 的 `SyncTest` 与 `bevy_ggrs` 的 8 条 rollback 陷阱清单、Tickwise 的“轻哈希每 tick → 首分歧 tick → 字段级 diff”两遍法，**不引入任何联机/回滚框架**；WASM mod 维持 I-01 裁决 B（DSL，不建 `wb_script`，WASM **deferred**），只固化重访时的二选一（`wasmtime` LTS 48 或 `wasmi` 2.0）。

### 0.2 当日基线数字（先记住这 12 个数）

| 项 | 2026-12-17 实测值（`[实证]`） | 对蓝图的直接影响 |
|---|---|---|
| Rust stable | **1.100.1**（[X-SF] §0.2 已核；本文全部工具 MSRV 均 ≤1.100.1） | `rust-toolchain.toml` 钉 1.100.1；CI 用 `dtolnay/rust-toolchain` 或 rustup 按文件安装 |
| Bevy | **0.20.1**（2026-10-28，MSRV 1.97.1，MIT OR Apache-2.0） | 默认 feature `["2d","3d","ui","audio"]` 含 `audio`（与 [AUDIO_PLAN] 一致，必须关）；`bevy_ci_testing`、`file_watcher`、`bevy_dev_tools` 为独立 feature |
| `bevy_ggrs` 兼容性 | **0.22.0（2026-06-26）只到 Bevy 0.19；Bevy 0.20 → 需仓库 main** | 即使未来要回滚联机，也不能直接 `cargo add bevy_ggrs`；本项目不引入 |
| `cargo-nextest` | **0.9.154**（2026-12-14，MSRV 1.91，Apache-2.0 OR MIT） | 首选测试运行器；`harness = false` 测试需实现 nextest 接口（`libtest-mimic`） |
| `insta` | **1.49.0**（2026-10-03，Apache-2.0，MSRV 1.66） | `INSTA_UPDATE` 默认 `auto`（CI 下等同 `no`）；建议 CI 显式 `INSTA_UPDATE=no` + `--unreferenced=reject` |
| `proptest` | **1.12.0**（2026-10-10，MIT OR Apache-2.0，MSRV 1.88） | 配套 `proptest-state-machine 0.9.0`、`proptest-derive 0.9.0`（同日） |
| `cargo-mutants` | **27.1.0**（2026-06-02，MIT，MSRV 1.88） | 变异测试：PR 用 `--in-diff` 增量，夜间全量；只对内核 crate |
| `cargo-fuzz` | **0.13.2**（2026-06-09，MIT OR Apache-2.0）；`libfuzzer-sys 0.4.13` | README 明示**不支持 Windows**（Unix-like x86-64/AArch64 + nightly）→ CI 放 `ubuntu-latest` |
| `iai-callgrind` → `gungraun` | `iai-callgrind 0.16.2`（2026-12-04）**已 EOL**；后继 **`gungraun 0.20.1`（2026-11-28）** | `DEMO_VALIDATION_PLAN.md` §1.1/§1.2 与 [X-SF] §9 的“iai-callgrind 0.16.2”应改为 `gungraun 0.20.1` |
| `ron` | **0.12.3**（2026-10-28，MIT OR Apache-2.0） | 原型 `content-schema` 用 0.8.1（INBOX 2026-12-18T00:45）；I2 统一升 0.12.3 并锁 `=0.12.3` |
| `cargo-deny` / `cargo-audit` | **0.22.3**（2026-12-03，MSRV 1.95）/ **0.23.0**（2026-11-10，MSRV 1.88） | 许可证白名单需显式包含 **BSL-1.0**（`xxhash-rust`）、`CC0-1.0`、`Apache-2.0 WITH LLVM-exception`；禁 AGPL（`dssim`）、CDDL（`inferno`） |
| GitHub 托管 runner | 公共仓库 `windows-latest`/`ubuntu-latest` 均 **4 CPU / 16 GB / 14 GB SSD** | 14 GB 磁盘是 Windows CI 的主要约束；性能基准不得以 runner 数字作验收 |

> 其他关键版本：`tickwise 0.2.2`；`ggrs 0.13.0`；`bevy_replicon 0.45.11`；`lightyear 0.31.0`；`bevy_egui 0.43.2`；`bevy-inspector-egui 0.38.0`；`bevy_ecs_tilemap 0.20.0`；`texture_packer 0.30.0`；`guillotiere 0.7.0`；`criterion 0.8.2`；`divan 0.1.21`；`dhat 0.3.3`；`memory-stats 1.2.0`；`tracy-client 0.19.1`；`puffin 0.20.0`；`samply 0.13.1`；`flamegraph 0.6.15`；`jsonschema 0.66.1`；`schemars 1.2.3`；`serde_ignored 0.1.14`；`serde_path_to_error 0.1.20`；`wasmtime` 稳定 51.0.1 / **LTS 48.0.11**（2026-12-04）；`wasmi 2.0.6`；`extism 1.42.0`；`wit-bindgen 0.64.1`；`wasm-bindgen 0.2.130`；`bevy_kira_audio 0.27.1`；`kira 0.12.6`；`rodio 0.23.0`；`cargo-llvm-cov 0.9.4`；`cargo-machete 0.10.1`；`cargo-udeps 0.1.61`；`cargo-semver-checks 0.52.0`；`sccache 0.21.0`；`Swatinem/rust-cache@v2`；`taiki-e/install-action@v2`；`actions/upload-artifact@v4+`。

### 0.3 选型总表（首选 / 备选 / 不采用）

| 领域 | 首选（版本） | 备选 | 不采用（原因） | 落点（crate / 文档 / 里程碑） |
|---|---|---|---|---|
| 测试运行器 | `cargo-nextest 0.9.154`（CI+本地；`cargo test` 保留兜底） | `cargo test` | — | CI / I0 |
| 快照测试 | `insta 1.49.0` + `cargo-insta 1.49.0`（`INSTA_UPDATE=no`） | 自写 golden 文本 diff | `expect-test`（未核）[待验证] | `wb_data`/`wb_sim`/`wb_headless` 测试 / I0–I4 |
| 属性测试 | `proptest 1.12.0` + `proptest-state-machine 0.9.0` + `proptest-derive 0.9.0` | `quickcheck 1.1.0`（不采用） | `quickcheck`（功能少、生态弱） | dev-dependencies / I1 起 |
| 模糊测试 | `cargo-fuzz 0.13.2` + `libfuzzer-sys 0.4.13` + `arbitrary 1.5.0`（仅 ubuntu CI） | `afl 0.19.2`、`honggfuzz 0.5.63`（未采用） | Windows 上 libFuzzer 不可用（实证） | 内容/存档/回放解析器 / I2、I4 夜间 |
| 变异测试 | `cargo-mutants 27.1.0`（`--in-diff` PR + 夜间全量） | — | — | `wb_core`/`wb_world`/`wb_sim` / I1 后夜间 |
| 并发模型检查 | `loom 0.7.3`（仅自研并发原语，`cfg(loom)`）；`shuttle 0.9.12` 备选 | — | 把 loom 用于整模拟/rayon 段（不支持/爆炸） | 小原语 / I3 可选夜间 |
| 分布式确定性模拟 | **只借鉴模式**（不依赖 `turmoil 0.7.2` / `madsim 0.2.34`） | — | 两者都绑定 tokio 运行时与 I/O 替换，内核无 tokio | `wb_headless fault/chaos` / I4 |
| 确定性 RNG | 自研 SplitMix64 + `derive_seed`（既定；12 章）；dev 用 `rand_pcg 0.10.3`/`rand_chacha 0.10.0` 参考向量对拍 | `rand_xoshiro 0.8.2`、`oorandom 11.1.5` | `rand` 的 `StdRng`/`SmallRng`/`thread_rng`（non-portable）；`fastrand`/`nanorand` | `wb_core`（自研）；dev-dependencies |
| 哈希 | 全文件/段：`blake3 1.8.9`；轻量每 tick：XXH3（`twox-hash 2.1.5` MIT，或 `xxhash-rust 0.8.21` BSL-1.0）；段 CRC：`crc32fast 1.5.6` | `wyhash 0.6.0` | `fnv 1.0.7`（2020 停更、慢、抗碰撞弱；原型 5.52 ms/5.6 MB） | `wb_core`/`wb_save` / I1、I4 |
| 回放/desync 诊断 | 自研 NWRP + `wb_headless replay --diff` + 每阶段 checksum + 首分歧五项；**借鉴** Tickwise 0.2.2 两遍法、GGRS `SyncTest` 与 `bevy_ggrs` 陷阱清单 | 直接依赖 `tickwise 0.2.2`（pre-1.0、109 下载，不采用） | `ggrs`/`bevy_ggrs`（无联机需求；0.22 仅到 Bevy 0.19）、`backroll 0.6.0`（2022 停更）、`naia 0.25.0`、`bevy_replicon`、`lightyear`、`bevy_save` | `wb_save`/`wb_headless` / I3–I4 |
| Bevy 无头测试 | 内置 `bevy_ci_testing` feature（RON 配置 + `NamedScreenshot` + `fixed_frame_time`）+ `Screenshot::primary_window()`/`save_to_disk`；自研 `wb_app --screenshot` 驱动 | 借鉴 `bevy_headless_test 0.2.0`（歧义检测/固定时间）、`bevy_mod_screenshot_test 0.3.0`（expected 目录）、`bevy_birdwatch 0.1.0`、`bevy_playtest 0.40.0`（不依赖） | 直接依赖上述 4 个极新 crate（★0–2，0.x，API 月变） | `wb_app` 测试 / I5 |
| 截图对比 | 像素级严格相等（自写 `image 0.25.10`/`png 0.18.1` 解码 + 逐像素 + 首差异坐标 + diff PNG）+ `insta` 对摘要 JSON 快照 | `dify 0.8.0`（CLI，诊断）、`image-compare 0.5.0`（库，SSIM/RMS，非阻塞报告） | `dssim 3.5.1`（AGPL-3.0）、`pixelmatch 0.1.0`（2021 停更） | `wb_app`/CI 截图作业 / I5 |
| 调试面板 | `bevy_egui 0.43.2` + `bevy-inspector-egui 0.38.0` + `puffin_egui 0.30.0`（feature `dev_panel` 默认关） | `bevy_gizmos`（内置） | 进发布构建 | `wb_app`（dev only） / I5 |
| 瓦片/图集/像素相机 | 自研 `wb_render` chunked tile layer + 自研像素相机 + 离线打包（`texture_packer 0.30.0` 或 `guillotiere 0.7.0`） | 参考 `bevy_ecs_tilemap 0.20.0`（chunk mesh / GPU 动画，不直接依赖）、`bevy_pixcam 0.20.1`/`bevy_smooth_pixel_camera 0.6.0`/`bevy_modern_pixel_camera 0.6.0`（仅参考）；`bevy_light_2d 0.11.0` 参考 | `bevy_ecs_tilemap` 直接承载 1024² 大地图（tile-per-entity 实体爆炸）；`bevy_pixel_camera 0.13.0`（停更）；`bevy_lit 0.11.0`（仅 Bevy 0.19）；非标准许可的 2D lightmap crate | `wb_render`/`wb_app` / I5、R4 |
| 基准 | `criterion 0.8.2`（正式）+ `divan 0.1.21`（迭代）+ `wb_headless bench --json`（端到端）；`gungraun 0.20.1`（Linux 指令计数，可选） | `hyperfine 2.0.0`（CLI 端到端） | `iai-callgrind 0.16.2`（EOL，明确被 gungraun 取代） | `benches/` + CI / I1 起 |
| 内存/剖析 | 自研 `Counting` allocator（门禁）+ `memory-stats 1.2.0`（RSS/Working Set 进报告）+ `samply 0.13.1`（Windows 可用） | `dhat 0.3.3`（夜间堆剖析，作者自述实验性）、`puffin 0.20.0`、`tracy-client 0.19.1`、`flamegraph 0.6.15` | 把 dhat/memory-stats 当门禁 | `wb_headless` / `wb_core` / 开发期 |
| 内容校验 | `serde 1.0.230` + `ron =0.12.3` + `serde_ignored 0.1.14`（未读字段）+ `serde_path_to_error 0.1.20`（字段路径）+ `deny_unknown_fields`（适用处）+ `schemars 1.2.3`/`jsonschema 0.66.1`（对外 JSON Schema，可选） | — | `valico 4.0.0`（2023 停更）；`#[serde(flatten)]`/untagged 滥用（RON 限制多、错误路径差） | `wb_data` / I2 |
| WASM mod | **deferred**（I-01 裁决 B，不建 `wb_script`）；重访选型：`wasmi 2.0.6`（确定性解释+fuel）或 `wasmtime` LTS 48.0.11（Component Model+WIT，`wit-bindgen 0.64.1`） | `extism 1.42.0`（BSD-3，插件 SDK） | `wasmer 7.6.0`（MSRV 1.99、选型冗余）；`cargo-component 0.21.1`（2025-03 后未发版） | 调研存档 / 重访触发 |
| 音频 | 维持 `AUDIO_PLAN.md`：`bevy_kira_audio 0.27.1`（kira 0.12，features `ogg/flac/wav/spatial/settings_loader`，**去掉 Bevy `audio`**） | 内置 `bevy_audio 0.20.1`（rodio 0.22） | `oddio 0.7.4`（2023 停更） | `wb_app::audio` / I5–I6 |
| CI | `Swatinem/rust-cache@v2` + `taiki-e/install-action@v2` + `actions/upload-artifact@v4+` + `dtolnay/rust-toolchain`；`cargo-deny 0.22.3` + `cargo-audit 0.23.0` + `cargo-machete 0.10.1`（+`cargo-udeps 0.1.61` 仅夜间）；`cargo-llvm-cov 0.9.4`；`cargo-semver-checks 0.52.0`（对外 crate） | `sccache 0.21.0`、`bacon 3.27.0`、`cargo-hack 0.6.48` | `actions/upload-artifact@v3`（已退役） | `.github/workflows/ci.yml` / I0 |

### 0.4 与 [X-SF]、[X-RA] 的分工与差异（避免重复）

- [X-SF] 已给出：Rust/Bevy/rand/bincode 基线、RNG 与浮点确定性结论、`proptest`/`insta`/`loom`/`criterion`/`divan`/`iai-callgrind`/`dhat`/`memory-stats` 的版本与简要取舍、workspace/profile 建议。**本文不重复论证**，只做三件事：① 把 [X-SF] 未覆盖的“模拟测试框架、回放/锁步、变异、fuzz、CI 工具链、截图对比、Bevy 测试专题、数据校验与 WASM”补齐；② 修正 [X-SF] 发布后出现的事实变化（`iai-callgrind` EOL→`gungraun`；`bevy_ggrs` 兼容矩阵；`ron 0.12.3`；`wasmtime` LTS 48 与月度节奏）；③ 给每项落“里程碑 + 门禁命令 + 失败处理”。
- [X-RA] 已给出：Bevy 0.20.1 版本/生态矩阵、像素相机、2D 光照、瓦片层、UI/中文字体、音频简述、`prototype/render-demo` 规格与 §9.7 截图回归原则。本文 §3–§4 只补“测试驱动方式/CI 组织/工具选型”，渲染实现细节一律引用 [X-RA]。

---

## 1. 确定性模拟测试

### 1.1 turmoil 0.7.2：单线程多 host + 种子化“苦难”注入

**事实（`[实证]`）**：turmoil 0.7.2（2026-04-24，MIT，tokio-rs/turmoil，★1356，最近提交 2026-12-07，下载 17.07M/近期 1.04M）。README 与 `lib.rs`：它在**单线程**内运行多个并发 host（host 是 `Future`），并给模拟网络与文件系统注入延迟、丢包、分区、崩溃、撕裂写；由种子 RNG 或手动控制（`partition`/`repair`/`hold`/`release`，`hold` 后可用 `links` 检视在途消息）。2026 年拆出了 `turmoil-net 0.1.0`（模拟 socket，2026-05-04）、`turmoil-fs 0.1.0`（模拟文件系统，2026-10-19）、`turmoil-io-uring 0.1.0`（2026-10-19），但后两者下载量仅 156/57，仍属新子 crate。

**核心机制**：`Builder::new().build()` → `sim.host(name, || async {…})` / `sim.client(name, || async {…})` → `sim.run()`；时间由模拟器统一推进（tokio 时间被替换），所有并发交错由单线程执行器确定；网络/文件系统 I/O 全是可控的模拟实现。

**适用点**：① 它的“在途消息可 `hold`、逐条 `release`、可声称“丢包/重复/乱序/延迟/崩溃”的确定性故障注入”与本项目 `DEMO_VALIDATION_PLAN.md` §1.1 T8（8 种故障注入）以及 12 章 `ExternalInput`、命令队列的迟到/乱序测试高度同构；② “故障注入用显式种子 + 可重放”与 `wb_headless fault --all --seed` 同构；③ “所有不确定性集中在模拟环境层”的边界思想应写入 14 章测试夹具规范。

**不适用点**：① turmoil 的 host 是 **tokio 异步任务**，本项目内核是**无 tokio 的同步 tick 循环**（[X-SF] §1.2 已定）；② 引入它等于把 tokio 的异步模型与 `turmoil::net`/`tokio::net` 类型带进测试，与 `wb_core`“零引擎/零运行时依赖”的依赖方向冲突；③ 其“多个 host 并发”能力对本项目（单世界、单线程裁决、阶段 2/3/4 用 rayon 分区）匹配度低。

**结论（DT-09）**：**不依赖，仅移植模式**：在 `wb_headless chaos`/`fault` 中实现“种子驱动的事件注入表（延迟/丢包/重复/乱序/截断）+ 检查点 + 在途命令可检视”；不引入 tokio。

### 1.2 madsim 0.2.34：`--cfg madsim` 全局替换运行时

**事实（`[实证]`）**：madsim 0.2.34（2025-10-11，Apache-2.0，madsim-rs/madsim，★1198，最近提交 2026-02-16，下载 8.45M/近期 1.56M）。它以 `RUSTFLAGS="--cfg madsim" cargo test` 启用；通过在 `Cargo.toml` 中把依赖替换为 `madsim-tokio`/`madsim-tonic`/`madsim-rdkafka` 等并用 `[patch.crates-io]` 覆盖 `quanta`、`getrandom` 等来消除一切不确定性；文档自述“All I/O-related interfaces must be mocked … all uncertainties should be eliminated”。

**评价**：思路（确定性运行时 + 混沌注入 + 失败可复现，借鉴 FoundationDB/sled）值得引用为 14 章“确定性思维”的外部依据（RisingWave 在生产级使用）。但它需要**整棵依赖图替换**且有全局 `cfg` 开关，对本项目（无 tokio、无网络主路径、内核独立 crate）收益为零、维护成本高。**结论：不采用，不借鉴实现（DT-10）**。

### 1.3 loom 0.7.3 / shuttle 0.9.12：只在“自研并发原语”上用

**事实（`[实证]`）**：
- loom 0.7.3（2026-11-08，MIT，tokio-rs/loom，★2913，最近提交 2026-11-30，MSRV 1.73，下载 90.5M/近期 25.1M）：在 C11 内存模型下穷举/置换线程交错（带状态归约），用法 `RUSTFLAGS="--cfg loom" cargo test --test <t> --release`，测试代码用 `loom::sync::*`/`loom::thread`；**已知不支持**：`SeqCst` 访存按 `AcqRel` 处理（`fence(SeqCst)` 支持）、load buffering 行为未探索（可能漏报，非 sound）。
- shuttle 0.9.12（2026-12-11，Apache-2.0，awslabs/shuttle，★1160，最近提交 2026-12-11，下载 9.13M/近期 3.40M）：**随机化**并发测试（PCT 算法），`shuttle::check_random(|| {…}, 100)`；自述非 sound（通过不证明正确），但能扩展到大得多的用例；自带 `std::sync`/`tokio`/`rand` 等 wrapper。

**对本项目**：蓝图已明确裁决“模拟独占一个线程；rayon 只用于阶段 2/3/4 的只读→私有缓冲；后台不得写世界”（`CONTRACTS-R0.md` §4.7 #5）。因此：① **整模拟不做并发模型检查**（没有共享可变交错可测）；② 需要 loom/shuttle 的只有极少数自研同步原语——未来若出现 `Arc<FlowField>` 发布环、双缓冲交换、快照 ring 等 ≤百行代码，用 `#[cfg(loom)]` 定向依赖 + `loom` 测试（夜间、非阻断）；③ rayon 内部的 work-stealing 不在 loom 模型内（loom 只跟踪 `loom::sync`/`loom::thread` 原语），**不能**声称“loom 测过并行段”。**结论（DT-11/DT-12）**：loom 为首选（只在 `cfg(loom)` 下编译）；shuttle 作更大用例的备选，不并用；两者均不进提交级门禁。

### 1.4 属性测试：proptest 1.12.0 + state-machine / derive；arbitrary 与 fuzz 共用

**事实（`[实证]`）**：`proptest 1.12.0`（2026-10-10，MIT OR Apache-2.0，MSRV 1.88，下载 291.7M/近期 102.0M，最近提交 2026-10-10）；同仓库的 `proptest-state-machine 0.9.0`（2026-10-10，MIT OR Apache-2.0，MSRV 1.88，`State machine based testing support for proptest`）与 `proptest-derive 0.9.0`（2026-10-10，MIT OR Apache-2.0，proptest `Arbitrary` trait 的自定义 derive）；`quickcheck 1.1.0`（2026-02-10，Unlicense OR MIT，★2819，最近提交 2026-04-03）仍在维护但功能弱；`arbitrary 1.5.0`（2026-10-06，MIT OR Apache-2.0，MSRV 1.71，下载 226.8M/近期 65.1M）是“从无结构字节生成结构化数据”的 trait，供 cargo-fuzz 使用。

**落地建议（DT-03/DT-04/DT-08）**：
1. `proptest` 放 `[workspace.dependencies]` 的 `dev-dependencies`；提交级跑小样本（如 `PROPTEST_CASES=64`），夜间跑大样本；失败产生的 `proptest-regressions/` 目录**必须入仓**（这是 proptest 的回归夹具约定，[待验证] 以 proptest book 为准）。
2. 本项目最值钱的四类属性（已在 `DEMO_VALIDATION_PLAN.md` §1.1/§4.5 点名）：`Table<T>` 世代语义 vs `BTreeMap` 对拍；空间索引 vs 穷举；A* vs Dijkstra、流场 vs Dijkstra；`stream(seed, sys, entity, tick, salt)` 同键同值且不同 `sys`/`entity` 不相关；积分补结（LOD 切换）与逐步精算在检查点哈希相等。
3. `proptest-state-machine` 用于**有状态序列**：`Table` 的随机 insert/remove/reuse、存档“写→读→迁移→续跑”的动作序列、命令队列的随机 `seq/tick` 交错。它比手写 proptest 策略更贴合“操作序列 + 不变量”的测试（[待验证] API 细节）。
4. `quickcheck` 不采用；`arbitrary` 仅在 fuzz 目标 crate 中引入，避免污染主依赖图。

### 1.5 快照测试：insta 1.49.0（+ cargo-insta 1.49.0）

**事实（`[实证]`）**：insta 1.49.0（2026-10-03，Apache-2.0，MSRV 1.66，mitsuhiko/insta，★3004，最近提交 2026-12-16，下载 150.7M/近期 49.8M）；`cargo-insta 1.49.0`（同日）。官方文档（2026-12-17 抓取）：
- `INSTA_UPDATE`：默认 `auto` = **CI 环境为 `no`**、本地为 `new`；可选 `always`（覆盖旧快照）、`unseen`、`new`（写 `.snap.new`）、`no`（不写）。
- `INSTA_FORCE_PASS=1` 使失败快照断言通过（用于一次性生成全部新快照）；`cargo insta test --review` = 先 force-pass 再打开审阅。
- `cargo insta test --unreferenced=delete|reject|warn|auto`：处理未引用快照；`auto` 本地 `delete`、CI `reject`；文档提醒只有跑全量测试时才有意义。
- `INSTA_OUTPUT=diff|summary|minimal|none`；`INSTA_GLOB_FILTER`；`INSTA_WORKSPACE_ROOT`。

**落地建议（DT-02）**：
- CI 显式设 `INSTA_UPDATE=no`（即使默认 `auto` 已在 CI 变为 `no`，显式写可防 CI 环境变量探测失效）；并加 `cargo insta test --unreferenced=reject` 或等价检查，防止孤儿 `.snap` 累积。
- `.snap` 入仓；`.snap.new` 不进仓（`.gitignore`）。上传失败工件时排除 `.snap.new`（或作为诊断附件仅保留 1 天）。
- 适合快照的对象（与 `DEMO_VALIDATION_PLAN.md` §1.1 T2 一致）：RON 校验错误文本（含文件+条目+字段路径）、事件日志片段、A* 路径、tick trace、存档头/段目录、`world_hash` 稳定值、`bench --json` 的结构 schema（**只快照字段名/类型，不 snapshot 时间数字**，避免噪声）。
- 不要用 insta 做二进制/图像快照（`.snap` 是文本）；截图摘要可序列化为 JSON（尺寸、像素哈希、颜色数、关键区域方差……）再做快照。

### 1.6 cargo-nextest 0.9.154：默认运行器，但有两条硬约束

**事实（`[实证]`）**：cargo-nextest 0.9.154（2026-12-14，Apache-2.0 OR MIT，nextest-rs/nextest，★3461，最近提交 2026-12-17，构建 MSRV 1.91，运行 MSRV 1.41；下载 14.76M/近期 1.94M）。自定义 harness（`harness = false`）**可以被 nextest 运行，但测试二进制必须实现 nextest 的接口**：`--list --format terse`、`--list --format terse --ignored`、以及精确执行 `--nocapture --exact`；官方推荐 `libtest-mimic`（0.4.0 或 ≥0.5.2）。基准测试需要支持 `--nocapture --exact --bench` 才能用 `cargo nextest bench`。

**落地建议（DT-01/DT-28）**：
1. `cargo nextest run --workspace` 作为 CI 默认；`cargo test` 保留为兜底（IDE、文档示例、`harness = false` 的截图驱动二进制）。
2. **截图/渲染测试二进制**若用 `harness = false`（Bevy App 不能在标准 libtest 线程里跑，`bevy_mod_screenshot_test` README 如此解释），要么走 `cargo test --test screenshots -- --nocapture`，要么引入 `libtest-mimic` 实现 nextest 接口，避免“nextest 跳过/报错”的隐性漏测。
3. nextest 的进程隔离对“全局状态污染”（环境变量 `INSTA_*`、当前目录、临时存档目录）是加分项；测试内不要依赖进程级共享状态。
4. 关于 `doctests`（nextest 默认不跑 doctest，[待验证]）：CI 额外跑一次 `cargo test --doc`（若文档有可运行示例）。
5. 重试/flaky/JUnit 输出是 nextest 的既有能力（`[待验证]` 具体配置名以 nexte.st 文档为准）；本项目原则上**不用 retries 掩盖 flaky**，而是把 flaky 当 bug（见 §8）。

### 1.7 cargo-mutants 27.1.0：检验“测试是否真的在测”

**事实（`[实证]`）**：cargo-mutants 27.1.0（2026-06-02，MIT，MSRV 1.88，sourcefrog/cargo-mutants，★1445，最近提交 2026-10-19，下载 1.29M/近期 677k）。README：“finds places where bugs could be inserted without causing any tests to fail”，前提是测试在 `cargo test` 或 `cargo nextest run` 下**非 flaky**。CI 文档（mutants.rs/ci.html）建议：PR 只对改动代码做变异测试（增量，比全量快得多）、`--in-place`（避免复制源码树）、GitHub Actions 下自动输出 annotations（`--annotations=github`；`--annotations=none` 关闭）、上传 `mutants.out` 工件。安装推荐 `taiki-e/install-action`（下载 release 二进制）。

**落地建议（DT-07）**：
- 只在 `wb_core`、`wb_world`、`wb_save`（迁移器）这类纯逻辑 crate 上跑；`wb_app`/渲染/截图测试不跑（慢且大量视觉断言不适合变异）。
- 触发策略：PR 用 `cargo mutants --in-place --in-diff <base>`（夜间/定时全量，或每周一次）；结果上传 `mutants.out`（`if-no-files-found: error`）。
- 必须有超时（默认超时与 `--timeout` 需查手册 `[待验证]`），防止某个变异体死循环拖垮 CI 预算；先在 `wb_core` 试跑一次得到实际耗时，再决定全量还是抽样。
- 变异得分**不作为硬门禁数字**（与 14 章“覆盖率不设百分比门槛”一致），而是作为“测试盲区清单”的生成器。

### 1.8 模糊测试：cargo-fuzz 0.13.2（仅 Linux CI）+ arbitrary 1.5.0

**事实（`[实证]`）**：cargo-fuzz README 明示：“`libFuzzer` needs LLVM sanitizer support, so this only works on x86-64 and Aarch64, and **only on Unix-like operating systems (not Windows)**. This also needs a nightly compiler”。命令：`cargo fuzz init`、`add`、`run`、`fmt`、`tmin`（最小化失败样本）、`cmin`（最小化语料）、`coverage`。`afl 0.19.2`（2026-12-05，Apache-2.0）、`honggfuzz 0.5.63`（2026-11-22）为同类备选，本项目只用 cargo-fuzz。`libfuzzer-sys 0.4.13` 许可证为 `(MIT OR Apache-2.0) AND NCSA`（cargo-deny 白名单要同时允许 NCSA）。

**落地建议（DT-05/DT-06）**：
- fuzz 目标只选**解析器/迁移器**：① RON 内容解析（`ron::from_str::<RawContent>` → 校验，断言“不 panic、不 OOM、错误可读”，用 `arbitrary` 生成字节）；② 存档 TOC/段解析（12 章 D7：篡改/截断/伪造长度必须被拒绝且不 panic）；③ 回放文件头/命令流解析；④ 迁移链（随机旧 schema 版本号/缺字段）。
- 语料与崩溃样本：`fuzz/corpus/` 的种子用最少固定样例（如 `wb_data/seeds.ron` 与最小存档），`tmin` 后的崩溃输入转成 `crates/*/tests/fixtures/fuzz/<name>.bin` 永久回归（防重复引入）。
- CI 位置：`ubuntu-latest` 夜间 job（`cargo +nightly fuzz run <target> -- -max_total_time=300` 每目标 5 分钟），产物 `artifacts/` 上传；PR 不跑 fuzz，只跑“种子语料回归”（把 corpus 里的样例作为普通单测逐个解析）。
- Windows 本地开发不能跑 libFuzzer：用 `proptest` 生成同分布输入做本地快速自测（同一 `arbitrary` 策略可复用于 proptest 的 `Arbitrary` 适配）。

### 1.9 确定性 RNG 选择：自研流 + 参考向量对拍

**事实（`[实证]`）**：`rand 0.10.5`（2026-12-09，MIT OR Apache-2.0）；`rand_pcg 0.10.3`（2026-11-18，MSRV 1.85，下载 345M）；`rand_chacha 0.10.0`（2026-02-02，下载 1.88B）；`rand_xoshiro 0.8.2`（2026-11-18，MSRV 1.85，下载 186M）；`rand_xorshift 0.5.0`（2026-02-02）；`oorandom 11.1.5`（2025-03-07，MIT，下载 351M/近期 95.8M）；`smallrand 1.1.0`（2026-05-12，MIT-0，下载 3,494）；`fastrand 2.5.0`（2026-07-19）；`nanorand 0.8.0`（2025-06-08，Zlib）。

**结论（与 [X-SF] §6.3 一致，不重复论证；DT-19）**：
- `wb_core` **不依赖 `rand`**：自研 SplitMix64 无状态流 `stream(seed, sys, entity, tick, salt)`（C-02/HASH-01 已定）与 PCG32 派生（I1 任务书“SplitMix64/PCG32 派生 RNG”）。理由：rand 0.9/0.10 有 value-breaking 变更；`StdRng`/`SmallRng` 文档明确 non-portable；浮点分布跨版本会变。
- 用 `rand_pcg 0.10.3`、`rand_chacha 0.10.0`、`rand_xoshiro 0.8.2`（仅 `dev-dependencies`）写**参考向量测试**：固定种子下逐条 `next_u32/next_u64` 与自研实现比对（PCG32 用 O'Neill 官方参考向量，[待验证] 具体数值以 rand_pcg 测试为准；也可直接用 rand_pcg 生成期望序列快照）。
- 禁止：`thread_rng`/`getrandom`/`fastrand`/`nanorand` 进入内核；`ahash`/`foldhash` 的随机种子不得进入任何顺序敏感结构（[X-SF] §8.2）。
- 视图层 RNG（粒子、镜头抖动、音频变体）可用 `bevy_rand 0.16.0`/`bevy_prng 0.16.0`（2026-10-09，MSRV 1.97.1，Bevy 0.20 配套；★112）或自研独立 `SaltTag::View` 流；**绝不与模拟 RNG 共享**（`AUDIO_PLAN.md` §0.2 不变量 1）。

### 1.10 哈希：blake3 全量 + XXH3 轻量 + CRC32 分段的“三段式”

**事实（`[实证]`）**：`blake3 1.8.9`（2026-12-01，CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception，下载 264M）；`xxhash-rust 0.8.21`（2026-11-15，**BSL-1.0**，下载 175M）；`twox-hash 2.1.5`（2026-10-04，MIT，MSRV 1.81，下载 341M）；`crc32fast 1.5.6`（2026-11-24，MIT OR Apache-2.0）；`fnv 1.0.7`（2020-05-14，Apache-2.0/MIT，下载 1.09B/近期 291M 但已 6 年未发版）；`wyhash 0.6.0`（2025-05-23，MIT OR Apache-2.0）。Tickwise README 示例默认 `HashAlgo::Xxh3`，并称“light hash budget guide 实测 recorder 自身每 tick 20 ns”；本项目原型实测 FNV-1a 全文件 5.52 ms/5.6 MB，占编码 80%（`DEMO_VALIDATION_PLAN.md` §4.2）。

**结论（DT-17/DT-18）**：
1. **全文件/存档段哈希**：`blake3`（既有计划，12 章）。理由：快（SIMD/多线程）、密码学级抗碰撞（防篡改 D7）、许可证友好（CC0/Apache 双选）。
2. **每 tick 轻量哈希**（回放校验的“轻哈希”/快速冒烟）：XXH3 64/128 位，用于“每 200 tick 记录 checksum + 首分歧定位”；**选 `twox-hash 2.1.5`（MIT）还是 `xxhash-rust`（BSL-1.0）由 cargo-deny 白名单决定**：如果希望依赖许可仅限 MIT/Apache/BSD，选 `twox-hash`；BSL-1.0 是宽松许可但需在 `deny.toml` 显式 `allow = ["BSL-1.0"]`。轻哈希**不用于防篡改**（D7 的篡改检测用 blake3 + CRC32）。
3. **段 CRC32**：`crc32fast`（12 章既有计划；用于段完整性快速校验，不用于安全）。
4. **FNV-1a 淘汰**：慢（原型数据）、2020 后停更、雪崩特性差；禁止再用作 `file_hash`/段哈希/`world_hash` 的聚合哈希（哈希表内部若必须固定种子可用 `rustc-hash`/`foldhash` 固定种子，但不得进入裁决顺序）。

---

## 2. 回放 / 锁步 / desync 诊断

本项目的“回放”不是联机回滚，而是**同一确定性内核在相同输入下的可复现重演**（12 章 NWRP；`CONTRACTS-R0.md` `C-04/GATE-15` 与 `GATE-03`；`DEMO_VALIDATION_PLAN.md` §4.2–§4.6）。因此外部工具的价值在于“**怎么测确定性、怎么在分歧时定位**”，而不是替代 `wb_save`。

### 2.1 GGRS 0.13.0 与 bevy_ggrs 0.22.0：SyncTest 模式与 8 条陷阱清单

**事实（`[实证]`）**：
- `ggrs 0.13.0`（2026-06-26，MIT OR Apache-2.0，gschup/ggrs，★711，最近提交 2026-11-30，MSRV 1.87，下载 166,982/近期 33,361）：“reimagination of the GGPO network SDK written in 100% safe Rust”；提供 P2P 回滚、观战、以及 `SyncTestSession`。
- `bevy_ggrs 0.22.0`（2026-06-26，MIT OR Apache-2.0，gschup/bevy_ggrs，★367，最近提交 2026-11-11）：**兼容矩阵写明 Bevy 0.20 → main（尚无 crates.io 版本）、Bevy 0.19 → 0.22、Bevy 0.18 → 0.21**。README 列出内部文档：`docs/pitfalls.md`、`docs/debugging-desyncs.md`、`docs/architecture.md`。
- `debugging-desyncs.md`：`SessionBuilder::with_check_distance(7)` 每帧重演最近 7 帧并比较 checksum；`checksum_component_with_hash::<T>()` 与 `ResourceChecksumPlugin::<T>` 注册校验状态；不匹配触发 `SyncTestMismatch`（SyncTest 不触发 `GgrsEvent::DesyncDetected`；P2P 下 `DesyncDetection::On { interval: 10 }` 才触发 `DesyncDetected`，含本地/远端 checksum 与帧号）；已知限制：快照会在 desync 报告前被裁剪，无法直接检查分歧帧快照。
- `pitfalls.md` 的 8 条陷阱：① **查询迭代顺序不稳定**（必须按稳定键排序或用 `RollbackOrdered`）；② `Messages<T>` 不随回滚快照恢复（回滚系统中读写消息会重复/漏）；③ `Local<T>` 不随快照恢复；④ 直接读 `ButtonInput` 等输入资源（重演帧读到的是当前输入）；⑤ 未注册组件/资源不会恢复；⑥ 回滚重建实体导致 `Entity` ID 不稳定（需 `MapEntities`）；⑦ `GlobalTransform` 只在 `PostUpdate` 更新，不应在回滚调度中读；⑧ 快照恢复会触发所有组件的变更检测。

**映射到本项目（DT-15）**：这些陷阱与本项目“确定性纪律”几乎一一对应，应原样改写成 14 章/12 章的检查表（而不是只在联机时才看）：
| GGRS 陷阱 | 本项目对应规则（既有或应补） |
|---|---|
| 查询迭代顺序不稳定 | 裁决一律按 `OrderKey` 全序（12 §3）；`HashMap::iter` 禁止进入结果（C-04/GATE-14）；任何“遍历实体/槽位”的系统必须排序或用索引数组 |
| `Messages` 不随快照 | 模拟内不使用 Bevy Message；`Fact`/命令队列/事件日志是权威状态的一部分并入 `world_hash`（C-04/GATE-06） |
| `Local<T>` 不随快照 | 系统内不得藏跨 tick 状态；所有跨 tick 计数/游标入注册表并入档（“RNG 计数器未入档”已列为 T8 故障之一） |
| 直接读输入 | 输入只在 `CommandBatch` 中按 `tick/seq` 注入（12 章）；视图/设备输入不得被模拟读取 |
| 未注册组件/资源 | 字段/实体/段均以注册表声明（C-01/C-03）；新增字段必须入 `world_hash` 覆盖检查 |
| Entity ID 不稳定 | 稳定 u64 ID + 世代槽位（12 章）；槽位复用不改变稳定 ID 语义 |
| `GlobalTransform` 时序 | 视图变换只在 `wb_render`/`wb_app` 派生；模拟不读任何变换/插值 |
| 变更检测被恢复触发 | 视图层只读快照差量，不做“变更即逻辑”的模拟规则 |

### 2.2 其他联机/复制框架：只列不采

- `backroll 0.6.0`（2022-11-13，ISC，HouraiTeahouse/backroll-rs，★373，最近提交 2022-11-14）：停更近 4 年，不采用。
- `naia-client`/`naia-server 0.25.0`（2026-05-12，MIT OR Apache-2.0，naia-lib/naia，★1189，最近提交 2026-05-13）：服务端权威复制 + 类型化消息；`Protocol` 握手哈希不匹配即拒绝；`TickBuffered` 通道按 tick 投递客户端输入用于预测/回滚。可借鉴“协议哈希不匹配即拒绝”对应我们的 `data_hash`/`content_hash` 不匹配拒载（`DEMO_VALIDATION_PLAN.md` §4.3）。
- `bevy_replicon 0.45.11`（2026-12-06，MIT OR Apache-2.0，simgine/bevy_replicon，★666，最近提交 2026-12-09，下载 312,796/近期 117,655；Bevy 0.20 ↔ 0.45）：服务端权威复制，无内置 I/O；状态序列化基于复制规则；不采用。
- `lightyear 0.31.0`（2026-10-21，MIT OR Apache-2.0，cBournhonesque/lightyear，★1258，最近提交 2026-12-16，MSRV 1.97.1）：预测/插值/回滚/确定性模块齐备，默认 postcard；不采用（联机不在 I1–I6 范围）。
- `bevy_save 2.0.1+4`（2025-08-16）：Bevy 世界保存；与 `wb_save` 的 19 段 TOC + 冷热分层 + `world_hash` 口径冲突，不采用。

### 2.3 Tickwise 0.2.2：两遍法记录/对比/diff（借鉴设计，不依赖）

**事实（`[实证]`）**：`tickwise 0.2.2`（2026-09-05，MIT OR Apache-2.0，cosgunhalil/Tickwise，★0，最近提交 2026-10-05，下载 109/近期 48；自述“feature complete, pre-1.0”，API 与格式 1.0 前可变）。其 README 描述的工作流：
- **Pass 1（常开、廉价）**：每 tick 记录输入 + 轻哈希（示例 `HashAlgo::Xxh3`；文档称 recorder 自身 20 ns/tick）→ `tickwise compare a.rec b.rec` 输出首个分歧 tick（并可被稍后的全哈希确认）。
- **Pass 2（按需、定向）**：按记录输入重放到首个分歧 tick 生成 dump（`dump_at_tick`）→ `tickwise diff a.dump b.dump` 做字段级 diff，并把差异分类为 `Structural`/`Exact`/`SubEpsilonFloat`；另支持录制时 `dump_interval` 每 N tick 存全量 dump，然后 `tickwise diff a.rec b.rec --at <tick>` **无需重放**即可字段级对比。
- **自检**：同一段会话重放一遍并再录一份，`tickwise compare original.rec replayed.rec`，非 identical 即说明模拟非确定。
- CLI 退出码：0 相同、1 有差异、2 错误（便于构建脚本分支）；`tickwise inspect` 看元数据。
- 接入方式：`SerdeProbe`（要求 `Serialize`）或手写 3 方法 `DeterminismProbe` trait；非侵入（不运行你的模拟，只在你驱动的循环里被调用）。
- 有 Bevy/Unity/Godot/Unreal 桥与“hash coverage checklist”“light hash budget”文档。

**结论（DT-14）**：**不依赖**（0.2.x pre-1.0、下载量 109、单人小项目风险高），但把它的两遍法作为 `wb_headless replay` 的规范蓝本：
1. 默认（常开）每 tick 只记轻哈希（XXH3 64 或无分配哈希），每 200 tick 记全 `world_hash`（blake3）；回放验证时逐 tick 比对轻哈希、必要时在首个分歧 tick 停下并 dump 双方完整状态（12 章“首个不匹配处停止并 dump 双方状态”，`DEMO_VALIDATION_PLAN.md` §4.3）。
2. 提供 `replay --diff a.bin b.bin`（首处分歧 tick/阶段/字段）与 `replay --dump-at <tick>`（字段级 diff，分类 `Structural/Exact/SubEpsilonFloat` 可借鉴，但本项目主路径禁止浮点入裁决，`SubEpsilonFloat` 仅对白名单生成期/视图字段有意义）。
3. 退出码约定采用 0/1/2，方便 CI 与脚本；失败时保留两份存档/回放文件与命令原文（`DEMO_VALIDATION_PLAN.md` §8.3）。
4. “自检模式”：一次运行直接录下输入与哈希，再以 `--verify` 重放一次并比哈希——这就是 `wb_headless replay --verify` 的最简实现。

### 2.4 我们的回放/锁步测试模式（建议写入 12/14 章）

结合 GGRS SyncTest、Tickwise 两遍法、`DEMO_VALIDATION_PLAN.md` §4.6 D1–D9，建议把“确定性测试模式”固化为 `wb_headless` 的 5 个子命令（I3–I4 实现）：
1. `replay --verify <file.nwrp>`：校验头部（`format_major/minor`、`gen_version`、`data_hash`、`content_hash`、`seed/size/style`、`build/git_sha`、`schema`）、段哈希、每 N tick checksum、`data_hash` 一致（不一致直接拒绝并提示迁移）、命令 `seq` 单调、窗口化 `ops` 在档内、`chunks_state` 存在；首个不匹配即停并 dump。
2. `replay --synctest --check-distance K --ticks N [--seed S]`（GGRS SyncTest 的本机版）：单实例每 tick 后回滚/重放到 `tick-K`，或更简单地——同进程创建两个 `World` 实例（A：正常路径；B：不参与渲染/不同批大小/不同线程数/随机 LOD 切换顺序），逐 tick 比 `world_hash` 与 8 阶段 checksum；这覆盖 D1/D2/D3/D5/D9 与 D12-08。
3. `replay --diff a b`：两份回放/两份存档的首个分歧（`FirstDivergence` 五项：observer/tick/action/event/resource_delta；另加 `phase/field/expected/actual`）。
4. `replay --dump-at <tick> --out <dir>`：输出该 tick 的完整状态（可按段/分片），供 `diff` 做字段级比较。
5. `fault --all --seed S` / `chaos --seed S --steps N`：借鉴 turmoil 的“种子化故障注入”，把 8 种故障（预留泄漏/流场过期/RNG 计数器未入档/迭代中结构修改/乱序/浮点/HashMap 迭代/存档段缺失/幽灵人口）做成可枚举、可复现的注入表；`--all` 对每个故障断言“必须被检出（非零退出 + 诊断）”。

**每阶段 checksum**：8 阶段（C-02/STAGE）各一个 64 位轻哈希 + 每 200 tick 全 `world_hash`；开销目标 `[待验证]`：轻哈希（对脏块/活跃集增量哈希或对已序列化阶段输出哈希）应 ≤ 0.05 ms/tick @1024²；若达不到，退化为只在 `--verify` 模式开启逐 tick 哈希（正常跑批只每 200 tick）。

---

## 3. Bevy 0.20.1 相关：版本/无头测试/截图对比/调试面板/热重载

> 版本与生态兼容矩阵、像素相机、光照、UI 的完整分析见 [X-RA] §1–§6；本节只写“测试与工程”相关内容，以及 2026-12-17 对 Bevy 0.20.1 源码/feature 的补充核对。

### 3.1 Bevy 0.20.1 feature 现状（直接读 release-0.20.1 的 Cargo.toml 与 bevy_asset 源码）

**事实（`[实证]`，`pages/bevy_0_20_1_Cargo.toml`、`pages/bevy_0_20_1_asset_lib.rs`）**：
- `default = ["2d", "3d", "ui", "audio"]`；`2d = ["default_app", "default_platform", "2d_bevy_render", "scene", "picking"]`；`audio = ["bevy_audio", "vorbis"]`（与 `AUDIO_PLAN.md` §1.1 一致）。
- `dev = ["debug", "bevy_dev_tools", "render_dev_tools", "file_watcher"]`——注释原文：“Enable this feature during development to improve the development experience … **This should not be enabled for published apps!**”。
- 独立 feature：`bevy_dev_tools`、`bevy_ci_testing = ["bevy_internal/bevy_ci_testing"]`、`serialize = ["bevy_internal/serialize"]`、`file_watcher = ["bevy_internal/file_watcher"]`、`bevy_sprite`/`bevy_sprite_render`、`bevy_gizmos`/`bevy_gizmos_render`。
- `bevy_asset` 文档：桌面热重载需开启 `bevy` 的 `file_watcher` feature；运行期可用 `AssetPlugin { watch_for_changes_override: Option<bool>, … }` 开关（默认 `None` → `cfg!(feature = "watch")`）。

**对工程的含义（DT-24/DT-33）**：
1. `wb_app` 的 Cargo.toml **不要用默认 feature**：按需列出 `2d` 所需子 feature（或 `default-features = false` + 选 `bevy_winit`、`bevy_sprite_render`、`bevy_ui_render`、`bevy_text`、`bevy_asset`、`bevy_log`、`bevy_gizmos` 等，最终以 I5 原型 `cargo tree` 为准 `[待验证]`）；**绝不启用 `audio`**，改由 `bevy_kira_audio` 承担（`AUDIO_PLAN.md` §1.3）。
2. 开发体验用一个 **`dev` 或自定义 `dev_panel` feature**（默认关）：依赖 `bevy_dev_tools`/`render_dev_tools`/`file_watcher`/`bevy_egui`/`bevy-inspector-egui`/`puffin_egui`；发布构建 `--no-default-features --features release` 不含任何 dev crate。
3. CI 截图构建：只开 `bevy_ci_testing`（不一定要 `bevy_dev_tools` 全量；`bevy_ci_testing` 自身会拉 `bevy_render`、`serde`、`ron 0.12`，见 `bevy_dev_tools/Cargo.toml`）。

### 3.2 无头/CI 测试的两种路径

#### A. Bevy 内置 `bevy_ci_testing`（`CiTestingPlugin`，feature 名 `bevy_ci_testing`）

**事实（`[实证]`，`pages/bevy_0_20_1_ci_testing_config.rs` 与 `pages/bevy_0_20_1_ci_testing_systems.rs`，与 main 版本逐字节相同）**：
- 文档注释：读取由环境变量 `CI_TESTING_CONFIG` 指定的 **RON** 文件（默认 `ci_testing_config.ron`），执行其中事件；当启用 `bevy_ci_testing` feature 时被包含在 `DefaultPlugins` 与 `MinimalPlugins` 中；建议只在测试时使用并在生产构建关闭。
- 配置结构：`CiTestingConfig { setup: CiTestingSetup { fixed_frame_time: Option<f32> }, events: Vec<(u32, CiTestingEvent)> }`（元组 `(frame, event)`）。
- 事件枚举 `CiTestingEvent`：`Screenshot`（整屏截图存 `./screenshot-{current_frame}.png`）、`ScreenshotAndExit`（截图后 `AppExit::Success`）、`NamedScreenshot(String)`（存 `./screenshot-{name}.png`）、`AppExit`、`StartScreenRecording`、`StopScreenRecording`、`MoveCamera { translation: Vec3, rotation: Quat }`、`Custom(String)`（发送 `CiTestingCustomEvent` 消息）。
- `fixed_frame_time` 通过 `TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(fixed_frame_time))` 生效——**这是消除帧率不确定性的关键**。
- 截图实现：`world.spawn(Screenshot::primary_window()).observe(save_to_disk(path))`（`Screenshot` 与 `save_to_disk` 来自 `bevy_render::view::screenshot`；`ScreenshotAndExit` 的 observer 收到 `ScreenshotCaptured` 后写盘并 `AppExit`）。
- 该模块还自动加 `EasyCameraMovementPlugin`（用于 `MoveCamera` 事件平滑移动相机）。
- 生产依赖：`bevy_dev_tools` 的 `bevy_ci_testing` feature 依赖 `serde`、`ron 0.12`、`bevy_render`。

**优点**：零自研即可做到“固定帧时长 + 第 N 帧命名截图 + 截图后退出”，非常适合 CI 冒烟与快速原型；`Custom(String)` 可让 `wb_app` 订阅并驱动自己的场景脚本。
**限制**：① 只截**主窗口整屏**（`Screenshot::primary_window()`），不能指定相机/视口/离屏 RT（需自研或看 0.20.1 的 `Screenshot` API 是否支持 `Screenshot::camera`/`texture`——`[待验证]`，本次未抓到 `bevy_render::view::screenshot` 0.20.1 源文件，路径 404）；② 输出路径固定为当前工作目录 `./screenshot-*.png`（CI 需 `working-directory` 或事后移动）；③ 帧号触发依赖渲染帧推进，软件渲染下帧时长与真实时间无关（`ManualDuration` 固定），但**管线编译/资产加载完成时机**仍可能因机器而异 → 需额外等待帧数/等待条件。
**建议（DT-25）**：CI 冒烟与 demo 录制直接用内置 `bevy_ci_testing`；正式 72 张截图矩阵（`DEMO_VALIDATION_PLAN.md` §1.3 夜间）用自研 `wb_app --screenshot` 驱动（见下），因为需要固定种子/固定场景/相机位置/缩放/光照相位/画质档/视口等参数。

#### B. 自研 `wb_app --screenshot`（推荐作为正式门禁，`wb_headless` 不依赖 Bevy）

- 思路：`wb_app` 为 Bevy 可执行；`--screenshot` 模式复用同一 `App` 构建函数（`fn build_app(plugins) -> App`，便于测试替换插件组），改为：无 OS 窗口/离屏相机（或使用最小窗口 + 固定虚拟分辨率 RT）、`RenderPlugin` 开启同步管线编译（`pipeline_compilation: PipelineCompilationMode::Synchronous` [待验证] 字段名）、关闭音频设备、禁用 vsync/帧率限制、`Time<Virtual>` 固定 dt、`Msaa::Off`、固定 `Tonemapping`/`DebandDither`、关闭粒子随机、`display_time`/光照相位/季节由场景文件给定；在“资产就绪 + 渲染稳定 N 帧”后调用 `Screenshot`（或复制帧到 CPU 缓冲）写 PNG，随后退出。
- 固定项清单（与 [X-RA] §9.7 一致）：种子、dt、相机位置/zoom、`display_time`、光照相位、画质档、粒子关闭、`Msaa::Off`、`Tonemapping` 固定、`DebandDither` 固定；再加：渲染后端/适配器名称（写入 `manifest.json`）、窗口物理尺寸、缩放因子（DPI）、字体加载完成、纹理上传完成。
- 软件渲染：CI 无 GPU 时使用 wgpu 的软件适配器（Linux 常见 lavapipe/llvmpipe；Windows 可能有 D3D WARP 或需安装 Mesa/llvmpipe）`[待验证]`；无论哪种，`software_renderer` 标记必须进入报告（`DEMO_VALIDATION_PLAN.md` §8.2），且**软件渲染截图与其预期图必须同软件渲染生成**，不得与硬件 GPU 的 golden 混比 [推断]。

### 3.3 2026 年出现的 Bevy 测试辅助（只借鉴模式，不依赖）

| crate | 版本/许可/活跃 | 机制要点（`[实证]`） | 本项目取舍 |
|---|---|---|---|
| `bevy_headless_test` | 0.2.0（2026-10-22），MIT OR Apache-2.0，★1，最近提交 2026-10-22，下载 155，Bevy 0.20 | 严格无头 `TestApp`：每帧前构建 `First/PreUpdate/Update/FixedUpdate/PostUpdate/Last`，**任何未排序且访问冲突的系统对直接让测试失败**（可配置 allow-list：按 pair/system/library 内部/data/按调度）；确定性时间（默认帧长 1/64 s，符合 Bevy fixed timestep，首帧不零 delta）；`step_n(n)`；消息/状态断言、UI 文本回读；可选 replicon 协议哈希与 UDP loopback | **不依赖**（0.x、★1）；借鉴“歧义检测 + allow-list + 固定时间步”写 `wb_app` 的系统测试帮助函数 |
| `bevy_birdwatch` | 0.1.0（2026-12-05），MIT OR Apache-2.0，★0，最近提交 2026-12-06，下载 16，Bevy 0.20 | 无窗口逐帧驱动 Bevy 游戏；`headless(DefaultPlugins.build(), RenderPlugin::default())` 换成无窗口、无 pipelined rendering、无音频设备、同步管线编译、相机画到离屏图像；测试可读/改世界、截图、录制；README 明示“young and still unstable” | **不依赖**；借鉴“离屏渲染 + 同步管线编译 + 测试可注入插件组”的 App 组织方式 |
| `bevy_mod_screenshot_test` | 0.3.0（2026-11-13），Apache-2.0，★1，最近提交 2026-11-13，下载 93 | `harness = false`；`ScreenshotTestPlugin` + `TestTasks::for_app(&mut app)`；任务序列（`run(label, system)` 内 `task.finish()`、`await_assets()`、`sleep(n)`、`take_screenshot(name)`、`validate()`）；首次写入 `expected/`，之后逐像素比较失败即红 | **不依赖**；借鉴“expected 目录 + 任务序列 + await_assets + sleep 帧数 + validate”工作流 |
| `bevy_playtest` | 0.40.0（2026-12-16），MIT OR Apache-2.0，★2，最近提交 2026-12-17，下载 646，Bevy 0.20 | 确定性 bot + oracles（NaN、越界/几何失控、软锁、panic、日志、不变量）；`cargo test` 直接失败；同 seed 重放失败须逐位复现（否则暴露非确定性）；`features = ["playtest"]` + self dev-dependency 使发布构建零代码；报告 JSON/JUnit | **不依赖**；借鉴“seed 指纹重放 = 免费确定性检测”和“oracles：NaN/越界/软锁/panic/日志/不变量”的 smoke 守则（`DEMO_VALIDATION_PLAN.md` §5.3 已有类似条款） |

> 共同观察：2026 年下半年 Bevy 测试生态出现一批“确定性 bot + 截图 + oracle”的小 crate，但全部是 ★0–2、0.x 预发布、几乎单人维护；它们证明需求真实且模式可行，**不足以作为依赖引入**。本项目自研成本低（`wb_headless` 已覆盖内核；`wb_app --screenshot` 是薄驱动），且可控。

### 3.4 截图对比工具链：像素级门禁 vs 感知级诊断

**事实（`[实证]`）**：
- `dify 0.8.0`（2026-01-04，MIT，jihchi/dify，CLI）：PNG/JPG/BMP、跨格式/跨尺寸比较、抗锯齿支持、blockout 区域、Win/Linux/macOS 支持；下载 3.26M/近期 2.26M。
- `image-compare 0.5.0`（2025-08-18，MIT，ChrisRega）：基于 `image` 的纯 CPU + rayon 图像比较库；RMS、MSSIM（8×8 窗口）、直方图距离（相关/卡方/交集/Hellinger）、混合 YUV 模式（Y 用 MSSIM、U/V 用 RMS）；下载 2.59M/近期 671k。
- `dssim 3.5.1`（2026-08-29，**AGPL-3.0**，kornelski/dssim）：多尺度 SSIM；许可证不适合并入本项目（即使只是 dev 工具也建议避免，见 `cargo-deny` bans）。
- `pixelmatch 0.1.0`（2021-01-14，MIT）：2021 后未发版，不采用。
- `image 0.25.10`（2026-03-10，MIT OR Apache-2.0，MSRV 1.88）、`png 0.18.1`（2026-02-14，MIT OR Apache-2.0）：解码/编码底座。

**建议（DT-26/DT-27）**：
1. **CI 硬门禁 = 逐像素/逐字节相等**：B10 的验收是“逐像素一致”（`CONTRACTS-R0.md` C-04/GATE-12；`DEMO_VALIDATION_PLAN.md` §1.3 截图子集 6 张提交级、72 张夜间）。实现：`image`/`png` 解码成 RGBA8 → 若尺寸不同立即失败（记录双方尺寸）→ 逐像素比较（`rayon` 可选）→ 输出 diff 计数、首个差异 `(x, y, expected RGBA, actual RGBA)`、差异包围盒、diff PNG（红=不同）到工件目录 → 再把 `{width, height, blake3(pixels), diff_count, bbox}` 写入摘要 JSON，用 `insta` 对摘要做快照（注意：`insta` 的 `INSTA_UPDATE=no` 保证不自动改）。
2. **非阻塞诊断 = 感知指标**：`image-compare`（如 MSSIM ≈ 1.0 但非 1.0 时提示“差异集中在 N 个像素”）作为夜间报告附带，不参与通过/失败；`dify` CLI 供人工排查时对比 expected/actual 生成可视化 diff。`dssim` 因 AGPL 不引入。
3. **稳定性防抖**：截图作业与基线必须同一 runner 镜像、同一软件/硬件渲染器、同一缩放与 DPI；每次运行把 `git_sha`、`data_hash`、`content_hash`、适配器名、wgpu 后端、窗口尺寸、`software_renderer` 写入 `manifest.json`（`DEMO_VALIDATION_PLAN.md` §8.2）。跨平台像素一致性（种子 65537）按 14 章 L2 原则只作 nightly 报告，不阻塞主线。
4. **失败工件**：上传 `expected/`、`actual/`、`diff/`、`manifest.json`（`retention-days` 建议短，PNG 可 `compression-level: 0` 加快上传）；控制台打印首差异像素和复现命令。

### 3.5 在 Bevy 测试中防“隐性非确定性”

即使模拟内核完全确定，Bevy 侧的测试仍要避开以下坑（Bevy 0.20 的 ECS 调度器多线程执行、`bevy_ggrs` 的教训同样适用）：
- **系统顺序**：测试用 `App` 时启用 `ScheduleBuildSettings` 的歧义检测（等同 `bevy_headless_test` 的严格模式）或对受影响调度用单线程 executor；`FixedUpdate` 用固定 dt。`wb_app` 的系统若写/读同一资源，必须显式 `.chain()`/`before/after` 或放入互不冲突的集合。
- **实体迭代**：视图层系统若从世界实体派生渲染状态，用按稳定 ID 排序的 `Vec`/`Query`（排序后）构建网格/实例缓冲，不依赖 `Query` 的 archetype 顺序（`bevy_ggrs` pitfalls 第一条）。虽然视图不决定模拟，但会影响截图稳定性（例如同一像素的多精灵绘制顺序/半透明排序）。
- **帧时间**：不要用 `Time::delta` 的真实时间驱动任何“逻辑帧计数”；用固定步长/帧号（`RollbackFrameCount` 类思路：自增 `FrameIndex`），`display_time` 由场景给定。
- **资源加载**：截图前等待显式条件（资产 `LoadState::Loaded` + N 帧 + 字体/图集就绪），不用裸 `sleep` 秒数；`EasyScreenshotPlugin` 的默认按键截图只用于人工。
- **渲染后端**：记录并固定 `WgpuSettings`（backends/adapter 选择）；不要在同一基线里混用“硬件 GPU”与“软件渲染”。`[待验证]`：`bevy_ci_testing` 是否强制 vsync；若 vsync 开，固定 `ManualDuration` 仍推进逻辑但帧呈现时机由显示刷新决定，CI 无显示器时应确保不阻塞。

### 3.6 调试面板：bevy_egui + inspector + puffin（仅 dev）

**事实（`[实证]`）**：
- `bevy_egui 0.43.2`（2026-12-11，MIT，vladbat00/bevy_egui，★1453，最近提交 2026-10-25，MSRV 1.95，egui 0.36，下载 3.27M/近期 718k）：`EguiPlugin::default()`、`EguiContexts`、`EguiPrimaryContextPass`；支持多窗口/分屏/paint callback。
- `bevy-inspector-egui 0.38.0`（2026-10-17，MIT OR Apache-2.0，★1659，最近提交 2026-10-17，下载 1.70M/近期 232k）：`quick::WorldInspectorPlugin` 显示实体/资源/资产（基于 `Reflect`）；`reflect_inspector`、`inspector_options`。
- `puffin_egui 0.30.0`（2026-03-18，MIT OR Apache-2.0，随 puffin 0.20.0）：游戏内显示 puffin 火焰图；`bevy_puffin 0.4.0`（2023-04-09）停更，不采用（可自己写 30 行系统接 `puffin_egui`）。
- `bevy_gizmos 0.20.1`（内置，MIT OR Apache-2.0）：调试线框/圈/箭头。

**建议（DT-32）**：`wb_app` 增加 `dev_panel` feature（默认关，仅 `debug_assertions` 或显式开启）：
- F1：性能面板（frame time/FPS、8 阶段 tick 时间来自 `wb_headless` 共享的统计结构、实体数/LOD 分布）；
- F2：世界检查器（`bevy-inspector-egui` 的 `WorldInspectorPlugin` 或只读反射面板）；
- F3：模拟控制（暂停/单步/倍速/种子显示/`world_hash` 显示/“打开回放目录”）。
这组面板是 I5 的开发效率工具，也是将来 `DEMO_VALIDATION_PLAN.md` 人工走查（六视口、三剧本）的辅助，但不作为验收证据（验收以 headless 报告与截图为证）。

### 3.7 资产热重载的边界

**事实（`[实证]`）**：`bevy_asset` 0.20.1 文档 + `AssetPlugin.watch_for_changes_override: Option<bool>`；`file_watcher` feature 开启桌面热重载。

**建议（DT-33）**：
- **允许热重载**：着色器（WGSL/WESL）、精灵图/图集、字体、UI 布局、音频 `settings_loader` 的 RON（若用）——它们只影响视图，不进入 `world_hash`/`data_hash`/回放（`AUDIO_PLAN.md` 不变量 2/11；回放校验只认 `data_hash`/`content_hash`）。
- **禁止热重载进模拟**：`wb_data` 的内容（`species.ron`、`rules.ron`、`freq.ron` 等）在启动时加载并计算 `content_hash`/`data_hash`；运行中替换文件不得改变正在进行的模拟（否则回放立即失效）。开发迭代用“重启 `wb_app`（秒级）+ `wb_headless validate-content`”，或提供一个显式的“重建世界”命令（丢弃当前世界、重载内容、重算 `data_hash`），绝不静默生效。
- CI 默认关闭 `file_watcher`；`watch_for_changes_override: Some(false)` 在测试构建中强制关。

### 3.8 不引外部依赖的纯 Rust 替代路径

| 需求 | 外部依赖方案 | 纯 Rust / 自研替代 | 建议 |
|---|---|---|---|
| 无窗口逐帧驱动 | `bevy_birdwatch` | `wb_app --screenshot` 自己写固定帧循环（`TimeUpdateStrategy::ManualDuration` + 帧计数 + `AppExit`） | 自研（薄） |
| 系统歧义/顺序检测 | `bevy_headless_test` | 用 Bevy 自带 `ScheduleBuildSettings`（`ambiguity_detection: LogLevel::Error`、`auto_insert_apply_deferred` 等）+ 单线程 executor 的测试 `App` | 自研辅助函数（~100 行） |
| 截图 | `bevy_mod_screenshot_test` | 内置 `Screenshot::primary_window()`/`save_to_disk` 或离屏 RT 读回 + `png`/`image` | 自研驱动 |
| 图像对比 | `dify` / `image-compare` | `image`/`png` 解码 + 逐像素（严格）+ 摘要 JSON（`insta`） | 严格门禁自研；诊断可选 `dify` CLI（不进构建） |
| 调试面板 | `bevy_egui` + `inspector` + `puffin_egui` | 无法零依赖替代；确实需要才开 `dev_panel` feature | 保留为 dev 可选依赖 |
| 像素相机 | `bevy_pixcam` 等 | 自研 ~30–60 行（视口缩放 + 像素吸附 + 取整），配像素断言单测 | 自研（[X-RA] §2.2 已裁定） |
| 图集打包 | `texture_packer`/`guillotiere` | 自写 skyline/shelf 打包器（离线脚本/工具 crate，不进运行时） | 离线可用库，运行时零依赖 |

---

## 4. 像素渲染与后期 / 瓦片地图 / WASM 目标（补 [X-RA]，只给测试与选型结论）

### 4.1 2D 光照与后期（测试视角）

- `bevy_light_2d 0.11.0`（2026-10-09，MIT，jgayfer/bevy_light_2d，★319，最近提交 2026-10-09，Bevy 0.20）：通用 2D 光照（法线贴图、单 pass 光照），[X-RA] §4.1 已拆解源码并建议“参考实现、不直接依赖”（自研或抄其 pass 组织）。
- `bevy_lit 0.11.0`（2026-06-22）仅到 Bevy 0.19；`bevy_2d_screen_space_lightmaps 0.20.0` 为非标准许可——均不采用（[X-RA] §1.2）。
- **测试要点**：光照测试要固定 `display_time`（昼/夜相位）、光源集合与法线图版本；像素断言包含“无光区域仍可读（可访问性）”“光源边缘 ≤ 1px 抖动”“同一帧重复渲染两次逐像素一致”。光照参数不得进入模拟（只读快照）。`[待验证]` 单 pass 光照在软件渲染/wgpu 后端下是否与硬件逐像素一致（跨平台只作 L2 报告）。

### 4.2 像素完美相机

- 现状：`bevy_pixel_camera 0.13.0`（2024-02-19，停更，仅到 Bevy 0.13，不采用）；2026 年的三个小替代：`bevy_smooth_pixel_camera 0.6.0`（2026-11-13，MIT OR Apache-2.0，★49，MSRV 1.97.1）、`bevy_modern_pixel_camera 0.6.0`（2026-10-21，MIT OR Apache-2.0，★13）、`bevy_pixcam 0.20.1`（2026-10-24，MIT，★10；crates.io 有 0.20.1 但 `max_version`/`default_version` 仍标 0.19.1，需注意锁版本 `=0.20.1` `[待验证]` 其与 Bevy 0.20.1 的实际兼容性）。
- 结论：沿用 [X-RA] §2.2 “参考源码、自研像素相机”；自研的验收用像素断言（16×16 瓦片在 0.25 px 相机偏移下边缘像素方差=0；缩放档切换不出现半像素采样；`TextureSampleType::Nearest` 且防渗色），见 [X-RA] §9.7 与 `CONTRACTS-R0.md` GATE-12（B11 像素吸附）。

### 4.3 精灵图集打包

- `texture_packer 0.30.0`（2025-04-02，MIT，PistonDevelopers/texture_packer，★80，最近提交 2025-04-02，下载 113,831）：skyline 启发式打包器，纯 Rust 库/工具；适合离线构建脚本。
- `guillotiere 0.7.0`（2026-03-18，MIT OR Apache-2.0，nical/guillotiere，下载 30.4M/近期 17.5M）：动态 2D atlas 分配器（也支持增量分配/释放，运行时可用，但本项目图集是离线构建产物）；适合构建期/编辑器工具。
- `rectangle-pack 0.4.2`（2021-05-03）：2021 后未更新，不采用。
- 建议（DT-35）：图集离线打包（`tools/atlas` 或 `build.rs` 之外的独立工具）产出 `atlas.png` + `atlas.ron/json`（每帧 rect/pivot/duration/event）+ 内容哈希；**确定性**：输入排序固定（按资源路径/帧 ID 排序）、打包算法版本化，产物哈希进 `data_hash` 或资源清单（`assets.lock.json`）；CI 跑一次“打包产物与仓库中清单一致”检查，防止忘提交重排。打包器选 `texture_packer`（skyline，API 简单）或 `guillotiere`（更高利用率/成熟）；两者都锁版本 `[待验证]`。

### 4.4 GPU 瓦片地图：bevy_ecs_tilemap 0.20.0 只作对照

**事实（`[实证]`）**：`bevy_ecs_tilemap 0.20.0`（2026-10-21，MIT，StarArawn/bevy_ecs_tilemap，★1298，最近提交 2026-10-21，下载 321,892；Bevy 0.18.1→0.18.1、0.20.1→0.20.0）。README：**“a tile per entity”**，内部按 chunk 组织、每 chunk 一个 mesh 批量送 GPU；支持图层、稀疏瓦片、GPU 动画、iso/hex、Tiled/LDTK 示例、`bench` 压力示例。

**评估**：tile-per-entity 对“几十万实体 + 每瓦片可被查询/修改”的中小地图方便，但本项目默认 1024²=1,048,576 格、2048²=4,194,304 格（`PERF_BUDGET.md` §3 规模档），每格一个 Bevy 实体会让实体数/内存/变更检测爆炸；[X-RA] §3.2 已裁定“自研分块网格/GPU 瓦片层”。`bevy_ecs_tilemap` 可借鉴点：① chunk mesh 的更新策略（脏 chunk 重建/局部更新）；② 图层与稀疏层表示；③ GPU 瓦片动画（每帧用图集内偏移，不重建 mesh）；④ 它的 `bench` 示例可作为我们 B1/B4 基准设计的外部参照。**结论（DT-34）**：不直接依赖；`bevy_fast_tilemap 0.8.1`（2024-10-27 停更）同样不采用。

### 4.5 WASM：Web 构建目标与 mod 运行时（deferred）

#### Web 目标
- `wasm-bindgen 0.2.130`（2026-10-30，MIT OR Apache-2.0，MSRV 1.81，下载 757M/近期 222.7M）是 wasm32-unknown-unknown 目标的 JS 桥接标准；Bevy 0.20 着色器语言为 WESL（`.wesl`，[X-RA] §1.1），`wesl` crate 0.6.0（2026-10-04，MIT OR Apache-2.0，MSRV 1.97.1，下载 1.72M）是 WESL 编译器（Bevy 使用其变体，`[待验证]` 是否需要直接依赖）。
- 本项目 I0–I6 以桌面 Windows（开发机）/Linux CI 为主；Web 原型是否保留 `[待验证]`，若保留：`wasm-bindgen` + `wasm32-unknown-unknown` 仅作用 `wb_app`（Bevy 视图层）；内核 crate 不能引入 `getrandom` 的 JS 后端问题（`wb_core` 自研 RNG 无系统随机，天然友好）。WASM 目标构建放 nightly/可选 job（耗时）。

#### mod 运行时（I-01 裁决 B：数据 DSL，不建 `wb_script`；WASM 远期 deferred，不在蓝图书范围）
记录重访证据与选型（DT-41）：
- **Wasmtime**：crates 稳定线最高 **51.0.1（2026-12-04）**，**LTS 48.0.11（2026-12-04）**（36.0.24 为上一 LTS 线）；预发布 52.0.0-rc.1（2026-12-05）。发布政策（docs.wasmtime.dev/stability-release.html，2026-12-17）：每月一个新 major（约 20 日）、**版本号能被 12 整除的为 LTS，支持 24 个月**、普通版本支持 2 个月；patch 兼容；预编译 `.cwasm` 绑定精确版本（含 patch）。支持 Component Model + WASI（`rustup target add wasm32-wasip2; rustc hello.rs --target wasm32-wasip2` 编出组件）；`wit-bindgen 0.64.1`（2026-12-11）生成 guest 绑定（Rust/C/C++/C#/Go/D/Zig）；许可证 Apache-2.0 WITH LLVM-exception。若重访且需要 JIT 性能 + WIT 强类型接口：钉 **48.0.11（LTS）** 或评估最新 LTS。
- **wasmi 2.0.6**（2026-12-11，MIT/Apache-2.0，MSRV 1.86，wasmi-labs/wasmi，★2366）：解释器；自述“Simple, correct and **deterministic** execution of WebAssembly”“built-in support for fuel metering”“compiler/JIT bomb resisting translation”“loosely mirrors Wasmtime API”；100% spec testsuite；两次安全审计（0.36–0.38、0.31）。注意 2.0.0–2.0.2 曾 yanked，必须锁 `=2.0.6`。若重访且看重**确定性 + 燃料预算 + 无 JIT 攻击面**：首选 wasmi。
- **extism 1.42.0**（2026-12-07，BSD-3-Clause，extism/extism，★5883）：插件框架（持久内存、host 函数、运行时限制器/计时器、受控 HTTP、支持 Windows）；如果重访时不想自己设计 host ABI 可评估，但其底层也是 wasmtime/wasmer，额外多一层依赖与 BSD-3 许可。
- **不采用**：`wasmer 7.6.0`（MSRV 1.99、选型冗余）；`cargo-component 0.21.1`（最后发布 2025-03，活跃度低）；`cargo-fuzz` 类不可用于 WASM 沙箱验证。
- **重访的硬前提（必须实测再谈）**：① 浮点/NaN 确定性（WASM 规范允许 NaN payload 实现相关；wasmtime 与 wasmi 之间、不同 CPU 之间能否逐位一致 `[待验证]`；若不能，mod 输出必须量化为整数/定点并进 `world_hash`）；② 燃料/指令预算如何计入 tick 预算与降级（超预算熔断回退原生 AI）；③ WASM 线性内存/实例状态如何进存档段 20 `mod_data` 与 `world_hash`（注册槽位）；④ 确定性与回放：同一 WASM 二进制哈希 + 引擎版本 + 燃料策略必须进回放头 `[待验证]`。这些与专题 13 的重访清单一致，本文不改变 I-01 裁决。

---

## 5. 性能与内存工具

> 口径前提（`PERF_BUDGET.md` §0.1、§2、§3；`CONTRACTS-R0.md` §4）：四类数字永不混用——“原型实测（开发机）/ CI 机器 / 预算目标 / 设计初值”；CI 的 `wb_headless bench --json` 是**端到端、机器相关**测量，不能拿 GitHub runner 数字去对 4 ms 预算（`PERF_BUDGET.md` §3.7 的预算基于开发机 i7-12700H 口径）；CI 上稳定的信号只有两种：程序内部计数器（`rules_evaluated_per_tick`、`alloc_per_step.p95`、`unknown_rate` 等不变量）与指令数（Valgrind，可选）。

### 5.1 基准框架

| 工具 | 版本（日期） | 许可证 | 活跃度 | 机制与限制（`[实证]`） | 本项目落点 |
|---|---|---|---|---|---|
| **criterion** | 0.8.2（2026-02-04） | Apache-2.0 OR MIT | ★515；最近提交 2026-11-24；MSRV 1.86 | 统计基准、`criterion_group!`/`criterion_main!`、`iter`/`iter_batched`、HTML 报告（feature `html_reports`）、`--save-baseline`/`--baseline` 对比；编译较重 | 正式微基准（`wb_core`/`wb_world`/`wb_path`/`wb_sim` 的 `benches/`）；本地/夜间对比基线，不直接把 CI runner 绝对值当验收 |
| **divan** | 0.1.21（2025-04-10） | MIT OR Apache-2.0 | ★1488；最近提交 2026-07-19；MSRV 1.80 | `#[divan::bench(args=[...])]`、`with_inputs`、`bench_local`；编译快、开销低；缺稳定统计/基线工具 | 迭代期微基准（`bencher.bench_local`）、开发快筛；不作 CI 门禁（[X-SF] §9.2 同结论） |
| **gungraun**（替 `iai-callgrind`） | **0.20.1（2026-11-28）**；`iai-callgrind 0.16.2` EOL | Apache-2.0 OR MIT | ★356；最近提交 2026-12-16；MSRV 1.88 | Valgrind Callgrind/Cachegrind/DHAT + Linux perf；指令数/估计周期等**机器无关**指标；每个基准只跑一次、CI 可复现；目标 `x86_64-unknown-linux-gnu`；`iai-callgrind` 自 0.17.0 起由 gungraun 接续（docs.rs 原文：“`iai-callgrind` does not receive any updates or fixes anymore”） | 夜间 `ubuntu-latest`（安装 valgrind + gungraun）；对热路径函数做指令数回归（`wb_core` 的定点/RNG/哈希、`wb_sim` 的 `OrderKey` 排序、`wb_path` 的桶重建）；**不要**把 iai-callgrind 写进新任务书 |
| **hyperfine** | 2.0.0（2026-10-07） | MIT OR Apache-2.0 | MSRV 1.97 | CLI 端到端计时（多次运行、预热、导出 JSON） | 可选：本机比较 `wb_headless` 不同编译参数/冷热启动；不进 CI 门禁 |

**建议（DT-21/DT-22）**：
1. 微基准三层：`divan`（迭代期，秒级）→ `criterion`（里程碑/夜间，带基线与 HTML）→ `gungraun`（可选，指令数，只对稳定小函数）。预算数字只由 `wb_headless bench --json`（端到端 profile）与 `criterion`（微基准）在开发机/自托管机器上产生并登记 `EV-P`（`PERF_BUDGET.md` §2.4/§6.5 的台账流程）。
2. `gungraun` 的落地条件：`ubuntu-latest` 需 `apt-get install -y valgrind`（或 gungraun 自身安装脚本 `[待验证]`），加 `taiki-e/install-action@v2` 安装 `gungraun`（若其支持列表含 gungraun，否则 `cargo install gungraun --locked`）；`--baseline` 需要保存/下载历史基准文件（`gungraun` 有默认基线目录，CI 上传/缓存 `target/gungraun` 或 `--save-summary` JSON `[待验证]`）。
3. 更新文档：`DEMO_VALIDATION_PLAN.md` §1.1（T7 行“可选 iai-callgrind 0.16.2”）、§1.2 工具版本口径、`ext-research-sim-foundations.md` §1.2/§9.1 的 `iai-callgrind 0.16.2` 应统一改为 `gungraun 0.20.1`，并写明 Linux/Valgrind 限制。

### 5.2 内存与分配

| 工具 | 版本（日期） | 许可证 | 活跃度 | 要点（`[实证]`） | 本项目用法 |
|---|---|---|---|---|---|
| **dhat** | 0.3.3（2024-02-04） | MIT OR Apache-2.0 | ★1022；最近提交 2025-02-20 | README 有显式 **Warning**：实验性，“may crash, hang, or otherwise do the wrong thing. Its maintenance is not a high priority of the author”。能力：全局 allocator 钩子堆剖析（DHAT viewer：`dh_view.html`）+ 测试断言（分配次数/峰值/全释放） | 仅夜间/本地堆剖析（`wb_data` 加载、`wb_save` 编码、`wb_sim` tick 峰值），不进门禁；门禁仍用自研 `Counting` allocator（debug 断言 `alloc_per_step.p95 == 0`，`C-04/GATE-07`） |
| **memory-stats** | 1.2.0（2024-06-26） | MIT OR Apache-2.0 | ★42；最近提交 2024-06-26 | `memory_stats()`：physical=Linux/macOS RSS、**Windows Working Set**；virtual=Windows Pagefile Usage；可选 `serde` | `wb_headless` 的 `MetricsReport.peak_mib`；`CONTRACTS-R0.md` `C-04/GATE-10` 的稳态 RSS 口径（Windows 用 Working Set 需在报告注明）；2024 后未更新，但 API 极小、风险低 |
| 自研 `Counting` allocator | — | 自研 | — | `#[global_allocator]` 包装 `System`，按阶段/线程计数；`wb_core::alloc_counter` 或测试 crate 内实现 | 热路径零分配门禁（GATE-07）与 `alloc_per_step` 报告字段；与 dhat 二选一下互不干扰（不同构建/feature） |
| cargo-bloat / cargo-llvm-lines / cargo-show-asm | 0.12.1（2024-05-10）/ 0.4.48（2026-08-19）/ 0.2.65（2026-11-11） | MIT / MIT OR Apache-2.0 / MIT OR Apache-2.0 | 各自维护 | 二进制体积定位；单态化膨胀计数；汇编查看 | 发布前/性能排查可选工具（`cargo llvm-lines -p wb_sim` 查泛型爆炸） |

**建议（DT-20）**：
- `peak_mib` 与分项 `mem_mib`（热/暖/冷/实体/索引）由程序内部计量 + `memory-stats` 双读：内部计量用于对预算表（`PERF_BUDGET.md` §3.1）；`memory-stats` 用于发现“预算外泄漏/碎片/运行时开销”。Windows CI 的 Working Set 会受系统缓存影响，报告里注明口径，不作为绝对门禁阈值。
- 零分配门禁用自研 `Counting` allocator（确定性、可断言），dhat 只在夜间给“分配热点榜单”（如每 tick 仍在堆分配的命令/缓存），两者不要同时启用（都替换 global allocator）。

### 5.3 剖析器（开发期）

| 工具 | 版本（日期） | 平台 | 要点（`[实证]`） | 建议 |
|---|---|---|---|---|
| **samply** | 0.13.1（2025-02-01） | Windows/Linux/macOS | 命令行采样 profiler，Firefox Profiler UI；Windows 用 `samply record -a`（全进程），预置 Microsoft Symbol Server；Linux 用 perf events（需 `perf_event_paranoid`） | **Windows 开发机首选**（`samply record -a target/release/wb_headless.exe bench ...`），装预编译二进制或 `cargo install samply` |
| **puffin / puffin_http / puffin_egui** | 0.20.0 / 0.17.0 / 0.30.0（2026-03-18） | 跨平台 | scope 开销约 50–200 ns、关闭时约 1 ns；每帧 `GlobalProfiler::lock().new_frame()`；`puffin_http` + `puffin_viewer` 远程看；`puffin_egui` 游戏内看；MSRV 1.92；`bevy_puffin` 停更 | 在 `wb_app`（`dev_panel` feature）与 `wb_headless --profile-frame`（可选）埋 `puffin::profile_scope!`；开销低可用于“哪一阶段超预算”的定位 |
| **tracy-client / tracy-client-sys / tracing-tracy** | 0.19.1 / 0.31.0 / 0.12.0（2026-11-27 / 2026-08-25） | 跨平台 | 帧级轨迹 + 实时连接 Tracy GUI；`tracing-tracy` 把 `tracing` span 送给 Tracy；`tracy-full 1.14.1` 为另一绑定 | 备选（需要安装 Tracy GUI）；与 `tracing`（已定 0.1.45）+`tracing-chrome` 二选一，不要同时埋三套 |
| **flamegraph**（cargo-flamegraph） | 0.6.15（2026-11-02） | Linux（perf/dtrace 类）为主 | crates.io 包名是 `flamegraph`（`cargo-flamegraph` 404），命令 `cargo flamegraph`；Windows 支持状态 `[待验证]` | Linux 夜间/本地可选；Windows 用 samply 替代 |
| tracing + tracing-chrome | 0.1.45（2026-12-14）/ 0.7.2（2024-03-15） | 跨平台 | 结构化 span + Chrome/Perfetto trace | 既有计划；`wb_headless --trace` 输出给 Perfetto 做时间线分析（与 12 章 `TraceEvent` 的 JSONL 是两套东西，不混用） |

**建议（DT-23）**：开发剖析组合 = `samply`（CPU 采样，Windows 首选）+ `puffin_egui`（帧内阶段瀑布，dev_panel）+ `tracing-chrome`（后端结构化 trace，可入 CI 工件 1 天）。CI 只做“基准/门禁”，不跑采样剖析。

### 5.4 CI 可用性矩阵

| 工具 | `ubuntu-latest`（4C/16G） | `windows-latest`（4C/16G/14G 盘） | 备注 |
|---|---|---|---|
| cargo-nextest | ✅ | ✅（注意 `harness = false` 接口、长路径） | 见 §1.6 |
| cargo-mutants | ✅（夜间/增量） | ✅（慢，可选） | 需超时与工件上传 |
| cargo-fuzz | ✅（nightly，Unix-like；README 明示） | ❌（README 明示不支持） | 夜间 job |
| loom | ✅ | ✅ `[待验证]` | `cfg(loom)` 测试，非默认 feature |
| gungraun | ✅（valgrind） | ❌（Valgrind 不支持 Windows） | 夜间可选 job |
| criterion / divan | ✅ | ✅ | CI 绝对值不作验收；仅冒烟 |
| wb_headless bench | ✅ | ✅ | Windows 开发机才是预算口径机（i7-12700H） |
| 截图（软件渲染） | ✅？（lavapipe 可用性 `[待验证]`） | ✅？（WARP/Mesa `[待验证]`） | 必须与基线同一环境 |
| puffin_http / samply | ✅ | ✅（samply 支持 Windows） | 不分发 `puffin_viewer`，CI 不跑 |

---

## 6. 内容校验 / Mod / 数据格式与迁移

### 6.1 RON 现状：0.8 → 0.9 → 0.10 → 0.11 → 0.12.3 的升级账

**事实（`[实证]`，`raw/ron.json`、`pages/ron_CHANGELOG.md`）**：
- 版本：`0.8.0`（2022-08-16）、`0.8.1`（2023-08-17）、`0.9.0`（2025-03-18）、`0.10.0`（2025-04-08，**yanked**）、`0.10.1`（2025-04-08）、`0.11.0`（2025-08-27）、`0.12.0`（2025-11-12）、`0.12.1`（2026-03-30）、`0.12.2`（2026-06-22）、**`0.12.3`（2026-10-28，最新）**；MIT OR Apache-2.0，MSRV 1.64，★4086，最近提交 2026-12-16，下载 140.8M/近期 27.0M。
- 关键变更（CHANGELOG）：
  - **0.9.0**：`value::Number` 扩展为显式全部数字类型并 non-exhaustive（后续 0.10.1/0.11 又调整）；强制 UTF-8；`PrettyConfig` 的 `new_line/indentor/separator` 改 `Cow<'static, str>`；**格式破坏**：byte string 由 base64 改为 Rusty byte string（`b"..."`）；`unwrap_variant_newtypes` 下 `Some` 按 newtype variant 处理。
  - **0.10.1**：`ron::value::Number` non-exhaustive（0.10.0 被 yank，不要引用 0.10.0）。
  - **0.11.0**：`SpannedError` 的 span 变为 `Span { start: Position, end: Position }`（便于编辑器/LSP 高亮）；新增 `no_std` 支持（新 `std` feature 默认开，关掉后 `from_reader` 等不可用）。
  - **0.12.0**：移除 `ron::error::Error::Base64Error`；移除远程 base64 byte string 反序列化。
  - **0.12.3**：新增 `ron::de::from_value`；移除 `once_cell` 依赖；支持 Rust 风格字符串续行转义；极大/极小浮点改指数表示；修复 `implicit_some`、递归限制、`RawValue` 等一批问题。
  - README（末尾限制）：对 `#[serde(flatten)]`、内部/邻接/无标签 enum、单元素 tuple 等有多条 round-trip 限制（例如 untagged enum 内不能含 `i128/u128`、`#[serde(flatten)]` 必须序列化为 map、同一 super-struct 只能有一个 flatten map 捕获未知字段）。
- 生态使用：Bevy 0.20.1 的 `bevy_dev_tools` 依赖 `ron 0.12`；`bevy_kira_audio 0.27.1` 的 `settings_loader` 依赖 `ron 0.12`；原型 `prototype/content-schema` 用 `ron 0.8.1`（INBOX 2026-12-18T00:45）。

**建议（DT-37）**：
1. `wb_data` 统一钉 **`ron = "=0.12.3"`**（工作区 `[workspace.dependencies]`），I2 从原型 0.8.1 升级；升级时逐条对照上面 5 个 breaking 点（若内容文件未用 byte string/`Base64Error`，影响主要落在 API 与 `SpannedError` 结构、`ron::Options` 的 extension 设置上）。
2. **显式扩展**：`RON` 默认不带 `implicit_some`/`unwrap_newtypes` 等扩展（需 `#![enable(implicit_some)]` 文件头或 `ron::Options::with_default_extension(...)` `[待验证]` 具体 API 名）。原型约定用 `implicit_some`（INBOX 内容）；升级后建议仍用 `Options` 统一配置，不依赖文件内 `#![enable]` 指令（避免每个文件重复/遗漏），并写一条“内容解析先用 `Options` 解析，未启用扩展的裸 `ron::from_str` 只用于测试”。
3. **避免 `#[serde(flatten)]`/untagged enum** 作为内容 DSL 的主结构：RON 对它们错误位置与 round-trip 有限制；DSL 用**外部标签枚举 + 显式字段名**（与 INBOX “闭合枚举写法 `Hunger(Gt(0.30))`、`Dist(Other, Le(9.0))`”一致）。
4. **错误诊断**：`ron::error::SpannedError` 给行列位置（0.11+ 为 start/end）；语义错误（引用不存在、类型不匹配、条件自相矛盾）在 `validate()` 里只能给“文件 + 条目 id + 字段路径”，无行号——这与原型结论一致（INBOX 建议“语义错误只有文件+条目+字段路径”）。若要行号：用 `serde_path_to_error` 包一层 `ron::de::Deserializer` 拿到字段路径 + `SpannedError` 的 span，组合为“文件:行:列 + 字段路径”。

### 6.2 校验工具：deny_unknown_fields、serde_ignored、serde_path_to_error、jsonschema

**事实（`[实证]`）**：
- `serde 1.0.230`（2026-12-08，MIT OR Apache-2.0）；`serde_json 1.0.157`（2026-12-07）。
- `serde_ignored 0.1.14`（2025-09-14，MIT OR Apache-2.0，dtolnay/serde-ignored，★109，最近提交 2026-06-24，下载 81.2M/近期 29.6M）：`Find out about keys that are ignored when deserializing data`——在反序列化时把未识别/被忽略的键交给回调（key path + 所属类型 `Deserialize` 名所在路径 `[待验证]` 精确签名）。
- `serde_path_to_error 0.1.20`（2025-09-15，MIT OR Apache-2.0，dtolnay/path-to-error，★429，最近提交 2026-06-24，下载 449M/近期 166.8M）：返回错误发生处的字段路径（`path()`），可包在 `ron` 反序列化器外层。
- `serde_with 3.25.0`（2026-11-19）：可选（如 `DisplayFromStr`、`DefaultOnNull` 等）。
- `jsonschema 0.66.1`（2026-12-14，MIT，Stranger6667/jsonschema，★847，最近提交 2026-12-17，下载 151M/近期 60.1M）：全 draft 支持、`validator_for(&schema)` 编译复用、`iter_errors` + `instance_path()`、结构化输出 v1（flag/list/hierarchical）、`macros` 编译期校验、`jsonschema-cli`；MSRV 1.85。
- `schemars 1.2.3`（2026-10-12，MIT，下载 785M）：从 Rust 类型生成 JSON Schema。
- `valico 4.0.0`（2023-05-13，MIT）：停更 2023，不采用。

**建议（DT-38/DT-39）**：
1. **主校验路径仍是 `wb_data::validate()`**（类型安全 + 引用完整性 + 关系一致性 + 规则健康 + 数值 lint；`DEMO_VALIDATION_PLAN.md` §1.1 T6、§5.1）：`#[serde(deny_unknown_fields)]` 可用在**不含 `flatten` 的纯结构体**上（ROM 字段全已知），但对需要“收集未读字段并统一报告”的地方（比如模组/未来字段兼容），用 `serde_ignored::deserialize` 收集被忽略键 → 由 `validate()` 判定 error（未知字段）或 warning（保留字段）并带“文件 + 条目 + 字段路径”。**两者不要混用**（deny_unknown_fields 会让 serde_ignored 收不到）。
2. `serde_path_to_error` 包一层，确保任何 RON 语法/类型错误都输出“文件 + 行列 + 字段路径”。
3. `schemars` 导出 `schema/content.schema.json`（可选、I2 后期）：给编辑器补全/文档/外部 Mod 作者；`jsonschema` 用于 CI 校验**JSON 侧**文件（`scenario.json`、`manifest.json`、`bench.json` 报告 schema、`MetricsReport` 结构）以及“Rust 类型导出的 schema 与实际 JSON 输出一致”的测试；**不用 jsonschema 去校验 RON 内容**（RON 不是 JSON，转换会丢位置/类型语义）。
4. 维护成本：schema JSON 若手写会漂移——用 `schemars` 从 Rust 类型生成 + `insta` 快照锁，CI 比较生成结果与入库文件是否一致。

### 6.3 数据迁移模式

**现状**：Rust 生态没有事实标准的“serde schema 迁移框架”（`[待验证]`）；蓝图已定“`serde(default)` 不作迁移，只在 `migrate()` 显式补并记 `Assumption`”（`DEMO_VALIDATION_PLAN.md` §4.2；`CONTRACTS-R0.md` SAVE-* 段表与 `schema_version: u32`）。可借鉴的工程模式：
- **版本号显式化**：每个存档/内容文件头有 `schema_version`（存档）/`format_version`（内容）；`migrate(v_from → v_from+1 → … → current)` 链式、每步纯函数、幂等可重放；迁移日志记 `Assumption`（补了什么默认值、为何）。
- **测试夹具**：`crates/wb_save/tests/fixtures/v{N}/` 放每个历史版本的最小存档/RON（含 0.x 原型格式），CI 用 `insta` 快照“迁移后旧档 → 新结构 + 迁移报告”；`proptest` 生成“旧版本结构的随机合法值 → 迁移 → 新结构 → 序列化往返”。
- **迁移图/校验**：`wb_headless migrate --from <file> --dry-run`（只报告将做的改动）；`validate` 拒绝未知版本、拒绝降级（除非显式 `--allow-downgrade`）；迁移不可逆字段（删除/重命名）必须写明不可逆。
- **Mod 内容迁移**：与 `ext-research-oss-game-mods.md`（GM 建议）一致：`migrations/ids.ron` 重命名链 + `PackageMigrations` 语义；内容版本用 `data_hash`/`content_hash` 与回放头拒载（DA-09/DA-10）。
- **WASM/mod 数据段**：存档段 20 `mod_data` 用 `state: BTreeMap<String, Vec<u8>>` + `schema_version: u32`，不混入 `world_hash`、全进 `file_hash`（`CONTRACTS-R0` SAVE-20，见 INBOX 2026-12-17T23:10 专题 13 修订）。

### 6.4 WASM mod 运行时的评估（写进报告供重访，不改变 I-01 裁决）

（选型事实见 §4.5 末尾；此处补“为什么 deferred 是对的 + 重访时的验收测试”）
1. **确定性成本**：内核的确定性依赖“整数/定点 + 自研 RNG + 全序”；WASM 模块天然可执行任意浮点/系统时间/随机（除非 host 不提供）；即使 wasmtime/wasmi 解释器本身确定，模块使用的 `f32/f64` 超越函数/NaN 位型在不同引擎/CPU 上可能不一致 `[待验证]`。若重访，必须要求 mod 输出经 host 量化（整数/定点）后才进 `world_hash`，并写跨引擎一致性测试（wasmtime vs wasmi）。
2. **预算**：tick 预算 4 ms（1024² 默认档）经不起脚本无界运行；wasmi 的 fuel metering 或 wasmtime 的 epoch/fuel 必须逐调用限额并在超限时熔断回退原生 AI（`CONTRACTS-R0.md` GATE-13 重访条款）。
3. **存档/回放**：WASM 实例的线性内存/全局变量属于 mod 状态，必须可序列化进段 20 或“重放初始化 + 输入序列”；引擎版本、模块哈希、燃料策略要进回放头与 `data_hash` 之外的 `mod_hash` `[待验证]`。
4. **依赖成本**：wasmtime 约月度 major + patch，需 24 个月 LTS 才敢钉版本；wasmi 纯 Rust、解释执行、确定性/燃料/审计更好，但性能较低（适合规则/事件钩子而非每 tick 每实体）。两者都显著增加 `wb_data`/`wb_sim` 依赖体积。
5. **结论**：维持 deferred。重访触发条件沿用专题 13（P2 完成后有明确性能/安全需求实测 + I-01 verdict 四项条件）；重访第一件事是写“最小 WASM 钩子原型 + 跨引擎确定性/燃料/存档三项实测”，不是直接建 `wb_script` crate。

---

## 7. 音频（简短，全部以 `AUDIO_PLAN.md` 为准）

- **Bevy 0.20.1 音频现状（`[实证]`）**：`bevy` 默认 feature `audio = ["bevy_audio", "vorbis"]`（`bevy_audio 0.20.1`，同 Bevy 版本，2026-10-28；依赖 `rodio 0.22`，AUDIO_PLAN 已核）。`bevy_kira_audio 0.27.1`（2026-10-13，MIT OR Apache-2.0，★477，最近提交 2026-10-13，MSRV 1.96，下载 593,547/近期 64,099）依赖 `kira 0.12.1`；其 Cargo.toml 实测 `default = ["ogg", "spatial"]`，另有 `flac`/`mp3`/`wav`/`settings_loader`（`ron 0.12` + `serde`）；README 原文：“the Bevy feature `audio` is enabled by default and not compatible with this plugin. Make sure to not have the `audio` feature enabled”。`kira 0.12.6`（2026-10-28，MIT OR Apache-2.0，★1085，最近提交 2026-10-28）。`rodio 0.23.0`（2026-10-11，MIT OR Apache-2.0）；`cpal 0.18.2`（2026-08-16，Apache-2.0）；`oddio 0.7.4`（2023-10-15 后停更，不采用）。
- **对 `AUDIO_PLAN.md` 的两点补充**：① `bevy_kira_audio` 的 `spatial` 默认开启会拉入 `bevy_curve`/`bevy_math`/`bevy_transform`——若空间化由本项目自己做（距离衰减/声像），可 `default-features = false` 并只选 `ogg`、`wav`、`flac`、`settings_loader`，减少依赖（`[推断]`，以 I5 实测为准）；② `bevy_audio` 的默认 `vorbis` 解码器与 `rodio 0.22` 版本随 Bevy 升级变化，若选备选方案必须锁 `=0.20.1`。
- **可直接引用的 CC0 / OFL 兼容资产来源（供 `AUDIO_PLAN.md` §6/§10 与 `ART_CONTENT_PIPELINE_PLAN.md` 引用；2026-12-17 访问）**：
  - **Kenney**（https://kenney.nl/support）：官方 FAQ 明确素材为 **CC0 / public domain**，允许商用、无需署名（欢迎 credit/放 badge）；唯一限制：不要使用站点 header 的 Kenney logo。适合 UI 音效、脚步、点击、卡牌/骰子类音效原型。
  - **Freesound**（https://freesound.org/help/faq/）：逐条许可——**CC0** 可商用可再分发（不可声称原作者）；**CC-BY** 可商用须署名（标题/作者/链接/许可）；**CC-BY-NC** 不可商用（商业游戏禁用）；旧上传可能仍是 **Sampling+**（类似 BY-NC），逐条核对；建议下载后登记 Freesound ID + 作者 + 许可 + 下载日期到 `assets/audio/SOURCES.csv`。
  - **OpenGameArt**（opengameart.org）：逐条为 CC0 / OGA-BY 3.0+ / CC-BY 4.0 / CC-BY-SA/GPL（后两者禁入）；`[待验证]` 以 AUDIO_PLAN §6 的已抓取页面为准（本次未另抓）。
  - **itch.io 素材包 / jsfxr / sfxr**：逐包核对许可；`jsfxr`/`sfxr` 合成产物视为原创（自录自建）；`[待验证]`。
  - **OFL 字体**（用于 UI/中文文本，对应 [X-RA] §6.4）：Google Fonts（Noto Sans SC/Noto Serif SC 等 OFL 1.1）、霞鹜文楷 LXGW WenKai（OFL 1.1）、思源黑体/宋体（Source Han，OFL 1.1）；随包附 OFL 文本，保留字体名（OFL 保留字体名条款）`[待验证]` 具体字体条款。
  - 与 `AUDIO_PLAN.md` 的既有不变量一致：CC-BY-SA/GPL/CC-BY-NC/自定义不明条款禁入；AI 音频仅草稿并登记；`audio.lock.json` 与 `--audio-null` 可断言事件 JSONL 进 CI；**音频资产与 `audio_hash` 不进 `world_hash`/回放**。

---

## 8. CI / 工程

> 目标：在不写 C 盘（本机）与 14 GB SSD（GitHub Windows runner）约束下，把 `IMPLEMENTATION_PHASE_PLAN.md` 的质量门（`cargo fmt --check`、`clippy -D warnings`、`cargo test`、基准、确定性、截图、内容校验）落到可执行的工作流。所有 Action 版本以 2026-12-17 抓取为准。

### 8.1 GitHub Actions 组件（版本/用法/注意）

| Action / 工具 | 2026-12-17 状态（`[实证]`） | 用法要点 | 风险/注意 |
|---|---|---|---|
| `dtolnay/rust-toolchain` 或 `actions-rust-lang/setup-rust-toolchain` | `dtolnay/rust-toolchain` ★1618，最近提交 2026-12-10 | 按 `rust-toolchain.toml`（1.100.1）安装；若用 `dtolnay/rust-toolchain@stable` 则绕过了钉版本，**不推荐**；应 `uses: dtolnay/rust-toolchain@master` + `with: toolchain: 1.100.1` 或直接 `shell: rustup show` 让其读文件 `[待验证]` | 必须**在缓存之前**安装 toolchain（rust-cache 的 key 用 rustc 版本） |
| `Swatinem/rust-cache@v2` | README 示例 `@v2`；默认 `prefix-key: "v0-rust"`；★1994，最近提交 2026-12-17 | 输入：`prefix-key`、`shared-key`、`key`、`workspaces`、`cache-on-failure`、`cache-all-crates`、`save-if`（示例 `${{ github.ref == 'refs/heads/master' }}`）；自动缓存 cargo registry + target 子集 | Windows 14 GB 盘：缓存恢复 + 新构建可能撑爆；设 `CARGO_TARGET_DIR` 并在 job 末尾清理不需要的 profile；PR 不保存缓存（`save-if` 仅 main） |
| `taiki-e/install-action@v2` | README 示例 `@v2`；`checksum` 默认 `true`（强烈不建议关闭）；`fallback` 默认 `cargo-binstall`；★566，最近提交 2026-12-16 | 例：`with: tool: cargo-nextest@0.9.154`、`cargo-llvm-cov@0.9.4`、`cargo-mutants@27.1.0`、`cargo-deny@0.22.3`、`cargo-audit@0.23.0`、`cargo-machete@0.10.1`、`cargo-semver-checks@0.52.0`（具体支持列表以 README "Supported tools" 为准）；可 `@tool` 简写（不钉版本） | 钉版本，避免“今天能跑明天挂”；无预编译二进制的工具会 fallback 到 `cargo-binstall`/`cargo-install`（慢） |
| `actions/upload-artifact@v4`（或更新） | README 顶部提示从 v3 升级到 v4；★4281，最近提交 2026-10-07 | `if-no-files-found: error`（截图/基准/基准基线缺失必须红）；`retention-days`（失败工件 7 天、基线 90 天等）；`compression-level: 0`（PNG/已压缩二进制/大型 JSONL）或默认 6（文本）；`overwrite: true`（同名重传）；输出 `artifact-id` | v3 已退役；工件名唯一（含矩阵维度）；私有仓库注意存储配额 |
| `actions/cache` | `@v4` `[待验证]` 当前主版本；`pages/actions_cache_README.md` 抓到 | 若不用 rust-cache 可手动缓存 `~/.cargo/registry`；用了 rust-cache 就不要重复缓存同一目录 | 两个缓存 Action 的 key 冲突/失效 |
| `actions/checkout` | README 示例 `@v6`（见 rust-cache README） | `fetch-depth: 0` 仅在需要 `git diff`（`cargo mutants --in-diff`、semver baseline）时使用；否则默认浅克隆即可 | 浅克隆导致 `--in-diff` 找不到 base |
| GitHub 托管 runner | 公共仓库：ubuntu/windows 均 **4 CPU / 16 GB RAM / 14 GB SSD / x64**；Windows 以管理员运行且 UAC 关闭（Docs，2026-12-17） | 提交级：`ubuntu-latest` 为主，`windows-latest` 跑编译/测试/截图子集；夜间：ubuntu 跑 fuzz/gungraun/mutants | Windows 14 GB 磁盘是主要瓶颈；私有仓库计费倍率 `[待验证]` |

### 8.2 推荐工作流矩阵（提交级 ≤10 分钟内，夜间 ≤4 小时，对应 `DEMO_VALIDATION_PLAN.md` §1.3）

| Job | Runner | 触发 | 命令（要点） | 失败处理 |
|---|---|---|---|---|
| `fmt-clippy` | ubuntu | push/PR | `cargo fmt --all --check`；`cargo clippy --workspace --all-targets --all-features -D warnings`（注意 `all-features` 含 `dev_panel`/`bevy_ci_testing`，需确认它们可编译 `[待验证]`；可拆成 `--features dev_panel`） | 阻断 ≤2 min |
| `test-ubuntu` | ubuntu | push/PR | `cargo nextest run --workspace --profile ci`（+ `cargo test --doc` 可选）；`INSTA_UPDATE=no`，`cargo insta test --unreferenced=reject`（若安装 cargo-insta） | 阻断 ≤5 min |
| `test-windows` | windows | push/PR | 同上（`--no-fail-fast`）；不跑 doctest/截图可选 | 阻断 |
| `content-validate` | ubuntu | push/PR | `wb_headless validate-content --content C0 --lint`；RON 解析/校验错误快照 | 阻断 ≤30 s |
| `determinism-fast` | ubuntu | push/PR | `wb_headless replay --seed 3271 --ticks 2000 --compare-threads 1,8`；`--seed 135 --ticks 2000 --compare-batch 1,2,5`；双实例逐 tick 200 tick；`--compare-step-callback` | 阻断 ≤3 min |
| `bench-smoke` | ubuntu（或 windows） | push/PR | `wb_headless bench --profile small --ticks 2000 --json bench.json` + 报告字段校验（`scripts/ci/check_bench_report.*`） | 退化 >10% 阻断（对同一 runner 历史基线；无基线时只存工件） |
| `screenshots-subset` | windows（或 ubuntu 软渲染 `[待验证]`） | push/PR | `wb_app --screenshot --set subset`（6 张）；逐像素对比 + 摘要 insta 快照；上传 expected/actual/diff | 阻断并附对比图 ≤2 min |
| `ci-gates` | ubuntu | push/PR | `cargo deny check`；`cargo audit`；`cargo machete`；`cargo tree` 禁止边检查（GATE-02）；`cargo fmt/clippy` 结果已在前面 | 阻断 ≤1 min |
| `nightly-fuzz` | ubuntu | schedule | `cargo +nightly fuzz run ron_parse -- -max_total_time=300`（其余目标同）；种子语料回归作为普通单测在 PR 已跑 | 通报；失败样本 `tmin` 后入回归夹具 |
| `nightly-proptest-big` | ubuntu | schedule | `PROPTEST_CASES=1024` 或按 crate 的大样本；全量 T3/T4 矩阵 | 通报；发布前必须绿 |
| `nightly-mutants` | ubuntu | schedule | `cargo mutants --in-place -vV --in-diff origin/main`（或全量、按 crate 分批）；上传 `mutants.out` | 通报（不阻断 PR） |
| `nightly-gungraun` | ubuntu | schedule | `apt-get install valgrind`；`cargo gungraun ...` 与基线比指令数 | 通报 |
| `nightly-screenshots-full` | windows/ubuntu | schedule | 72 张全矩阵（3 时段 × 多缩放 × 多视口/画质档/种子 65537）；跨平台报告（L2） | 通报；发布前须复盘 |
| `nightly-save-migrate` | ubuntu | schedule | 旧版本存档迁移夹具（insta 快照）+ 迁移往返 proptest + 回放兼容；`cargo llvm-cov --nextest` 产报告，人工看“整块未测” | 通报 |
| `release-semver` | ubuntu | 发布 tag | `cargo semver-checks`（仅对对外发布 crate）；`cargo llvm-lines`/`cargo bloat` 报告 | 阻断发布（semver）|

**YAML 骨架（要点版，供 I0 `impl-I0-ci` 任务参考；占位以实际 crate 名为准）**：

```yaml
name: ci
on:
  push: { branches: [main] }
  pull_request:
  schedule: [{ cron: "0 18 * * *" }]   # UTC 18:00 = 北京 02:00
concurrency: { group: ci-${{ github.ref }}, cancel-in-progress: true }
env:
  CARGO_TERM_COLOR: always
  INSTA_UPDATE: "no"
  RUST_BACKTRACE: "1"
jobs:
  test:
    strategy:
      fail-fast: false
      matrix:
        os: [ubuntu-latest, windows-latest]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v6
      - uses: dtolnay/rust-toolchain@master
        with: { toolchain: "1.100.1", components: "rustfmt, clippy" }
      - uses: Swatinem/rust-cache@v2
        with: { prefix-key: "v0-rust", save-if: "${{ github.ref == 'refs/heads/main' }}" }
      - uses: taiki-e/install-action@v2
        with: { tool: cargo-nextest@0.9.154 }
      - run: cargo fmt --all --check
      - run: cargo clippy --workspace --all-targets -D warnings
      - run: cargo nextest run --workspace --no-fail-fast
      - name: determinism fast
        if: matrix.os == 'ubuntu-latest'
        run: |
          cargo run --release -p wb_headless -- replay --verify --seed 3271 --ticks 2000 --compare-threads 1,8
          cargo run --release -p wb_headless -- replay --verify --seed 135 --ticks 2000 --compare-batch 1,2,5
      - name: content validate
        run: cargo run --release -p wb_headless -- validate-content --content C0 --lint
      - uses: actions/upload-artifact@v4
        if: failure()
        with:
          name: fail-${{ matrix.os }}-${{ github.run_attempt }}
          path: |
            target/nextest/ci/junit.xml
            artifacts/fail/
          if-no-files-found: warn
          retention-days: 7
```

> 注：`cargo clippy --all-features` 可能启用 `dev_panel`/`bevy_ci_testing` 等重依赖；I0 可先 `--workspace --all-targets`（默认 features），另设一个 `clippy-dev` job 编译 `--features dev_panel` 防 rot。截图/基准 job 在独立 workflow 文件（`screenshots.yml`）中，避免拖慢主 CI。

### 8.3 依赖治理与版本策略

**事实（`[实证]`）**：
- `cargo-deny 0.22.3`（2026-12-03，MIT OR Apache-2.0，EmbarkStudios/cargo-deny，★2535，最近提交 2026-12-08，MSRV 1.95（crates 元数据）/README 徽章写 1.88，按 1.95 处理）：“Cargo plugin for linting your dependencies”；`cargo deny init && cargo deny check`；四类检查 advisories / bans / licenses / sources；SPDX 3.25.0；官方 GitHub Action `EmbarkStudios/cargo-deny-action`。
- `cargo-audit 0.23.0`（2026-11-10，Apache-2.0 OR MIT，rustsec/rustsec，★2018，最近提交 2026-12-16，MSRV 1.88）：审计 `Cargo.lock` 的 RustSec 漏洞；对不可信项目用 `--file <Cargo.lock>` 且从项目外运行。
- `cargo-machete 0.10.1`（2026-11-16，MIT，bnjbvr/cargo-machete，★1427，最近提交 2026-12-16）：未使用依赖；稳定工具链可运行；误报用 `[workspace.metadata.cargo-machete] ignored = [...]` 或 `renamed` 表；支持 JSON。
- `cargo-udeps 0.1.61`（2026-04-29，MIT OR Apache-2.0，est31/cargo-udeps，★2158，最近提交 2026-10-22）：README 明示“needs Rust nightly to actually run”；可选夜间。
- `cargo-semver-checks 0.52.0`（2026-12-02，Apache-2.0 OR MIT，obi1kenobi/cargo-semver-checks，★1714，最近提交 2026-12-16，MSRV 1.93）：基于 rustdoc JSON；每个版本至少支持发布时的 stable+beta；不需要发布到 crates.io（可指定 baseline）；Action `obi1kenobi/cargo-semver-checks-action@v2`。
- `cargo-llvm-cov 0.9.4`（2026-12-06，Apache-2.0 OR MIT，taiki-e/cargo-llvm-cov，★1514，最近提交 2026-12-10，MSRV 1.87）：支持 `cargo test`/`cargo nextest`；输出 html/lcov/cobertura/json。
- `sccache 0.21.0`（2026-12-04，Apache-2.0，mozilla/sccache，MSRV 1.91）；`bacon 3.27.0`（2026-12-12，AGPL-3.0，本地后台检查）；`cargo-hack 0.6.48`（2026-12-09，Apache-2.0 OR MIT，feature powerset 测试）。

**建议（DT-43/DT-44/DT-45/DT-46）**：
1. `deny.toml` 白名单（与 [X-SF] 及本文实测许可证对齐）：`MIT`、`Apache-2.0`、`Apache-2.0 WITH LLVM-exception`、`BSD-3-Clause`、`BSD-2-Clause`、`ISC`、`Zlib`、`CC0-1.0`、`Unlicense`、`NCSA`（`libfuzzer-sys`）、`BSL-1.0`（`xxhash-rust`，如采用）；禁用 `AGPL-3.0`（`dssim`）、`CDDL-1.0`（`inferno`，仅在被 dev 依赖拉入时评估）、`CC-BY-NC-*`、`GPL-*`；`bans` 里可禁 `bevy_ggrs`/`bevy_replicon`/`lightyear`/`wasmtime`/`wasmi`/`extism` 等“禁止进入内核依赖图”的 crate（配合 GATE-02/13 的 `cargo tree` 检查），`deny.toml` 的 `bans` 与 `cargo tree` 脚本互为备份。
2. `cargo-audit` 与 `cargo-deny advisories` 二选一或都跑（都很快）；advisory 数据库需联网（CI 环境有网）。
3. `cargo-machete` 作为提交级门禁（快），`cargo-udeps` 仅夜间（nightly 安装成本）。
4. `cargo-semver-checks` 只在发布对外 crate 时阻断；内部 workspace 的 crate 为 0.x 且未发布，semver 规则不适用，可跳过。
5. `cargo-llvm-cov` 不设百分比阈值，只产出报告并人工发现“整块没测的模块”（与 `DEMO_VALIDATION_PLAN.md` §1.1 一致）；`--nextest` 集成可减半耗时。

### 8.4 Windows runner 的工程注意事项

1. **磁盘 14 GB**：`target/` 在 Windows 上动辄 5–10 GB（尤其 Bevy 的全量编译 + 多 profile）。措施：只构建需要的 profile（CI 用 `--release` 做 headless 冒烟，debug 只跑 `cargo nextest`）；`CARGO_PROFILE_DEV_DEBUG=0`（或 `CARGO_PROFILE_TEST_DEBUG=0` / `line-tables-only`）降低 PDB 体积；`cargo clean` 不需要的包；单 job 只跑一类任务；`Swatinem/rust-cache` 会压缩缓存并设上限（默认会清理旧缓存，具体上限 `[待验证]`）；在 job 末尾 `df -h`/`Get-PSDrive` 打印剩余空间便于排查。
2. **换行与权限位**：仓库加 `.gitattributes`（`* text=auto`，`*.snap text eol=lf`、`*.ron text eol=lf`、`*.json text eol=lf`、`*.png binary`、`*.bin binary`），避免 Windows checkout 把 golden 文件改成 CRLF 导致逐字节比较失败；脚本用 LF。
3. **路径长度**：Windows 默认 260 字符限制；`E:\新worldbox项目调查\...` 本机路径含中文与长目录名；`game` 仓库建议用短路径或在 CI 用 `C:\a\<repo>`（GitHub 默认短路径）；Rust target 路径保持短。
4. **Defender / 杀软**：Windows runner 上实时扫描会显著拖慢 `rustc`/`cargo`（[推断]，CI 环境无法改 Defender 设置；本地开发机可把 `E:\rust\target` 加入排除项）。`sccache` 在 Windows MSVC 上可用本地磁盘缓存，可选。
5. **MSVC 工具链**：`windows-latest` 已带 VS Build Tools；Bevy 在 Windows 上默认 DX12/Vulkan 后端；截图在无 GPU runner 上的软件渲染可用性必须实测（`[待验证]`），不可用则截图子集只跑 ubuntu（lavapipe）或改用自托管机器。
6. **测试临时目录**：`wb_headless` 测试用 `tempfile`/`std::env::temp_dir()` 下的唯一目录，避免并发测试互踩；Windows 文件删除延迟（句柄未释放）导致清理失败时重试。
7. **超时/膨胀**：给每个 job 设 `timeout-minutes`（测试 20、夜间 job 60–180、fuzz 目标 10）；PR 的 `cargo mutants --in-diff` 设 `timeout-minutes: 30` 防止单变异体超时拖死。

### 8.5 版本与锁定策略（跨文档一致）

- `Cargo.toml`：所有直接依赖用精确版本或 `=x.y.z` 锁（Bevy 子系统 `=0.20.1`；`ron = "=0.12.3"`）；`Cargo.lock` 入仓；renovate/dependabot 的升级 PR 必须跑完整 CI + 截图回归 + `cargo deny`（[X-RA] §1.3 同建议）。
- `rust-toolchain.toml`：`channel = "1.100.1"`，`components = ["rustfmt", "clippy"]`；夜间 job 另用 `nightly-YYYY-MM-DD` 钉日期（fuzz/udeps）。
- 工具二进制（nextest/mutants/llvm-cov/deny/audit/machete/gungraun）在 CI 中钉版本（`taiki-e/install-action` 的 `tool: name@x.y.z`），版本变更走单独 PR 并记录原因。
- 禁止：在发布构建启用 `dev`/`dev_panel`/`file_watcher`；在内核 crate 的 `[dependencies]` 出现任何测试/基准/渲染/网络/WASM crate；`cargo tree` 检查（GATE-02）与 `deny.toml` bans 双保险。

---

## 9. 与 I1–I6 的实现映射与可采纳清单

### 9.1 里程碑 × 工具 × 门禁命令

> 里程碑定义见 `IMPLEMENTATION_PHASE_PLAN.md` §二（I0 脚手架、I1 内核基础件、I2 内容与数据、I3 模拟循环与 AI、I4 存档/回放/无头、I5 渲染/表现层、I6 内容与玩法闭环）。下表把本文工具落到每个里程碑的**首个可执行动作**与**完成判据**。

| 里程碑 | 工具/机制（新增或确认） | 首个动作（任务书可拆） | 完成判据（CI 可判定） |
|---|---|---|---|
| **I0 脚手架** | `rust-toolchain.toml`(1.100.1)；`cargo-nextest 0.9.154`；`insta 1.49.0`；`cargo-deny 0.22.3`；`cargo-audit 0.23.0`；`cargo-machete 0.10.1`；`Swatinem/rust-cache@v2`；`taiki-e/install-action@v2`；`actions/upload-artifact@v4+`；`.gitattributes`（LF/二进制）；`deny.toml`；`.config/nextest.toml`（profile ci） | `impl-I0-scaffold` 增补：workspace 级 `[workspace.dependencies]`（dev：proptest/insta/criterion/divan/rand_pcg/rstest/assert_cmd/trybuild；不把 nextest 当依赖）；`impl-I0-ci`：`.github/workflows/ci.yml` + `screenshots.yml` + `deny.toml` + `scripts/ci/check_bench_report.*`；`impl-I0-testkit`：`tests/common` 夹具（固定种子、临时目录、`INSTA_UPDATE=no`） | CI 绿：fmt/clippy/nextest（空测试通过）/deny/audit/machete；`cargo tree` 禁止边脚本就位（GATE-02 骨架）；`deny.toml` 白名单含 `BSL-1.0`/`CC0-1.0`/`NCSA`/`Apache-2.0 WITH LLVM-exception`，bans 含 `bevy_ggrs`/`wasmi`/`wasmtime`/`extism`/`turmoil`/`madsim` |
| **I1 内核基础件** | `proptest 1.12.0`（+state-machine 0.9.0）；`insta`；`criterion 0.8.2` + `divan 0.1.21`；自研 `Counting` allocator；`memory-stats 1.2.0`（可选依赖）；dev 对拍 `rand_pcg 0.10.3`/`rand_chacha 0.10.0`；`blake3 1.8.9`；`twox-hash 2.1.5` 或 `xxhash-rust 0.8.21`；`loom 0.7.3`（cfg(loom)）；`rstest 0.29.1`/`pretty_assertions 1.4.1` | `wb_core`：RNG 参考向量测试（SplitMix64/PCG32 对 rand_pcg 快照）、`derive_seed`/`stream()` 属性测试、Q12 定点往返/边界、哈希聚合稳定性快照（`world_hash` 空世界金值）；`wb_world`：`Table`/世代槽位 proptest vs `BTreeMap`、`TerrainBase` 16B/偏移编译期断言（GATE-01）；`wb_*` `benches/`（divan 模板）；Counting allocator 测试（`alloc_per_step` 字段可读） | `cargo nextest run -p wb_core -p wb_world` 绿；`PROPTEST_CASES=64` 提交级；`alloc_per_step.p95==0` 的测试夹具可用；criterion 基线文件入库（`benches/baseline`）；哈希/快照金值有 insta 快照（含 `INSTA_UPDATE=no` 验证） |
| **I2 内容与数据** | `ron =0.12.3`；`serde_ignored 0.1.14`；`serde_path_to_error 0.1.20`；`schemars 1.2.3`（可选）；`jsonschema 0.66.1`（JSON 侧）；`cargo-fuzz 0.13.2`（解析器目标）；`arbitrary 1.5.0`；`trybuild 1.0.128`（可选） | `wb_data`：升级 RON 0.12.3 + `Options` 扩展统一（`implicit_some`）；`deserialize` 包 `serde_path_to_error`；`serde_ignored` 收集未读键进 `validate()`（错误/警告分级）；错误报告 `insta` 快照（文件+条目+字段路径）；fuzz 目标 `ron_parse_validate`（种子语料入仓）；`validate-content --lint` 输出 JSON schema 校验（如提供 `schema/*.json`） | `validate-content --content C0 --lint` 全绿；fuzz 种子语料回归通过（PR）；`ron::from_str` 裸调用清零检查（代码审查/脚本）；500 生物/5000 规则基准与原型对照（无回归） |
| **I3 模拟循环与 AI** | 自研双世界 synctest（`wb_headless replay --synctest`）；`proptest` 状态机；`loom`（仅自研并发原语，可选）；`puffin`（可选 `--profile-frame`） | `wb_sim`：8 阶段调度 + `OrderKey` 全序 proptest（全序/无并列）；命令队列随机 `seq/tick` 交错 proptest；双实例逐 tick `world_hash` 对照（D1/D2/D3/D5/D9）；每阶段 checksum；T8 故障注入表（借鉴 turmoil 模式）`fault --all`；`wb_path`：A* vs Dijkstra、流场 vs Dijkstra 对拍 proptest；桶重建基准（divan/criterion） | `replay --synctest` 在 1T/8T、batch 1/2/5、step-callback 下哈希一致（GATE-03 激活）；`fault --all` 全部“必须检出”；`PathQueue` 冒烟（P95 指标字段可读） |
| **I4 存档/回放/无头** | 自研 NWRP + `wb_headless replay --verify/--diff/--dump-at`；`blake3` 全量 + `crc32fast` 段校验 + XXH3 轻量；`insta`（存档头/段布局/迁移快照）；`proptest`（迁移往返）；`cargo-fuzz` 存档解析；`assert_cmd 2.2.2` + `predicates 3.1.4`（CLI 测试）；`tickwise` 模式；`memory-stats 1.2.0`（`peak_mib`） | `wb_save`：TOC 分段 + `file_hash` + 迁移链 + 旧档夹具 `tests/fixtures/v*/`；`wb_headless`：`replay --verify/--diff/--dump-at`、`scenario`、`bench --json`、`validate-content`、`fault/chaos`；fuzz 目标 `save_parse`/`replay_header_parse`；CLI `assert_cmd` 测试（退出码 0/1/2） | 存档往返一致（GATE-05 激活）；回放逐字节一致（GATE-15 激活）；8 类损坏注入全部拒绝且不覆盖原档；`replay --diff` 对“人为注入分歧”给出首个分歧 tick/阶段/字段；`bench.json` 字段齐全（§8 报告 schema 校验） |
| **I5 渲染/表现层** | Bevy `=0.20.1`（`default-features=false`，去 `audio`，无 `dev`）；`bevy_ci_testing` feature；`Screenshot`/`save_to_disk` 或自研离屏读回；`image 0.25.10`/`png 0.18.1`（像素 diff）；`dify 0.8.0`（诊断，可选）；`bevy_egui 0.43.2` + `bevy-inspector-egui 0.38.0` + `puffin_egui 0.30.0`（`dev_panel` feature）；`file_watcher`（仅 dev）；`texture_packer 0.30.0`/`guillotiere 0.7.0`（离线打包）；`samply 0.13.1`（开发剖析） | `wb_app`：`fn build_app(plugins) -> App` + `--screenshot --set subset|full --out <dir>` 固定参数驱动；`bevy_ci_testing` RON 配置（`ci_testing_config.ron`）用于冒烟；`tests/screenshots.rs`（harness=false 或 libtest-mimic）；`dev_panel` feature；截图 diff 工具（`scripts/ci/img_diff` 或 `wb_app --img-diff`）；`assets.lock.json`/图集清单哈希检查 | 截图子集 6 张逐像素一致（GATE-12 激活）且 `manifest.json` 字段齐全；像素断言（吸附/无渗色/步态相位/静止帧不变）通过；`dev_panel` 不进入 release 二进制（`cargo tree` 检查）；`--screenshot` 在 CI 无 GPU 环境可跑（或明确限定 runner） |
| **I6 内容与玩法闭环** | 全量：`replay --verify` 长跑、全量截图矩阵 72 张、V1–V6 Demo、`cargo-llvm-cov` 报告、`cargo-mutants` 夜间、`gungraun` 指令计数（Linux）、`cargo-fuzz` 夜间、`cargo-semver-checks`（对外 crate） | 把 `DEMO_VALIDATION_PLAN.md` §2 V1–V6、§3 用例、§4 D1–D9 全部映射到 `wb_headless` 场景与 CI job；积累 1000 年/400,000 tick 长跑基线；每周一次 mutants/fuzz/全矩阵截图 | M0–M6 门禁全部激活（`CONTRACTS-R0.md` §4.6 GATE-01…GATE-15）；夜间全绿；发布前 tag 跑 release 流程（semver + 全量回放 + 全量截图） |

### 9.2 可采纳清单 DT-01 … DT-50

> 列含义：**编号**｜**工具/机制**｜**机制要点**｜**落地章**｜**责任里程碑**｜**许可证**｜**风险/备注**。章号指蓝图 7 分册中的章节（14=测试与验证、12=确定性存档与重放、13=性能工程与基准、10=渲染与像素美术、02=技术栈与架构、20=内容与规则 DSL、23=Mod 与脚本、25=美术素材管线、26=Demo 与验证用例集；以 R1 定稿为准）。

| 编号 | 工具/机制 | 机制要点 | 落地章 | 里程碑 | 许可证 | 风险/备注 |
|---|---|---|---|---|---|---|
| DT-01 | `cargo-nextest 0.9.154` | 并行 + 进程隔离 + 过滤集 + JUnit（`--profile ci`）；`cargo test` 保留兜底 | 14、02 | I0 | Apache-2.0 OR MIT | `harness=false` 需 nextest 接口（`libtest-mimic`）；doctest 需另跑（`[待验证]`） |
| DT-02 | `insta 1.49.0` + `cargo-insta 1.49.0` | `.snap` 快照 + `INSTA_UPDATE=no` + `cargo insta test --unreferenced=reject`；`.snap.new` 不入仓 | 14、12、20 | I0 | Apache-2.0 | 不 snapshot 时间/路径噪声；只对文本/摘要 JSON |
| DT-03 | `proptest 1.12.0`（+`proptest-derive 0.9.0`） | 属性 + shrink；提交小样本、夜间大样本；`proptest-regressions/` 入仓 | 14、12、09 | I1 | MIT OR Apache-2.0 | 运行时长；策略必须避免无限收缩 |
| DT-04 | `proptest-state-machine 0.9.0` | 操作序列 + 不变量：`Table`、存档迁移、命令队列交错 | 14、12 | I1、I4 | MIT OR Apache-2.0 | 需写 reference model；学习成本 |
| DT-05 | `cargo-fuzz 0.13.2` + `libfuzzer-sys 0.4.13` + `arbitrary 1.5.0` | 解析器/迁移器 fuzz（RON、存档 TOC、回放头）；`tmin/cmin` 最小化 | 14、12、20 | I2、I4（夜间 ubuntu） | MIT OR Apache-2.0 + NCSA | **Windows 不支持**（README 实证）；需 nightly；语料体积控制 |
| DT-06 | fuzz 语料治理 | 最小种子语料回归进 PR 单测；崩溃样本 `tmin` 后入 `tests/fixtures/fuzz/` | 14 | I2、I4 | — | 语料腐化/重复；每目标 `timeout-minutes: 10` |
| DT-07 | `cargo-mutants 27.1.0` | PR `--in-diff` 增量 + 夜间全量（`--in-place -vV`）；GitHub annotations；上传 `mutants.out` | 14 | I1 后夜间 | MIT | 慢、需超时；仅内核 crate；不作硬数字门禁 |
| DT-08 | 不采用 `quickcheck` / `afl` / `honggfuzz` | proptest 已覆盖；cargo-fuzz 足够 | 14 | — | — | 减少依赖面 |
| DT-09 | `turmoil 0.7.2` **模式移植**（不依赖） | 单线程确定性世界 + 种子化故障（延迟/丢包/分区/崩溃/撕裂写）+ `hold/release` 检视在途消息 | 14、12 | I4（`wb_headless fault/chaos`） | MIT（只参考） | 绑定 tokio；不引入异步运行时；模式自研 |
| DT-10 | 不采用 `madsim 0.2.34` | `--cfg madsim` 全局替换 tokio/tonic 依赖图 | 14 | — | Apache-2.0 | 侵入大、无 tokio 主路径；只引思路 |
| DT-11 | `loom 0.7.3`（`cfg(loom)` 条件依赖） | 穷举并发交错；仅自研小同步原语（≤百行） | 14、13 | I3 可选夜间 | MIT | 不支持 `SeqCst` 访存/load buffering；**不能**用于 rayon 并行段 |
| DT-12 | `shuttle 0.9.12`（备选） | 随机化并发测试（PCT），可扩展更大用例 | 14 | 可选夜间 | Apache-2.0 | 非 sound；不与 loom 并用；不进提交级 |
| DT-13 | 自研确定性测试模式（SyncTest 式） | 双 `World` 逐 tick 对照 + 8 阶段 checksum + 每 200 tick 全 `world_hash` + D1–D9 | 12、14 | I3、I4 | 自研 | 覆盖不足会漏（配 DT-15 陷阱清单）；性能开销需预算 |
| DT-14 | `tickwise 0.2.2` **模式借鉴**（不依赖） | 两遍法：轻哈希每 tick → `compare` 首分歧 tick → 重放 dump → 字段级 `diff`（Structural/Exact/SubEpsilonFloat）；dump_interval；退出码 0/1/2 | 12、14、26 | I4 | MIT OR Apache-2.0（只参考） | pre-1.0、下载 109；只移植设计 |
| DT-15 | GGRS 0.13.0 / bevy_ggrs 0.22.0 **规范借鉴** | `SyncTest`（重演 K 帧 + checksum 注册 + `SyncTestMismatch`）、`DesyncDetection::On{interval}`、8 条 rollback 陷阱→本项目检查表 | 12、14 | I3 | MIT OR Apache-2.0（只参考） | bevy_ggrs 0.22 只到 Bevy 0.19（0.20 需 main）；不引入 |
| DT-16 | 不采用 `backroll`/`naia`/`bevy_replicon`/`lightyear`/`bevy_save` | 联机复制/回滚/保存框架；仅借鉴“协议哈希不匹配拒载”等 | 12、26 | — | ISC / MIT-Apache | 不在 I1–I6 范围；依赖重、版本绑 Bevy |
| DT-17 | 哈希三段式：`blake3 1.8.9` + XXH3（`twox-hash 2.1.5` MIT 或 `xxhash-rust 0.8.21` BSL-1.0）+ `crc32fast 1.5.6` | 全文件/段 blake3；每 tick 轻哈希；段 CRC32；轻哈希不用于防篡改 | 12、13 | I1、I4 | CC0/Apache；MIT 或 BSL-1.0；MIT/Apache | 轻哈希必须固定顺序、无指针/无随机种子；选 BSL-1.0 需 deny 白名单 |
| DT-18 | 淘汰 FNV-1a（`fnv 1.0.7`） | 2020 后未发版；原型实测 5.52 ms/5.6 MB 占编码 80%；雪崩弱、抗碰撞弱 | 12 | I1 | Apache-2.0 / MIT | 禁止用于 `file_hash`/段哈希/`world_hash` 聚合；哈希表内部可另用固定种子 `rustc-hash`/`foldhash` |
| DT-19 | RNG：自研 SplitMix64/PCG32 + dev 对拍 `rand_pcg 0.10.3`/`rand_chacha 0.10.0`/`rand_xoshiro 0.8.2`；视图可用 `bevy_rand 0.16.0` | 参考向量 + 同键同值属性；`SaltTag` 隔离系统/视图/音频 | 12、14 | I1 | MIT OR Apache-2.0 | 禁 `StdRng`/`SmallRng`/`thread_rng`/`getrandom` 进内核；rand 0.9/0.10 有 value-breaking |
| DT-20 | 内存：自研 `Counting` allocator（门禁）+ `memory-stats 1.2.0`（报告 `peak_mib`，Windows=Working Set）+ `dhat 0.3.3`（夜间剖析） | `alloc_per_step.p95==0`；RSS 分项；dhat 找热点 | 13、14 | I0、I1 | 自研；MIT/Apache；MIT/Apache | dhat 作者自述实验性，不进 CI 门禁；dhat 与 Counting 不同时启用 |
| DT-21 | `criterion 0.8.2`（正式）+ `divan 0.1.21`（迭代） | criterion 基线/HTML；divan `bench_local`/`with_inputs` 快筛；不混口径 | 13 | I1 | Apache-2.0 OR MIT；MIT OR Apache-2.0 | CI runner 噪声大；divan 不作门禁；基准文件/基线目录入仓 |
| DT-22 | `gungraun 0.20.1` 取代 EOL 的 `iai-callgrind 0.16.2` | Valgrind 指令数/估计周期，机器无关；Linux `x86_64-unknown-linux-gnu`；夜间可选 | 13、14 | 夜间 ubuntu | Apache-2.0 OR MIT | 需 valgrind；仅小函数；更新 DEMO/X-SF 中的旧名 |
| DT-23 | 剖析：`samply 0.13.1`（Windows 首选）+ `puffin 0.20.0`/`puffin_egui 0.30.0`（dev 面板/阶段瀑布）+ `tracy-client 0.19.1`（备选）+ `tracing-chrome 0.7.2` | 采样/帧内/轨迹三类分离；CI 不跑剖析 | 13 | 开发期（I3/I5） | MIT OR Apache-2.0 等 | 不要同时埋 tracing-chrome + tracy + puffin；tracy/flamegraph 平台限制 |
| DT-24 | Bevy 0.20.1 feature 策略 | `default-features=false` 精选；**去 `audio`**；`dev`/`dev_panel`/`file_watcher` 不进 release；`bevy_ci_testing` 独立 feature | 02、10、17 | I5 | MIT OR Apache-2.0 | feature 名随版本变；I5 原型 `cargo tree` 实测锁定 |
| DT-25 | 内置 `bevy_ci_testing`（RON：`fixed_frame_time` + 按帧事件 `Screenshot`/`NamedScreenshot`/`ScreenshotAndExit`/`AppExit`/`Custom`）+ `Screenshot::primary_window()`/`save_to_disk` | 零自研实现固定帧时长 + 命名截图 + 退出；`Custom(String)` 驱动场景 | 10、14 | I5 | MIT OR Apache-2.0 | 仅整窗截图；输出 `./screenshot-*.png`；需额外等待资产/管线就绪帧 |
| DT-26 | 截图三层：像素级严格（自研 `image`/`png` diff + 首差异坐标 + diff PNG）+ 摘要 JSON `insta` 快照 + 诊断（`dify 0.8.0` CLI、`image-compare 0.5.0` 库，非阻塞） | B10 逐像素一致；记录尺寸/哈希/bbox；`manifest.json` 记渲染器与软件标记 | 14、26 | I5 | MIT / MIT | 软/硬渲染不可混比；同 runner 同镜像；PNG 工件 `retention-days` 短 |
| DT-27 | 不采用 `dssim 3.5.1`（AGPL-3.0）/`pixelmatch 0.1.0`（2021 停更） | 许可证与维护风险 | 14 | — | — | deny.toml ban AGPL |
| DT-28 | 截图驱动：`harness = false` 测试 + `cargo test --test screenshots`；或 `libtest-mimic` 实现 nextest 接口 | Bevy App 不在 libtest 线程跑；nextest 可运行自定义 harness（需 `--list/--exact`） | 14 | I5 | MIT/Apache（libtest-mimic `[待验证]`） | nextest 接口不完整会导致漏测；CI 两个入口择一并写清 |
| DT-29 | 借鉴 `bevy_headless_test 0.2.0` 模式（不依赖） | 系统歧义检测 + allow-list；确定性时间 1/64 s；`step_n`；消息/状态断言；UI 文本回读 | 14 | I5 | MIT OR Apache-2.0（只参考） | ★1、0.x；自研 ~100 行 |
| DT-30 | 借鉴 `bevy_birdwatch 0.1.0` 与 `bevy_mod_screenshot_test 0.3.0` 模式（不依赖） | 无窗口/离屏相机/同步管线编译；`expected/` 目录 + 任务序列 + `await_assets` + `sleep(n)` + `validate()` | 14、10 | I5 | MIT OR Apache-2.0；Apache-2.0（只参考） | 极新（★0/★1）；只取工作流 |
| DT-31 | 借鉴 `bevy_playtest 0.40.0` 模式（不依赖） | 确定性 bot + oracles（NaN/越界/软锁/panic/日志/不变量）+ 同 seed 指纹重放即确定性检测；`playtest` feature 零发布开销 | 14、26 | I5/I6 | MIT OR Apache-2.0（只参考） | ★2、0.x；用其 oracle 清单完善 §5.3 smoke 守则 |
| DT-32 | `dev_panel`：`bevy_egui 0.43.2` + `bevy-inspector-egui 0.38.0` + `puffin_egui 0.30.0`（+ 内置 `bevy_gizmos`） | 世界/资源检视、帧时间/阶段瀑布、模拟控制（暂停/单步/倍速/`world_hash` 显示） | 11、14 | I5 | MIT；MIT OR Apache-2.0 | 仅 dev feature；增加编译时间；不作为验收证据 |
| DT-33 | 热重载边界（`file_watcher` + `AssetPlugin.watch_for_changes_override`） | 仅视图资产热重载；内容 RON 不热进模拟（重启/重建世界）；测试构建强制关 | 10、13、17 | I5 | MIT OR Apache-2.0 | 防止 `data_hash`/回放漂移；发布关闭 `file_watcher` |
| DT-34 | 不依赖 `bevy_ecs_tilemap 0.20.0`（仅对照） | tile-per-entity 模型对 1024²/2048² 不可行；借鉴 chunk mesh/脏 chunk 更新/GPU 动画/稀疏层 | 10 | I5 | MIT（只参考） | 自研 chunked tile layer + B1/B4 基准 |
| DT-35 | 图集离线打包：`texture_packer 0.30.0`（skyline）或 `guillotiere 0.7.0`（atlas allocator）；不用 `rectangle-pack 0.4.2`（停更） | 离线工具产出 `atlas.png` + 清单（rect/pivot/duration/event）+ 内容哈希入清单；CI 校验清单一致 | 25、10 | I5/R4 | MIT；MIT OR Apache-2.0 | 锁版本；输入排序固定保证确定性；构建期工具不进运行时 |
| DT-36 | 像素相机自研（参考 `bevy_pixcam 0.20.1`/`bevy_smooth_pixel_camera 0.6.0`/`bevy_modern_pixel_camera 0.6.0`；不用停更的 `bevy_pixel_camera 0.13.0`） | 视口缩放 + 像素吸附 + 取整；nearest + 防渗色；像素断言单测（[X-RA] §2.2/§9.7） | 10 | I5 | MIT / MIT-Apache（只参考） | `bevy_pixcam` 0.20.1 的 crates `default_version` 仍为 0.19.1（锁 `=0.20.1` `[待验证]`） |
| DT-37 | `ron = "=0.12.3"` 统一（从原型 0.8.1 升级）；扩展显式配置（`implicit_some` 等）；避免 `#[serde(flatten)]`/untagged 主结构 | 0.9 格式变更/0.11 `SpannedError` 结构/0.12 移除 `Base64Error` 逐条核对；错误含 span 行列 | 02、13、20 | I2 | MIT OR Apache-2.0 | 升级清单；扩展 API 名 `[待验证]`（`ron::Options`） |
| DT-38 | serde 校验栈：`#[serde(deny_unknown_fields)]`（纯结构）+ `serde_ignored 0.1.14`（未读字段审计）+ `serde_path_to_error 0.1.20`（字段路径） | 未知字段/保留字段分级报告；所有反序列化错误带“文件+行列+字段路径” | 20、13 | I2 | MIT OR Apache-2.0 | 二者不混用；flatten 与 deny_unknown_fields 不兼容 |
| DT-39 | `schemars 1.2.3` + `jsonschema 0.66.1` | Rust 类型导出 JSON Schema（文档/编辑器/Mod 作者）；jsonschema 只校验 JSON 侧（scenario/manifest/bench 报告）；`insta` 锁 schema 防漂移 | 14、20 | I2、I4 | MIT / MIT | 不用于 RON 校验；两份 schema 漂移需测试锁 |
| DT-40 | 数据迁移模式：显式 `migrate()` 链 + `schema_version` + `insta` 旧档夹具 + `proptest` 往返；不采用 `valico 4.0.0` | 每步纯函数、幂等、记 `Assumption`；未知版本拒载；`migrate --dry-run` | 12 | I4 | 自研 | `serde(default)` 不当迁移；不可逆字段显式声明 |
| DT-41 | WASM mod 运行时 **deferred**（I-01 裁决 B）；重访选型：`wasmtime` LTS **48.0.11**（月度发布、每 12 版 LTS 支持 24 个月）或 `wasmi 2.0.6`（确定性解释 + fuel + 无 JIT + 审计）；`wit-bindgen 0.64.1`；`extism 1.42.0`（可选）；不用 `wasmer 7.6.0`/`cargo-component 0.21.1` | 重访验收：跨引擎浮点/NaN 确定性、燃料计入 tick 预算与熔断、模块状态入段 20 与 `mod_hash` | 13、23 | 重访触发 | Apache-2.0 WITH LLVM-exception；MIT/Apache-2.0；BSD-3-Clause | 不建 `wb_script`、不公开 ABI；wasmi 2.0.0–2.0.2 曾 yanked 须锁 `=2.0.6` |
| DT-42 | 音频：维持 `bevy_kira_audio 0.27.1`（`kira 0.12`，关闭 Bevy `audio`；可评估关 `spatial` 减少依赖）；`bevy_audio 0.20.1` 仅备选；资产来源 Kenney（CC0）、Freesound（CC0/CC-BY；禁 CC-BY-NC 与 Sampling+）、OpenGameArt/itch（逐条）、jsfxr（原创合成）、OFL 字体（Noto/霞鹜文楷等） | 与 `AUDIO_PLAN.md` 一致：`audio.lock.json`、`--audio-null` JSONL 断言、`audio_hash` 不进 `world_hash`/回放 | 10、25 | I5/I6 | MIT OR Apache-2.0；CC0/OFL | 不在本报告重复清单；音频不参与确定性 |
| DT-43 | CI Action：`Swatinem/rust-cache@v2`（先 toolchain 后 cache；`save-if` 仅 main）+ `taiki-e/install-action@v2`（checksum 开；`tool@version`）+ `actions/upload-artifact@v4+`（`if-no-files-found: error`、`retention-days`、`compression-level`）+ `dtolnay/rust-toolchain` | 版本钉死；工件名含矩阵维度；失败上传 `.snap.new`/JUnit/diff | 14、CI | I0 | MIT/Apache 等（`[待验证]` 各 Action 许可） | Windows 14 GB 盘与缓存体积；v3 已退役 |
| DT-44 | 依赖治理：`cargo-deny 0.22.3`（advisories/bans/licenses/sources；白名单含 BSL-1.0/NCSA/CC0-1.0/Apache-LLVM；ban AGPL/CDDL）+ `cargo-audit 0.23.0` + `cargo-machete 0.10.1`（稳定）+ `cargo-udeps 0.1.61`（仅夜间 nightly） | `deny.toml` 的 bans 与 `cargo tree` 禁止边脚本（GATE-02/13）双保险 | 14、CI | I0 | MIT OR Apache-2.0 / Apache-2.0 OR MIT / MIT | 白名单每个新依赖评审；cargo-deny MSRV 1.95 |
| DT-45 | `cargo-llvm-cov 0.9.4`（`--nextest`；html/lcov/cobertura/json） | 夜间产出报告，人工找“整块未测模块”；不设百分比门槛 | 14 | 夜间 | Apache-2.0 OR MIT | 覆盖率≠测试有效性（与 DT-07 互补） |
| DT-46 | `cargo-semver-checks 0.52.0`（仅对外发布 crate；`--baseline-rev` 等）+ `cargo-hack 0.6.48`（可选 feature 组合） | 发布前检查 API 破坏；rustdoc JSON 绑定 stable 版本 | CI、发布 | 发布前 | Apache-2.0 OR MIT | 内部 0.x crate 不阻断；工具随 Rust 升级更新 |
| DT-47 | 测试辅助：`rstest 0.29.1`（fixture/参数化）+ `assert_cmd 2.2.2` + `predicates 3.1.4`（CLI 退出码/输出）+ `trybuild 1.0.128`（编译失败 UI 测试：如“wb_script 不存在/禁止依赖边”）+ `pretty_assertions 1.4.1` | `wb_headless` 子命令行为测试、禁止项编译期断言、可读 diff | 14 | I0–I4 | MIT OR Apache-2.0 / MIT | 编译时间；trybuild 快照随 rustc 版本可能变（钉 toolchain） |
| DT-48 | Windows runner 约束：4C/16GB/14GB SSD；`.gitattributes`（LF/binary）；短路径；`CARGO_PROFILE_*_DEBUG` 缩减；Defender 排除（本地）；`timeout-minutes` | 主 CI ubuntu、Windows 跑编译+测试+截图子集；fuzz/gungraun 只在 ubuntu | CI | I0 | — | 软件渲染可用性 `[待验证]`；私有仓库计费 `[待验证]` |
| DT-49 | 自研回放/分叉诊断工具链：`wb_headless replay --verify/--synctest/--diff/--dump-at` + `fault/chaos`；失败保留两份存档与复现命令 | 首分歧即停 + 字段级 diff + 退出码 0/1/2 + `manifest.json` | 12、14、26 | I4 | 自研 | 与 DT-13/DT-14 配套；闭区间修复后加回归夹具 |
| DT-50 | 基准口径纪律：`wb_headless bench --json`（端到端、机器相关）/ `criterion`（微基准）/ `gungraun`（指令数，机器无关）三口径分离；CI runner 数字不作 4 ms 预算验收 | 预算数字只在开发机/自托管机产出并登记 EV-P；CI 只做退化检测与报告字段校验 | 13、14 | I1–I4 | — | 混口径是过去项目最常见的“假退化/假达标”来源 |

### 9.3 对现有种子文档的修改建议（供主进程/各 owner 合入）

1. **`DEMO_VALIDATION_PLAN.md`**
   - §1.1 T7 行与 §1.2：`iai-callgrind 0.16.2` → **`gungraun 0.20.1`**（iai-callgrind 已 EOL，docs.rs 原文“does not receive any updates or fixes anymore”；自 0.17.0 起由 gungraun 接续）；补充“仅 Linux/Valgrind”。
   - §1.1/§1.2：把 `cargo-nextest 0.9.154` 从“可选但不作依赖”升为**首选运行器**（CI 用 `cargo nextest run --workspace`，`cargo test` 作兜底；`harness=false` 测试二进制需实现 nextest 接口或用 `cargo test --test`）；补 `cargo-mutants 27.1.0`（夜间/PR 增量）、`cargo-fuzz 0.13.2`（仅 ubuntu nightly）、`dify 0.8.0`/`image-compare 0.5.0`（诊断，非阻塞）。
   - §1.2 快照口径：明确 `INSTA_UPDATE=no` 与 `cargo insta test --unreferenced=reject`；`.snap.new` 不入仓；不要快照时间/路径数字。
   - §1.3 CI 表：新增 `fmt-clippy`（已有）、`ci-gates`（`cargo deny check` + `cargo audit` + `cargo machete` + `cargo tree` 禁止边）、`test-windows`；注明 GitHub 公共仓库 runner 为 4C/16GB/14GB 盘、Windows 磁盘与软件渲染限制；截图 job 注明“同一渲染器/镜像/缩放，否则只作 L2 报告”。
   - §4.3/§8.2：回放头可增 `engine_version`/`mod_hash`（若重访 WASM）；`MetricsReport` 增加 `renderer_adapter`（或并入 `host.renderer`）与 `renderer_software`（已有 `software_renderer`）；`peak_mib` 口径注明“Windows Working Set”。
2. **`CONTRACTS-R0.md`**
   - §3.1 crate 依赖契约：增加 **dev-dependencies 白名单**（proptest/proptest-state-machine/insta/criterion/divan/rand_pcg/rand_chacha/rand_xoshiro/rstest/assert_cmd/predicates/trybuild/pretty_assertions/arbitrary/cargo-fuzz 的 libfuzzer-sys/loom（cfg(loom)）/dhat（可选）/memory-stats）与**禁止进入内核 `[dependencies]` 的 crate 清单**（tokio、turmoil、madsim、shuttle、loom 非 cfg、ggrs、bevy_ggrs、backroll、naia、bevy_replicon、lightyear、bevy*、bevy_egui、bevy-inspector-egui、bevy_kira_audio/kira/rodio、wasmtime、wasmi、extism、wasmer、jsonschema/schemars 如不选、dhat、memory-stats（若只放 wb_headless 则可））。
   - §4.6 硬门禁：新增 **`C-04/GATE-16` 工具链与 CI 门禁版本锁定**（`rust-toolchain.toml`=1.100.1；`Cargo.lock` 入仓；`ron =0.12.3`；`INSTA_UPDATE=no`；`cargo deny`/`audit` 绿；发布构建不含 `dev`/`dev_panel`/`file_watcher`/`audio`；`cargo tree` 无禁止边），并给 GATE-03/05/12/15 补“验证命令”列（`wb_headless replay --verify …`、`wb_headless bench --json …`、`wb_app --screenshot …`）。
   - §4.6 GATE-12：明确 B10“逐像素一致”的判定=RGBA8 逐像素相等（尺寸不同直接失败），要求 `manifest.json` 记录渲染器/软件标记/缩放/`git_sha`/`data_hash`；B11 像素吸附断言按 [X-RA] §9.7。
3. **`PERF_BUDGET.md`**
   - §1.2/§6.2：补一条“CI 基准纪律”：GitHub 托管 runner（4C/16GB/14GB）与开发机（i7-12700H/20T）不可比；CI 仅做同 runner 历史退化（>10%）与报告字段校验；`gungraun` 指令计数作为可选机器无关信号；剖析工具（samply/puffin/dhat）不产生预算数字。
   - §2.4/§6.5：EV-P 台账若后续加入 gungraun/criterion 实测，再申请新号（EV-P29+），**不要**把工具版本或 runner 规格写成 EV-P；`peak_mib` 的 Windows Working Set 口径注明。
   - §3.4/§5：渲染线程/阶段预算中，若启用逐 tick 轻哈希（`--verify` 模式），其开销单独列行（预算建议 ≤0.05 ms/tick @1024²，`[待验证]`）。
4. **`IMPLEMENTATION_PHASE_PLAN.md`**
   - §三“首批任务”：新增 `impl-I0-ci`（CI workflow 骨架、`deny.toml`、`.gitattributes`、`rust-toolchain.toml`、`scripts/ci/check_bench_report.*`、`cargo tree` 禁止边脚本）与 `impl-I0-testkit`（`tests/common`：固定种子、临时目录、`INSTA_UPDATE=no` 提示、双世界夹具骨架）。
   - I1 验收补：`proptest`/`insta`/`criterion`/`divan` 骨架 + `Counting` allocator + RNG 参考向量；I2 补 `ron 0.12.3` + `serde_ignored`/`serde_path_to_error` + fuzz 目标；I3 补双世界 synctest + `fault --all`；I4 补 `replay --verify/--diff/--dump-at` + 存档 fuzz；I5 补 `wb_app --screenshot` + `bevy_ci_testing` 冒烟 + `dev_panel` feature 门控；I6 补夜间全套（mutants/fuzz/gungraun/72 截图/llvm-cov）。
   - §二 I5 行：注明“Bevy 0.20.1 `default-features=false`、去 `audio`、`dev_panel` 默认关；`bevy_ggrs` 不引入（0.22 仅到 Bevy 0.19）”。
5. **`ext-research-sim-foundations.md`（勘误，不必重写）**
   - §1.2/§9.1 “`iai-callgrind 0.16.2`” → `gungraun 0.20.1`（EX-… 说明）；§6.3/§9 可补一句 `rand_pcg 0.10.3`/`rand_xoshiro 0.8.2` 仍可作为 dev 参考向量（已一致）。
6. **`SHARED_CONTEXT.md`**：在技术栈条目下加一行“测试/基准/CI 工具栈见 `ext-research-deterministic-testing-tooling.md` §0.3；`iai-callgrind` 已 EOL→`gungraun`；`ron` 统一 0.12.3；Bevy 0.20.1 无 `audio` feature、无 `dev` 进 release”。

### 9.4 主要风险与缓解

| 风险 | 触发条件 | 影响 | 缓解 |
|---|---|---|---|
| 外部测试 crate 版本漂移（0.x 新 crate） | 误依赖 `bevy_playtest`/`bevy_birdwatch`/`tickwise` | API 月变、维护中断 | 本文统一“只借鉴不依赖”；确需引入时钉 `=x.y.z` 并限制在 dev |
| 截图 flaky（软/硬渲染、窗口/DPI、字体） | 跨机器/跨镜像比对 | 假红/假绿 | 同 runner 同镜像；`manifest.json` 记录渲染器与软件标记；跨平台只作 L2；固定 `Msaa::Off`/`Tonemapping`/缩放/等待条件 |
| 基准噪声导致假退化 | GitHub runner 共享、CPU 节流 | 误阻断或误判达标 | 三口径分离；CI 仅同 runner 历史对比 + 字段校验；预算数字只在开发机/自托管机登记 |
| `harness = false` 测试被 nextest 漏跑 | CI 只用 nextest | 截图测试形同虚设 | 用 `libtest-mimic` 或独立 `cargo test --test screenshots` step；CI 校验测试计数/报告存在 |
| fuzz 只在 Linux | Windows 开发机无法本地 fuzz | 解析器 bug 漏到 CI | 种子语料回归进 PR 单测；proptest 本地同分布；夜间 ubuntu fuzz 固定时长 |
| Windows 14 GB 磁盘耗尽 | Bevy 全量编译 + 多 profile + 缓存 | job 失败 | 单 job 单任务；`*_DEBUG` 缩减；release only；清理；监控磁盘 |
| 许可证误入（AGPL/CDDL/BSL） | dev 传递依赖拉入 `dssim`/`inferno` 等 | 合规风险 | `cargo-deny` 白名单 + bans；`xxhash-rust` 若用需显式白名单 BSL-1.0，或改用 `twox-hash` |
| `ron` 0.8.1→0.12.3 升级回归 | 原型的 parser/快照依赖旧行为 | 解析/诊断行为变化 | 逐条对照 CHANGELOG；用 insta 快照锁错误文本；`Options` 显式扩展；I2 首个任务 |
| `bevy_ggrs` 兼容幻觉 | 以为 0.22 支持 Bevy 0.20 | 尝试联机时返工 | README 矩阵已实证：0.20 需 main；本项目不引入 |
| WASM 重访的确定性陷阱 | 未来直接上 wasmtime/wasmi | 跨引擎/跨平台分歧、存档爆炸 | 维持 deferred；重访前做跨引擎确定性/燃料/存档三项原型 |
| 变异/覆盖率被当 KPI | 用得分卡门禁 | 刷数字、耗 CI | 只作诊断/盲区清单；不设百分比门槛（与 14 章一致） |
| `memory-stats`/`dhat` 停更 | 新工具链/平台不兼容 | 报告字段缺失 | API 极小、封装在 `wb_headless` 一处，失败时降级为内部计量；dhat 仅可选 feature |

---

## 10. 开放问题（Q-DT-01 … Q-DT-12）

1. **Q-DT-01（测试运行器口径）**：是否将 `cargo-nextest` 定为 CI 唯一运行器（发布前保留一次 `cargo test --workspace` 全量含 doctest/`harness=false` 兜底）？还是提交级双跑（耗时翻倍）？建议：PR 用 nextest，`cargo test --test screenshots` 单独 step，发布前跑一次 `cargo test`。
2. **Q-DT-02（gungraun 门禁）**：`gungraun 0.20.1` 是否进入夜间门禁（需在 ubuntu runner 安装 valgrind，并决定基线文件存放方式）？还是仅作为本地/里程碑用的可选信号？建议：先本地/里程碑试 2 周，再决定是否夜间阻断。
3. **Q-DT-03（截图 runner 与软件渲染）**：截图子集/全矩阵用 `windows-latest` 还是 `ubuntu-latest`（lavapipe）？或申请自托管机器？无 GPU runner 上 wgpu 软件适配器哪个可用、是否与本地 Windows 截图逐像素一致，需要 I5 实测。
4. **Q-DT-04（`dev_panel` 依赖）**：是否允许 `dev_panel` feature 引入 `bevy_egui`/`bevy-inspector-egui`/`puffin_egui`（开发构建编译时间增加）？还是只保留自研只读调试文本面板？建议：允许，但默认关、仅开发构建。
5. **Q-DT-05（xxhash 许可证）**：轻哈希选 `twox-hash 2.1.5`（MIT）还是 `xxhash-rust 0.8.21`（BSL-1.0，需 deny 白名单放行）？建议：`twox-hash`，保持许可栈简单。
6. **Q-DT-06（逐 tick 轻哈希是否常开）**：`--verify` 模式下逐 tick 轻哈希的预算上限（建议 ≤0.05 ms/tick @1024²）是否可接受？正常模式是否只每 200 tick 全哈希？需 I3/I4 实测后定。
7. **Q-DT-07（夜间窗口是否够）**：每晚 4 h 内要装下：proptest 大样本 + 3–4 个 fuzz 目标×5 min + mutants（全量或增量）+ 72 截图 + longrun 40,000 tick×3 + 跨平台 L2 + gungraun + llvm-cov。是否需要把 mutants/fuzz 降为每周、或加自托管 runner？建议：I6 前实测一次总耗时再分配。
8. **Q-DT-08（schemars/jsonschema 是否引入）**：维护 Rust 类型 + 导出 JSON Schema 两份产物是否值得？还是只保留 Rust 类型 + `serde_ignored` 审计？若引入，`schema/*.json` 的 owner 与漂移检查由谁负责（20 章/14 章）？建议：I2 只上 `serde_ignored`+`serde_path_to_error`；schemars/jsonschema 推迟到有外部 Mod 作者/编辑器需求时。
9. **Q-DT-09（`harness=false` 截图测试接 nextest 还是独立 step）**：用 `libtest-mimic` 写 nextest 兼容 harness，还是保留 `cargo test --test screenshots -- --nocapture` 独立 CI step？建议：先独立 step（简单可靠），若 nextest 报告统一性重要再接 `libtest-mimic`。
10. **Q-DT-10（`deny.toml` bans 是否列入未来 crate）**：是否用 `cargo-deny` bans 禁止 `wasmtime`/`wasmi`/`extism`/`ggrs`/`bevy_ggrs`/`turmoil`/`madsim` 等（防误引入）？还是只靠 `cargo tree` 脚本（GATE-02/13）？建议：两者都做（bans 防依赖树；tree 脚本防 workspace 路径依赖）。
11. **Q-DT-11（RON 扩展配置方式）**：`implicit_some` 等扩展用文件头 `#![enable(...)]` 还是统一 `ron::Options::with_default_extension(...)`？是否允许 `unwrap_newtypes`？建议：统一 `Options`（单点配置、无文件遗忘）；不启用 `unwrap_newtypes`（降低歧义）。
12. **Q-DT-12（跨平台像素一致性的等级）**：是否正式把“跨平台逐像素一致（种子 65537 等）”降为 L2 仅夜间报告、不阻断发布（与 14 章 D-02 一致）？若产品要求跨平台截图一致，需要固定软件渲染与完全相同的资产/驱动，成本很高。建议：采用 L2；发布前给结论（通过或差距说明）。

---

## 11. 来源与证据锚点

- **来源台账**：`web_refs/ext-dettest/SOURCES.md`（按 9 节组织：确定性模拟/属性模糊快照变异/RNG 哈希、回放锁步、Bevy 与测试辅助、性能内存、内容/WASM、音频、CI；每条含 URL、版本、许可证、活跃度、关键摘录；文末列出 8 项未能核实事宜）。
- **原始抓取**：`web_refs/ext-dettest/raw/*.json`（158 个 crate）、`raw/_summary.txt`、`raw/gh_meta.json`（65 仓库）、`raw/atoms/*.atom`、`pages/*`（69 份）、`_scripts/{fetch_crates,search_crates,fetch_gh,fetch_pages}.py`。
- **关键外部锚点（节选，均 2026-12-17 访问）**：
  - `pages/bevy_0_20_1_Cargo.toml`（default/dev/bevy_ci_testing/file_watcher feature）；`pages/bevy_0_20_1_ci_testing_config.rs`、`pages/bevy_0_20_1_ci_testing_systems.rs`（CiTestingConfig/事件/Screenshot API；与 main 版本 `diff` 相同）；`pages/bevy_0_20_1_asset_lib.rs`（`watch_for_changes_override`）。
  - `pages/bevy_ggrs_README.md`（兼容矩阵：0.20→main、0.19→0.22）、`pages/bevy_ggrs_pitfalls.md`、`pages/bevy_ggrs_debugging_desyncs.md`。
  - `pages/tickwise_README.md`（两遍法/20ns/退出码/差异分类）、`pages/bevy_playtest_README.md`、`pages/bevy_headless_test_README.md`、`pages/bevy_birdwatch_README.md`、`pages/bevy_mod_screenshot_test_README.md`。
  - `pages/turmoil_README.md`、`pages/turmoil_lib.rs`、`pages/madsim_README.md`、`pages/shuttle_README.md`、`pages/loom_README.md`。
  - `pages/cargo_mutants_README.md` + mutants.rs/ci.html（WebFetch）、`pages/cargo_fuzz_README.md`、`pages/insta_README.md` + insta.rs/docs/advanced（WebFetch）、`pages/nextest_README.md` + nexte.st/docs/design/custom-test-harnesses（WebFetch）。
  - `pages/ron_CHANGELOG.md`、`pages/ron_README.md`、`pages/jsonschema_README.md`、`pages/wasmtime_README.md` + docs.wasmtime.dev/stability-release.html（WebFetch）、`pages/wasmi_README.md`、`pages/wit_bindgen_README.md`、`pages/extism_README.md`。
  - `pages/gungraun_README.md` + docs.rs/iai-callgrind（WebFetch，EOL 声明）、`pages/dhat_README.md`、`pages/memory_stats_README.md`、`pages/puffin_README.md`、`pages/samply_README.md`、`pages/criterion_README.md`、`pages/divan_README.md`。
  - `pages/rust_cache_README.md`、`pages/install_action_README.md`、`pages/upload_artifact_README.md`、`pages/actions_cache_README.md`、`pages/cargo_deny_README.md`、`pages/cargo_audit_README.md`、`pages/cargo_semver_checks_README.md`、`pages/cargo_llvm_cov_README.md`、`pages/cargo_machete_README.md`、`pages/cargo_udeps_README.md`。
  - GitHub 托管 runner 规格：docs.github.com/en/actions/reference/runners/github-hosted-runners（WebFetch）；Kenney：kenney.nl/support；Freesound：freesound.org/help/faq/（均 WebFetch）。
- **内部锚点**：`synthesis/blueprint/IMPLEMENTATION_PHASE_PLAN.md`（I0–I6、crate 规划、质量门）；`CONTRACTS-R0.md` §3.1（crate 契约）、§4.2/§4.6（预算与 GATE-01…15）、§4.7（降级顺序）；`PERF_BUDGET.md` §0–§3、§6.5；`DEMO_VALIDATION_PLAN.md` §1（T0–T9、工具版本、CI 门禁）、§4（确定性回归）、§5（内容/平衡验证）、§8（输出 schema）；`AUDIO_PLAN.md` §0–§1、§6、§10；`ext-research-sim-foundations.md` §1.2/§6.3/§9/§10；`ext-research-rendering-animation.md` §1.2/§2.2/§3.2/§4.1/§7/§9.7；INBOX 2026-12-18T00:45（content-schema 原型：ron 0.8.1、管线耗时、未读字段）；INBOX 2026-12-17T23:10（专题 13：WASM deferred、段 20 `mod_data`）。

### 11.1 置信度与未验证清单（汇总）

| 事项 | 状态 | 建议验证动作 |
|---|---|---|
| 所有 crate 版本/日期/许可证/MSRV/下载量 | `[实证]`（crates.io API 2026-12-17） | — |
| 65 仓库 ★/最近提交 | `[实证]`（HTML/atom 2026-12-17） | — |
| Bevy 0.20.1 `CiTestingConfig`/事件/Screenshot API | `[实证]`（release-0.20.1 源码文件） | I5 原型实跑一次 `ci_testing_config.ron` |
| `bevy_ggrs` 0.20 需 main | `[实证]`（README 矩阵） | 不引入，无需验证 |
| iai-callgrind EOL → gungraun | `[实证]`（docs.rs 页面） | 夜间可行性试跑 |
| 软件渲染在 CI 可用性（lavapipe/WARP） | `[待验证]` | I5 用 ubuntu/windows runner 各跑一次 `wb_app --screenshot` |
| nextest 对 doctest / 自定义 harness 的细节 | `[待验证]`（自定义 harness 已抓文档；doctest 未确认） | I0 在脚手架仓库跑一次对照 |
| `taiki-e/install-action` 支持工具列表/各 Action 许可证 | `[待验证]` | 查 README Supported tools / LICENSE |
| Windows 私有仓库计费倍率、Defender 对编译影响 | `[待验证]` | 查 GitHub Docs / 本地实测 |
| `ron::Options` 扩展 API 名、`implicit_some` 细节 | `[待验证]` | I2 升级时查 docs.rs 0.12.3 |
| proptest-regressions 约定、proptest-state-machine API | `[待验证]` | 查 proptest book / crates 文档 |
| WASM 跨引擎浮点/NaN 确定性、wasmtime/wasmi 状态入档 | `[待验证]` | 重访时做原型（不在 I1–I6） |
| `bevy_pixcam 0.20.1` 与 Bevy 0.20.1 实际兼容（`default_version` 仍 0.19.1） | `[待验证]` | 仅参考，不依赖；自研相机不受影响 |

---

## 12. 附：抓取复现与文件清单

- 抓取脚本（均走 `http://127.0.0.1:7892` 代理）：
  - `python -I web_refs/ext-dettest/_scripts/fetch_crates.py <crate...>` → `raw/<crate>.json`；
  - `python -I web_refs/ext-dettest/_scripts/search_crates.py "<query>" ...` → crates.io 搜索；
  - `python -I web_refs/ext-dettest/_scripts/fetch_gh.py <owner/repo> ...` → `raw/gh_meta.json` + `raw/atoms/*.atom`；
  - `python -I web_refs/ext-dettest/_scripts/fetch_pages.py <url> <name> ...` → `pages/<name>`。
- 规模：`raw/*.json` 158 个 crate；`raw/gh_meta.json` 65 仓库；`raw/atoms/*.atom` 65 份；`pages/*` 69 份；`SOURCES.md` 1 份；本报告 1 份；`ext-research-deterministic-testing-tooling-SUMMARY.md` 1 份。
- 抓取日期：**2026-12-17**（WebFetch 外部文档同日均在该日完成；`SOURCES.md` §9 列出未核实项）。

**结语（给蓝图的三句话）**：① 测试工具链本身不制造确定性——确定性来自“单线程裁决 + 全序 + 注册表 + 逐字节哈希 + 首分歧即停”，工具只是让破坏确定性的提交在 5 分钟内变红；② 选成熟工具时优先“可删除、可钉版本、许可证干净、平台明确”的（nextest/insta/proptest/cargo-deny/cargo-mutants），对 0.x 新潮 crate（tickwise/bevy_playtest/bevy_birdwatch/bevy_headless_test）只拿模式不拿依赖；③ 所有测量口径（开发机 vs CI runner、端到端 vs 指令数、堆分配 vs RSS）写进文档并禁止混用，否则“预算达标”只是另一种形式的非确定性。
