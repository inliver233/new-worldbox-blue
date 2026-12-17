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
