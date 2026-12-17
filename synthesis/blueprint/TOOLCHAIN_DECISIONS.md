# 工具 / 依赖 / 版本 / 许可选型权威清单（TOOLCHAIN_DECISIONS）

> **版本**：v1.0（2026-12-18）。**性质**：汇总性权威清单，供 `game/docs/DEV_STANDARDS.md`、`game/.github/workflows/ci.yml`、I2–I6 实现任务书与蓝图 02/13 章引用。**不新增决策**：每行“决策”只复述已落盘契约/调研/裁决（`CONTRACTS-R0.md` v0.3、`AUDIO_PLAN.md`、`ART_CONTENT_PIPELINE_PLAN.md`、`ext-research-*.md`、`prototype/*`、`SHARED_CONTEXT.md` §9 M-01…M-06）的结论；与 R0 冲突时以 R0 为准。
> **数据访问日**：2026-12-17（各外部调研 crates.io/GitHub 抓取日；本清单未新增联网核查）。**当前仓库事实**：`game`（main，10 crate）与 `fix-i0-contract` worktree（13 active＋1 保留名）均为**零第三方依赖**；`CONTRACTS-R0.md` §3.1“允许依赖”是白名单上限，不是已引入。**本清单所有第三方 crate 均为“拟引入/条件采纳”或“仅记录”，不得写成已安装。**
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
| `wb_app` | L4 | 占位（零第三方） | 内部：`wb_core/wb_api/wb_sim/wb_save/wb_render`（feature 可选 `wb_mod/wb_net/wb_narrative`）；`bevy =0.20.1`、`bevy_kira_audio =0.27.1`（I5/I6，`[待验证]`）、`crossbeam-channel 0.5.17`、`arc-swap 1.9.5`、`tracing 0.1.45`；dev：`bevy_egui 0.43.2`、`bevy-inspector-egui 0.38.0`、`puffin_egui 0.30.0`、`bevy_aseprite_ultra 0.10.0`、`image 0.25.10`/`png 0.18.1`、`insta 1.49.0` | `C-03/CRATE-13`；`AUDIO_PLAN.md` §1.3；`DT-32/42` |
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
