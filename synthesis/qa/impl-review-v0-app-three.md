# V0 App 三合分支（v0-10b 资产绑定 + v0-14 输入/脚本 + main v0-12 HUD）—— 独立审校报告（task `review-app-three`）

> 审校对象：`feat/v0-app-three` @ `738d71992cfebb59b042b5415c3297e1d730b97d`（worktree `E:/新worldbox项目调查/game-worktrees/v0-app-three-merge`，审校前后 `git status --porcelain` 空）。
> 拓扑：`738d719` 为 merge commit（父 1 = `4f5525d` main 基线；父 2 = `99c987f` `feat/v0-10b-assets-bind`）；v0-14 源码按文件取自 `6257bd1`（非 merge，未带入其旧基线祖先）。ahead 7 / behind 5（main=`f67303a`）。
> 范围（`git diff --stat main...feat/v0-app-three`）：59 文件 +11,047 / −350，**全部**位于 `crates/wb_app/**`、`docs/**`、`tests/screenshots/**`；相对分支基线 `4f5525d` 无任何 app/docs/截图之外改动；`Cargo.toml` / `Cargo.lock` 未改（`git diff main...feat/v0-app-three -- crates/wb_app/Cargo.toml` 为空）。
> 审校方式：只读审查全部 diff/关键源码/测试/报告；实跑 `cargo test -p wb_app --no-default-features --locked`、`cargo build -p wb_app --no-default-features --locked`、`cargo check -p wb_app --all-targets --locked`（默认 `bevy_view`）、`bash scripts/check_deps_gate.sh`、`node workspace/scripts/check_layering.mjs --path <worktree> --json --no-baseline`；用无 Bevy 二进制双跑 `--headless --shot-set v0_10` 校验逐字节确定性；核对提交 PNG 的字节/FNV-1a64 与三份 metrics JSON；目视 2 张重录截图（`04_world_hud_z1.png`、`v0_12_01_hud.png`）。
> 环境：rustc/cargo 1.100.1；`CARGO_TARGET_DIR=E:\rust\target-review-app3`（审校后已删）；日志 `E:/rust/review-app3-logs/`。未改分支源码、未 push、未访问 `repos/`。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass）｜总评 7.8 / 10｜P0×0 / P1×3（1 项必改 + 2 项继承/追踪）/ P2×12｜可合并，但合并前须落 D49（`default = []`）与报告/度量修订；v0-14 输入宿主接线、CJK/D46 字体与 `assets/ui` 收口保持 OPEN，不得据此把 V0-14/V0-10 记完成。**

**一句话**：本次三合**干净、可复现**——与现行 main `f67303a` 文本 0 冲突（`git merge-tree --write-tree main feat/v0-app-three` exit 0，tree `75b0454a`），main 的 first-screen P0/P1 修复全部保留（`highwater[0]`、默认 1024/Watershed、1/2/5/10 速度档、`Box<dyn UiBackend>`、DET、`wb_api::ui`），v0-10b 的 `assets/art` 真实像素绑定与 v0-14 的输入/脚本 app-only 文件均完整带入且 `input/script` 键位裁决已落；wb_app `--no-default-features` **136 测试全过**（120 lib + 15 `input_script` + 1 `save_roundtrip`）、默认 `bevy_view` `cargo check --all-targets` exit 0；headless 双跑 9 图 sha256 逐字节一致且 `state_hash` 与提交的 Bevy metrics 一致。主要扣分点：**分支 `Cargo.toml:48 default=["bevy_view"]` 与 D49/`check_layering` LAY-DEP-03 冲突（门禁实测 P0=1 FAIL，继承自 main）**；`assets/ui` 与 CJK 字体真源未接（D46 半实现，`L` 键切中文仍会渲染空白/错字）；Bevy 指标两份 JSON 受采集时机器负载污染（gen_ms 10.7–11.5 s、fps 11–22，与本机空闲复跑 0.38–1.79 s / 0.05 ms tick 相差 10×+）；报告 §5「01/02/03 菜单三屏字节一致」与实际提交物不符（仅 01 相同）。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 合并正确性（冲突解法 / main 修复保留） | 8.8 | 0 文本冲突；main `4f5525d..f67303a` 5 提交均未触 `wb_app`（改 `wb_render::atlas::palette` 内部 ramp、`wb_sim::session` 加法 API、`wb_world`/`wb_headless`/`wb_save` 等），对本分支依赖面无 API 破坏；逐项核对 main 的 F5 highwater、默认 1024/Watershed、速度 1/2/5/10、`dyn UiBackend`、DET、`wb_api::ui` 均在。 |
| 2. 资产绑定（真实像素 / 字体 / CJK） | 7.5 | `assets/art`（A1x 7 页 2,907 帧）真实接入：瓦片/树/小装饰/`person` 人形/图标（`art_icon16_*→icon_*` 别名 45 个）/8×8 ASCII 字体/远景缩略图；**`assets/ui`（`atlas_ui.png` 39 个 `ui_icon_*`）完全未读**；`assets/fonts`（bitmap8/Fusion Pixel/Noto）未接，`L` 键切中文时 `draw_text_atlas` 跳过非 ASCII。 |
| 3. 确定性 | 8.5 | headless 双跑 `v0_10` 9 图 sha256 全部相同；`state_hash` 与提交 Bevy metrics 一致（512：`c43379f710bdb35d`；1024：`7c5ecece1a0875d3`）；提交 PNG 字节/FNV 与报告表一致（抽查 6 张）；脚本化输入纯模拟时间、无墙钟/随机/哈希序。Bevy 侧仅单次采集，无「Bevy 双跑逐字节」证据。 |
| 4. 测试/门禁有效性 | 8.2 | 136 项实测全过；deps gate PASS；`cargo check`（默认 features）0 warning；`check_layering` **P0=1 FAIL（LAY-DEP-03）**；报告自报的 workspace 2,264 / clippy / `screenshot_regression --ignored` 未复跑。 |
| 5. 性能（启动/帧预算） | 7.2 | `ArtBank::load` debug opt1 ≈ 0.27 s（进程一次，OnceLock）+ 18.0 MiB 合并页上传一次；headless 1024 生成 1.79 s / 512 0.38 s，tick avg 0.03–0.05 ms，3 draw calls；但提交的 `v0_first_screen_metrics.json` / `v0_10_metrics.json` 性能字段受负载污染，不能作预算证据。 |
| 6. 需求锚点（D40 / UI-SCR / F / ART） | 7.8 | V0 闭环（新世界→生成→真实画面→时间流动→HUD/面板→存读档 roundtrip）成立；`assets/ui`、CJK、dual-grid 角块（F-144）、实体动画/朝向、FX/tint、脚本驱动真实宿主仍缺。 |
| 7. 报告一致性/诚实度 | 7.2 | §4.2 对 v0-14 遗留的披露诚实；但 §5「01/02/03 字节一致」失实、§5 性能数字未标注采集负载、`input/mod.rs:27` 引用不存在的 `docs/V0_14_INPUT_SCRIPT_REPORT.md`。 |
| **总评** | **7.8 / 10** | 有条件通过（Conditional Pass）。 |

---

## 1. 实际复核（全部实跑，`738d719` 工作树）

| 命令 / 探针 | 结果 |
|---|---|
| `git merge-tree --write-tree main feat/v0-app-three` | **exit 0，无冲突**（tree `75b0454a6af8d04920a0d739f7068d2ad875d25c`；main=`f67303a`） |
| `cargo test -p wb_app --no-default-features --locked` | **136 passed / 0 failed**：`lib` 120 + `input_script` 15 + `save_roundtrip` 1（`screenshot_regression` 0 tests 默认 ignored；doc-tests 0）；与报告 §6 一致 |
| `cargo build -p wb_app --no-default-features --locked` | exit 0 |
| `cargo check -p wb_app --all-targets --locked`（默认 `bevy_view`，从零编 bevy） | **exit 0，0 warning**（6m45s） |
| `bash scripts/check_deps_gate.sh`（工作树） | **PASS**（13 active + `wb_script` 保留未创建；R0 v0.3 方向合规） |
| `node workspace/scripts/check_layering.mjs --path <wt> --json --no-baseline` | **FAIL：P0=1（LAY-DEP-03，`crates/wb_app/Cargo.toml` `default = ["bevy_view"]`）、WARN=70**；loc 268,833 / prod 228,295；expect 7、panic 2、unreachable 3、allow_attr 62、oversized 123/hard 48、tests 1,690 |
| `wb_app --headless --seed 3271 --size 512 --style continent --ticks 30 --shot-set v0_10 --screenshot-dir hl1|hl2` | 两次 exit 0；**9 张 PNG sha256 逐一相同**；`state_hash=c43379f710bdb35d`、`instances=986`、`pop=48`、`draw_calls=3`；与提交 Bevy metrics 同 hash/同实例数；gen_ms 375 / 725 ms、tick_avg 0.050 / 0.054 ms |
| `wb_app --headless --seed 3271 --ticks 30 --screenshot-dir hlfirst`（1024 Watershed） | exit 0；`state_hash=7c5ecece1a0875d3`、`instances=992`、`pop=48`、`draw_calls=3`，与提交 `v0_first_screen_metrics.json` 一致；gen_ms 1,790 ms、tick_avg 0.030 ms |
| `wb_app --headless --size 512 --style continent --ticks 30 --screenshot-script hud` | exit 0，7 张 `v0_12_*`；`state_hash=6fd747f838c2ffbd`（metrics 头部截断显示 `6fd747`）与提交 `v0_12_hud_metrics.json` 一致 |
| `wb_app --headless --screenshot-script bogus ...` | **exit 0 静默跑默认 tour**（未报错）→ 见 P2-3 |
| `git cat-file -s` + 自算 FNV-1a64（6 张 PNG） | 与报告 §5 表完全一致（例：`01_main_menu.png` 25,618 / `a6368e67357a6b04`；`04_world_hud_z1.png` 306,898 / `d4e7e1b1d3195b5a`；`v0_12_01_hud.png` 302,644 / `1b179891e377e865`） |
| `cargo test --lib -- assets::tests::t0_artbank_loads_pages_atlas_and_palette --exact` | 0.27 s（含加载+全量像素/色板校验；`ArtBank::load` debug opt1 量级 ≈ 0.15–0.25 s，一次性） |
| 目视截图 | `04_world_hud_z1.png`：1024 Watershed，真实瓦片/树/人物/8×8 像素字体/v0-12 HUD（3 组工具栏、速度条暂停图标、缩放图标、`FIT`、小地图）；`v0_12_01_hud.png`：512 Continent T240 同类。与报告描述一致 |

未复跑（依赖报告）：`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --locked -D warnings`、`cargo test --workspace --locked`（报告 2,264 passed / 0 failed / 16 ignored）、`screenshot_regression --features bevy_view -- --ignored`（报告 1 passed）、Bevy 实窗口 26 图重录（无 GPU 驱动）。
审校副产物 `cargo test` 在工作树生成的未跟踪 `saves/slot1.wbsv` 已删除，工作树恢复干净。

---

## 2. 冲突解法与 main 修复保留核对（PASS）

- **三方合并语义**：`738d719` 相对 main 只增改 `wb_app`/文档/截图；逐文件看 `git diff main...feat/v0-app-three`：
  - `app_shell.rs`：`atlas: &'static FirstAtlas` → `art: &'static dyn WorldArt`（`crate::assets::world_art()`），新增 `art()`/`has_real_art()`；audio imports 保留。
  - `lib.rs`：`pub mod assets`、`pub use assets::{ArtBank, real_art, world_art}`、`pub use atlas::{ArtSprite, WorldArt}`、`pub use session::script`、`bake_ui_frame_with`；`AppConfig` 同时含 `screenshot_script`/`script_log`/`shot_set`；USAGE 合并 `--screenshot-script hud|screens|<file>`、`--script-log`、`--shot-set first|v0_10`。
  - `main.rs`：新增 `is_script_file`（`main.rs:19`）与 `run_script_headless`，在 `--help` 之后、`--smoke`/`--headless` 之前分派 `--screenshot-script <file>`；Bevy `setup` 用 `rt.art().data()` 建图集纹理/布局、`CpuUiBackend::with_art(real_art())`、`art.frame_for_uv`、`world.art_thumbnail(art)`；`Box<dyn UiBackend>` 结构保留。
  - `session/mod.rs`：`pub mod script;`、`art_thumb`/`art_thumb_sig`、`art_thumbnail()`、`walkable()` 修正为内容序（`session/mod.rs:221-226`）；**`meta.highwater[0]`（`session/mod.rs:992-1000`）保留**。
  - `screens/mod.rs`：`WorldHudScreen::build` 仍走 `crate::hud::build_world_hud`（v0-12 HUD 完整保留）；`button_icon`（`screens/mod.rs:33`）宽按钮图标+文字、窄按钮图标+`fallback`；主菜单 3 图标 + QUIT 无；测试断言 HUD 图标 3 个、命中 18 个。
  - `hud/speed_bar.rs` / `hud/bottom_bar.rs`：暂停/继续、缩小/放大改用 `ui::widgets::asset_icon_button`（`ui/widgets.rs:84`），`||`/`-`/`+` 回退；`1X/2X/5X/10X/STEP/FIT` 仍文字，命中/tooltip 不变。
  - `raster.rs`：`DrawOp::Ring`（v0-12）与 `DrawOp::Icon`（v0-10b）并集；`bake_ui_frame_with`（`raster.rs:154`）按 `art` 有无在 `draw_text_atlas`/`draw_text` 间切换；`blit_frame_scaled`（`raster.rs:274`）。
  - `ui/mod.rs`：`DrawOp::Icon{x,y,size,name,fallback}` + `UiFrame::icon()`，`MinimapOp` 保留。
  - `ui/font.rs`：仅新增 `draw_text_atlas`（`ui/font.rs:530`），main 的 `cjk_font_dir`/`cjk_font_available` 原样保留。
  - `tour.rs`：命名预设仅 `hud|screens`（`tour.rs:100-102`）；`shot_set=="v0_10"` 分支在 `if let Some(dir) = &cfg.shot_dir` 内（`tour.rs:120` 起），9 张命名与测试一致。
  - `atlas.rs`：新增 `ArtSprite`/`WorldArt` trait 与 `FirstAtlas` 实现（经 `WW_TO_ASSET_BIOME` 取色、水体 16..=24 不装饰）；`scene.rs` `build_world_scene(..., art: &dyn WorldArt, tick)`，脚点 `top_left = foot - anchor`。
  - `headless.rs`：`run_headless_with(cfg, &mut dyn UiBackend)` 保留，`run_headless` 用 `CpuUiBackend::with_art(real_art())`。
- **behind 的 5 个 main 提交**（`455ef23`/`2e41d23`/`9933317`/`ed70654`/`f67303a`）：`git log 4f5525d..main -- crates/wb_app Cargo.toml Cargo.lock` 为空；`git diff --stat 4f5525d main -- crates/wb_app assets/ Cargo.toml Cargo.lock` 为空。对 wb_app 的依赖面：`wb_render/src/atlas/palette.rs` 只改 `default_ramps()` 内部去 `expect`（`PALETTE`/`Palette::world()` 未变）；`wb_sim::session::{host,mod,save}` 为加法（`MAX_*`、`StatePayloadMeta`、`state_payload_meta`）；`wb_save`/`wb_world`/`wb_headless`/`wb_narrative`/`wb_mod`/`wb_net` 对本分支无接口破坏。**语义漂移提示**：合入 `f67303a` 后 wb_sim/wb_world 的 patrol-d-r2 + hardening-s-batch-1 可能改变 `state_hash`/金值，需在合并结果上重跑 wb_app 测试与截图；本次编译是在 `4f5525d` 依赖面完成。

---

## 3. 资产绑定 / 字体 / CJK（部分通过）

- **`assets/art` 真接**：`assets.rs`（2,217 行）纯 Rust PNG 解码（inflate stored/fixed/dynamic + filter 0..4、尺寸上限 16384/4096²、`checked_mul`）、`AtlasMeta::from_json_str + validate()`、读 `manifest.json` 版本（`art-v0.2.0-a1x`，实测存在）、7 页纵向合并 1024×4608 = 18.0 MiB、`palette.json` 对账；目录解析 `find_art_dir()`（`assets.rs:809-843`）：`WB_ART_DIR` → `CARGO_MANIFEST_DIR/../../assets/art` → cwd 5 级 → exe 7 级，取首个含 `atlas/atlas.json` 者；缺失回退 `FirstAtlas`。
- **图标**：实测 `assets/art/atlas/atlas.json` 2,907 帧，`art_icon16_*=45`、`art_icon_*=135`、`icon_*=0`、`ui_font_ascii_*=94`、`tile_*=494`、`decor_*=26`、`fx_*=130`；`assets.rs:1067` 起把 `art_icon16_<rest>` 同时登记为 `icon_<rest>` 与 `art_icon16_<rest>`，HUD/主菜单所用 `icon_speed_pause`/`icon_speed_play`/`icon_nav_zoom_in`/`icon_nav_zoom_out`/`icon_panel_world`/`icon_panel_settings`/`icon_spawn_person` 全部命中 `art_icon16_*`（实测为 true）。图标缺失/无资产时窄按钮画 `fallback` 文本（`raster.rs:250-265`）。
- **字体/CJK（P1-3/P2-4）**：有资产时 `DrawOp::Text*` 走 `draw_text_atlas`（`ui/font.rs:530`，`assets/art` 的 `ui_font_ascii_033..126` 8×8 字形），非 ASCII 仅推进不绘制；`assets/fonts`（`bitmap8.json/png` = ASCII+37 符号、`fusion-pixel-12px.ttf`、`noto-sans-sc-subset.otf`）**无任何光栅器读取**；`cjk_font_available()`（`ui/font.rs:391-415`）只要 `bitmap8.json` 存在即返回 true → `state.rs::toggle_lang`（`L` 键）切到 `Lang::Zh`，而 `draw_text_atlas` 跳过非 ASCII / 内置 `glyph()` 对中文截断为非法字形。默认 `Lang::En`（截图均英文）不受影响，但**可玩构建按 `L` 会出现空白/错字 UI**（该缺陷继承自 main `4f5525d`，本分支未修复也未阻断）。`raster.rs:196/211` 只在 `art.is_some()` 时用 `draw_text_atlas`，`art=None` 才回落 `draw_text`。
- **`assets/ui` 未接**：全 `wb_app` 仅 `input/keymap.rs:29` 注释提及 `assets/ui/keymap.ron`；`assets/ui/atlas_ui.{png,json,ron}`（102 帧 / 39 个 `ui_icon_*` 32×32 图标 / 九宫格 / 光标 / theme.ron）零读取。与 D46「UI 图标/九宫格/光标/令牌以 `assets/ui/atlas_ui.*` 为唯一权威、字体以 `assets/fonts/` 为唯一真源、`assets/art` 字体 deprecated」不符；仍用 `assets/art` 的 `art_icon16_*`（16×16）与 `art/font.png`（8×8）。报告 §4.2-4 / §7 已自认 open（P2-9）。
- **可部署性（P2-10）**：`find_art_dir` 依赖仓库目录布局或 `WB_ART_DIR`；`E:/rust/target-app3/debug/wb_app.exe` 这类仓库外 target 双击启动（非仓库 cwd）会静默回退程序化 `FirstAtlas`（`eprintln` 提示）。V0 可玩构建需打包 `assets/art` 或设 `WB_ART_DIR`/随 exe 放资产目录（现有 exe 7 级上级搜索本就可发现 exe 旁若放 `assets/art`）。

---

## 4. 确定性（PASS，附缺口）

- **headless 双跑**：`--headless --seed 3271 --size 512 --style continent --ticks 30 --shot-set v0_10` 两次 9 图 sha256 逐一相同（`v0_10_loading` `6bc77b6e…`、`v0_10_world_mid_z1` `e49e261b…` 等）；`state_hash=c43379f710bdb35d` 两次相同且等于提交的 Bevy `v0_10_metrics.json`；`instances=986` 相等。`--headless` 1024 Watershed 的 `state_hash=7c5ecece1a0875d3` 与 `v0_first_screen_metrics.json` 一致；`--headless --screenshot-script hud` 的 `6fd747f8…` 与 `v0_12_hud_metrics.json` 一致。
- **脚本化输入**：`input/backend.rs` `ScriptedInputBackend` 用 `frame as f64 * frame_ms` 模拟时钟（`backend.rs:222,242,259`）；`session/script/{json,mod,runner}.rs` 无 `Instant`/`SystemTime`/`rand`/`HashMap` 迭代（grep 无命中）；`MockScriptExecutor` 10 Hz×倍率确定性 tick；`tests/input_script.rs` t01（scripted replay 双跑一致）、t12（paused wait 超时 + 确定性）通过；脚本大小/步骤/等待上限（`session/script/mod.rs:83-89`，`load_script` `:701`）。
- **缺口（P2-12）**：Bevy 实窗口截图只有一轮采集（无「Bevy 双跑逐字节一致」证据）；`screenshot_regression` 默认 ignored 且仅单张；逐字节确定性目前只在 headless CPU 路径成立 + Bevy 与 headless `state_hash` 同值。建议空闲环境补一轮 Bevy 重录比对（或把双跑确定性测试放进 ignored 回归）。

---

## 5. 测试/门禁（实测 vs 自报）

- **实测通过**：`cargo test -p wb_app --no-default-features --locked` → 120 lib + 15 `input_script` + 1 `save_roundtrip` = **136 passed / 0 failed**（与报告 §6 完全一致）；`cargo check -p wb_app --all-targets --locked`（默认 `bevy_view`）exit 0 / 0 warning；`check_deps_gate.sh` PASS；bin `--screenshot-script v0_flow.json --script-log` 路径由 t14 覆盖通过；`--help`/`--smoke`/未知参数退出码由 t15 覆盖通过。
- **测试数可信度**：`grep -c '#[test]'` 统计与 120 一致（assets 8、atlas 2、input 19、script 15、screens 7、raster 7、scene 2、ui/font 3、ui/i18n 3、ui/mod 5、hud/minimap 1、tour 2、headless 3、lib 7、session 4、app_shell 9、state 6 等）；18 个 `#[test]` 在 t 文件之外逐一均为真实断言（非空壳）。
- **未复跑**：workspace 2,264 / clippy `-D warnings` / `screenshot_regression --ignored`（报告称 1 passed，seed 135/512/ticks 10，PNG 317,941 B，`state_hash=4370a60d5f62345d`）。

---

## 6. 性能（粗核）

- 新增加载：`ArtBank::load` 实测 debug opt1 ≈ 0.27 s（含校验测试；一次性 OnceLock）；合并页 1024×4608 = 18.0 MiB 上传一次（超 16 MiB low 预算，已知 open）；`art_thumbnail` 按世界懒烘焙一次（512² 262k / 1024² 1M 格循环，headless 全流程 0.4–1.8 s 已含）。
- 帧预算：场景 986–992 实例、3 draw calls；headless tick avg 0.030–0.054 ms / max 0.2–1.4 ms；Bevy 侧仍每实例一个 Sprite（无 GPU instancing），0.5× ≈ 3,700 实例（v0-10b 审校 P2-4 已知）。
- **指标污染（P2-2）**：提交的 `v0_first_screen_metrics.json`（1024）`gen_ms=10,753`、`load_ms=10,788`、`avg_frame_ms=44.3`、`fps=22.55`；`v0_10_metrics.json`（512）`gen_ms=11,456`、`load_ms=11,629`、`tick_avg_ms=1.4521`、`tick_max_ms=71.08`、`fps=11.45`；而 11 分钟后采集的 `v0_12_hud_metrics.json`（同为 512）`gen_ms=938.6`、`fps=67.28`；本机空闲 headless 复跑 512 `gen_ms=375/725`、1024 `gen_ms=1,790`、tick 0.03–0.05 ms；v0-10b 独立态同参 `gen_ms=391.6`/`1,358.6`、fps 138.79/92.44。→ 前两份 JSON 的耗时/FPS 字段系采集时机器负载导致（截图/状态哈希/实例数不受影响），不得用作性能证据；需空闲环境重录并同步报告表。

---

## 7. 需求锚点对照（D40 / GAME_DEV_REQUIREMENTS）

| 锚点 | 状态 | 证据/缺口 |
|---|---|---|
| UI-SCR-01 加载画面 | 部分 | `03_loading.png`/`v0_10_loading.png` 有阶段文本/进度；版本/data_hash/许可/取消生成未做 |
| UI-SCR-02 主菜单 | 部分 | 4 按钮（新世界/继续/设置/退出）+ 真实图标；缺 读取世界/画廊/Mod/百科/语言下拉/最近世界/设置页 |
| UI-SCR-03 新世界 | 部分 | 种子/尺寸/风格；缺内容档/开局模式/预设/预览（预览 gen 预算未做） |
| UI-SCR-04 主游戏 HUD | 较好（V0 子集） | v0-12 `hud/*` 完整保留 + 3 个真实图标；顶栏/底栏/速度条/小地图/提示条可见（`v0_12_01_hud.png`）；左图层栏/toast 队列等未全 |
| UI-SCR-05 神力 / 06 观察器 / 09 编年史 / 12 存读档 | 有面板骨架 | v0-12 面板（`v0_12_02..05`）原样合入未被三合覆盖；数据源仍自造 `GameSession`（T8d 未做） |
| F-143 / ART-02（640×360 虚拟画布） | 通过（1280×720） | `main.rs:261` `ImagePlugin::default_nearest()`、`:306-312` `Camera2d` `scale: 0.5`、`Msaa::Off`（仅 1280×720 实跑） |
| F-144（分块瓦片 + dual-grid 角块） | 部分 | 瓦片网格在 wb_render；**390 个 `tile_<biome>_corner_01..15` 已加载未接线**（生境/水陆硬切） |
| F-145（11 层合成） | 部分 | `scene.rs` Ground/Deco/Entity 三层 + UI；Shadow/Water/Overlay/Canopy/Lighting/Weather/Selection 未接 |
| F-146（48B 实例合批） | 部分 | 3 draw calls（Ground/Deco/Entity）；Bevy 侧逐实例 Sprite，非 GPU instancing |
| F-147（三档 LOD） | 通过（既有） | TILES/OVERVIEW 切换（`v0_10_world_far_0_25.png`、`v0_12_07_minimap_overview.png`） |
| ART-26（像素完美采样） | 部分 | nearest/Msaa::Off/相机 scale 0.5 有；ClampToEdge/无 mipmap/平移量化/实体吸附未逐项验证 |

**V0 闭环（D40）**：新游戏→生成→真实像素画面→时间流动→HUD/速度/面板→F5 存读档（`save_roundtrip` 集成测试 + `save_to`/`Continue`）已闭合；**玩家干预（神力/放置）真实写路径、脚本驱动真实宿主、`assets/ui`/CJK、双 grid/动画**仍是 V0 收尾缺项。

---

## 8. 问题清单

### P0（0）
无。

### P1（3）
- **P1-1【合并前必改 — D49 / LAY-DEP-03】** `crates/wb_app/Cargo.toml:48` `default = ["bevy_view"]`（`:50` `bevy_view = ["dep:bevy"]`）。实测 `check_layering.mjs --path <wt> --json --no-baseline`（干净树）→ `status=FAIL, p0=1`：`LAY-DEP-03 wb_app 的 default feature 启用了 bevy（必须默认关闭）`，建议 `default = []；bevy 仅经 --features bevy_view 启用`。该项继承自 main `a074593`/`4f5525d`（分支 `git diff main...feat/v0-app-three -- crates/wb_app/Cargo.toml` 为空，非本分支引入），但按主进程 D49「default 必须为空、bevy_view 可选」为必改：改为 `default = []`，同步 `Cargo.toml:24-26` 注释/USAGE/README/CI 命令（可玩构建改 `cargo run -p wb_app --features bevy_view -- ...` 或提供脚本），并复跑 `check_layering` 回 P0=0、`verify_all` arch.layering。
- **P1-2【遗留追踪 — v0-14 宿主接线，不阻塞三合但不得记 V0-14 完成】** 真实 Bevy 输入/脚本执行器仍未接线：Bevy 宿主走 main 的 `AppKey`/`ui::InputMap`，`wb_app::input::{InputRouter,InputMap,InputEvent}` 与 `session::script::ScriptRunner` 仅纯逻辑；`--screenshot-script <file>` 只跑 headless `MockScriptExecutor` 输出 JSONL（不产 PNG/不点 UI/不存读档，`tests/scripts/v0_flow.json` 指向的 `tests/screenshots/v0/` 也不存在，`git ls-tree` 0 文件）；`BevyInputBackend` 仅别名；`UiFrame` 无 `UiHitTest`；双套真源 `input::{InputMap,InputAction,PanelId}` vs `ui::{InputMap,InputAction}`/`wb_api::ui::PanelId`；`WorldAction→Intent/UiAction` 映射缺位；示例脚本键位 `F` 仍为旧「跟随」语义（现 `F`=fit、`V`=follow）。报告 §4.2/§7 已诚实列明；合并后须继续保持 OPEN 并派 T8d/V0-11。
- **P1-3【D46 字体/CJK，继承自 main，必需在 V0 可玩前收口】** `ui/font.rs:391-415` `cjk_font_available()` 以 `assets/fonts/bitmap8.json` 存在为准，但 bitmap8 为 ASCII+37 符号字体，无 CJK 字形；`L` 键切 `Lang::Zh` 后 `draw_text_atlas`（`ui/font.rs:530`）跳过所有非 ASCII（空格/中文仅推进），改走 `draw_text` 时 `glyph()` 以 `c as u8` 截断产生错字；Fusion Pixel 12 / Noto 子集未接。建议：在 CJK 光栅器就绪前让 `cjk_font_available()` 只认真实 CJK 字体（或临时禁用 `L` 切换），避免可玩构建中文空白；随后按 D46 接 `assets/fonts`（`bitmap8`/Fusion Pixel/Noto）并补中文冒烟截图。

### P2（12）
1. **报告 §5 失实**：`docs/V0_APP_THREE_REPORT.md:146` 称「`01..10` 与 `v0_10_*` 的 01/02/03 菜单三屏字节一致属预期」；实际仅 01 相同（25,618 / `a6368e67357a6b04`），02 `02_new_world` 30,428（`c44a61234c3b7e23`）≠ `v0_10_new_world` 30,290（`a223f972c6a32d10`），03 22,068（`2388f0de86e20c83`）≠ 21,926（`01840971df5d7470`）——因 02/03 展示种子/尺寸/风格（1024 Watershed vs 512 Continent），字节不同才是预期；请改表述。
2. **性能指标污染**：`tests/screenshots/v0_first_screen_metrics.json`（gen_ms 10,753 / load_ms 10,788 / avg_frame_ms 44.34 / fps 22.55）与 `v0_10_metrics.json`（gen_ms 11,456 / load_ms 11,629 / tick_avg_ms 1.4521 / tick_max_ms 71.08 / fps 11.45）明显受采集时负载影响（headless 复跑 0.38/1.79 s、tick 0.03–0.05 ms；v0_12 同机 11 分钟后 0.94 s / 67 fps）；需空闲环境重录并更新报告 §5 表，或标注"非性能基线"。
3. **CLI 校验回退**：`lib.rs:288-293` `--screenshot-script` 接受任意字符串不校验；`tour.rs:100-102` 只匹配 `hud|screens`，其它关键字静默落入默认 tour（实测 `--screenshot-script bogus` exit 0 跑默认世界 tour），与 main 原 `invalid --screenshot-script` exit 2 行为不同；建议非 `.json`/非存在文件的值仍按 main 报错（或仅在 `--headless`/Bevy 之外明确提示）。
4. **`assets/ui` 零接入 + 字体 deprecated 未收口（D46）**：`assets/ui/atlas_ui.{png,json,ron}`（39 个 `ui_icon_*`、九宫格、光标、theme.ron）无读取；UI 图标仍取 `assets/art` `art_icon16_*`、字体取 `assets/art/font.png`（D46 标 deprecated）；报告 §0.1.7/§7 已列 open。
5. **`draw_text_atlas` 静默跳过非 ASCII**（`ui/font.rs:530-575`）：无告警、无回退到 `draw_text`，与 main 的 `draw_text` 行为不一致；至少对非 ASCII 输出诊断或在文本层做语言过滤。
6. **死链**：`crates/wb_app/src/input/mod.rs:27` 引用 `docs/V0_14_INPUT_SCRIPT_REPORT.md`，该文件不在分支（三合报告声明取代其归档）；改为指向 `docs/V0_APP_THREE_REPORT.md` 或删除。
7. **D42 生产 `expect` 无 `// invariant:`（继承 main，巡检 R3-P0-01）**：`crates/wb_app/src/main.rs:622`、`:668`、`headless.rs:43`（`expect("checked")`）；本分支未新增（新代码非测试段 0 `unwrap/expect/panic/unsafe`），但合并后仍会被巡检记红；顺手改 `let-else`。
8. **新 `#[allow]` 缺 `reason`（D-008/DEV_STANDARDS）**：`ui/font.rs:529`、`ui/widgets.rs:83`、`screens/mod.rs:32`、`raster.rs:273`、`input/event.rs:13`（`allow(missing_docs)`）等；`check_layering` 记 `allow_attr=62`。
9. **测试污染工作树**：`cargo test -p wb_app` 会在 crate cwd 创建未跟踪 `saves/slot1.wbsv`（经 `default_save_path()`，`session/mod.rs:1273`）；建议该测试改用临时 `save_path`（与 `save_roundtrip.rs` 一致）。
10. **部署路径**：`find_art_dir()`（`assets.rs:809-843`）在仓库外 exe（如 `E:/rust/target-app3/debug/wb_app.exe`）且非仓库 cwd 时找不到 `assets/art` → 静默回退程序化图集；V0 可玩分发需随 exe 放 `assets/` 或设 `WB_ART_DIR`，并在 README/启动脚本写明。
11. **体量与纹理**：`assets.rs` 2,217 行、`input/router.rs` 1,470、`session/script/mod.rs` 963、`runner.rs` 935（oversized 门槛）；`ArtBank` 合并页 1024×4608 = 18.0 MiB > 16 MiB low 预算（`WbInstance.page` 已支持按页拆分，留后续）；`wb_app` loc 16,677+ → check_layering 总 oversized 123/hard 48。
12. **Bevy 确定性证据缺**：仅 headless 双跑逐字节 + Bevy 单次采集；无 Bevy 双跑比对自动化；`screenshot_regression` 默认 ignored 且只单张。

---

## 9. 评分与结论

**总评 7.8 / 10 — 有条件通过（Conditional Pass）。**

**合并前必改（4 条）**：
1. **P1-1（D49）**：`crates/wb_app/Cargo.toml:48` `default = ["bevy_view"]` → `default = []`（保留 `bevy_view = ["dep:bevy"]`），同步注释/CI/README/可玩启动命令，复跑 `check_layering`（P0→0）与 `verify_all arch.layering`。若主进程坚持可玩构建默认开，则须先正式改 D49 与 `check_layering` LAY-DEP-03 口径，不能两边矛盾并存。
2. **P1-3（CJK 开关）**：`cjk_font_available()` 在仅有 `bitmap8.json`（ASCII-only）时返回 true 导致 `L` 切中文空白/错字；交叉前改判据（只认真实 CJK 字体）或暂禁 `L` 切换，并记 D46 字体收口 follow-up。
3. **P2-1 + P2-2（报告/指标）**：修订 `docs/V0_APP_THREE_REPORT.md:146` 的「01/02/03 字节一致」表述；空闲环境重录 `v0_first_screen_metrics.json` 与 `v0_10_metrics.json`（或标注性能字段无效）；`state_hash`/截图 FNV 无需变（已复核一致）。
4. **P2-3 + P1-2 记录**：恢复 `--screenshot-script` 非法值报错（`lib.rs:288` / `tour.rs:100`）；在 `docs/V0_APP_THREE_REPORT.md` 与合入记录中明确 V0-14 宿主接线（P1-2）与 `assets/ui`/CJK（P1-3/P2-4）保持 OPEN，不把 V0-14/V0-10 记完成。

**合并动作建议**：`git merge feat/v0-app-three` 到 `f67303a` 文本 0 冲突；合并结果上重跑 `cargo test -p wb_app --no-default-features --locked`、`cargo check -p wb_app --all-targets --locked`、`check_deps_gate.sh`、`check_layering`、并按上表更新截图/指标（`f67303a` 的 patrol-d-r2 / hardening-s-batch-1 可能改变 `state_hash`）。

**证据路径**：`E:/rust/review-app3-logs/{test_nodef.log,build_nodef.log,check_default.log,layering2.json,hl1/,hl2/,hlfirst/,hud/}`；审校 target `E:\rust\target-review-app3` 已删除。
