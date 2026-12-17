# 工具 / 依赖 / 版本 / 许可选型权威清单（TOOLCHAIN_DECISIONS）

> **版本**：v1.0（2026-12-18）。**性质**：汇总性权威清单，供 `game/docs/DEV_STANDARDS.md`、`game/.github/workflows/ci.yml`、I2–I6 实现任务书与蓝图 02/13 章引用。**不新增决策**：每行“决策”只复述已落盘契约/调研/裁决（`CONTRACTS-R0.md` v0.3、`AUDIO_PLAN.md`、`ART_CONTENT_PIPELINE_PLAN.md`、`ext-research-*.md`、`prototype/*`、`SHARED_CONTEXT.md` §9 M-01…M-06）的结论；与 R0 冲突时以 R0 为准。
> **数据访问日**：2026-12-17（各外部调研 crates.io/GitHub 抓取日；本清单未新增联网核查）。**当前仓库事实（2026-12-18 深夜刷新，main `9a12f0e`；fix-patrol-f-r2）**：`game` main 已是 **13 个 active crate**（`wb_script` 保留不建）、`rust-toolchain.toml` 钉 `channel = "1.100.1"`；第三方依赖已按授予表引入：`wb_data` = `serde =1.0.230` / `ron =0.12.3`，`wb_mod` = `serde` / `ron`，`wb_app` = `bevy =0.20.1`（optional feature `bevy_view`，默认关；根 `Cargo.toml [workspace.dependencies]`）；**M-14 收口（`9a12f0e`）：哈希统一走自实现 `wb_core::blake3`，不再引入第三方 `blake3` crate（`wb_data` 外部依赖已删）**；其余 crate（wb_core/wb_api/wb_path/wb_world/wb_sim/wb_save/wb_headless/wb_render/wb_net/wb_narrative）仍零第三方。`CONTRACTS-R0.md` §3.1“允许依赖”是白名单上限；下文 §2 授予表中的“拟引入/条件采纳”为**历史原文**，现状以本行与各 crate `Cargo.toml` 为准。
> **状态戳**：`[已落盘]`＝版本/许可已在落盘调研或原型 Cargo.lock 中出现；`[待验证]`＝调研未核或未实测；`[未落盘]`＝对应调研文件尚未产出（见 Q-TC-16）。**未核查项不编造版本/许可**。
> **编号**：本清单新增 `Q-TC-01…Q-TC-18`（§5）；引用既有编号 `DT-*`（`ext-research-deterministic-testing-tooling.md`）、`RD-*`（`ext-research-rendering-animation.md`）、`SF-*`（`ext-research-sim-foundations.md`）、`AP-*`（`ext-research-ai-pixel-art-2d-presentation.md`）、`PF-*`（`ext-research-pixelfx.md`）、`GM-*`（`ext-research-oss-game-mods.md`）、`AT-*`/`APK-*`/`TOL-*`/`FNT-*`、`AU-*`/`Q-AU-*`、`D-ART-*`、`C-03/CRATE-*`/`BEVY-01`/`ENV-01`/`GATE-*`。

---

## 0. 速览

### 0.1 生产依赖（按 crate；当前均为“授予上限”，非已引入）

| crate | 层 | 当前状态 | 允许的第三方依赖（授予；详见 §4.3） | 依据 |
|---|---|---|---|---|
| `wb_core` | L0 | **std-only（零第三方）** | 默认无；经评审后可选 `blake3 1.8.9`（I3/I4 包装）、`libm 0.2.16`（仅必须时）、`smallvec 1.16.6`/`arrayvec 0.7.9`/`fixedbitset 0.5.9`（容器，经评审）；**禁 `rand`/`bincode`/任何引擎** | `CONTRACTS-R0.md` §3.1 `C-03/CRATE-01`；`DEV_STANDARDS.md` §2.3；`ext-research-sim-foundations.md` §1.2 |
| `wb_api` | L1 | **零第三方**（仅 `wb_core`） | 默认无；`smallvec`（`TYPE-12`/`TYPE-13` 字段，待依赖评审，I1 报告 O-11） | `C-03/CRATE-02` |
| `wb_data` | L1 | **零第三方**（仅 `wb_core`） | `serde 1.0.230`(derive)、`ron =0.12.3`、`serde_ignored 0.1.14`、`serde_path_to_error 0.1.20`、`thiserror 2.0.21`；可选（I2 后期/deferred）`schemars 1.2.3`、`jsonschema 0.66.1`（仅 JSON 侧） | `C-03/CRATE-03`；`DT-37/38/39`；`ext-research-sim-foundations.md` §7/§10.1 |
| `wb_path` | L2 | **零第三方**（仅 `wb_core`） | `rustc-hash 2.1.5`（只读查找）、`smallvec`、`arrayvec`；**dev**：`pathfinding 4.17.0`（对拍）、`proptest 1.12.0` | `C-03/CRATE-04`；`SF-07`；`DT-03` |
| `wb_world` | L2 | **零第三方**（仅 `wb_core`） | `rayon 1.12.0`（阶段 2 并行，I3）、`noise =0.9.0`（仅生成期，计入 `gen_version`）、`libm 0.2.16`（生成期仅必须时）、`spade 2.15.1`（生成期 Voronoi，可选）、`rustc-hash`/`smallvec`/`arrayvec` | `C-03/CRATE-05`；`DEV_STANDARDS.md` §2.3；`SF-06/13` |
| `wb_sim` | L3 | **零第三方**（仅 `wb_core`） | `rayon 1.12.0`（阶段 2/3/4）、`thiserror 2.0.21`、`smallvec`、`arrayvec`、`fixedbitset`、`indexmap 2.15.0`、`rustc-hash`（只读查找）；**禁 `bevy_*`/`rand`/`bincode`/`wb_script`/WASM/网络** | `C-03/CRATE-09`、`CRATE-15`；`GATE-02` |
| `wb_save` | L3 | **零第三方**（仅 `wb_core`） | `serde 1.0.230`、`blake3 1.8.9`、`crc32fast 1.5.6`、`zstd 0.14.5`/`lz4_flex 0.14.2`（可选 feature）、`twox-hash 2.1.5`（或 `xxhash-rust 0.8.21`）、`thiserror 2.0.21`；可选 `postcard 1.2.0`；**禁 `bincode`、`bevy_*`、`wb_sim` 实现** | `C-03/CRATE-10`；`SF-11`；`DT-17/37` |
| `wb_mod` | L2 | 占位（零第三方） | `serde`、`ron =0.12.3`、`serde_ignored`、`serde_path_to_error`、`thiserror` | `C-03/CRATE-07`；`DT-38`；`GM-11/12/16` |
| `wb_render` | L2 | 占位（零第三方） | `wb_core`、`wb_api`；`bevy =0.20.1`（`default-features=false`，features 子集；**禁 `audio`/`dev`/`file_watcher`**）；`wgpu` 仅经 Bevy 重导出，**不直接依赖**；dev 可选 `bevy_egui`/`bevy-inspector-egui`/`puffin_egui`（`dev_panel` feature） | `C-03/CRATE-08`、`BEVY-01`；`RD-01`；`DT-24/32` |
| `wb_app` | L4 | 占位（零第三方） | 内部：`wb_core/wb_api/wb_sim/wb_save/wb_render`（**D44 裁决增 `wb_world/wb_data/wb_path/wb_headless`**；feature 可选 `wb_mod/wb_net/wb_narrative`）；`bevy =0.20.1`、`bevy_kira_audio =0.27.1`（I5/I6，`[待验证]`）、`crossbeam-channel 0.5.17`、`arc-swap 1.9.5`、`tracing 0.1.45`；dev：`bevy_egui 0.43.2`、`bevy-inspector-egui 0.38.0`、`puffin_egui 0.30.0`、`bevy_aseprite_ultra 0.10.0`、`image 0.25.10`/`png 0.18.1`、`insta 1.49.0` | `C-03/CRATE-13`；`AUDIO_PLAN.md` §1.3；`DT-32/42` |
| `wb_headless` | L4 | **零第三方**（占位） | `serde_json 1.0.157`（仅 bench JSON）、`memory-stats 1.2.0`、`tracing 0.1.45`/`tracing-chrome 0.7.2`（可选）、`thiserror 2.0.21`；dev：`assert_cmd 2.2.2`/`predicates 3.1.4`/`insta`/`proptest`；**禁 `bevy_*`/`wgpu`/`wb_render`/`wb_app`/`wb_script`** | `C-03/CRATE-14`；`DT-20/47` |
| `wb_net` / `wb_narrative` | L3 | 占位（零第三方） | 仅 `wb_core`/`wb_api`/`wb_save`；`wb_narrative` 可加 `serde`/`serde_json`/`blake3`/`thiserror`，默认 feature 关闭；LLM 栈见 §1.K | `C-03/CRATE-11/12`；`research-multiplayer-mod-llm.md` |
| `wb_script` | — | **保留名，不创建** | —（不得出现在任何依赖树；CI `deps` 门禁已覆盖） | `C-03/CRATE-06`；I-01 裁决 B；`GATE-13` |

### 0.2 dev 依赖（拟引入；白名单以 R0 §3.1 扩展 + CI `deps` 门禁为准）

- 测试：`proptest 1.12.0`（+`proptest-state-machine 0.9.0`、`proptest-derive 0.9.0`）、`insta 1.49.0`（`INSTA_UPDATE=no`）、`rstest 0.29.1`、`pretty_assertions 1.4.1`、`assert_cmd 2.2.2`、`predicates 3.1.4`、`trybuild 1.0.128`、`arbitrary 1.5.0`；`libtest-mimic`（`harness=false` 接 nextest，`[待验证]`）。
- 对拍/参考：`rand_pcg 0.10.3`、`rand_chacha 0.10.0`、`rand_xoshiro 0.8.2`（RNG 参考向量，仅 dev）；`pathfinding 4.17.0`（A*/Dijkstra 对拍，仅 dev）。
- 基准：`criterion 0.8.2`、`divan 0.1.21`、`gungraun 0.20.1`（Linux/Valgrind 夜间可选；**替代 EOL 的 `iai-callgrind 0.16.2`**）。
- 剖析/内存：自研 `Counting` allocator（门禁）、`memory-stats 1.2.0`、`dhat 0.3.3`（夜间可选）、`puffin 0.20.0`/`puffin_egui 0.30.0`、`samply 0.13.1`、`tracing-chrome 0.7.2`。
- 并发模型：`loom 0.7.3`（仅 `cfg(loom)` 自研小原语）；`shuttle 0.9.12` 备选（不并用）。
- 模糊/变异：`cargo-fuzz 0.13.2` + `libfuzzer-sys 0.4.13` + `arbitrary 1.5.0`（仅 ubuntu nightly；**Windows 不支持**）；`cargo-mutants 27.1.0`（PR `--in-diff`/夜间全量）。
- 视图测试：`image 0.25.10`、`png 0.18.1`（逐像素 diff）；`dify 0.8.0`/`image-compare 0.5.0` 仅非阻塞诊断；`bevy_ci_testing`（Bevy feature）；`bevy_egui`/`bevy-inspector-egui`/`puffin_egui`（`dev_panel` feature 默认关）。

### 0.3 CI / 工具链

- 编译器：**Rust 1.100.1**（`rustc 1.100.1 (20ddd0171 2026-11-25)`），`rust-toolchain.toml` 钉 `channel = "1.100.1"` + `components = ["rustfmt", "clippy"]`；edition 2024、`resolver = "3"`、`rust-version = "1.100"`；`Cargo.lock` 入库；CI 全部 `--locked`（`C-03/ENV-01`；`DEV_STANDARDS.md` §2.1；`fix-i0-contract` P1-2 已改）。
- 门禁命令：`cargo fmt --all -- --check`；`cargo clippy --workspace --all-targets --locked -- -D warnings`；`cargo test --workspace --locked`（首选 `cargo nextest run --workspace`，`cargo test` 兜底）；`deps` job（`cargo tree` 禁止边 + 零第三方/白名单）；`cargo deny check`、`cargo audit`、`cargo machete`；`INSTA_UPDATE=no`。
- GitHub Actions（2026-12-17 调研状态，`[待验证]` 许可/主版本）：`actions/checkout@v4`（现行）/`@v6`（调研示例）；`dtolnay/rust-toolchain@master` + `toolchain: 1.100.1`（**不用 `@stable`**）；`Swatinem/rust-cache@v2`（先 toolchain 后 cache，`save-if` 仅 main）；`taiki-e/install-action@v2`（`tool: name@x.y.z`，checksum 开）；`actions/upload-artifact@v4+`（`if-no-files-found: error`；v3 已退役）。
- 工具版本钉死：`cargo-nextest 0.9.154`、`cargo-deny 0.22.3`、`cargo-audit 0.23.0`、`cargo-machete 0.10.1`、`cargo-llvm-cov 0.9.4`、`cargo-mutants 27.1.0`、`cargo-semver-checks 0.52.0`（仅对外发布 crate）、`cargo-udeps 0.1.61`（仅夜间 nightly）、`gungraun 0.20.1`（Linux/Valgrind 夜间）。
- 口径：CI runner（4C/16GB/14GB 盘）数字**不作** 4 ms 预算验收；预算数字只在开发机/自托管机产生并登记 EV-P；CI 仅做同 runner 历史退化（>10%）与报告字段校验（`DT-50`；`PERF_BUDGET.md` §1.2/§6.2）。

### 0.4 外部工具（离线；不随游戏分发、不链接进二进制、不进 `Cargo.lock`）

- 美术主链：**Aseprite v1.3.18.7**（$19.99/人；EULA 禁再分发二进制；`ASEPRITE_BIN` 环境变量；作品归作者）＋自研 Rust `pack_atlas`（可读 `aseprite-loader 0.4.2` 导出 JSON）＋`check_art`；零预算备选 Pixelorama v1.2.4（MIT）/LibreSprite v1.3（GPL-2.0，仅工具）。
- 图集/压缩：`oxipng`（`-o 4 --strip safe`，无损，P0 构建步骤）；可选 `zopfli`；**禁 `pngquant`**（有损量化改调色板）；`ImageMagick`（P1 批处理）；`texture_packer 0.30.0`/`guillotiere 0.7.0`（离线打包库）。
- 地图/关卡参考：LDtk 1.5.3（MIT）/Tiled v1.12.2（GPL-2.0，仅外部参考，不发布其运行时）。
- 字体：Fusion Pixel 2026.11.10（OFL-1.1 + MIT 构建程序；zh_hans 12px 单 TTF）；Noto Sans/Serif SC（子集化）、JetBrains Mono（OFL-1.1）；`pyftsubset` 子集化（`[待验证]` 许可）。
- 音频：FFmpeg/ffprobe/SoX（构建期 CLI；LGPL/GPL 构建；`ebur128=peak=true`/`loudnorm`）；jsfxr（Unlicense，草稿）；自研 `synth_sfx`（主力）。
- AI 草稿（可选，不进构建依赖、API key 不入库）：PixelLab、Retro Diffusion、Pixel Art Fixer（MIT 清洗组件）；`tools/artgen` + `tools/artqa` 自研（M-06）。
- 特效参考：`patch-gg/pixelfx` v0.3.1（commit `5294518`，MIT，字体除外）仅配方参考，不依赖。

### 0.5 许可白名单 / 禁例（详见 §3）

- 代码依赖（`cargo-deny` licenses 白名单）：`MIT`、`Apache-2.0`、`MIT OR Apache-2.0`、`Apache-2.0 WITH LLVM-exception`、`BSD-2-Clause`、`BSD-3-Clause`、`ISC`、`Zlib`、`CC0-1.0`、`Unlicense`、`NCSA`（`libfuzzer-sys`）、`BSL-1.0`（仅若采用 `xxhash-rust`）、`Unicode-3.0`、`MPL-2.0`（仅工具链外围，不静态链接进内核）。**禁**：`GPL-*`、`AGPL-3.0`、`LGPL-*`、`CDDL-1.0`、`CC-BY-NC-*` 进入依赖树。
- 字体：**OFL-1.1** 允许（随包附 `OFL.txt`、保留版权声明、不得单独出售、修改不得用保留名）；`Zpix` 商用收费禁用。
- 素材（美术/音频）：白名单＝**CC0 1.0**（第一梯队）／**OGA-BY 3.0/4.0**（第一梯队，须署名）／**CC-BY 4.0**（第二梯队，署名＋注明修改＋许可链接）；`CC-BY 3.0-only` 谨慎/默认盘外；**默认禁** `CC-BY-SA`、`GPL` 素材、`CC-BY-NC`、无许可/自定义不明包；**严禁**商业游戏素材（WorldBox/星之海/星露谷等）；调色板仅用正文明确 CC0 或自建 P01–P64；AI 仅草稿（≤30%，T0 关键轮廓 0%，登记+披露）。
- 工具许可：GPL 工具（Tiled、LibreSprite、FFmpeg GPL 构建）仅作独立外部工具，不链接、不拷贝源码、不随游戏分发；AGPL 工具（`dssim`、`bacon`）不进入默认工具链。

---

## 1. 大表（工具 / 库 / 版本 / 许可 / 决策）

> 列说明：**决策** ∈ {采纳, 条件采纳, 拒绝, deferred}。**采纳**＝契约/裁决已定且无待验证项；**条件采纳**＝已选型但带触发条件/仅 dev/仅离线/仅备选/待实测或待依赖评审；**拒绝**＝明确不采用（含“仅借鉴模式不依赖”“仅原型对照”）；**deferred**＝暂缓、重访时再评。**版本(固定)** 列中 `=` 为建议的 Cargo 精确锁；未引入的版本均为“拟钉”。**依据**列给出编号与来源文件名/节；`[已落盘]`/`[待验证]` 见文首说明。

### 1.A Rust 工具链与内核基础（哈希 / RNG / 错误）

| 项目/库 | 版本(固定) | 许可 | 用途 | 用于(crate/阶段) | 决策 | 依据(ID/来源) | 风险/备注 |
|---|---|---|---|---|---|---|---|
| Rust 工具链（rustc/cargo） | **1.100.1**（`channel = "1.100.1"`） | MIT OR Apache-2.0 | 编译器/构建 | 全 workspace / I0+ | 采纳 | `C-03/ENV-01`；`DEV_STANDARDS.md` §2.1；`fix-i0-contract` P1-2 | `[已落盘]` main `game` 已钉 `channel = "1.100.1"`（`rust-toolchain.toml`）；Bevy 0.20.1 MSRV 1.97.1 ≤ 1.100.1 |
| edition / resolver / MSRV | 2024 / `resolver = "3"` / `rust-version = "1.100"` | — | 语言与构建 | 全 workspace | 采纳 | `C-03/ENV-01`；`DEV_STANDARDS.md` §2.1 | 成员继承 `[workspace.package]` |
| 自研 RNG：SplitMix64 / PCG32 / xoshiro256** + `derive_seed`/`stream` | 自研（无 crate） | 项目许可 | 确定性随机流 | `wb_core` / I1 | 采纳 | `C-03/CRATE-01`、`C-02/HASH-01`；`SF-12`；`DT-19`；`DEV_STANDARDS.md` §4.3 | 不依赖 `rand`；`rand` 不进内核 |
| `rand` | 0.10.5 | MIT OR Apache-2.0 | RNG | 内核 | 拒绝 | `SF-12`；`DT-19` | `[已落盘]` `StdRng`/`SmallRng` non-portable、value-breaking；`thread_rng` 禁用 |
| `rand_pcg` / `rand_chacha` / `rand_xoshiro` | 0.10.3 / 0.10.0 / 0.8.2 | MIT OR Apache-2.0 | RNG 参考向量对拍 | **dev-only**（`wb_core` 测试 / I1） | 条件采纳 | `DT-19`；`SF-12` | 仅 dev-dependencies，不得进 `[dependencies]` |
| `libm` | `=0.2.16` | MIT | 确定性超越函数 | `wb_core`/`wb_world` 生成期仅必须时（I3） | 条件采纳 | `SF-13`；`C-03/ENV-01` | 优先 1024 项查表/整数定点；若用必须钉版本并加跨平台向量测试 |
| `thiserror` | 2.0.21 | MIT OR Apache-2.0 `[待验证]`（调研未逐项列许可） | 库错误枚举 | 各库 crate（I2+） | 条件采纳 | `SF-11`；`DEV_STANDARDS.md` §6 | 当前零第三方；引入须扩展 R0 允许列与 CI 白名单 |
| `anyhow` | 版本 `[待验证]`（已落盘调研未给版本） | MIT OR Apache-2.0 `[待验证]` | 应用边界错误汇总 | `wb_headless`/`wb_app`（可选） | 条件采纳 | `DEV_STANDARDS.md` §6 | 仅应用边界；库 crate 不用 |
| `blake3` | `=1.8.9` | CC0-1.0 OR Apache-2.0 | 全量/内容/世界/整档哈希 | `wb_core`（`Digest32` 包装）、`wb_save` / I3–I4 | 条件采纳 | `DT-17`；`SF-11`；`DEV_STANDARDS.md` §4.5 | `[已落盘]` I1 报告 O-16：尚未引入，`Digest32` 占位；**2026-12-18 复核：M-14 收口后采用自实现 `wb_core::blake3`，未引入外部 `blake3` crate** |
| `twox-hash`（XXH3） | `=2.1.5` | MIT | 每 tick 轻量哈希（`--verify`） | `wb_core`/`wb_save` / I4 | 条件采纳 | `DT-17`；`Q-DT-05`（首选） | 与 `xxhash-rust` 二选一；轻哈希不用于防篡改 |
| `xxhash-rust`（XXH3） | 0.8.21 | BSL-1.0 | 轻量哈希（备选） | 同上 | 条件采纳 | `DT-17`；`Q-DT-05`（备选） | 选它须 `deny.toml` 显式放行 BSL-1.0；建议用 `twox-hash` |
| `crc32fast` | 1.5.6 | MIT OR Apache-2.0 | 存档段 CRC32 | `wb_save` / I4 | 条件采纳 | `DT-17`；`SF-11` | 与段哈希/blake3 分工：段 CRC 仅校验 |
| `fnv` | 1.0.7 | Apache-2.0 / MIT | 哈希 | — | 拒绝 | `DT-18`；`EV-P14` | 2020 停更；原型 5.52 ms/5.6 MB（占编码 ~80%） |
| `wyhash` | 0.6.0 | `[待验证]`（调研未列） | 哈希备选 | — | deferred | `DT-17` | 非首选 |

### 1.B 数据格式 / 序列化 / 内容校验

| 项目/库 | 版本(固定) | 许可 | 用途 | 用于(crate/阶段) | 决策 | 依据(ID/来源) | 风险/备注 |
|---|---|---|---|---|---|---|---|
| `serde`（derive） | `=1.0.230` | MIT OR Apache-2.0 | 序列化派生 | `wb_data`/`wb_save`/`wb_mod`/`wb_narrative` / I2+ | 条件采纳 | `DT-38`；`SF-11`；`DEV_STANDARDS.md` §2.3 | `[已落盘]` 原型 content-schema 亦用 1.0.230 |
| `ron` | **`=0.12.3`** | MIT OR Apache-2.0 | 内容/配置/`freq.ron`/`weights.ron` | `wb_data`（主）`wb_mod`/`wb_app`（设置）/ I2+ | 条件采纳 | `DT-37`；INBOX `ext-dettest` correction（2026-12-17T22:35） | `[已落盘]` 原型 content-schema 用 **0.8.1**，I2 升级并核对 5 个 breaking；扩展用 `ron::Options` 显式 `implicit_some`（API 名 `[待验证]`）；避免 `flatten`/untagged |
| `serde_ignored` | 0.1.14 | MIT OR Apache-2.0 | 未读字段审计 | `wb_data`/`wb_mod` / I2 | 条件采纳 | `DT-38` | 与 `deny_unknown_fields` **不混用**（同结构二选一） |
| `serde_path_to_error` | 0.1.20 | MIT OR Apache-2.0 | 反序列化字段路径 | `wb_data`/`wb_mod` / I2 | 条件采纳 | `DT-38` | 与 `SpannedError` 行列组合为“文件:行:列+字段路径” |
| `serde_json` | `=1.0.157` | MIT OR Apache-2.0 | bench JSON / JSON 侧文件 / LLM 响应 | `wb_headless`（主）、`wb_data` 测试、`wb_narrative` / I2+ | 条件采纳 | `DEV_STANDARDS.md` §2.3；`DT-39` | **不用于存档**；`[已落盘]` 原型用 1.0.157 |
| `schemars` | 1.2.3 | MIT | 由 Rust 类型导出 JSON Schema | `wb_data`（I2 后期可选） | deferred | `DT-39`；`Q-DT-08` | 建议推迟到有外部 Mod 作者/编辑器需求 |
| `jsonschema` | 0.66.1 | MIT | CI 校验 JSON 侧（scenario/manifest/bench） | CI / `wb_data` 测试 | deferred | `DT-39`；`Q-DT-08` | **不用于 RON 校验** |
| `serde_with` | 3.25.0 | `[待验证]` | serde 辅助适配 | 可选 | deferred | `DT §6.2` | 非必需 |
| `valico` | 4.0.0 | MIT | JSON Schema 校验 | — | 拒绝 | `DT-39` | 2023 停更 |
| `bincode` | 1.3.3（原型）/ 3.0.0（墓碑） | MIT | 二进制序列化 | —（禁进 `wb_save`） | 拒绝 | `SF-11`；`DEV_STANDARDS.md` §2.3；`C-03/ENV-01` | `[已落盘]` sim-core 仅作原型对照；3.0.0 为墓碑版 |
| `postcard` | 1.2.0 | MIT OR Apache-2.0 `[待验证]` | 结构化冷段可选编码 | `wb_save` 可选 feature / I4 | deferred | `SF-11` | 不进默认依赖；保留自研段容器 |
| `rmp-serde` | 1.3.1 | MIT | MessagePack 外部交换/调试 | 备选 | deferred | `SF-11` | 不默认引入 |
| `rkyv` | 0.8.18 | MIT | 零拷贝存档 | 备选 | deferred | `SF-11` | 仅当读档成为瓶颈再评估 |
| `savefile` / `speedy` | — | `[待验证]` | 派生式存档 | — | 拒绝 | `SF-11` | 布局交给宏，与段表/冷热分页冲突 |

### 1.C 压缩 / 存档 / 快照发布

| 项目/库 | 版本(固定) | 许可 | 用途 | 用于(crate/阶段) | 决策 | 依据(ID/来源) | 风险/备注 |
|---|---|---|---|---|---|---|---|
| `zstd` | `=0.14.5` | MIT OR Apache-2.0 | 存档归档压缩 | `wb_save`（可选 feature）/ I4 | 条件采纳 | `SF-11`；`DEV_STANDARDS.md` §2.3 | 压缩体积/耗时 `[待实测 GAP-P13]` |
| `lz4_flex` | `=0.14.2` | MIT `[待验证]` | 低延迟压缩 | `wb_save`（可选 feature）/ I4 | 条件采纳 | `SF-11`；`DEV_STANDARDS.md` §2.3 | 与 zstd 按段选型 |
| `arc-swap` | 1.9.5 | MIT OR Apache-2.0 | 三缓冲快照发布 `ArcSwap<Frame>` | `wb_app`/`wb_headless`（跨线程桥）/ I5 | 条件采纳 | `SF §3/§8`；`DEV_STANDARDS.md` §2.3 | 仅视图侧；内核不直接依赖 |
| `crossbeam-channel` | 0.5.17 | MIT OR Apache-2.0 | 命令/快照通道 | `wb_app`/`wb_headless` / I5 | 条件采纳 | `SF §1.2` | 模拟独占线程，不得后台线程写世界 |
| `bytemuck` | 1.25.2 | Zlib OR Apache-2.0 OR MIT `[待验证]` | `repr(C)` 列零拷贝（可选） | `wb_save`/视图（可选） | 条件采纳 | `SF §8.1`；`[已落盘]` render-demo 用 1.25.2 | 不用于热层结构体 `memcpy` 入档（规范序列化仍手写小端） |
| `wincode` | 0.6.3 | `[待验证]` | bincode 兼容迁移 | 备选 | deferred | `SF §7.1` | 不默认引入 |

### 1.D 并行 / 容器 / 空间索引 / 世界生成

| 项目/库 | 版本(固定) | 许可 | 用途 | 用于(crate/阶段) | 决策 | 依据(ID/来源) | 风险/备注 |
|---|---|---|---|---|---|---|---|
| `rayon` | `=1.12.0` | MIT OR Apache-2.0 | 阶段 2/3/4 按块/分区并行 | `wb_world`/`wb_sim` / I3 | 条件采纳 | `C-04 §4.7 #5`；`SF §1.2`；`DEV_STANDARDS.md` §4.6 | `[已落盘]` sim-core 实测 1/2/4/8/20 线程逐字节一致；8 线程拐点；`<0.3 ms` 阶段不并行 |
| `indexmap` | 2.15.0 | Apache-2.0 OR MIT | 插入序映射 | `wb_sim`/`wb_data`（需要有序遍历处）/ I2 | 条件采纳 | `SF-15`；`DEV_STANDARDS.md` §2.3/§4.2 | 确定性路径禁用 `HashMap` 迭代序 |
| `smallvec` | 1.16.6 | MIT OR Apache-2.0 | 小容器（`TYPE-12/13`） | `wb_core`/`wb_api`/`wb_sim` / I1–I2 | 条件采纳 | `SF §8.1`；`DEV_STANDARDS.md` §2.3 | 勿用 2.0 rc；I1 报告 O-11：`wb_api` 暂用 `Vec`，待依赖评审 |
| `arrayvec` | 0.7.9 | MIT OR Apache-2.0 | 定长容器 | `wb_core`/`wb_sim` | 条件采纳 | `SF §8.1`；`DEV_STANDARDS.md` §2.3 | 溢出策略需测试 |
| `fixedbitset` | 0.5.9 | MIT OR Apache-2.0 | 位集 | `wb_core`/`wb_path`/`wb_sim` | 条件采纳 | `SF §8.1` | 可先用自研位集 |
| `rustc-hash` | 2.1.5 | MIT OR Apache-2.0 | `FxHashMap` 只读查找（固定种子） | `wb_path`/`wb_data`/`wb_sim` / I2–I3 | 条件采纳 | `SF-15`；`DEV_STANDARDS.md` §2.3/§4.2 | **仅只读查找**；`clippy.toml` 禁 `HashMap::iter` 等 |
| `slotmap` | 1.1.1 | Zlib | 世代槽位表（备选） | `wb_core` 若不自研 `Table` | 拒绝 | `SF-04` | 默认自研 `Table<T>`（I1 已实现 `SlotMap`）；迭代序不稳定、key 非永久 ID |
| `bitflags` | 2.13.2 | MIT OR Apache-2.0 | 位标志 | 可选 | 条件采纳 | `SF §8.1` | 非必需 |
| `bumpalo` | 3.20.4 | MIT OR Apache-2.0 | 临时 arena | 可选（加载期） | deferred | `SF §8.1` | 热路径不用 |
| `hashbrown` | 0.17.2 | MIT OR Apache-2.0 | HashMap 底层 | 间接依赖 | 条件采纳 | `SF §8.1` | 仅只读查找 |
| `noise` | **`=0.9.0`** | MIT OR Apache-2.0 `[待验证]` | 世界生成噪声 | `wb_world` 仅生成期 / I3 | 条件采纳 | `DEV_STANDARDS.md` §2.3；`SF §6.1` | 钉 `=0.9.0`；升级必须 bump `gen_version` 并重录金样 |
| `spade` | 2.15.1 | MIT OR Apache-2.0 `[待验证]` | Voronoi/Delaunay（生成期） | `wb_world` 生成期 / I3 | 条件采纳 | `SF §6.2` | 鲁棒性优先；仅生成期 |
| `delaunator` / `voronoice` | 1.1.0 / 0.2.0 | `[待验证]` | 快速 2D Voronoi（备选） | 生成期 | deferred | `SF §6.2` | 备选 |
| `fast_poisson` | 1.0.2 | `[待验证]` | 散点摆放 | 生成期 | deferred | `SF §6.2` | 备选 |
| `rstar` | 0.14.0 | MIT OR Apache-2.0 | 可选二级空间索引 | `wb_path`（可选）/ I3 | deferred | `SF-14` | 仅当非均匀大对象查询成瓶颈；结果不保证顺序 |
| `kiddo` | 6.4.0 | `[待验证]` | 静态点云 KD 树 | — | 拒绝 | `SF §1.2` | 仅离线分析，不进内核 |
| `pathfinding` | 4.17.0 | Apache-2.0 / MIT | A*/Dijkstra 对拍 + `kuhn_munkres` | **dev-only**（`wb_path` 测试）/ I3 | 条件采纳 | `SF-07` | 热路径自研；不放 `[dependencies]` |
| `hecs` | 0.11.4 | MIT OR Apache-2.0 | ECS（若必须） | 备选 | deferred | `SF-03`；`SF §2.6` | 内核默认显式 SoA；若用只用于具名个体子域 |
| `parry2d` / `rapier2d` | 0.31.1 / 0.36.1 | Apache-2.0 `[待验证]` | 2D 碰撞/物理 | —（禁进 `wb_sim`） | 拒绝 | `SF §1.2/§8.3` | 网格离散规则内置；未来抛射/落石另议 |
| `tracing` | 0.1.45 | MIT | 结构化日志/span | `wb_headless`/`wb_app` / I3+ | 条件采纳 | `DT-23`；`SF §1.2` | 热路径不调用格式化日志 |
| `tracing-chrome` | 0.7.2 | MIT | Chrome/Perfetto trace | `wb_headless --trace`（可选） | 条件采纳 | `DT-23` | 与 `tracy-client` 二选一 |

### 1.E 测试 / 基准 / 剖析 / 变异

| 项目/库 | 版本(固定) | 许可 | 用途 | 用于(crate/阶段) | 决策 | 依据(ID/来源) | 风险/备注 |
|---|---|---|---|---|---|---|---|
| `cargo-nextest` | 0.9.154 | Apache-2.0 OR MIT | 测试运行器（CI+本地首选） | CI / I0 | 条件采纳 | `DT-01`；`Q-DT-01` | `[已落盘]` `harness=false` 需 nextest 接口/`libtest-mimic` 或独立 `cargo test --test`；doctest 另跑；`cargo test` 兜底 |
| `insta` + `cargo-insta` | 1.49.0 / 1.49.0 | Apache-2.0 | 快照测试 | dev-deps / I0+ | 条件采纳 | `DT-02` | `INSTA_UPDATE=no`；`.snap.new` 不入仓；`cargo insta test --unreferenced=reject` |
| `proptest`（+`proptest-state-machine` / `proptest-derive`） | 1.12.0 / 0.9.0 / 0.9.0 | MIT OR Apache-2.0 | 属性/状态机测试 | dev-deps / I1+ | 条件采纳 | `DT-03/04`；`TESTING.md` T1 | `[已落盘]` I1 报告 O-20：当前用确定性伪随机循环，待依赖评审；`PROPTEST_CASES=64` 提交级、夜间大样本；`proptest-regressions/` 入仓 |
| `quickcheck` | 1.1.0 | Unlicense OR MIT | 属性测试 | — | 拒绝 | `DT-08` | 功能弱于 proptest |
| `cargo-mutants` | 27.1.0 | MIT | 变异测试 | 夜间/PR `--in-diff` | 条件采纳 | `DT-07` | 仅内核 crate；不设得分门槛；需超时 |
| `cargo-fuzz` + `libfuzzer-sys` + `arbitrary` | 0.13.2 / 0.4.13 / 1.5.0 | MIT OR Apache-2.0 + NCSA | 解析器/存档/回放 fuzz | 夜间 **ubuntu-only** / I2、I4 | 条件采纳 | `DT-05`；INBOX `ext-dettest` correction | **Windows 不支持**（README 实证）；需 nightly；语料回归入 PR 单测 |
| `loom` | 0.7.3 | MIT | 并发模型检查 | `cfg(loom)` 可选夜间 / I3 | 条件采纳 | `DT-11` | 仅自研小同步原语（≤百行）；不用于整模拟/rayon 段 |
| `shuttle` | 0.9.12 | Apache-2.0 | 随机化并发测试（备选） | 可选夜间 | deferred | `DT-12` | 非 sound；不与 loom 并用 |
| `turmoil` / `madsim` | 0.7.2 / 0.2.34 | MIT / Apache-2.0 | 确定性故障注入/运行时 | 仅移植模式 | 拒绝 | `DT-09/10` | 绑 tokio；内核无 tokio；`wb_headless fault/chaos` 自研 |
| `tickwise` | 0.2.2 | MIT OR Apache-2.0 | 回放两遍法 diff | 仅借鉴模式 | 拒绝 | `DT-14` | pre-1.0、下载少；自研 NWRP `replay --diff` |
| `ggrs` / `bevy_ggrs` / `backroll` / `naia` / `bevy_replicon` / `lightyear` / `bevy_save` | 0.13.0 / 0.22.0 / 0.6.0 / 0.25.0 / — / — / 2.0.1+4 | 各 MIT/Apache/ISC | 联机回滚/复制/保存 | — | 拒绝 | `DT-15/16`；INBOX correction | `bevy_ggrs 0.22` 只到 Bevy 0.19；仅借 SyncTest/陷阱清单 |
| `criterion` | 0.8.2 | Apache-2.0 OR MIT | 正式微基准 + HTML 基线 | dev-deps `benches/` / I1+ | 条件采纳 | `DT-21` | CI runner 绝对值不作验收；基线目录入仓 |
| `divan` | 0.1.21 | MIT OR Apache-2.0 | 迭代期快速微基准 | dev-deps / I1+ | 条件采纳 | `DT-21` | 不作 CI 门禁 |
| `gungraun` | 0.20.1 | Apache-2.0 OR MIT | Valgrind 指令计数（机器无关） | 夜间 **Linux** 可选 / I6 | 条件采纳 | `DT-22`；INBOX correction | 替代 EOL `iai-callgrind`；需 `valgrind`；仅小函数；基线存放方式 `[待验证]` |
| `iai-callgrind` | 0.16.2 | Apache-2.0 OR MIT | 指令计数 | — | 拒绝 | `DT-22`；INBOX correction | **已 EOL**（docs.rs 原文）；文档不得再写为新任务书选型 |
| `hyperfine` | 2.0.0 | MIT OR Apache-2.0 | CLI 端到端计时 | 可选本地 | deferred | `DT §5.1` | 不进 CI 门禁 |
| 自研 `Counting` allocator | 自研 | 项目许可 | 热路径零分配门禁 | `wb_core`/测试/`wb_headless` / I0+ | 采纳 | `DT-20`；`C-04/GATE-07` | `alloc_per_step.p95 == 0`；与 `dhat` 不同时启用 |
| `memory-stats` | 1.2.0 | MIT OR Apache-2.0 | RSS/Working Set 进报告 `peak_mib` | `wb_headless` / I4 | 条件采纳 | `DT-20` | Windows＝Working Set 需注明；2024 后未更新但 API 极小；失败降级为内部计量 |
| `dhat` | 0.3.3 | MIT OR Apache-2.0 | 堆剖析（夜间/本地） | 可选 feature / I2+ | 条件采纳 | `DT-20` | 作者自述实验性；**不进 CI 门禁**；与 Counting 不同时启用 |
| `samply` | 0.13.1 | `[待验证]`（调研未列许可） | CPU 采样剖析（Windows 首选） | 开发期 / I3、I5 | 条件采纳 | `DT-23` | 不进 CI；装预编译二进制或 `cargo install` |
| `puffin` / `puffin_egui` / `puffin_http` | 0.20.0 / 0.30.0 / 0.17.0 | MIT OR Apache-2.0 | 帧内阶段瀑布 / dev 面板 | `wb_app` `dev_panel`、`wb_headless --profile-frame`（可选） | 条件采纳 | `DT-23/32` | 默认关；不随发布分发 `puffin_viewer` |
| `tracy-client` / `flamegraph` | 0.19.1 / 0.6.15 | `[待验证]` | 帧轨迹 / 火焰图 | 备选 | deferred | `DT-23` | 与 `tracing-chrome` 二选一；平台限制 |
| `rstest` / `assert_cmd` / `predicates` / `trybuild` / `pretty_assertions` | 0.29.1 / 2.2.2 / 3.1.4 / 1.0.128 / 1.4.1 | MIT OR Apache-2.0 / MIT | 参数化/CLI/编译失败/可读 diff | dev-deps / I0–I4 | 条件采纳 | `DT-47` | `trybuild` 快照随 rustc 版本可能变（钉 toolchain） |
| `libtest-mimic` | `[待验证]`（版本与许可未在调研给出） | `[待验证]` | `harness=false` 接 nextest | `wb_app` 截图测试 / I5 | deferred | `DT-28`；`Q-DT-09` | 建议先独立 `cargo test --test screenshots` step |
| `cargo-bloat` / `cargo-llvm-lines` / `cargo-show-asm` | 0.12.1 / 0.4.48 / 0.2.65 | MIT / MIT OR Apache-2.0 | 体积/单态化/汇编 | 发布前可选 | deferred | `DT §5.2` | 不进 CI 门禁 |

### 1.F Bevy / 渲染 / UI / 音频

| 项目/库 | 版本(固定) | 许可 | 用途 | 用于(crate/阶段) | 决策 | 依据(ID/来源) | 风险/备注 |
|---|---|---|---|---|---|---|---|
| `bevy` | **`=0.20.1`** | MIT OR Apache-2.0 | 视图层引擎（窗口/输入/UI/渲染/音频装配） | `wb_render`/`wb_app` / I5 | 采纳 | `C-03/BEVY-01`；`RD-01`；`SF-01` | `[已落盘]` `bevy-bench/Cargo.lock` 锁 0.20.1（MSRV 1.97.1）；`default-features=false`，**发布禁 `audio`/`dev`/`file_watcher`**；升级走独立 PR + 重跑截图回归；精确 feature 集 `[待验证]`（见 §2） |
| `bevy`（旧版触发） | `=0.18.1` | MIT OR Apache-2.0 | 触发条件锁旧版 | 同上 | 条件采纳 | `C-03/BEVY-01` | 仅“已有按 0.18 动工的代码”或“0.20.1 API/生态阻塞”时；当前新仓库未动工 → 0.20.1 |
| `wgpu`（随 Bevy） | 30.0.2 | MIT OR Apache-2.0 | 渲染后端（`bevy_render` 传递） | `wb_render`/`wb_app` 经 Bevy 重导出 | 采纳 | `PERF_BUDGET.md` §1.1；`bevy-bench/Cargo.lock`；`ext-research-rendering-animation.md` §1.1 | `[已落盘]` **纠正“wgpu 31 随 Bevy”**：Bevy 0.20.1 锁 **wgpu 30.0.2**；`wb_render` 不直接依赖 `wgpu` |
| `wgpu`（独立） | 31.0.1 | MIT OR Apache-2.0 | 独立 2D 渲染器 | 仅 `prototype/render-demo` | 拒绝 | `PERF_BUDGET.md` §1.1；`render-demo/README.md` §1 | `[已落盘]` 原型实测口径；引用 EV-P17–P24 须注明“wgpu 31.0.1 非 Bevy”；不进产品依赖 |
| `bevy_ci_testing`（Bevy feature） | 随 Bevy 0.20.1 | MIT OR Apache-2.0 | CI 冒烟：RON 配置 `fixed_frame_time` + 按帧截图 + `Custom(String)` | `wb_app` 测试 / I5 | 条件采纳 | `DT-25` | `[已落盘]` 只截主窗口整屏；输出 `./screenshot-*.png`；正式门禁用自研 `wb_app --screenshot` |
| `bevy_egui` | 0.43.2（egui 0.36，MSRV 1.95） | MIT | 调试面板（`dev_panel` feature 默认关） | `wb_app` dev-only / I5 | 条件采纳 | `DT-32`；`Q-DT-04` | 仅 dev；不进发布构建；是否允许由 Q-DT-04 裁 |
| `bevy-inspector-egui` | 0.38.0 | MIT OR Apache-2.0 | 世界/资源检查器 | `wb_app` dev-only | 条件采纳 | `DT-32` | 仅 `dev_panel` |
| `bevy_gizmos` | 内置 0.20.1 | MIT OR Apache-2.0 | 调试线框/圈/箭头 | `wb_app` dev | 采纳 | `DT-32` | 内置，无需额外依赖 |
| `bevy_ecs_tilemap` | 0.20.0 | MIT | GPU 瓦片图对照 | 仅对照 | 拒绝 | `DT-34`；`RD-02` | tile-per-entity 对 1024²/2048² 不可行；自研分块 mesh |
| `bevy_pixel_camera` | 0.13.0 | MIT OR Apache-2.0 | 像素相机 | — | 拒绝 | `DT-36`；`RD-02` | 停更（仅到 Bevy 0.13）；自研 ~150 行 |
| `bevy_modern_pixel_camera` / `bevy_pixcam` / `bevy_smooth_pixel_camera` | 0.6.0 / 0.20.1 / 0.6.0 | MIT OR Apache-2.0 / MIT / MIT OR Apache-2.0 | 像素相机（备选/参考） | 仅参考 | 拒绝 | `DT-36`；`RD-02` | 体量小、★少；`bevy_pixcam 0.20.1` 的 crates 默认版本仍 0.19.1 `[待验证]` |
| `bevy_light_2d` | 0.11.0 | MIT | 2D 光照参考（SDF/衰减公式） | 仅参考 | 拒绝 | `RD-02`；`RD-15`；`DT §4.1` | 无法线/昼夜/季节；自研单 pass 光照 |
| `bevy_lit` / `bevy_firefly` / `bevy_2d_screen_space_lightmaps` | 0.11.0 / 0.19.0 / 0.20.0 | MIT / MIT OR Apache-2.0 / **non-standard** | 2D 光照 | — | 拒绝 | `RD-02`；`DT §4.1` | 后者许可非标准；`bevy_lit 0.11` 仅到 Bevy 0.19 |
| `bevy_hanabi` / `bevy_enoki` | 0.20.0 / 0.8.0 | MIT OR Apache-2.0 / MIT（crate） | GPU 粒子 | 仅非基准装饰特效 | deferred | `RD-18` | 基准内粒子必须无状态着色器；hanabi 自述重度开发中、wasm 仅 WebGPU |
| `aseprite-loader` | 0.4.2 | MIT OR Apache-2.0 | 解析 `.aseprite`（tags/slices/pivot） | 离线 `tools/pack_atlas` / R4 | 条件采纳 | `RD-07`；`ART_CONTENT_PIPELINE_PLAN.md` §6.2 | 构建期/离线工具，不进运行时；无 bevy 依赖 |
| `bevy_aseprite_ultra` | 0.10.0 | MIT | 开发期 `.aseprite` 热重载 | `wb_app` dev feature / I5 | 条件采纳 | `RD-07`；`DT §1.2` | 仅开发期；0.8.2 的 docs.rs 构建失败；不进基准与发布 |
| `bevy_spritesheet_animation` | 8.0.1 | MIT | 图集帧动画（备选） | 备选 | deferred | `ext-research-rendering-animation.md` §8 | 事件帧须由模拟事件驱动；自建 FSM 为主 |
| `bevy_tweening` | 0.17.0 | MIT OR Apache-2.0 | 补间（UI/相机/装饰） | 可选 | 条件采纳 | §8 选型总表 | 不进模拟/哈希 |
| `bevy_pancam` | 0.22.0 | MIT OR Apache-2.0 | 相机平移缩放（参考） | 可选/参考 | 条件采纳 | §8 选型总表 | 无像素吸附；自研吸附 |
| `bevy_framepace` | 0.23.0 | MIT OR Apache-2.0 | 限帧（基准用） | 可选 | deferred | §8 选型总表 | 非必需 |
| `leafwing-input-manager` | 0.22.0 | MIT OR Apache-2.0 | 输入映射 | 可选 | deferred | §8 选型总表 | 可自研 |
| `bevy_prototype_lyon` | 0.18.0 | MIT OR Apache-2.0 | 矢量选中环/调试图形 | 可选 | deferred | §8 选型总表 | 非必需 |
| `bevy_feronia` | 0.10.0 | MIT | 植被风摆（参考） | 可选参考 | deferred | `RD-19` | 非必需 |
| `bevy_headless_test` / `bevy_birdwatch` / `bevy_mod_screenshot_test` / `bevy_playtest` | 0.2.0 / 0.1.0 / 0.3.0 / 0.40.0 | MIT OR Apache-2.0 / Apache-2.0 等 | Bevy 测试辅助 | 仅借鉴模式 | 拒绝 | `DT-29/30/31` | ★0–2、0.x 预发布；自研薄驱动（~100 行） |
| `image` / `png` | 0.25.10 / 0.18.1 | MIT OR Apache-2.0 | 截图逐像素 diff 解码/编码 | `wb_app` tests / CI（dev） | 条件采纳 | `DT-26` | `[已落盘]` render-demo 用 `png 0.17.16`，bevy-bench 锁 `png 0.18.1`；产品 dev 统一 0.18.1 |
| `dify`（CLI）/ `image-compare` | 0.8.0 / 0.5.0 | MIT | 感知级诊断（非阻塞） | CI 诊断可选 | 条件采纳 | `DT-26` | 不进构建依赖；诊断不参与通过/失败 |
| `dssim` | 3.5.1 | **AGPL-3.0** | 感知 diff | — | 拒绝 | `DT-27` | `deny.toml` ban AGPL；即使 dev 也避免 |
| `pixelmatch` | 0.1.0 | MIT | 图像 diff | — | 拒绝 | `DT-27` | 2021 停更 |
| `texture_packer` / `guillotiere` | 0.30.0 / 0.7.0 | MIT / MIT OR Apache-2.0 | 离线图集打包/atlas 分配器 | 离线 `tools/atlas` / I5/R4 | 条件采纳 | `DT-35` | 不进运行时；输入排序固定保证确定性；锁版本 |
| `usvg` / `resvg` / `tiny-skia` | 0.51.0 / 0.51.0 / 0.12.0 | `[待验证]`（usvg/resvg 未在调研列明）/ tiny-skia BSD-3-Clause | SVG 草稿栅格化 | 离线图标草稿 | 条件采纳 | `RD-12` | 正式图标用 Aseprite 像素直出；`usvg::render_to_png` 不存在，须 `usvg::Tree` + `resvg::render` |
| `bevy_kira_audio` | **`=0.27.1`** | MIT OR Apache-2.0 | 音频（四总线/补间/流式） | `wb_app::audio` / I5–I6 | 条件采纳 | `AUDIO_PLAN.md` §1.2/§1.3；`DT-42` | `[已落盘]` 在线核查：依赖 `bevy_* ^0.20`、`kira ^0.12.1`、MSRV 1.96；features `ogg/flac/wav/spatial/settings_loader`（`default-features=false`）；**必须关 Bevy `audio` feature**；**未在本仓库编译验证 `[待验证]`**（Q-TC-01）；`spatial` 默认拉 `bevy_curve/bevy_math/bevy_transform`，可评估关闭 |
| `kira` | 0.12.6（经 `bevy_kira_audio`） | MIT OR Apache-2.0 | 音频引擎 | 传递依赖 | 条件采纳 | `AUDIO_PLAN.md` §1.2 | 不直接依赖 |
| `bevy_audio` + `rodio` | 0.20.1 + 0.22.2 | MIT OR Apache-2.0 | 内置音频（备选/MVP） | 备选 | deferred | `AUDIO_PLAN.md` §1.2/§1.3 | 无总线/补间/时钟；rodio 正在重写；选它须锁 `=0.20.1` 并改 02 章 feature |
| `cpal` | 0.18.2 | Apache-2.0 | 音频设备（经 kira） | 间接 | 条件采纳 | `AUDIO_PLAN.md` §1.2 | 不裸用；自研引擎不采用 |
| `oddio` | 0.7.4 | MIT OR Apache-2.0 | 音频 | — | 拒绝 | `AUDIO_PLAN.md` §1.2 | 2023-10 后停更；无解码器/无 Bevy 集成 |
| FMOD / Wwise | 商业 | 商业授权 | 商业中间件 | — | 拒绝 | `AUDIO_PLAN.md` §1.3 | 授权/包体成本；仅参考概念 |

### 1.G 脚本 / WASM / 本地 AI 推理（均 deferred 或拒绝）

| 项目/库 | 版本(固定) | 许可 | 用途 | 用于(crate/阶段) | 决策 | 依据(ID/来源) | 风险/备注 |
|---|---|---|---|---|---|---|---|
| `wb_script` crate | — | — | 脚本层 | **保留名，不创建** | 拒绝 | `C-03/CRATE-06`；I-01 裁决 B；`GATE-13` | 仅 `wb_api` 端口预留（`Observation/Intent/HookHost`）；不得出现在任何依赖树 |
| `wasmtime` | LTS **48.0.11**（稳定线 51.0.1） | Apache-2.0 WITH LLVM-exception | WASM mod 运行时（重访：离线/竞技场加速） | deferred | deferred | `DT-41`；`M-05`；`SHARED_CONTEXT.md` §9 | 月度 major、每 12 版 LTS 支持 24 个月；Cranelift 编译/链接成本大（原型 4–5 min）；`[已落盘]` script-bench 实测 51.0.1 |
| `wasmi` | **`=2.0.6`** | MIT OR Apache-2.0 | WASM 确定性解释器（重访默认后端） | deferred | deferred | `DT-41`；`M-05` | 2.0.0–2.0.2 曾 yanked 须锁 `=2.0.6`；首调 +2905 fuel 坑（用 Eager 或预热）；`[已落盘]` script-bench |
| `rhai` | 1.27.0 | `[待验证]`（调研未列） | 脚本 VM（点缀 ≤~20 次/tick） | deferred | deferred | `DT-41`；`M-05`；script-bench | 慢 40–120×；`default-features=false` + `std` 关 ahash/runtime-rng；仅 P3 重访 |
| `extism` | 1.42.0 | BSD-3-Clause | 插件框架 | deferred | deferred | `DT-41` | 底层仍是 wasmtime/wasmer，多一层依赖 |
| `wasmer` / `cargo-component` | 7.6.0 / 0.21.1 | MIT / `[待验证]` | WASM 运行时/组件工具 | — | 拒绝 | `DT-41` | MSRV 1.99 / 活跃度低 |
| `wat` | 1.264.0 | `[待验证]` | WAT 解析 | 仅 script-bench 原型 | 拒绝 | `script-bench/Cargo.toml` | 原型内联手写 WAT 用；不进产品 |
| `wit-bindgen` | 0.64.1 | `[待验证]` | WASM Component guest 绑定 | deferred | deferred | `DT-41` | 仅重访若选 Component Model |
| `wasm-bindgen` | 0.2.130 | MIT OR Apache-2.0 | Web 目标 JS 桥接 | 仅 `wb_app`（可选） | deferred | `DT §4.5` | Web 原型是否保留 `[待验证]`；内核不引入 |
| `tract-onnx` / `tract-core` | 0.23.11 | `[待验证]`（调研未列） | 纯 Rust ONNX 推理（I-02 B1/C 若重访） | deferred | deferred | `I-02` verdict/exploration；INBOX 2026-12-17 | 不引入默认构建；不建 `wb_intuition` crate；MSRV 1.91 |
| `candle-core` / `burn` | 0.11.1 / 0.22.1 | `[待验证]` | 离线训练小 MLP | 离线工具（非运行时） | deferred | `I-02` exploration §4.1 | 不进运行时/默认构建 |
| `ort` / `tch` | 2.0.0-rc.15 / 0.27.0 | `[待验证]` | ONNX/libtorch 绑定 | — | 拒绝 | `I-02` exploration §4.1 | `ort` 仍 rc 且引 C++；`tch` 需 libtorch（GB 级） |

### 1.H 外部工具（离线；不进依赖树）

| 项目/工具 | 版本(固定) | 许可 | 用途 | 用于(crate/阶段) | 决策 | 依据(ID/来源) | 风险/备注 |
|---|---|---|---|---|---|---|---|
| Aseprite | v1.3.18.7（2026-12-15） | **EULA**（$19.99/人；禁再分发二进制；作品归作者） | 像素编辑主线 + CLI 导出 | `tools/art` / R4、I5 | 条件采纳 | `ext-research-art-tools-assets.md` §2.1/§2.2；`TOL-01`；`ART_CONTENT_PIPELINE_PLAN.md` §6.2 | `[已落盘]` 每人一份许可；脚本只调 `ASEPRITE_BIN`，不内置二进制；CI 机需合法安装或预生成物；PixelLab 插件需 ≥1.3.7 |
| Pixelorama | v1.2.4（2026-11-03） | MIT | 零预算备选/CLI 批量导出 | 备选 | 条件采纳 | `X-AT` §2.1；`TOL-03` | Godot 4.8 工程；与 `.aseprite` 互转需经 PNG/JSON |
| LibreSprite | v1.3（2026-10-02） | GPL-2.0（工具本身） | 零预算备选 | 备选 | 条件采纳 | `X-AT` §2.1；`TOL-02` | 仅作外部工具，不链接/不拷源码；GPL 不传染作品；缺 tilemap/slices/Lua/CLI 生态 |
| TexturePacker | 9.0.0 | 商业（$49.99 永久；试用产出禁发布） | 可选打包/pivot/9-patch 可视化 | 可选 | deferred | `X-AT` §2.1；`TOL-07` | 主线仍自研 `pack_atlas` |
| Free Texture Packer | 0.6.7 | MIT | 备选打包/拆图 | 可选 | deferred | `X-AT` §2.1；`TOL-08` | 作者停止功能迭代；Node ≥20.9；CLI 不支持自定义 exporter |
| Tiled | v1.12.2（2026-05-27） | GPL-2.0（应用）；libtiled BSD-2 | 地形/terrain 规则参考、演示关 | 仅参考 | 条件采纳 | `X-AT` §2.1；`TOL-05` | 仅外部参考，不发布其运行时、不链接其代码 |
| LDtk | 1.5.3 | MIT | 关卡/规格参考（Q-AT-07 倾向） | 仅参考 | 条件采纳 | `X-AT` §2.1；`TOL-06` | 不发布其运行时；Haxe 生态 |
| ImageMagick | 版本未固定 `[待验证]` | ImageMagick License（Apache 风格；GitHub NOASSERTION） | 批处理、通道/调色板脚本 | `tools/art` P1 | 条件采纳 | `ext-research-art-asset-sources.md` §5 `TOL-10` | 注意色彩空间/alpha 预乘；固定版本 |
| oxipng | 版本未固定 `[待验证]` | MIT | PNG 无损压缩 `-o 4 --strip safe` | `tools/art` P0 构建步骤 | 采纳 | `TOL-11`；`ART_CONTENT_PIPELINE_PLAN.md` §6.3 | 不改变像素；不保留 ICC/垃圾元数据 |
| zopfli | 版本未固定 `[待验证]` | `[待验证]` | 无损再压（备选） | `tools/art` | 条件采纳 | `ART_CONTENT_PIPELINE_PLAN.md` §6.3 | 备选；压速慢 |
| pngquant | — | 有损量化（libimagequant；GitHub NOASSERTION） | 有损量化 | — | 拒绝 | `TOL-12`；`ART_CONTENT_PIPELINE_PLAN.md` §6.3 | 改调色板产生噪点，违反 ART-T01 |
| Lospec（站/API） | 在线 | **无统一许可字段** | 调色板参考/量化/抖动预览 | 仅参考 | 条件采纳 | `X-AT` §2.1；`TOL-13`；`APK` §6.1 | 只取正文明确 CC0 的或只取颜色数值并致谢；默认自建 P01–P64 |
| PixelLab | SaaS（持续更新） | 商业 SaaS（ToS 2026-10-30；输出可商用，Open RAIL-M 约束） | AI 草稿/变体 | 可选（不进构建） | 条件采纳 | `ext-research-ai-pixel-art-2d-presentation.md` §2.1/§2.6；`TOL-14` | 仅草稿+人工修订+`ai_assisted` 登记；T0 关键轮廓 0%；API key 不入库；ToS 版本入资产记录 |
| Retro Diffusion | SaaS（持续更新） | 商业 SaaS（输出可商用；RD Flow 64 开源权重仅个人非商用） | AI 草稿/限色/拆图 | 可选（不进构建） | 条件采纳 | `AI` §2.1/§2.3；`TOL-15` | 同上；优先用其 Palette/Reducer 辅助；Q-AP-01 做 A/B |
| Pixel Art Fixer | 开源 | MIT | 网格检测+两阶段重建+限色 | `tools/artqa` 可复用 | 条件采纳 | `AI` §2.1/`AP-16` | 可嵌入/借鉴；非生成式 |
| Scenario | SaaS | 商业；条款未取 `[待验证]` | AI 草稿/自训 | — | deferred | `TOL-16` | 未核前不进流程 |
| Krea / Leonardo / Pixelmash / 国内平台 | — | 各商业/平台条款 `[待验证]` | 通用生图/像素化 | 不作主线 | 拒绝 | `AI` §2.1 | 不作主线资产来源 |
| 自研 `tools/artgen` + `tools/artqa` | 自研 | 项目许可 | 幂等 job/内容哈希/预算门/catalog lint/QA 16 项 | R4 / I5 | 采纳 | `AP-16`；`SHARED_CONTEXT.md` §9 M-06 | 硬/警分级；与 CI 绑定 |
| FFmpeg / ffprobe / SoX | 版本未固定 `[待验证]` | FFmpeg 为 LGPL/GPL 构建 | 构建期重采样/归一/编码/`ebur128=peak=true`/`loudnorm` | `tools/audio` / R4 | 条件采纳 | `AUDIO_PLAN.md` §6.2 | **不随游戏分发、不链接进二进制**；固定构建版本 |
| jsfxr | 在线（2026-05-05 仍更新） | Unlicense | 原型期 UI/合成音草稿 | 原型期 | 条件采纳 | `AUDIO_PLAN.md` §6.2；`DT §7` | 定稿进 `synth_sfx` 或人工重制；manifest 记工具与版本 |
| 自研 `synth_sfx` | 自研 | 项目许可 | 参数化合成（风/雨/火/水/UI/神力/元素生物音） | `tools/audio` / R4 | 采纳 | `AUDIO_PLAN.md` §6.2 | 可复现生成；`generator` 字段入 `audio.lock.json` |
| loudness-scanner / LMMS / Bfxr / Audacity / Tenacity | — | — | 音频辅助工具 | — | deferred | 已落盘调研**未核查** | 未在 `AUDIO_PLAN.md`/`ext-research-*` 出现；不得写成已选型；如需用先补调研 |
| `patch-gg/pixelfx` | v0.3.1（commit `5294518`） | MIT（字体除外；Patch Pixel 字体非 MIT） | 像素特效配方/act 参考 | 仅配方参考 | 拒绝 | `ext-research-pixelfx.md` §1.1/§4.7；`Q-PX-10` | 不建依赖；不复制字体；只借配方；Node ≥18（原型 Node 24.11.1，esbuild devDep ^0.25.10 仅画廊） |
| Shadertoy 作品 | 逐作品（常见 CC-BY-NC-SA 3.0） | 多数非商用 | 特效思路 | — | 拒绝 | `ext-research-pixelfx.md` §4.7 | 仅看思路，不复制代码/参数 |
| PixiJS / Phaser / Excalibur | 8.23.0 / 4.3.0 / 1.0.1 | MIT / MIT / BSD-2 | Web 美术/交互原型对照 | 仅原型对照 | 拒绝 | `ext-research-rendering-animation.md` §8 | 不作最终视图层 |

### 1.I CI / 依赖治理

| 项目/库 | 版本(固定) | 许可 | 用途 | 用于(crate/阶段) | 决策 | 依据(ID/来源) | 风险/备注 |
|---|---|---|---|---|---|---|---|
| `cargo-deny` | 0.22.3 | MIT OR Apache-2.0 | advisories/bans/licenses/sources | CI `ci-gates` / I0 | 条件采纳 | `DT-44` | `[已落盘]` MSRV 1.95；`deny.toml` 尚未落盘；bans 与 `cargo tree` 双保险 |
| `cargo-audit` | 0.23.0 | Apache-2.0 OR MIT | RustSec 漏洞审计 | CI | 条件采纳 | `DT-44` | 需联网 advisory DB |
| `cargo-machete` | 0.10.1 | MIT | 未使用依赖 | CI 提交级 | 条件采纳 | `DT-44` | 误报用 `[workspace.metadata.cargo-machete]` |
| `cargo-udeps` | 0.1.61 | MIT OR Apache-2.0 | 未使用依赖（精确） | 夜间 nightly | deferred | `DT-44` | 需 nightly |
| `cargo-semver-checks` | 0.52.0 | Apache-2.0 OR MIT | API 破坏检查 | 发布前（仅对外 crate） | deferred | `DT-46` | 内部 0.x crate 不阻断 |
| `cargo-llvm-cov` | 0.9.4 | Apache-2.0 OR MIT | 覆盖率报告（`--nextest`） | 夜间 | 条件采纳 | `DT-45` | **不设百分比门槛**，只找整块未测模块 |
| `sccache` | 0.21.0 | Apache-2.0 | 编译缓存（Bevy 大依赖树） | 可选 | deferred | `DT §8.3`；`SF §10.3` | Windows MSVC 可用本地磁盘缓存 |
| `bacon` | 3.27.0 | **AGPL-3.0** | 本地后台检查 | — | 拒绝 | `DT §8.3` | AGPL 不进默认工具链 |
| `cargo-hack` | 0.6.48 | Apache-2.0 OR MIT | feature 组合测试 | 可选 | deferred | `DT-46` | 非必需 |
| `actions/checkout` | `@v4`（现行 ci.yml）/`@v6`（调研示例） | `[待验证]` | 检出 | `.github/workflows/ci.yml` | 条件采纳 | `DT-43`；`fix-i0-contract/.github/workflows/ci.yml` | `[已落盘]` 现行用 `@v4`；`@v6` 见 rust-cache README 示例，主版本 `[待验证]`；`fetch-depth: 0` 仅 `--in-diff`/semver 需要 |
| `dtolnay/rust-toolchain` | `@master` + `toolchain: 1.100.1` | `[待验证]` | 安装钉死 toolchain | CI | 条件采纳 | `DT-43`；`fix-i0-contract` P1-2 | **不用 `@stable`**（绕过钉版本）；须在缓存之前 |
| `Swatinem/rust-cache` | `@v2` | `[待验证]` | cargo/target 缓存 | CI | 条件采纳 | `DT-43` | `save-if` 仅 main；Windows 14 GB 盘风险 |
| `taiki-e/install-action` | `@v2` | `[待验证]` | 安装 nextest/mutants/deny 等（`tool@x.y.z`） | CI | 条件采纳 | `DT-43` | checksum 默认开；无预编译二进制会 fallback 编译 |
| `actions/upload-artifact` | `@v4+` | `[待验证]` | 工件（截图/基准/失败现场） | CI | 条件采纳 | `DT-43` | `if-no-files-found: error`；`retention-days`；v3 已退役 |
| `actions/upload-artifact@v3` | — | — | 工件 | — | 拒绝 | `DT-43` | 已退役 |

### 1.J 字体与素材来源（许可白名单；素材不进 Cargo 依赖）

| 项目/库 | 版本(固定) | 许可 | 用途 | 用于(crate/阶段) | 决策 | 依据(ID/来源) | 风险/备注 |
|---|---|---|---|---|---|---|---|
| Fusion Pixel Font | 2026.11.10 | OFL-1.1（字体）+ MIT（构建程序） | 像素 UI 主字体（12/24 px） | `assets/fonts` / R4 | 采纳 | `ext-research-art-asset-sources.md` §4 `FNT-01`；`RD-13/14` | `[已落盘]` 取 `zh_hans` 比例 12px 单 TTF（整包 zip 48.88 MiB 不可全入）；随包附 `OFL.txt`（Copyright (c) 2022, TakWolf）；`FontSmoothing::None`+整数坐标 |
| Ark Pixel Font | 2026.11.10 | OFL-1.1 + MIT | 像素字体回退 | 回退 | 条件采纳 | `FNT-02` | 16px 已废弃；仅 Fusion 缺字回退 |
| Cubic 11 | v1.500（2026-06-27） | OFL-1.1（保留名 “Cubic / 俐方體”） | zh-Hant 回退 | 回退 | deferred | `FNT-03` | 繁体取向，简体缺字风险 |
| Zpix（最像素） | v3.3.0 | **商业**（$1000/产品；禁修改/转换/拆分） | 字体 | — | 拒绝 | `FNT-04`；`RD-13` | 个人免费≠商用免费 |
| DotGothic16 | 在线 | OFL-1.1 | 日文 16px 回退 | 回退 | deferred | `FNT-05` | 中文覆盖有限 |
| Noto Sans SC / Noto Serif SC | 在线 | OFL-1.1 | 正文/图鉴/编年史 | `assets/fonts`（子集化） | 采纳 | `FNT-06`；`ART_CONTENT_PIPELINE_PLAN.md` §1.5 | 整包 OTF 7.95/11.23 MiB，必须按 UI 文案子集化 + CI 测字形覆盖 |
| JetBrains Mono | 在线 | OFL-1.1 | 数字/表格等宽 13 px | `assets/fonts` | 采纳 | `FNT-07` | 与 CJK 混排用回退 |
| Sarasa Mono SC | 在线 | OFL-1.1 | 中文等宽备选 | 备选 | deferred | `FNT-08` | 体积大需子集；同屏 ≤2 字体句柄 |
| Unifont / Silver | — | 未核 `[待验证]` | 16px 替代/英文备选 | — | deferred | `FNT-09/10` | 未核前不进依赖 |
| `pyftsubset`（fonttools） | `[待验证]` | `[待验证]`（调研未列） | 字体子集化 | `tools/art` | 条件采纳 | `ext-research-art-asset-sources.md` §4 | 许可/版本待核；CI 需测字形覆盖 |
| CC0 素材包（Kenney 20 包、0x72、Pixel Adventure 1/2、Buch Colony sim、ansimuz 等） | — | CC0 1.0 | 占位/测试夹具（不替代 T0 原创） | `assets/art` / R4 | 条件采纳 | `APK` §0/§1–§3 | 逐包登记 `source_id`+快照；`art_manifest.json` 100% 登记 |
| OGA-BY 3.0/4.0 素材（OGA 逐条） | — | OGA-BY 3.0/4.0 | 素材来源 | 同上 | 条件采纳 | `APK` §0.2；`AT-02` | 必须按原文署名+许可链接；优先 OGA-BY 3.0 |
| CC-BY 4.0 素材（DawnLike、Zoria、LimeZu Serene Village revamped 等） | — | CC-BY 4.0 | 素材来源 | 同上 | 条件采纳 | `APK` §0.2 | 署名+注明修改+许可链接；不得暗示作者背书 |
| CC-BY 3.0-only 素材（Game-icons.net、Toen's、Ravenmore、700+ RPG Icons 等） | — | CC-BY 3.0（含 anti-DRM） | 素材 | — | 拒绝 | `APK` §0.2/§0.1；`Q-APK-01` | 默认盘外；仅主进程逐条豁免并记录 `drm_clause_waived` 才可 |
| CC-BY-SA / GPL 素材（LPC Base 等） / CC-BY-NC / 商业游戏素材 | — | 传染/非商用/专有 | 素材 | — | 拒绝 | `APK` §0.2；`AT-03/04/06`；`DEV_STANDARDS.md` §12.2 | CC-BY-SA/GPL 仅独立 mod 包且主进程批准；商业素材连下载/描摹/喂 AI 都禁止 |

### 1.K LLM 可选栈（`wb_narrative`，默认关闭；`ext-research-llm-narrative-local.md` **尚未落盘**）

| 项目/库 | 版本(固定) | 许可 | 用途 | 用于(crate/阶段) | 决策 | 依据(ID/来源) | 风险/备注 |
|---|---|---|---|---|---|---|---|
| 本地端点：Ollama / vLLM（OpenAI 兼容 HTTP） | `[待验证]`（未落盘调研） | 各自开源许可 `[待验证]` | 本地小模型推理服务 | `wb_narrative` 外部端点（可选） | deferred | `research-multiplayer-mod-llm.md`（LLM 定位）；`synthesis/themes/17-llm-agent-world-sim.md` N1/§需核验⑤ | 空密钥允许本地端点；本地小模型在 JSON 契约/长上下文稳定率 `[待验证]`；默认 feature 关闭 |
| `llama.cpp` / `llama-cpp-rs` | `[待验证]` | `[待验证]` | 本地推理嵌入 | 候选 | deferred | 未落盘（Q-TC-11） | **无落盘调研，不得写入选型**；须等 `ext-research-llm-narrative-local.md` |
| `mistral.rs` | `[待验证]` | `[待验证]` | Rust 本地推理 | 候选 | deferred | 未落盘（Q-TC-11） | 同上 |
| 远程 API（OpenAI 兼容 / Anthropic） | `[待验证]` | 商业服务条款 | 叙述扩写/编年史 | `wb_narrative`（feature 默认关） | 条件采纳 | `research-multiplayer-mod-llm.md`；`C-03/CRATE-12`；`SAVE-22` | 无 Key 走模板 fallback；响应录制回放（`external_inputs` 段 22，blake3 键控）；LLM 不写世界状态 |
| 模板 fallback（无 LLM） | 自研 | 项目许可 | 失败封闭的确定性叙述 | `wb_narrative` / I6 | 采纳 | `research-multiplayer-mod-llm.md`；themes/17 | 默认路径；`test_mode`/`replay` 走 fallback |

---

## 2. 版本固定建议

> 原则：**直接依赖精确锁 `=x.y.z`**（Bevy 子系统 `=0.20.1`、`ron = "=0.12.3"`、`blake3 = "=1.8.9"` 等）；`Cargo.lock` 入库；升级走独立 PR + 完整 CI + 截图回归 + `cargo deny`（`DT §8.5`；`C-03/BEVY-01`）。**2026-12-18 晚现状**：`[workspace.dependencies]` 已含 `bevy = "=0.20.1"`（仅 `wb_app` optional 引用）；`wb_data`/`wb_mod` 已引入 `serde =1.0.230`、`ron =0.12.3`；**M-14 收口（`9a12f0e`）后不再引入第三方 `blake3`（统一 `wb_core::blake3`）**；内核 crate 仍零第三方。下列模板是**首次引入时**的写法。

### 2.1 `rust-toolchain.toml`（必须）

```toml
[toolchain]
channel = "1.100.1"            # 不用 "stable"；main 已落盘（rust-toolchain.toml）
components = ["rustfmt", "clippy"]
# targets = ["wasm32-unknown-unknown"]  # 仅当启用 Web 目标（Q-TC-11/§4 D-01）
```

### 2.2 根 `Cargo.toml`（workspace）建议

```toml
[workspace]
resolver = "3"
members = [ "crates/wb_core", "crates/wb_api", "crates/wb_data", "crates/wb_path",
            "crates/wb_world", "crates/wb_mod", "crates/wb_render", "crates/wb_sim",
            "crates/wb_save", "crates/wb_net", "crates/wb_narrative", "crates/wb_app",
            "crates/wb_headless" ]          # 13 active；wb_script 不创建
# default-members = ["crates/wb_headless", "crates/wb_app"]  # 可选（SF §10.3；fix-i0 P2-8 未做）

[workspace.package]
version = "0.1.0"
edition = "2024"
rust-version = "1.100"
license = "MIT OR Apache-2.0"      # TBD：待主进程确认并落盘 LICENSE（Q-TC-10）

[workspace.dependencies]
# —— 内核/数据（I2–I4 按授予表逐步启用；未获授予前不得出现）——
serde = { version = "=1.0.230", features = ["derive"] }
ron = "=0.12.3"
serde_ignored = "=0.1.14"
serde_path_to_error = "=0.1.20"
serde_json = "=1.0.157"            # 仅 bench JSON / JSON 侧；不用于存档
thiserror = "=2.0.21"
blake3 = "=1.8.9"
crc32fast = "=1.5.6"
twox-hash = "=2.1.5"              # 或 xxhash-rust =0.8.21（需 deny 放行 BSL-1.0）
zstd = "=0.14.5"
lz4_flex = "=0.14.2"
rayon = "=1.12.0"
indexmap = "=2.15.0"
smallvec = { version = "=1.16.6", features = ["union", "const_generics"] }
arrayvec = "=0.7.9"
fixedbitset = "=0.5.9"
rustc-hash = "=2.1.5"
noise = "=0.9.0"                   # 仅 wb_world 生成期；升级 bump gen_version
spade = "=2.15.1"                  # 仅生成期（可选）
libm = "=0.2.16"                   # 仅必须时；钉版本
arc-swap = "=1.9.5"
crossbeam-channel = "=0.5.17"
tracing = "=0.1.45"
memory-stats = "=1.2.0"
# —— 视图层（仅 wb_render / wb_app；I5 首次引入并扩展 CI 白名单）——
bevy = { version = "=0.20.1", default-features = false, features = [
  # 以下 15 项已在 prototype/render-demo/bevy-bench（=0.20.1）编译通过 [已落盘]：
  "bevy_asset", "bevy_winit", "bevy_window", "bevy_camera", "bevy_render",
  "bevy_core_pipeline", "bevy_sprite", "bevy_sprite_render", "bevy_image",
  "bevy_color", "bevy_log", "bevy_state", "png", "multi_threaded", "std",
  # 以下按需追加，组合未在本仓库编译验证 [待验证]（Q-TC-17）：
  # "bevy_ui", "bevy_text", "bevy_ui_render", "bevy_picking", "bevy_gizmos",
  # "bevy_ci_testing"（仅测试）, "bevy_dev_tools", "file_watcher"（仅 dev）
] }
bevy_kira_audio = { version = "=0.27.1", default-features = false, features = [
  "ogg", "flac", "wav", "spatial", "settings_loader",   # spatial 可评估关闭（Q-TC-01）
] }
# —— dev（仅 [dev-dependencies]；不得进 [dependencies]）——
proptest = "=1.12.0"
proptest-state-machine = "=0.9.0"
proptest-derive = "=0.9.0"
insta = "=1.49.0"
criterion = { version = "=0.8.2", default-features = false, features = ["html_reports"] }
divan = "=0.1.21"
rand_pcg = "=0.10.3"
rand_chacha = "=0.10.0"
rand_xoshiro = "=0.8.2"
pathfinding = "=4.17.0"
rstest = "=0.29.1"
pretty_assertions = "=1.4.1"
assert_cmd = "=2.2.2"
predicates = "=3.1.4"
trybuild = "=1.0.128"
arbitrary = "=1.5.0"
loom = "=0.7.3"
dhat = "=0.3.3"
image = "=0.25.10"
png = "=0.18.1"
bevy_egui = "=0.43.2"
bevy-inspector-egui = "=0.38.0"
puffin_egui = "=0.30.0"
```

- **profile 建议**（`CONTRACTS-R0.md` `C-03/ENV-01`；`SF §10.2`）：`[profile.release] opt-level = 3, lto = "thin", codegen-units = 1, panic = "unwind", debug = "line-tables-only"`；**核心 crate 保留 `overflow-checks = true`**（`[profile.release.package.wb_core] overflow-checks = true` 或等价逐包设置；**当前根 Cargo.toml 未设置，见 §4 D-14**）；`[profile.dev] opt-level = 1`；**禁用 `-C target-cpu=native`**；`[profile.release] panic = "abort"` 仅可用于独立分发 profile（测试档不可，需 `catch_unwind`）。
- **依赖特性纪律**：`wb_data`/`wb_save` 等内核 crate 不得开启会拉入 `std::time`/系统随机/并行运行时的 feature；`serde` 不启 `rc`/`derive` 之外不必要 feature；`smallvec` 勿用 2.0 rc。
- **`bevy` feature 精确集合**：`bevy-bench` 的 15 项已实证编译（无 UI/文本/音频）；`bevy_ui`/`bevy_text`/`bevy_ui_render`/`bevy_picking`/`bevy_gizmos`/`bevy_kira_audio` 组合须 I5 `cargo check` 后回填 02/10 章（Q-TC-17）；**发布构建绝不启用 `audio`/`dev`/`file_watcher`/`bevy_dev_tools`**。
- **成员写法**：`foo.workspace = true`；`[profile.*]`/`[patch]` 只写在 workspace 根。

### 2.3 CI 建议（2026-12-17 调研状态；Action 版本/许可 `[待验证]`）

| 项 | 现行 `game`（main） | `fix-i0-contract` worktree | 建议（本清单/DT-43） |
|---|---|---|---|
| `actions/checkout` | `@v4` | `@v4` | 保留 `@v4` 或升 `@v6`（`[待验证]`）；`--in-diff`/semver 需 `fetch-depth: 0` |
| toolchain | `@master` + `toolchain: 1.100.1`（已按 fix-i0 合并） | `@master` + `toolchain: 1.100.1` | `@master` + `1.100.1`（与 `rust-toolchain.toml` 一致）；先 toolchain 后 cache |
| 缓存 | 无 | 无 | `Swatinem/rust-cache@v2`（`save-if` 仅 main） |
| 工具安装 | 无 | 无 | `taiki-e/install-action@v2`（`tool: cargo-nextest@0.9.154` 等） |
| `--locked` | 无 | clippy/test 已加 | 全部 cargo 命令 `--locked`；`Cargo.lock` 入库 |
| 依赖门禁 | 无 | `deps` job（锁文件仅 13 包 + 禁止边 + `wb_script`） | 保留；**首次加 dev-deps/第三方时须把“锁文件仅 13 包”改为 `cargo tree -e normal` + 分 normal/dev 白名单**（Q-TC-04） |
| `cargo-deny`/`audit`/`machete` | 无 | 无 | `ci-gates` job（`deny.toml` 白名单/ban；advisory；未使用依赖） |
| 工件 | 无 | 无 | `actions/upload-artifact@v4+`（`if-no-files-found: error`、`retention-days`、失败上传 diff/JUnit） |
| 环境变量 | `CARGO_TERM_COLOR` | 同左 | 增 `INSTA_UPDATE: "no"`、`RUST_BACKTRACE: "1"` |
| 仓库文件 | 无 `.gitattributes` | 无 | `.gitattributes`（`* text=auto`；`*.snap`/`*.ron`/`*.json` LF；`*.png`/`*.bin` binary） |

---

## 3. 许可矩阵

### 3.1 代码（Rust crate / workspace）

| 许可 | 处置 | 说明/要求 | 代表（已落盘） |
|---|---|---|---|
| MIT / Apache-2.0 / MIT OR Apache-2.0 | **允许（第一梯队）** | 保留版权与许可文本；`THIRD_PARTY_NOTICES.txt` 汇总 | 绝大多数 crate（bevy、serde、ron、rayon、tokio 系工具等） |
| Apache-2.0 WITH LLVM-exception | **允许** | 与 Apache-2.0 同义务 + LLVM 例外 | `wasmtime`（deferred）；部分 LLVM 相关 crate |
| BSD-2-Clause / BSD-3-Clause / ISC / Zlib | **允许** | 保留版权/许可；BSD-3 不得用作者名背书 | `tiny-skia`（BSD-3）；`slotmap`（Zlib，未采用）；`libtiled`（工具） |
| CC0-1.0 / Unlicense | **允许** | 无署名义务，仍登记 | `blake3`（CC0-1.0 OR Apache-2.0）；`jsfxr`（Unlicense） |
| NCSA | **允许（dev/夜间）** | 仅 `libfuzzer-sys` 带入 | `libfuzzer-sys 0.4.13` |
| BSL-1.0 | **条件允许** | 仅若采用 `xxhash-rust 0.8.21`；须 `deny.toml` 显式白名单 | `xxhash-rust`（备选） |
| Unicode-3.0 | **允许（外围）** | 仅工具链外围（如 `unicode-ident` 等传递） | — |
| MPL-2.0 | **条件允许（仅工具链外围）** | 不静态链接进内核；文件级 copyleft 须保留源码可得性 | 若被 `resvg`/`usvg` 等工具传递拉入 `[待验证]` |
| GPL-* / AGPL-3.0 / LGPL-* | **禁止进入依赖树** | 即使 dev 传递依赖也避免（`dssim` AGPL、`bacon` AGPL）；`cargo-deny` licenses + bans 双保险 | `dssim 3.5.1`、`bacon 3.27.0` 拒绝 |
| CDDL-1.0 | **禁止/需评估** | 仅当 dev 依赖被 `inferno` 拉入时评估 | `inferno`（未采用） |
| CC-BY-NC-* | **禁止** | 非商用 | — |
| 商业许可（EULA/SaaS/商业中间件） | **不进依赖树** | 仅外部工具（Aseprite/TexturePacker/PixelLab 等）且不随仓库分发 | Aseprite、PixelLab、Retro Diffusion |

- **项目自身许可**：根 `Cargo.toml` 当前 `MIT OR Apache-2.0` 为**占位 TBD**（`DEV_STANDARDS.md` §12.1；`fix-i0` P2-6）；主进程确认后落盘 `LICENSE-MIT`/`LICENSE-APACHE`（Q-TC-10）。确认前新增源码不单独声明其他许可。
- **GPL 工具**：Tiled、LibreSprite、FFmpeg（GPL 构建）只作独立外部工具，不链接其库、不拷源码进仓库、不随游戏分发。
- **`#![forbid(unsafe_code)]` 边界**：仅约束 workspace crate；第三方 crate（bevy/wgpu/rayon/zstd 等）内部 `unsafe` 不算本项目代码（`DEV_STANDARDS.md` §3.2 建议加一句澄清，见 §4 D-18）。

### 3.2 字体（OFL-1.1）

| 项 | 要求 | 已落盘字体 |
|---|---|---|
| 允许 | OFL-1.1；随包附 `OFL.txt` 原文；保留版权行；不得单独出售字体文件；修改字体不得使用保留名；字体许可与代码许可隔离（写入 `THIRD_PARTY_NOTICES.txt`） | Fusion Pixel（+MIT 构建程序）、Noto Sans/Serif SC、JetBrains Mono、Ark Pixel、Cubic 11、DotGothic16、Sarasa Mono SC |
| 禁止 | 商用收费/禁修改字体；未授权商业字体；SDF/BMFont | Zpix（$1000/产品，禁修改） |
| 待验证 | 许可未核 | Unifont、Silver |

### 3.3 美术/音频素材与调色板

| 级别 | 许可 | 处置 | 要求/代表 |
|---|---|---|---|
| A | CC0 1.0 | **白名单（第一梯队）** | 无署名义务，仍登记 `source_id`+快照；Kenney、0x72、Pixel Adventure、Buch Colony sim 等；音频 Kenney/Freesound CC0 |
| B | OGA-BY 3.0/4.0 | **白名单（第一梯队）** | 必须按原文署名+许可链接；无 ShareAlike，允许 DRM 平台；OGA 多许可优先 OGA-BY 3.0 |
| C | CC-BY 4.0 | **白名单（第二梯队）** | 署名+许可链接+注明是否修改；不得暗示作者背书；DawnLike、Zoria、LimeZu Serene Village revamped 等 |
| D | CC-BY 3.0-only | **默认盘外（需裁决）** | 含 anti-DRM 条款；仅作者明示豁免或主进程逐条批准并记录 `drm_clause_waived`；Game-icons.net、Toen's 等 |
| E | 自定义 itch/CraftPix/作者许可 | **不进白名单** | 逐包读正文；默认不进主线；仅主进程 `approved_by` 逐包批准并留快照 |
| F | CC-BY-NC / 无许可免费包 | **禁止** | Sprout Lands/Mystic Woods 免费版、Anokolisa 等 |
| G | CC-BY-SA 3.0/4.0、GPL 2.0/3.0 素材、商业游戏素材 | **严禁主线** | 仅独立 mod 包且主进程批准；商业游戏素材（WorldBox/星之海/星露谷等）连下载/描摹/喂 AI 都禁止 |
| H | AI 直接成品 | **仅草稿** | T0 关键轮廓 AI 直接像素 0%；全项目 AI 直接像素/音频 ≤30%；逐帧登记 `ai_assisted`/`ai_tools`/`human_edit_note`；Steam/itch 披露；签名音/命中帧禁 AI 定稿 |
| 调色板 | — | **仅正文明确 CC0 或自建 P01–P64** | Lospec 无统一许可字段，仅参考；不把示例画/调色板当授权素材 |

- 登记流程：`art_manifest.json` / `audio_manifest.json` + `SOURCES.csv` + `CREDITS.csv` + `LICENSES/` 原文快照；CI 校验“未登记即失败”；发版生成 `THIRD_PARTY_NOTICES.txt` + 游戏内 Credits 屏（`AT-02/29`；`AUD-T13`）。
- 音频另守：`AUDIO_PLAN.md` §6.1 白名单（CC0/OGA-BY 3.0+/CC-BY 4.0）；禁 CC-BY-SA/GPL/NC/Sampling+；Freesound 只取 CC0/CC-BY；商业游戏音频（WorldBox、Ashfolk ElevenLabs）不得下载/截取/转写/作 prompt。

---

## 4. 与 `DEV_STANDARDS.md` / `TESTING.md` / CI 的差异清单 + I2–I6 依赖授予表

### 4.1 差异清单（建议改的行；D-01…D-18）

| 编号 | 位置（当前文件/行） | 现状 | 建议改为 | 依据 |
|---|---|---|---|---|
| **D-01** | `game/rust-toolchain.toml`；`DEV_STANDARDS.md` §2.1 “固定方式” | **已解决（2026-12-18 晚）**：main `rust-toolchain.toml` 已 `channel = "1.100.1"`（历史：曾为 `stable`） | 合并 `fix-i0-contract`（已 `channel = "1.100.1"`）；DEV 改为“已固定 1.100.1” | `fix-i0-contract` P1-2；`C-03/ENV-01` |
| **D-02** | `game/Cargo.toml` `members`；`DEV_STANDARDS.md` §2.2 | **已解决（2026-12-18 晚）**：main 已 13 active crate（含 `wb_mod`/`wb_net`/`wb_narrative`；`wb_script` 保留不建）；历史：曾为 10 crate | 合并 fix-i0（13 active + 1 保留名）；DEV 改 13 active、依赖图补 `wb_mod`/`wb_net`/`wb_narrative` | `C-03/CRATE-01..14`；`fix-i0` P1-1 |
| **D-03** | `game/.github/workflows/ci.yml` | `dtolnay/rust-toolchain@stable`；无 `--locked`；无 `deps` job | 合并 fix-i0（`@master`+1.100.1、`--locked`、`deps` job）；再按 §2.3 增 nextest/cache/deny/audit/machete/upload-artifact/.gitattributes | `fix-i0` P1-2/P1-3；`DT-43` |
| **D-04** | `DEV_STANDARDS.md` §2.3 “已定方向” | 列表缺 `serde_ignored`、`serde_path_to_error`、`fixedbitset`、`crossbeam-channel`、`libm`、`spade`、`tracing-chrome`、`memory-stats`、`thiserror` 版本、dev-deps 白名单与版本 | 按本清单 §1/§2.2 补全精确版本；明确“当前零第三方，按 I2–I6 授予表逐步引入” | `DT-37/38`；`SF §10.1`；本清单 §4.3 |
| **D-05** | `DEV_STANDARDS.md` §2.3 “禁用” | 写“`parking_lot` 以外的非审计同步原语需评审” | `parking_lot` 未在已落盘调研/白名单中；改为“`arc-swap 1.9.5`/`crossbeam-channel 0.5.17` 为已审计并发原语；其他同步原语须评审”，避免默认放行 `parking_lot` | `SF §3/§8`；本清单 §1.C |
| **D-06** | `DEV_STANDARDS.md` §2.3 `serde_json` | 仅写“bench JSON 导出” | 补“及 JSON 侧文件（scenario/manifest/bench 报告）校验与 `wb_narrative` 响应解析；仍不用于存档” | `DT-39` |
| **D-07** | `DEV_STANDARDS.md` §2.3 许可白名单 | 未列 `BSL-1.0`/`CC0-1.0`/`NCSA`/`Apache-2.0 WITH LLVM-exception`/`Unlicense`；未列 ban `CDDL-1.0`/`AGPL-3.0`/`CC-BY-NC` | 按 §3.1 补齐；`deny.toml` 同步 | `DT-44`；§3.1 |
| **D-08** | `DEV_STANDARDS.md` §3.2 `#![forbid(unsafe_code)]` | 写“所有 crate 的 lib.rs/main.rs 第一行” | 澄清“仅 workspace crate；第三方 crate 内部 unsafe 不属本项目代码”；并补 `wb_core` 的 `unsafe_code = "forbid"` 已由 workspace lints 继承 | `AUDIO_PLAN.md` §1.1；`fix-i0` |
| **D-09** | `DEV_STANDARDS.md` §12.1 代码许可 | `license = "MIT OR Apache-2.0"` 占位 TBD；无 `LICENSE*` 文件 | 主进程确认后落盘 `LICENSE-MIT`/`LICENSE-APACHE` 并去 TBD | `fix-i0` P2-6；Q-TC-10 |
| **D-10** | `game/Cargo.toml` `[profile.release]` | 未设 `overflow-checks`（默认 false） | 按 `C-03/ENV-01` 为核心 crate 设 `overflow-checks = true`（`[profile.release.package.wb_core]` 等，跑基准验证影响） | `C-03/ENV-01`；`SF §10.2` |
| **D-11** | `DEV_STANDARDS.md` §2.3 `ron`/`serde` | 未写版本；未写 RON 扩展配置纪律 | 写明 `ron = "=0.12.3"`、`serde = "=1.0.230"`；`implicit_some` 用 `ron::Options` 统一配置；避免 `flatten`/untagged 主结构；原型 0.8.1 升级后重录基准 | `DT-37`；INBOX correction |
| **D-12** | `DEV_STANDARDS.md` §3.1 序列化 | 写“RON 字段统一 `deny_unknown_fields`” | 补“需收集未读字段/兼容未来字段处改用 `serde_ignored`；二者不混用；错误包 `serde_path_to_error`” | `DT-38` |
| **D-13** | `DEV_STANDARDS.md` §2.3 已定方向 `noise` | 写 `noise = "=0.9.0"` | 保留；补“仅 `wb_world` 生成期；升级必须 bump `gen_version` 并重录金样” | `SF §6.1`；`DEV_STANDARDS.md` §2.3 已有半句 |
| **D-14** | `TESTING.md` §2 T7 / §1 工具 | 仍写 `iai-callgrind 0.16.2`（EOL） | 改 `gungraun 0.20.1`（仅 Linux/Valgrind 夜间可选）；同步 `DEMO_VALIDATION_PLAN.md` §1.1/§1.2 | `DT-22`；INBOX correction |
| **D-15** | `TESTING.md` §2 “可选增强” | 写“`cargo nextest` 可选但不作为依赖” | 按 `DT-01` 升为 CI/本地首选运行器（`cargo test` 兜底；`harness=false` 走独立 step 或 `libtest-mimic`）；`INSTA_UPDATE=no` + `cargo insta test --unreferenced=reject` | `DT-01/02`；`Q-DT-01/09` |
| **D-16** | `TESTING.md` §2 T1 / `I1_WBAPI_REPORT.md` O-20 | proptest “待依赖评审”，当前用确定性伪随机循环 | I1/I2 任务书给 proptest 依赖授予（dev-only）并接入 T1；`proptest-regressions/` 入仓 | `DT-03/04`；`I1_WBAPI_REPORT.md` O-20 |
| **D-17** | `fix-i0-contract` CI `deps` job（锁文件仅 13 包） | 一旦加入任何 dev-dep（proptest/insta/criterion）或第三方，`Cargo.lock` 将出现外部包名 → 门禁 FAIL | 改为：`cargo tree -e normal` 白名单（按 §4.3）+ 单独 dev 白名单；`Cargo.lock` 全量不再要求“仅 13 包”；并在 I2/I5 首次引入时同步扩展 | Q-TC-04；`DT §8.3` |
| **D-18** | `I1_WBAPI_REPORT.md` O-11/O-16；`fix-i0` 遗留 | `wb_api` `DebugPanel.rows`/`Observation.cues/events` 用 `Vec`（待 `smallvec` 评审）；`blake3` 未引入（`Digest32` 占位） | I2 前完成 `smallvec` 评审与 `wb_core` `blake3` 包装（扩展 R0 允许列/CI 白名单）；或正式记录“改用 `Vec`”的裁决 | `I1_WBAPI_REPORT.md` O-11/O-16；`fix-i0` 遗留 I3/I4 |

> 另：`game/docs/I0_FIX_REPORT.md`、`I1_WBAPI_REPORT.md` 不在 `game/docs/`（在 `game-worktrees/fix-i0-contract/docs/` 与 `game-worktrees/i1-wbapi/docs/`，尚未合并）；`game/docs/TESTING.md` §6.2 的 `host.renderer`/`software_renderer` 口径与 `DT §9.3` 建议一致，无需改。

### 4.2 里程碑 × 依赖授予时点

| 里程碑 | 首次允许引入 | 门禁变化 |
|---|---|---|
| I0–I1（历史基线） | **零第三方**（std-only）；dev 仍用确定性伪随机循环（2026-12-18 晚现状：已进入 I2+，见 §2.2 与文件头“当前仓库事实”） | 零第三方门禁保持（内核 crate 仍零第三方） |
| I1 收尾–I2 | `wb_data`：`serde`、`ron =0.12.3`、`serde_ignored`、`serde_path_to_error`、`thiserror`；dev：`proptest`（+state-machine/derive）、`insta`、`rstest`、`pretty_assertions`；`wb_core` 评审通过后 `blake3`、`smallvec`（`wb_api`）；`wb_headless` dev `assert_cmd`/`predicates` | CI `deps` 门禁改为 normal/dev 分列白名单（D-17）；`cargo deny/audit/machete` 上线；`deny.toml` 落盘 |
| I3 | `wb_world`/`wb_sim`/`wb_path`：`rayon`、`rustc-hash`、`arrayvec`、`fixedbitset`、`indexmap`；`wb_world` 生成期 `noise =0.9.0`（可选 `spade`、`libm`）；dev `pathfinding`、`criterion`、`divan`、`rand_pcg`/`rand_chacha` | 基准基线入仓；`loom` 仅 `cfg(loom)` |
| I4 | `wb_save`：`blake3`、`crc32fast`、`zstd`/`lz4_flex`（可选 feature）、`twox-hash`（或 `xxhash-rust`）、可选 `postcard`；`wb_headless`：`serde_json`、`memory-stats`、`tracing`/`tracing-chrome` | 夜间 `cargo-fuzz`（ubuntu）、`cargo-mutants`、`cargo-llvm-cov` |
| I5 | `wb_render`/`wb_app`：`bevy =0.20.1`（features 子集）、`bevy_kira_audio =0.27.1`（`[待验证]`）、`crossbeam-channel`、`arc-swap`、`tracing`；dev：`bevy_egui`/`bevy-inspector-egui`/`puffin_egui`/`bevy_aseprite_ultra`/`image`/`png`/`bevy_ci_testing` | **扩展 CI 白名单**为“13 workspace + 已批准引擎/工具库”；`cargo tree` 禁止边覆盖 bevy 传递闭包；`dev_panel` 不进 release 检查；截图 job |
| I6 | 全量；`wb_narrative` 若启用：`serde`/`serde_json`/`blake3`/`thiserror`（默认 feature 关）；`gungraun`（Linux 夜间）；`cargo-semver-checks`（对外 crate） | 夜间全套；`deny.toml` bans 覆盖 `bevy_ggrs`/`wasmi`/`wasmtime`/`extism`/`turmoil`/`madsim` |

### 4.3 I2–I6 依赖授予表（每 crate 允许的第三方依赖；**= 上限，不是已引入**）

| crate | 允许的 normal 依赖（第三方） | 允许的 dev 依赖 | 明确禁止 | 首次引入里程碑 |
|---|---|---|---|---|
| `wb_core` | 默认无；`blake3 =1.8.9`、`libm =0.2.16`（仅必须时）、`smallvec`/`arrayvec`/`fixedbitset`（经评审） | `proptest`、`rand_pcg`/`rand_chacha`/`rand_xoshiro`、`insta`、`criterion`、`divan`、`loom`（`cfg(loom)`） | `rand`、`bincode`、`bevy_*`、`rayon`（核心不并行）、`std::time` 依赖 crate | I1 收尾（评审后） |
| `wb_api` | 默认无；`smallvec =1.16.6`（`TYPE-12/13`，待评审） | `insta`、`proptest` | 一切引擎/网络/存储/模拟实现；`bevy_*` | I2 |
| `wb_data` | `serde =1.0.230`、`ron =0.12.3`、`serde_ignored =0.1.14`、`serde_path_to_error =0.1.20`、`thiserror =2.0.21`；可选（deferred）`schemars`、`jsonschema` | `proptest`、`insta`、`trybuild`、`arbitrary`（fuzz 目标） | `bevy_*`、`bevy_asset` 作主加载器、`wb_world`/`wb_sim`/`wb_render`、脚本 VM | I2 |
| `wb_path` | `rustc-hash =2.1.5`（只读查找）、`smallvec`、`arrayvec` | `pathfinding =4.17.0`、`proptest`、`criterion`、`divan` | `wb_world`、`wb_sim`、`bevy_*`、`rand` | I3 |
| `wb_world` | `rayon =1.12.0`、`noise =0.9.0`（生成期）、`libm =0.2.16`（生成期仅必须时）、`spade =2.15.1`（生成期可选）、`rustc-hash`、`smallvec`、`arrayvec` | `proptest`、`insta`、`criterion`、`divan` | `wb_sim`/`wb_path`/`wb_save`/`wb_render`/`bevy_*`/`rand`/`bincode` | I3 |
| `wb_sim` | `rayon =1.12.0`、`thiserror =2.0.21`、`smallvec`、`arrayvec`、`fixedbitset`、`indexmap =2.15.0`、`rustc-hash` | `proptest`、`insta`、`criterion`、`divan`、`puffin`（可选） | `bevy_*`、`wb_render`、`wb_save`、`wb_net`、`wb_script`、`wb_mod`、`wb_narrative`、`rand`、`bincode`、WASM/网络/LLM | I3 |
| `wb_save` | `serde =1.0.230`、`blake3 =1.8.9`、`crc32fast =1.5.6`、`zstd =0.14.5`、`lz4_flex =0.14.2`、`twox-hash =2.1.5`（或 `xxhash-rust`）、`thiserror =2.0.21`、可选 `postcard =1.2.0`、可选 `bytemuck` | `insta`、`proptest`、`arbitrary` | `bincode`、`wb_sim` 实现、`bevy_*`、`rand` | I4 |
| `wb_mod` | `serde`、`ron =0.12.3`、`serde_ignored`、`serde_path_to_error`、`thiserror` | `insta`、`proptest` | `wb_sim` 内部、`bevy_*`、`wb_script` | I6（P1 规划） |
| `wb_net` | 仅 `wb_core`/`wb_api`/`wb_save`（传输实现待 23 章定；`crossbeam-channel` 可选） | `insta`、`proptest` | `wb_sim` 内部、`bevy_*`、`wb_script` | I6（可选 feature） |
| `wb_narrative` | `serde`、`serde_json`、`blake3`、`thiserror`（默认 feature 关；LLM 栈见 §1.K，均 `[待验证]`/deferred） | `insta`、`proptest` | `wb_sim` 内部、`bevy_*`、持世界锁、运行时推理框架进默认构建 | I6（可选 feature） |
| `wb_render` | `bevy =0.20.1`（features 子集，禁 `audio`/`dev`/`file_watcher`）；`wgpu` 仅经 Bevy 重导出 | `bevy_egui`/`bevy-inspector-egui`/`puffin_egui`（`dev_panel` feature）、`insta`、`png`/`image` | `wb_sim`、`wb_save`、`wb_world`、`wb_script`、`wb_egui` 进发布 | I5 |
| `wb_app` | `bevy =0.20.1`、`bevy_kira_audio =0.27.1`（I5/I6，`[待验证]`）、`crossbeam-channel`、`arc-swap`、`tracing` | `bevy_egui`、`bevy-inspector-egui`、`puffin_egui`、`bevy_aseprite_ultra`、`image`、`png`、`insta`、`proptest` | 直接改模拟状态；`wb_script`；发布带 `dev`/`dev_panel`/`file_watcher`/`audio` | I5 |
| `wb_headless` | `serde_json =1.0.157`、`memory-stats =1.2.0`、`tracing =0.1.45`、`tracing-chrome =0.7.2`（可选）、`thiserror =2.0.21` | `assert_cmd`、`predicates`、`insta`、`proptest`、`criterion`、`divan`、`dhat`（可选 feature） | `bevy_*`、`wgpu`、`wb_render`、`wb_app`、`wb_script` | I4 |

---

## 5. 开放问题（Q-TC-01…Q-TC-18）

1. **Q-TC-01（`bevy_kira_audio 0.27.1` 对 Bevy 0.20.1 兼容性 `[待验证]`）**：在线核查（`AUDIO_PLAN.md` §1.2，2026-12-17）显示其依赖 `bevy_* ^0.20`、`kira ^0.12.1`、MSRV 1.96，README 兼容表 `Bevy 0.20 ↔ 0.27`；但**未在本仓库实际编译/播放验证**。I5 首次引入时须：`cargo check` 全量 + 最小播放测试 + 确认关闭 Bevy `audio` feature + 评估是否关 `spatial`（减少 `bevy_curve/bevy_math/bevy_transform` 依赖）；失败则回退内置 `bevy_audio 0.20.1`（接口 ≤1 人周切换，`AUDIO_PLAN.md` §1.3）。
2. **Q-TC-02（LLVM OOM 规避）**：`prototype/render-demo/README.md` §5 记录 rustc 1.100.1 在 `opt-level≥1` 下对“循环内计算 blit 参数并调用泛型 `blit`”触发 `rustc-LLVM ERROR: out of memory`（exit `0xc0000409`）；规避=拆两段式 + `#[inline(never)]` + 独立 `CARGO_TARGET_DIR`（避免共享 `E:\rust\target` 文件锁）。是否在 `DEV_STANDARDS.md` 写入“视图层热循环避免大泛型内联/长函数”的编译规避条款、或升级 rustc 前先复测，`[待验证]`。
3. **Q-TC-03（wgpu 版本口径）**：Bevy 0.20.1 经 `bevy-bench/Cargo.lock` 锁 **wgpu 30.0.2**；`prototype/render-demo` 独立用 **wgpu 31.0.1**。产品只走 Bevy 重导出；02/10/13 章引用 EV-P17–P24 时必须注明“wgpu 31.0.1、离屏无呈现、非 Bevy”（`PERF_BUDGET.md` §1.1 已注）。
4. **Q-TC-04（依赖门禁口径）**：`fix-i0-contract` 的 `deps` job 以“`Cargo.lock` 仅 13 个 workspace 包”实现零第三方门禁；一旦加入 dev-deps 或 `blake3`/`serde`/`ron` 即 FAIL。建议改为 `cargo tree -e normal` 白名单 + dev 白名单，并由主进程裁决 `blake3`/`smallvec`/`thiserror` 的 R0 允许列扩展时点（I1 报告 O-11/O-16）。
5. **Q-TC-05（RON 0.8.1→0.12.3）**：`ron::Options::with_default_extension(...)` 的精确 API 名与扩展常量 `[待验证]`；是否启用 `unwrap_newtypes`（建议不）；升级后 `content-schema` 原型基准与错误快照需重录（INBOX correction）。
6. **Q-TC-06（schemars/jsonschema）**：是否引入以及 `schema/*.json` owner 与漂移检查归属（建议 I2 只上 `serde_ignored`+`serde_path_to_error`，推迟到有外部 Mod/编辑器需求；`Q-DT-08`）。
7. **Q-TC-07（轻哈希二选一）**：`twox-hash 2.1.5`（MIT）vs `xxhash-rust 0.8.21`（BSL-1.0 需 `deny.toml` 放行）；建议 `twox-hash` 保持许可栈简单（`Q-DT-05`）。
8. **Q-TC-08（AI 素材合规）**：Steam/itch 披露口径、中国《标识办法》对离线预生成资产的适用性、`human_edit_ratio ≥ 50%` 可测性、PixelLab vs Retro Diffusion A/B、AI 直接像素/音频 ≤30% 与 T0 0% 的审计方式；需法务/主进程确认（`Q-AP-01/07/08/09`；`AUDIO_PLAN.md` §6.4）。
9. **Q-TC-09（许可白名单边界）**：是否对 CC-BY 3.0-only 素材逐条豁免 anti-DRM（`Q-APK-01`）；`deny.toml` 白名单是否含 `BSL-1.0`/`CC0-1.0`/`NCSA`/`Apache-2.0 WITH LLVM-exception`/`Unlicense`（`DT-44`）；`MPL-2.0` 仅工具链外围的边界。
10. **Q-TC-10（workspace 代码许可）**：根 `Cargo.toml` 仍为 `MIT OR Apache-2.0` 占位 TBD；主进程确认并落盘 `LICENSE*`（`fix-i0` P2-6）。
11. **Q-TC-11（LLM 本地栈未落盘）**：`ext-research-llm-narrative-local.md` 尚未在 `synthesis/blueprint/` 出现（`ext-research-audio-assets.md` 亦未落盘，音频以 `AUDIO_PLAN.md` 为准）；`llama.cpp`/`llama-cpp-rs`、`mistral.rs`、`candle`、`ort`、Ollama 的版本/许可/确定性/离线回放均未核。在调研落盘前不得写入选型；`wb_narrative` 默认关闭，仅 OpenAI 兼容端点 + 模板兜底（`research-multiplayer-mod-llm.md`；themes/17 N1）。
12. **Q-TC-12（CI Action 版本与许可）**：`actions/checkout@v6`、`upload-artifact@v4+`、`rust-cache@v2`、`install-action@v2`、`dtolnay/rust-toolchain@master` 的当前主版本与许可未逐一核实（`DT-43` 标 `[待验证]`）；现行 `ci.yml` 用 `checkout@v4` + `dtolnay@stable`，须按 fix-i0 升 `1.100.1`+`--locked`。
13. **Q-TC-13（截图 runner 与软件渲染）**：`windows-latest` vs `ubuntu-latest`（lavapipe）可用性与逐像素一致性未实测（`Q-DT-03`）；影响 I5 截图门禁与 B10/B11 激活。
14. **Q-TC-14（仅 Linux 工具）**：`cargo-fuzz`、`gungraun`、`loom`（Windows `[待验证]`）在 Windows 开发机不可用/受限；需定夜间 ubuntu job 与基线存放；`cargo-udeps` 需 nightly。
15. **Q-TC-15（外部工具版本固定）**：Aseprite 采购份数/CI 机合法二进制、FFmpeg 构建版本、ImageMagick/oxipng/zopfli 版本、`pyftsubset` 许可、`samply` 许可在已落盘调研中未给出，需补核并固定版本（§1.H/§1.J 已标 `[待验证]`）。
16. **Q-TC-16（未落盘调研）**：`ext-research-llm-narrative-local.md`、`ext-research-audio-assets.md` 未落盘；本清单未引用任何 LN/AA 编号，避免悬空引用；待其落盘后增补 §1.K 与音频工具版本。
17. **Q-TC-17（Bevy feature 精确集合）**：`bevy-bench` 已实证 15 个 feature（无 UI/文本/音频）；`bevy_ui`/`bevy_text`/`bevy_ui_render`/`bevy_picking`/`bevy_gizmos`/`bevy_kira_audio` 组合未编译验证；0.20 子 crate 拆分随版本变，I5 须以 `cargo tree` 实测锁定并回填 02/10 章。
18. **Q-TC-18（`deny.toml` 未落盘）**：`cargo-deny 0.22.3` 的 licenses 白名单与 bans（`bevy_ggrs`/`wasmi`/`wasmtime`/`extism`/`turmoil`/`madsim`/`ggrs`/`dssim`/`inferno` 等）须在 I0/I2 落盘；`cargo-audit` 与 `cargo-deny advisories` 二选一或都跑；`cargo-deny` MSRV 1.95 与 Rust 1.100.1 兼容（`[已落盘]`）。

---

## 6. 来源索引（本清单引用）

- 契约：`CONTRACTS-R0.md` v0.3 §3.1（`C-03/CRATE-01..14`、`CRATE-15`、`BEVY-01`、`ENV-01`、`NET-01`）、§4.6（`GATE-01..15`）。
- 蓝图/方案：`AUDIO_PLAN.md` §0–§1、§6、§9.3；`ART_CONTENT_PIPELINE_PLAN.md` §1.5、§6.2–§6.6、§9.1；`PERF_BUDGET.md` v1.1 §1.1–§1.2、§6.2；`evidence-ledger.md` v1.2 §7.2；`IMPLEMENTATION_PHASE_PLAN.md` §二；`SHARED_CONTEXT.md` §9（M-01…M-06）；`INBOX.md`（`ext-dettest` 2026-12-17T22:30/22:35；`render-demo` 19:12；`content-schema`/`pixelfx` 条目）。
- 扩展调研：`ext-research-deterministic-testing-tooling.md`（§0.3、§1–§8、§9.2 DT-01…50、§9.4、§10）；`ext-research-rendering-animation.md`（§1.2–§1.3、§8、§10 RD-01…24、§11）；`ext-research-sim-foundations.md`（§1.2–§1.3、§2–§10、§12 SF-01…22）；`ext-research-art-tools-assets.md`（§2.1–§2.9、§3、§4）；`ext-research-art-asset-sources.md`（§0.2、§4–§6）；`ext-research-ai-pixel-art-2d-presentation.md`（§2.1、§2.6、§6.4 AP-01…24、§6.5）；`ext-research-pixelfx.md`（§1.1、§4.7、§5.6）；`ext-research-oss-game-mods.md`（§10.1–§10.4 GM-01…22）；`research-multiplayer-mod-llm.md`；`synthesis/themes/17-llm-agent-world-sim.md`；`synthesis/ideas/I-01-.../verdict.md`、`I-02-tiny-decision-models/{verdict,exploration,debate}.md`。
- 原型：`prototype/render-demo/{README.md,Cargo.toml,bevy-bench/Cargo.toml,bevy-bench/Cargo.lock}`；`prototype/script-bench/{README.md,Cargo.toml,Cargo.lock}`；`prototype/content-schema/{README.md,Cargo.toml,Cargo.lock}`；`prototype/sim-core/Cargo.lock`；`prototype/pixelfx-demo/`；`prototype/ai-bench/README.md`。
- 实现仓库（只读核对）：`game/{Cargo.toml,rust-toolchain.toml,.github/workflows/ci.yml}`；`game/docs/{DEV_STANDARDS.md,TESTING.md,ARCHITECTURE.md,I0_REPORT.md}`；`game-worktrees/fix-i0-contract/{Cargo.toml,rust-toolchain.toml,.github/workflows/ci.yml,docs/I0_FIX_REPORT.md}`；`game-worktrees/i1-wbapi/docs/I1_WBAPI_REPORT.md`。
