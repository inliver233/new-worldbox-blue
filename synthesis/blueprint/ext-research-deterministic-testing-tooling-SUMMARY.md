# ext-research-deterministic-testing-tooling 摘要（2026-12-17）

范围：I1–I6 的确定性测试、回放/desync 诊断、Bevy 0.20.1 无头测试与截图对比、像素渲染/瓦片/WASM、性能内存、内容校验/Mod、音频、CI。正文 `ext-research-deterministic-testing-tooling.md`（18,456 汉字；DT-01…DT-50；Q-DT-01…12）；来源 `web_refs/ext-dettest/SOURCES.md`（158 crate、65 仓库、69 页，2026-12-17）。

## 核心结论
1. 测试栈：`cargo-nextest 0.9.154` 首选（`harness=false` 需 nextest 接口/`libtest-mimic`），`cargo test` 兜底；`insta 1.49.0`（显式 `INSTA_UPDATE=no` + `--unreferenced=reject`）；`proptest 1.12.0`（+state-machine 0.9.0）；`cargo-mutants 27.1.0`（PR `--in-diff`、夜间全量，不设得分门槛）；`cargo-fuzz 0.13.2`+`arbitrary 1.5.0` 仅 ubuntu nightly（libFuzzer 不支持 Windows）。
2. 确定性模拟：`turmoil 0.7.2`/`madsim 0.2.34` 绑 tokio，只移植“单线程世界+种子故障注入+hold/release 检视”模式到 `wb_headless fault/chaos`；`loom 0.7.3` 仅 `cfg(loom)` 自研并发原语，`shuttle 0.9.12` 备选；整模拟不做并发模型检查。
3. 回放/锁步：不引入 GGRS/bevy_ggrs（**bevy_ggrs 0.22 只到 Bevy 0.19，0.20 需 main**）/naia/bevy_replicon/lightyear/bevy_save；借鉴 Tickwise 0.2.2 两遍法（轻哈希每 tick→首分歧 tick→dump 字段 diff→退出码 0/1/2）与 GGRS SyncTest + 8 条 pitfalls 检查表；哈希三段式 blake3 1.8.9 全量 + XXH3 轻量（建议 twox-hash MIT）+ crc32fast；FNV-1a 淘汰。
4. RNG 维持自研 SplitMix64/PCG32，dev 用 rand_pcg 0.10.3/rand_chacha 0.10.0 参考向量；禁 StdRng/SmallRng/thread_rng。
5. Bevy 0.20.1：`default-features=false`，去 `audio`、`dev`/`file_watcher` 不进发布；`bevy_ci_testing` feature 的 RON 配置（`fixed_frame_time`+按帧 `NamedScreenshot`/`ScreenshotAndExit`/`Custom`）与 `Screenshot::primary_window()`/`save_to_disk` 已实证；正式截图用自研 `wb_app --screenshot`；严格逐像素门禁 + 摘要 JSON insta + dify/image-compare 仅诊断；dssim(AGPL)不采用；bevy_headless_test/playtest/birdwatch/mod_screenshot_test 极新（★0–2），只借模式不依赖。
6. 性能：正式 criterion 0.8.2 + 迭代 divan 0.1.21 + `wb_headless bench`；**iai-callgrind 0.16.2 已 EOL，后继 gungraun 0.20.1（Linux/Valgrind 夜间可选）**；内存门禁用自研 Counting allocator，memory-stats 1.2.0 进报告，dhat 0.3.3 仅剖析；samply 0.13.1（Windows）+ puffin_egui（dev_panel）。
7. 内容：RON 统一 `=0.12.3`（原型 0.8.1 升级；0.9 格式变更/0.11 SpannedError/0.12 移除 Base64Error）；`serde_ignored 0.1.14`+`serde_path_to_error 0.1.20`；schemars/jsonschema 仅 JSON 侧可选；迁移显式链+insta 夹具+proptest。
8. 像素/瓦片/音频/WASM：瓦片自研 chunked 层（bevy_ecs_tilemap 0.20.0 仅对照）；图集离线 texture_packer 0.30.0/guillotiere 0.7.0；维持 AUDIO_PLAN（bevy_kira_audio 0.27.1，关 `audio`；Kenney CC0、Freesound CC0/CC-BY、禁 CC-BY-NC/Sampling+）；WASM mod 维持 deferred，重访选型 wasmtime LTS 48.0.11 / wasmi 2.0.6 / extism 1.42.0。
9. CI：rust-cache@v2（先 toolchain）+ install-action@v2 + upload-artifact@v4+；cargo-deny 0.22.3（白名单含 BSL-1.0/NCSA/CC0-1.0/Apache-LLVM，禁 AGPL/CDDL）+ cargo-audit 0.23.0 + cargo-machete 0.10.1 + cargo-llvm-cov 0.9.4（仅报告）；GitHub 公共 runner 4C/16GB/14GB 盘，CI 基准不作 4 ms 预算验收。

## 需合入的修正
DEMO_VALIDATION_PLAN/ext-sim-foundations 的 iai-callgrind→gungraun；DEMO §1.2 补 nextest/mutants/fuzz 与 insta 环境；CONTRACTS-R0 增 dev-deps 白名单与 GATE-16 工具链锁定；PERF_BUDGET 补 CI 基准纪律；IMPLEMENTATION_PHASE_PLAN 增 `impl-I0-ci`/`impl-I0-testkit`。
