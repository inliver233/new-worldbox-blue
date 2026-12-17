# ext-research-deterministic-testing-tooling 摘要（2026-12-17）

正文 18,440 汉字，DT-01…50、Q-DT-01…12；来源 `web_refs/ext-dettest/SOURCES.md`。

- 测试：nextest 0.9.154 首选（harness=false 需适配）；insta 1.49.0（INSTA_UPDATE=no、未引用拒绝）；proptest 1.12.0；cargo-mutants 27.1.0（PR 增量）；cargo-fuzz 0.13.2 仅 Linux nightly。
- turmoil/madsim 绑 tokio，仅移植种子故障注入模式；loom 只测自研并发原语。
- 不引入 GGRS/bevy_ggrs（0.22 仅到 Bevy 0.19）等；借鉴 Tickwise 两遍法与 GGRS SyncTest+8 陷阱；哈希 blake3+XXH3+crc32，淘汰 FNV。
- RNG 保留自研 SplitMix64/PCG32；dev 对拍 rand_pcg/rand_chacha。
- Bevy 0.20.1：去 audio、dev/file_watcher 不进发布；bevy_ci_testing RON 配置与 Screenshot API 已实证；正式截图自研驱动，逐像素门禁+摘要快照+dify 诊断；dssim(AGPL) 禁用；新测试 crate 只借模式。
- 性能：criterion+divan+wb_headless bench；iai-callgrind 已 EOL→gungraun 0.20.1；Counting allocator 门禁+memory-stats+dhat/samply/puffin。
- 内容：RON 统一 =0.12.3；serde_ignored+serde_path_to_error；迁移显式链+insta/proptest。
- 瓦片自研；WASM mod 维持 deferred（重访 wasmtime LTS 48/wasmi 2.0.6）；音频维持 AUDIO_PLAN。
- CI：rust-cache@v2+install-action@v2+upload-artifact@v4+；cargo-deny/audit/machete/llvm-cov；CI 基准不作预算验收。
- 合入：DEMO 改 gungraun 并补工具；CONTRACTS-R0 加 dev-deps 白名单+GATE-16；PERF_BUDGET 加 CI 基准纪律；IMPLEMENTATION_PHASE_PLAN 加 impl-I0-ci/testkit。
