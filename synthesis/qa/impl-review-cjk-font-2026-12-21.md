# 实施审校：feat/cjk-font-render @ 1a2396f（纯 Rust CJK 字体图集：Fusion Pixel → Noto 子集 → bitmap8）

> 审校：review-fixes-b（独立审校子进程）｜日期：2026-12-21｜审校时 main = `ecfd0ba`、feat/v0-app-three = `738d719`（另有 `feat/v0-app-three-r1` = `e658413`）
> 分支：`feat/cjk-font-render`，任务书写 `@2fc8d2f`，审校中作者推进到 **`1a2396f`**（`2fc8d2f` 为字体图集本体；`1a2396f` 追加 `--lang/WB_LANG` 中文 UI、真实字宽布局、面板像素截断换行与 Agent Note）。本报告以 **1a2396f** 为准，`2fc8d2f` 已单独实测并记录差异。

## 0. 结论

**有条件通过（Conditional Pass），8.5/10，P0=0 / P1=2 / P2=5。**

- 纯 Rust 自研 SFNT/glyf、CFF Type 2、PNG/zlib inflate、定点扫描线光栅器 + `Mutex<HashMap<(char,scale)>>` 惰性缓存：零新增第三方依赖、零 `unsafe`、非测试代码零 `unwrap/expect/panic`、全边界检查（inflate 50M 守卫、PNG 宽高 ≤4096、CFF 递归 ≤16、glyf 复合 ≤8）；D46 回退链 Fusion Pixel → Noto 子集 → bitmap8 → 内置 5×7 严格实现；字体资产与 CREDITS/SOURCES/OFL 均为 main 既有（`i6-fonts-ui-assets`），本分支未改资产、未改 `Cargo.toml/Cargo.lock`。
- **真正接入主循环**（D40 口径）：`font.rs` 的 `draw_text/draw_text_centered/text_width/text_height` 被 `raster.rs::bake_ui_frame` 与 `screens/widgets/panels` 调用，`CpuUiBackend` 渲染成 UI 纹理供 Bevy 主循环显示；`--lang zh`/`WB_LANG=zh` 在字体可加载时启用中文（`try_set_lang`），不可用时回退英文避免豆腐块；`L` 键沿用 `state.toggle_lang()`。`t6_all_i18n_zh_and_en_text_rasterizes` 对 `ALL_KEYS` 全部中英文逐字验证有字形且非空，回归覆盖强。
- 对 main `ecfd0ba`：`merge-tree` **exit 0 零冲突**。对 `feat/v0-app-three`：`lib.rs` 1 处文本冲突（`AppConfig` 的 `lang` vs `script_log`/`shot_set` 字段与默认值，并集即可）；对 `feat/v0-app-three-r1` 另加 `ui/font.rs`（见 P1-1）。

## 1. 元数据与冲突

| 项 | 值 |
|---|---|
| 分支 tip | `1a2396f`（`2fc8d2f` 字体图集 → `1a2396f` zh UI/布局/note）；base `9dc0e00` |
| `2fc8d2f` diff --stat | 7 文件 +3210/−19：`ui/font.rs`（+77/−19）、`ui/font/{atlas 373, bitmap8 647, cff 716, raster 449, sfnt 577}.rs`、`tests/cjk_font.rs` 371 |
| `1a2396f` 增量 | 20 文件 +390/−84：`app_shell.rs`、`hud/{mod,toast,top_bar}.rs`、`lib.rs`、`panels/{chronicle,inspector,mod,power_picker,save_load}.rs`、`screens/mod.rs`、`ui/{i18n,widgets}.rs`、`font/{atlas,bitmap8,cff,raster,sfnt}.rs` 小修、`tests/cjk_font.rs`、Agent Note |
| `git merge-tree main 1a2396f` | **exit 0**，零冲突 |
| `git merge-tree feat/v0-app-three 1a2396f` | **exit 1**：`crates/wb_app/src/lib.rs`（`AppConfig` 字段/默认值并集：`lang` + `script_log`/`shot_set`） |
| `git merge-tree feat/v0-app-three-r1 1a2396f` | exit 1：`lib.rs` + `ui/font.rs`（r1 已合 `main` 后 `font.rs` 有 `cjk_font_available` 探测改动） |

## 2. 实测

- `cargo test -p wb_app --no-default-features --locked`（`2fc8d2f`）：lib **77 passed** + `cjk_font` **7 passed** + `save_roundtrip` 1 passed。
- `cargo test -p wb_app --no-default-features --locked`（`1a2396f`）：lib **78 passed** + `cjk_font` **7 passed** + `save_roundtrip` 1 passed，exit 0。
- `cargo clippy -p wb_app --no-default-features --all-targets --locked -- -D warnings`（`1a2396f`）：exit 0，0 warning。
- `cjk_font.rs` 7 测：`t1` 回退链加载（Fusion→Noto→bitmap8 顺序、`global_atlas().is_some()`、`font_source()=="assets/fonts"`、行高 12/24）；`t2` 常见汉字「新世界盒存档」12 px 11×11/advance 12、互异、有墨，24 px 22×22 逐像素 = 12 px 最近邻 2×；`t3` 回退链（ASCII→Fusion、`✓`→Noto、`✗`→bitmap8、`😀`/`U+0378`→`None`、空格 advance 6）；`t4` 两次独立加载光栅化一致、缓存与纯光栅化一致、整段绘制逐字节一致；`t5` 中文绘制点亮像素 >200、真实前进宽度、居中对称、越界/负坐标/空串/控制字符不 panic；`t6` i18n 全量 zh/en 逐字可光栅化非空；`t7` 可选样张。
- 试合并验证：`wt-merge-cjk`（base `9dc0e00` 合 `1a2396f`）自动合并成功，`cjk_font` 7 passed（与分支一致）。

## 3. 正确性审阅

### 3.1 字体解析/光栅化
- `sfnt.rs`：版本校验（`0x00010000`/`true`/`OTTO`）、表数 ≤512、`head/hhea/maxp/cmap/hmtx` 必需；`cmap` format 4/12 按原始字节二分/分段查表；`glyph_index` 过滤 `gid==0` 与 `>= num_glyphs`；`advance_px` 四舍五入；`loca` 短/长格式；`glyf` 简单+复合字形（深度 ≤8、2.14 定点仿射 `Affine`）；所有切片用 `.get()`/`checked_add`，坏数据 `None/Err`。`CFF ` 缺失回退判定清晰（`glyf`+`loca` → TrueType，否则 CFF）。
- `cff.rs`：CFF INDEX/DICT、CID FDArray/FDSelect/Private DICT、Type 2 charstring（rmoveto/hmoveto/vmoveto、rlineto/hlineto/vlineto、rrcurveto、rcurveline/rlinecurve、vv/hh/vh/hvcurveto、hintmask/cntrmask 跳过、callsubr/callgsubr、flex 族、endchar、宽度剥离）；递归深度 ≤16；`chunks_exact` 已换 `as_chunks::<N>()` 消除 panic 面。**注意**：charstring 解释使用 `f32`（Type 2 规范本身是浮点），在同一平台逐字节确定（`t4` 双跑一致），但跨平台/跨编译器的 `f32` 舍入不保证与整数路径同等强度（P2-1）。
- `raster.rs`：字体单位 → 1/64 px 定点、y 翻转、二次/三次贝塞尔自适应离散（深度 ≤10）、非零环绕、每行 8 子扫描线 + 解析水平覆盖、`i64` 中间量；`binary=true` 50% 阈值二值化（Fusion Pixel 像素硬边）；**纯整数，无浮点**。
- `bitmap8.rs`：手写 JSON 扫描（仅取 `cp/rect/advance/blank`）与 PNG 解码（zlib inflate stored/fixed/dynamic Huffman、5 种行滤波、8-bit RGBA 非隔行）；`w,h > 4096` 拒绝；`inflate_block` 有 50M 输出守卫与距离越界检查；失败返回 `Err`。
- `atlas.rs`：`load_from_dir` 单个字体缺失/损坏跳过，至少一个可用即成功；`glyph(ch, scale)` 先查缓存（命中即 `Arc` clone），未命中纯光栅化后写缓存（缺失也缓存 `None`）；`draw_text` 逐字符 `glyph` + alpha 混合 `blend_px` 裁剪；`advance/text_width/line_height(12*scale)/baseline(10*scale)`；`text_width` 不触发光栅化（只用 `hmtx` 前进宽度）——布局热路径无光栅化开销。

### 3.2 接入与 D46
- `font.rs`：`cjk_font_dir()` 顺序 `WB_FONT_DIR` → `CARGO_MANIFEST_DIR/../../assets/fonts` → `assets/fonts` → `cwd/assets/fonts`；`global_atlas()` 进程级 `OnceLock<Option<FontAtlas>>`；`draw_text/draw_text_centered/text_width/text_height` 有 atlas 走真实字形，否则回退内置 5×7（旧路径保留）；`cjk_font_available() = global_atlas().is_some()`（由「目录存在」升级为「可加载」）；`glyph()` 5×7 保留给旧单测/兜底。
- D46 单一真源：只读 `assets/fonts/`，未新增派生字体资产，未动 `assets/ui`；回退链 Fusion Pixel → Noto 子集 → bitmap8 → 5×7 与 D46 一致。
- 许可合规：`assets/fonts/CREDITS.md`、`SOURCES.csv`、`OFL.txt`、`LICENSES/{ark-pixel,cubic-11,galmuri,noto-sans-sc}` 为 main 既有（`b484d9e`），本分支零修改、零新增素材、零新增第三方依赖（`Cargo.toml`/`Cargo.lock` 未改）。自研解析器无第三方代码。
- `--lang en|zh`（`WB_LANG`）解析在 `lib.rs::parse_args`，`AppRuntime::new` 在 `try_set_lang(Zh)` 成功时设 `state.lang` 与 `world_name="新世界盒"`；i18n 新键 `hud.seed/hud.world/new.land` 替换硬编码 `SEED/WORLD/BYTES`；`hud.hint` 收紧单行；HUD/toast/tooltip/菜单标题按 12 px 行高与真实字宽重排；面板 `truncate_px/wrap_lines_px` 按像素预算截断换行；`app_shell` 新增 `t0_lang_zh_cli_enables_chinese_ui_and_draws_cjk` 实测中文主菜单标题/按钮文案与像素。

## 4. 确定性
- `raster.rs` 纯整数定点；`atlas.rs` 缓存只存结果不改结果（`t4` 对比缓存路径与纯光栅化一致）；两次独立 `FontAtlas::load_from_dir` 光栅化结果 `PartialEq` 相等；整段绘制两次逐字节一致。CFF 路径含 `f32`（P2-1）。字体图集不进模拟哈希/存档，属表现层。

## 5. 性能
- 惰性光栅化 + 按 `(char, scale)` 缓存：首帧为实际用到的码点各光栅化一次（UI 语料 ~600 字 × 1–2 档），之后 O(1) 查表；`text_width` 不触发光栅化；`draw_text` 每字符 1–2 次 `Mutex` 锁（非竞争，µs 级）。测试 7 项总耗时 0.02–0.22 s，可接受。
- 缓存无上限（按实际渲染码点增长，~150 KB 量级，可接受）；`glyph()` 命中与插入分两次加锁（P2-3）；`draw_text` 每字符加锁可批量读锁优化（P2-3）。

## 6. P0 / P1 / P2

| 级别 | 项 | 位置 | 必改/说明 |
|---|---|---|---|
| **P1-1** | 与 `feat/v0-app-three` 合并冲突：`lib.rs` `AppConfig`（`lang` vs `script_log`/`shot_set` 字段与 `Default`）并集；与 `feat/v0-app-three-r1` 另加 `ui/font.rs` 冲突 | `crates/wb_app/src/lib.rs`、`ui/font.rs` | 合并 app-three 时解决（并集）；注意 app-three 的 `--shot-set`/`--script-log` 解析与本分支 `--lang` 互不影响 |
| **P1-2** | 英文 UI 布局度量改变：`text_height` 7×scale → 12×scale、`text_width` 改比例前进宽度，HUD/菜单/面板坐标重排；`tests/screenshots/*.json` 既有 golden 指标（`v0_12_hud_metrics.json`、`v0_first_screen_metrics.json`、`v0_10_metrics.json`）未重录 | `ui/font.rs`、`hud/*`、`screens/mod.rs`、`panels/*` | 合并后须重录截图基线（`--screenshot-script hud|screens` 与 v0_10 集），否则 `screenshot_regression`（ignored）与 verify_v0 截图基线与现状不一致 |
| P2-1 | CFF Type 2 解释用 `f32`；同平台确定，跨平台/跨编译器舍入不保证（仅影响 Noto 子集回退字形） | `ui/font/cff.rs` | 可接受；如需强跨平台可改定点 |
| P2-2 | 打包 exe 在仓库外运行时 `cjk_font_dir` 仅靠 cwd `assets/fonts` 命中，否则回退 5×7（与 main 现状一致） | `ui/font.rs:409-428` | 发布打包时把 `assets/fonts` 随包或设 `WB_FONT_DIR` |
| P2-3 | `glyph()` 命中/插入两次加锁、`draw_text` 每字符加锁；缓存无上限 | `ui/font/atlas.rs:244-256, 311-345` | 低风险优化项 |
| P2-4 | 自研解析器只覆盖本资产子集（不支持点匹配复合字形、`seac`、CFF2/可变字体、非 RGBA8/隔行 PNG）；13/16 px Noto 档未接布局 | `sfnt.rs`/`cff.rs`/`bitmap8.rs` | 已写入 Agent Note 上限；换字体/扩语料需复跑 `cjk_font` |
| P2-5 | `global_atlas` 进程级 `OnceLock` 不可重置（测试只能依赖进程环境）；`WB_FONT_DIR` 运行期改无效 | `ui/font.rs:433-441` | 可接受；测试用同一进程一致 |

## 7. 合并建议
1. `git merge 1a2396f` 到 main：零冲突（实测 `merge-tree main 1a2396f` exit 0）。
2. 合并 `feat/v0-app-three` 时：`lib.rs` `AppConfig` 并集（`lang` + `script_log` + `shot_set` 及默认值）；`parse_args` 两分支选项并存；`app_shell.rs` 的 `AppRuntime::new` 中文初始化与 app-three 的 `art` 字段并存。
3. 合并后复跑 `cargo test -p wb_app --no-default-features --locked`（lib 78 + `cjk_font` 7 + `save_roundtrip` 1）与默认 features `cargo check -p wb_app --all-targets --locked`（bevy_view）；重录 `tests/screenshots/*` 基线并跑 `verify_v0` 截图项。
4. 可选：`--lang zh` 截图标定（作者产物在 `tmp/recovery/cjk-shot/zh*/`）。

## 8. 验证清单
- `git -C game merge-tree --write-tree --name-only main feat/cjk-font-render`（1a2396f）→ exit 0。
- `git -C game merge-tree --write-tree --name-only feat/v0-app-three feat/cjk-font-render` → `crates/wb_app/src/lib.rs`（exit 1）。
- `cargo test -p wb_app --no-default-features --locked`（1a2396f）→ 78 + 7 + 1 passed；`clippy -D warnings` exit 0。
- `2fc8d2f` 同口径 → 77 + 7 + 1 passed。
- 日志：`E:/新worldbox项目调查/tmp/review-fixes-b/logs/cjk-*.log`。
