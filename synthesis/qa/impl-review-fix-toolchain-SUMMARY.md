通过，可快进；P0×0 P1×0 P2×6。报告 synthesis/qa/impl-review-fix-toolchain.md。
仅6文件（docs/CI/Cargo.toml），无代码/依赖/lock改动。
fmt/clippy/test全绿（220 passed）；其余门禁全过；toolchain=rustc。
D-01..18吻合（12/4/2）；Bevy 0.20.1/wgpu 30.0.2、TBD正确。
P2：缺.gitattributes；白名单非per-crate；D-07分类；提交type；proptest缺feature；TESTING前瞻命令。
合并：main即父提交，无冲突。
