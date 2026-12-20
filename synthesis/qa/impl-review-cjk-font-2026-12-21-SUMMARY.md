# 实施审校摘要：feat/cjk-font-render @ 1a2396f

- **结论**：有条件通过（Conditional Pass）｜**评分 8.5/10**｜**P0=0 / P1=2 / P2=5**
- **分支**：`feat/cjk-font-render`，任务书写 `@2fc8d2f`，审校中作者推进到 **`1a2396f`**（`2fc8d2f` 字体图集 + `1a2396f` `--lang/WB_LANG` 中文 UI、真实字宽布局、面板像素截断换行、Agent Note）；base `9dc0e00`。
- **冲突**：对 main `ecfd0ba` **零冲突**（exit 0）；对 `feat/v0-app-three` 冲突 1 文件 `crates/wb_app/src/lib.rs`（`AppConfig` 的 `lang` vs `script_log`/`shot_set` 并集）；对 `feat/v0-app-three-r1` 另加 `ui/font.rs`。
- **实测**：`wb_app --no-default-features` 全测：`1a2396f` **78 lib + 7 `cjk_font` + 1 `save_roundtrip` passed**（`2fc8d2f` 为 77+7+1）；`clippy -p wb_app --no-default-features --all-targets --locked -- -D warnings` exit 0 / 0 warning；试合并 base 后 `cjk_font` 7 passed。
- **核心判定**：
  - 纯 Rust SFNT/glyf + CFF Type 2 + PNG/zlib inflate + 定点扫描线光栅器，零新增第三方依赖、零 `unsafe`、非测试代码零 unwrap/expect/panic；inflate 50M 守卫、PNG ≤4096、CFF 递归 ≤16、glyf 复合 ≤8。D46 回退链 Fusion Pixel → Noto 子集 → bitmap8 → 5×7 严格实现；字体资产与 CREDITS/SOURCES/OFL 为 main 既有（本分支未改，无许可问题）。
  - **真接入主循环**：`draw_text/text_width/text_height` 经 `raster::bake_ui_frame` / `CpuUiBackend` 进入 Bevy 主循环 UI 纹理；`--lang zh`/`WB_LANG` 在字体可加载时启用中文，否则回退英文；`t6_all_i18n_zh_and_en_text_rasterizes` 对全量 zh/en 文案逐字验证有字形非空；`app_shell` 新增中文主菜单像素测试。双跑确定性（整数光栅 + 缓存一致）通过。
  - **P1-1**：与 app-three 合并冲突（`lib.rs` `AppConfig` 字段并集；r1 另加 `ui/font.rs`）。
  - **P1-2**：英文布局度量改变（`text_height` 7→12、`text_width` 比例前进宽度，HUD/菜单/面板重排），`tests/screenshots/*.json` 既有 golden 未重录 → 合并后须重录截图基线并复跑 `verify_v0`。
  - P2：CFF 用 `f32`（跨平台舍入）；仓库外 exe 字体查找依赖 cwd；`glyph()`/`draw_text` 逐字符加锁与缓存无上限；解析器子集上限（已声明）；`global_atlas` `OnceLock` 不可重置。
- **报告**：`synthesis/qa/impl-review-cjk-font-2026-12-21.md`；日志 `tmp/review-fixes-b/logs/cjk-*.log`。
