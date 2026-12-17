# I5 wb_render 审校摘要（fb3d3e9）

结论：**有条件通过**，8.3/10；**P0×0、P1×2、P2×14**。详版 `synthesis/qa/impl-review-i5-wbrender.md`。

复核全绿：fmt/clippy -D warnings/test（wb_render 89+1 doctest、wb_app 5）；默认 feature 下 `cargo tree -e normal/-e all` 0 第三方（bevy 为 wb_app 可选依赖、`bevy_view` 默认关），**当前 main（1736fc8）deps 门禁实测通过**（报告 Open-1 “会 FAIL” 已过时）；unsafe 扫描 0 命中；实跑预编译 Bevy 二进制复现截图：1280×720、991 实例、2 draw calls、过绘 1.051×、30 色，SHA-256 与提交 PNG 逐字节一致；基准三次中位（20k 0.867 ms、50k 2.193 ms、裁剪 1.7/4.7 µs、相机 12.4 µs）复核吻合。

P1：① 四季色偏 `SeasonTint::for_season`（lighting.rs:70-100）与 10 §5.6 表（#7fd88a/0.12 等）不一致且未登记；② bevy 写在 wb_app/Cargo.toml 而非根 `[workspace.dependencies]`，`DEV_STANDARDS §2.4` 要求的白名单/TOOLCHAIN_COMPLIANCE_REPORT 未同步（主进程处理）。

主要 P2：`build_chunk_mesh` 忽略 `art`、tile.wgsl 采样占位；Low 档阴影全关；SortKey Ord 与打包序不一致；`visible_chunks` 空网格下溢；`--help` exit 2；`build_scene` 每帧重生成图集；WGSL 未做解析校验。

可合并性 PASS：基于 9d94a75、main 现 1736fc8，`merge-tree` 仅 `Cargo.lock` 冲突（main 加 1 行 wb_save→wb_world）；建议合并后保留 Bevy 条目并补该行/离线重生成 lock 再跑 `--locked` 门禁；保持 `bevy_view` 默认关，CI 另设可选 bevy_view job。
