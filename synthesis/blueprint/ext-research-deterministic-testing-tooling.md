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

**事实（`[实证]`）**：`proptest 1.12.0`（2026-10-10，MIT OR Apache-2.0，MSRV 1.88，下载 291.7M/近期 102.0M，最近提交 2026-10-10）；同仓库的 `proptest-state-machine 0.9.0`（2026-10-10，含 `proptest` 默认依赖之外的 `prop_filter`? 不——见 crates 元数据）与 `proptest-derive 0.9.0`（2026-10-10，`#[derive(Arbitrary)]` 风格的策略派生）；`quickcheck 1.1.0`（2026-02-10，Unlicense OR MIT，★2819，最近提交 2026-04-03）仍在维护但功能弱；`arbitrary 1.5.0`（2026-10-06，MIT OR Apache-2.0，MSRV 1.71，下载 226.8M/近期 65.1M）是“从无结构字节生成结构化数据”的 trait，供 cargo-fuzz 使用。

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
