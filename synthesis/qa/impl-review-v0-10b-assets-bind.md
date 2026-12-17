# V0-10b 真实像素资产接入第一屏世界渲染 —— 独立审校报告（task `review-v0-10b-assets-bind`）

> 审校对象：`feat/v0-10b-assets-bind` @ `e1da828`（worktree `E:/新worldbox项目调查/game-worktrees/v0-10b-assets-bind`，工作树干净）。构成：`e41b7fb`（first-screen）+ `7bbe234`（合入 `feat/i6-real-assets-a1 @ 9061d24`）+ `44060fb`（合入 main `1f5be7e`）+ `e1da828`（本任务）。`git diff e41b7fb..e1da828 --stat`：**35 文件 / +3,026 −135**（新增 `crates/wb_app/src/assets.rs` 1,876 行含测试；改 `atlas.rs`/`scene.rs`/`raster.rs`/`session.rs`/`screens/mod.rs`/`main.rs`/`headless.rs`/`app_shell.rs`/`tour.rs`/`lib.rs`/`ui/{mod,font}.rs`；新增 `tests/screenshots/v0_10_*.png` 9 张 + `v0_10_metrics.json`；重录 `tests/screenshots/01..10_*.png` + `v0_first_screen_metrics.json`；`docs/V0_10B_REAL_ASSETS_BIND_REPORT.md`）。零新依赖、`Cargo.lock`/`Cargo.toml` 未变、`wb_render`/`assets/art`/`tools/art`/`content` 零改动。
> **审校期间 main 发生重要推进**：审校开始时 main=`959afe4`（→`b26aa54`），**结束时 main=`a074593`** —— 已合入 `feat/i5-first-screen` 修复（`a93e4ce`：F5 highwater/save、D44 deps gate、默认 1024² Watershed、速度 1/2/5/10、DET、`Box<dyn UiBackend>`、`wb_api::ui`、`session.rs→session/mod.rs`）与 `19dc5ce`（1024 Watershed 重录 10 图）。`git diff --stat 3d7242d a074593 -- crates/wb_app .github scripts Cargo.toml` 为空（main 的 wb_app 与修复分支树一致）。**本分支基线仍是旧 `e41b7fb`，未含上述修复**（见 §2⑤/§3 P0-1、P1-1、P2-7）。
> 权威依据：`V0_PLAYABLE_SLICE.md` V0-10/V0-13 行与 §5、`GAME_DEV_REQUIREMENTS.md`（U40 画面/ART）、`impl-review-i5-first-screen.md`、`impl-review-i6-real-assets-a1.md`、`impl-review-i6-real-assets-a1-extra-SUMMARY.md`、`docs/V0_10B_REAL_ASSETS_BIND_REPORT.md`、`assets/art/README.md`。
> 审校方式：只读审查全部 diff/源码/测试/报告；**实际查看** 9 张 `v0_10_*.png`、重录 `01..10`、旧 `e41b7fb` 截图（`git show` 到临时目录对比）、资产 `tiles_contact.png`/`scene_mock_640x360.png`/`icons_contact.png`；实跑 fmt / clippy（workspace + `bevy_view`）/ `test -p wb_app` / `test --workspace` / Bevy `--shot-set v0_10` 复跑（9 图逐字节比对）/ headless 双跑 / `screenshot_regression --ignored` / `check_deps_gate.sh`；在临时 detached worktree（`E:/rust/review-v010b/wt-merge-*`，审校后已全部 `worktree remove --force` 清理）实做与 **main@959afe4、main@a074593、feat/i5-first-screen@3d7242d** 的合并；自写 Python 生成 PNG 测试向量与 Rust 探针（`wt-merge-main` 临时测试，已随 worktree 删除）独立验证 PNG 解码器与 A1x 资产兼容性。未修改分支源码、未合并/推送、未访问 `repos/`。
> 环境：rustc/cargo 1.100.1；`CARGO_TARGET_DIR=E:\rust\target-review-v010b`（临时合并用 `-merge`/`-i5fix`/`-main2`，已清理）；Windows 11 / RTX 3060 Laptop / Vulkan；日志 `E:/rust/review-v010b/logs/`，复跑截图 `E:/rust/review-v010b/{hl1,hl2,bevy_shots}`。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass）｜总评 7.6 / 10｜P0×1（继承，合入现行 main 自动消解）、P1×4（含 2 项继承/适配）、P2×10｜可合并，但必须走 merge-main/reconcile（在现行 main `a074593` 上解 6 处小冲突 + 重录 `01..10` + 补 1 行 headless 接线/1 处测试断言），不可 fast-forward 直接合入。**

**一句话**：本分支把 `assets/art`（1,290 帧 / 6 页 / 64 色）**真实接进了第一屏世界渲染**——纯 Rust 自研 PNG 解码经独立向量验证**逐字节正确**（filters 0–4、stored/fixed/dynamic Huffman 全过），26 生境→真实瓦片映射**修正了 first-screen 的群系序错位**（原程序化色块把“湖泊/沼泽”涂成棕/灰，现为正确水/沙/草/林/树/花/蘑菇/岩），HUD/主菜单 6 个真实图标、资产 8×8 像素字体、45 物种动画映射+取帧器就绪、远景缩略图改真实瓦片均色；Bevy 9 张截图**逐字节可复现**（本次复跑 sha256 全等）、headless 与 Bevy `state_hash=b4ef3dbb0dd0c191` 一致、CPU 与 Bevy 两条路径画面一致；fmt/clippy（workspace + bevy_view）/wb_app 49 测试/workspace 测试全绿。**画面从“程序化占位色块”跃升到“明显是像素游戏画面”**（草甸/沙滩/林/水/树/人物图标/字体/图标均真实像素风），但仍未到“一流像素游戏/WorldBox ProMax”：无动画（48 人全同静态 `icon_spawn_person` 图标）、无 dual-grid 角块（生境硬切）、水体 4 变体深色斑块重复明显、远景概览平灰、无四时段 tint/天气/FX/聚落建筑/中文。

**P0/P1 要点**：
- **P0-1（继承自 `e41b7fb`，本分支未修；合入现行 main 自动消解）**：`session.rs:743` `save_to` 仍未设 `meta.highwater[0]` → 任何有人口世界 F5 必失败（`SaveBuilder::build` 拒 `last.id > highwater[0]=0`）。现行 main `a074593` 已修（`session/mod.rs` `meta.highwater[0]=max entity id` + `save_roundtrip` 集成测试），且本分支对 `session.rs` 的改动在重命名合并中**自动并入 `session/mod.rs`**（临时合并实测 `save_roundtrip` 1 passed、wb_app 55 lib passed）。
- **P1-1（继承自 `e41b7fb`；合入现行 main 自动消解）**：分支上 `bash scripts/check_deps_gate.sh` **exit 1**：`FAIL: wb_app -> wb_world 不在 R0 v0.3 允许依赖内`（`scripts/check_deps_gate.sh:117`）。现行 main `a074593` 的 D44 门禁已放行 `wb_app → 下层 crates`（实测合并后门禁 PASS）。
- **P1-2（本分支自身缺陷，回退路径退化）**：① 无真实资产时 HUD 暂停/缩放按钮**变空白**——`screens/mod.rs:33` `button_icon` 对窄按钮（w<64）只发 `DrawOp::Icon` 不画文字，而 `bake_ui_frame`（`raster.rs:70`）无资产时忽略 `Icon`；② 程序化 `FirstAtlas` 回退**仍按资产序**给内容序 biome 上色/放小装饰（`atlas.rs:103-155` + `generate_first_atlas` 用 `biome_base_color(biome)`），回退画面颜色仍错位。
- **P1-3（资产升级适配，非本分支当前缺陷）**：对 `feat/i6-real-assets-a1-extra @ 2168c9c`（2,907 帧 / 7 页 / 131 物种）**不适配**（实测探针）：`ArtBank::load` 能载入但 **icons=0**（A1x 改名 `art_icon_*`/`art_icon16_*`）→ `entity()` 人物回退 **frame 0 = `tile_deep_sea_v00`**（深海瓦片当人）、HUD/主菜单图标全消失；5 个人形物种动画混入 e/n/s（person idle 12 / walk 18 / hurt 6 / dead 9 帧按 index 混排，`work/fight` 被跳过）；合并页 1024×4608 = **18.0 MiB**（超 16 MiB low 预算）。须先适配再升 A1x（与 extra 审校 P1-2 一致，本审校给出实测证据）。
- **P1-4（V0-10 范围未闭合项，报告已诚实披露）**：实体仅静态 16×16 人物图标（45 物种 idle/walk/hurt/dead 取帧器就绪但无物种实体数据源；无朝向/行走/受击/死亡动画；48 人全同图）；无 FX 粒子/拾取高亮/悬停/选中环/预览圈；无四时段 tint/昼夜光照；无 dual-grid 角块；中文未接；0.5× 水体 4 变体重复明显。属 follow-up（D42 时间盒 MVP 边界），不阻塞本次合并。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. 功能正确性（ArtBank/PNG 解码/映射/图标/字体） | 8.4 | 自研 inflate+filter 经独立向量（f0–f4/mixed/fixed/stored/HUFFMAN_ONLY/坏 CRC/坏 filter/截断）**逐字节正确**；26 生境映射与 `BIOME_KEYS`/`content/biomes.ron` 逐项一致、水陆互斥；装饰/物种/图标/字体表与 `atlas.json` 实测吻合；`walkable` 群系序修复正确；人物脚点 `foot - anchor` 修正正确；`ArtBank` 合并页/帧序/调色板对账正确。扣分：回退路径退化（P1-2）、极端尺寸 PNG panic（P2-2）、`draw_text_atlas` 文档与实现不符（P2-3）。 |
| 2. 画面/截图质量（U40） | 7.4 | 真实瓦片/32×48 树/16×16 小装饰/人物图标/8×8 字体/HUD 图标全部生效，观感**显著优于旧程序化版**（旧 04 图是纯色块+噪点、人物色块；新 04/08 是草甸/沙滩/林/水/树/花/蘑菇/岩）；仍非一流：人物全同且静态、无角块过渡（硬切）、水体斑块重复、森林棕斑像泥地、远景灰平+蓝河线突兀、16px 图标（齿轮/放大镜）偏弱、`FPS 0`/`LAND 52P` 等继承瑕疵（merge 后由 main 修复）。 |
| 3. 测试有效性（+11） | 8.0 | 49 项 wb_app 测试全部真跑：真实 6 页 PNG 解码+全像素 alpha 二值/∈64 色板（>5 万不透明像素）、26 生境映射全表+UV 反查、装饰确定性/生境表、45 物种 4 动画帧数/时长/事件/取帧/钳制/鹿画布锚点、人物回退图标/Agent 回退/缺图标兜底、真实资产场景 UV 可反查/尺寸、CPU 光栅逐像素∈64 色板且≠程序化、图标/字体指令与烘焙、9 图 tour。**缺口**：真实资产 PNG 全为 filter 0 + dynamic Huffman → filter 1–4/fixed/stored 未被套件覆盖（审校已外部验证正确）；无 `v0_10` Bevy 截图回归入 CI（`#[ignore]`）；无回退路径 UI 按钮测试/回退群系序测试；无 `huge dims` 拒绝测试。 |
| 4. 代码质量/分层/依赖/性能 | 7.8 | `#![forbid(unsafe_code)]`；零新依赖（`Cargo.lock` 未变）；`WorldArt` trait 抽象干净（`ArtBank`/`FirstAtlas` 可替换、测试可注入）；非测试代码 0 `unwrap/expect/TODO`；确定性（无 HashMap 迭代序入渲染、无墙钟）。扣分：`frame_index_for_uv` 每实例线性扫 1,290 帧（P2-4）；`ArtBank::load` 未调 `validate()`/未核 `ART_VERSION`（P2-5）；`assets.rs` 1,876 行偏大；继承 `wb_app→wb_world` 依赖边（P1-1，merge 后 D44 放行）。 |
| 5. 合并兼容性/升级适配 | 7.6 | 与 main@959afe4 文本 0 冲突且 wb_app 49 测试通过；与 **现行 main@a074593** 4 源文件 6 小 hunk + 10 图 + 1 metrics 冲突，人工解 6 hunk + 1 测试断言后 `wb_app` **55 lib + 1 集成 passed**、clippy 0 warning、**deps gate PASS**；合并需重录 `01..10`（main 新默认 1024 Watershed / 5X/10X / DET）并可选重录 `v0_10` 指标（新字段 `ai_actors/story_events`）。A1x 升级需适配（P1-3）。 |
| 6. 报告一致性/诚实度 | 7.4 | 范围/文件/指标/截图指纹/字节数/49 测试/截图命令/复现性/open 项（角块、物种实体、动画、FX、tint、中文、图标覆盖、合并页）**大体准确且诚实**，无硬编码假数据；**3 处数字失准**：workspace 测试数（报 1,362/11 ignored/37 bins，实测 1,728 non-doc +21 doc = 1,749 passed / 0 failed / 12 ignored / 45 test bins）、资产加载“<100 ms”（实测 `ArtBank::load` 220–249 ms，debug opt1）、合并页“11.0 MiB”（实为 10.5 MiB = 11,010,048 B）。未披露继承的 F5 P0 / deps gate P1 / 回退按钮空白 / A1x 不适配（P2-1、P2-7）。 |
| **总评** | **7.6 / 10** | 有条件通过；真实资产接入**实质成功、可复现、可测**；按 §4 走 merge-main 收口后可合。 |

---

## 1. 独立复核结果（全部实跑）

| 命令 / 探针 | 结果 |
|---|---|
| `cargo fmt --all -- --check`（e1da828） | **通过**（exit 0） |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | **通过**（exit 0；1m52s） |
| `cargo clippy -p wb_app --features bevy_view --all-targets --locked -- -D warnings` | **通过**（exit 0；2m07s） |
| `cargo test -p wb_app --locked` | **49 passed / 0 failed**（lib 49；与报告一致；+11） |
| `cargo test --workspace --locked` | **1,749 passed / 0 failed / 12 ignored**（58 条 `test result` = 45 测试二进制 + 13 doc-test 套件；非 doc 为 1,728 passed / 12 ignored / 45 bins）。**与报告“1,362 passed / 11 ignored / 37 bins”不符（P2-1）**，但 0 failed 结论成立 |
| `cargo test -p wb_app --features bevy_view --test screenshot_regression --locked -- --ignored` | **1 passed**（3.91 s；316,199 B / 1280×720；`state_hash=be91f738436b1a7a`；与报告一致） |
| **Bevy 复跑 9 图**：`wb_app --seed 3271 --size 512 --style continent --ticks 30 --shot-set v0_10 --screenshot-dir <tmp> --metrics <tmp>` | **成功；9 张 PNG 与提交物 sha256 逐字节一致**（25,335 / 30,120 / 22,493 / 300,090 / 105,878 / 961,770 / 43,756 / 199,807 / 300,452 B；FNV 与 metrics 全吻合）；`state_hash=b4ef3dbb0dd0c191`、`content_hash=70132c86…ae666d1a`、`instances=986`、`DC=3`、`pop=48`、`frames=240`；本次 `gen_ms=411.3`、`load_ms=417.7`、`avg_frame=8.88 ms/112.7 FPS`、`tick_avg=0.0327/max=0.4805`（报告 391.6/393.1/7.56/132.3/0.0193/0.1235 —— 同量级，机器负载波动） |
| **headless 双跑**：`--headless --seed 3271 --size 512 --style continent --ticks 30 --shot-set v0_10` ×2 | 两跑 9 张 1280×720 **逐字节一致**（sha256 全等；每张 3,687,468 B stored-deflate）；`state_hash=b4ef3dbb0dd0c191` 与 Bevy 一致；`content_hash`/`instances=986` 一致；gen_ms 511/535。**CPU 光栅图与 Bevy 截图目检同一画面**（瓦片/树/人物/HUD 位置一致） |
| **独立 PNG 解码向量**（Python 生成 → Rust 探针 `decode_png_rgba`） | `f0/f1/f2/f3/f4`（13×7 各 filter 0–4）、`mixed`（64×64 混合 filter）、`fixed`（`Z_FIXED` 固定 Huffman）、`stored`（`Z_HUFFMAN_ONLY`）、`stored0`（level 0 stored）**全部逐字节等于原始 RGBA**；`badfilter`/`badadler`/`trunc` 均 `Err`；**`huge.png`（IHDR 0xFFFFFFFF×0xFFFFFFFF 合法 CRC）→ PANIC**（`assets.rs:508` `(stride + 1) * height` 溢出，P2-2） |
| 真实资产 PNG 特征扫描 | 6 页 PNG 全部 **filter=0、zlib 0x78da、首块 btype=2（dynamic Huffman）**（`terrain`/`creatures` 首块 bfinal=0 多块）→ filter 1–4 与 fixed/stored 路径不在套件覆盖内（审校已外部验证正确） |
| `ArtBank::load` 计时（debug opt1 测试二进制，3 次） | 220.6 / 249.4 / 229.4 ms（报告“<100 ms”偏乐观，P2-1） |
| `bash scripts/check_deps_gate.sh`（分支 e1da828） | **exit 1**：`FAIL: wb_app -> wb_world 不在 R0 v0.3 允许依赖内`（继承 P1-1；现行 main 已修） |
| **A1x 兼容探针**：`ArtBank::load(E:/rust/review-v010b/a1x/assets/art)`（`git archive 2168c9c assets/art` 解出） | `Ok`：`frames=2907 pages=7 species=131 icons=0 palette=64`；合并页 `1024×4608` = **18,874,368 B = 18.0 MiB**；`icon_frame("icon_spawn_person")=None`；`entity(Person)` → `frame=0 name=tile_deep_sea_v00 size=[16,16]`；`person` 动画 `idle=12, walk=18, hurt=6, dead=9`（3 向混排），`deer=4/4/2/3`（P1-3） |
| 合并试做 A：`main@959afe4` + `e1da828`（临时 worktree） | 文本 0 冲突（仅 `Cargo.lock`/`lib.rs` 自动合并）；`cargo test -p wb_app --locked` **49 passed**；`cargo clippy -p wb_app --all-targets --locked -- -D warnings` exit 0 |
| 合并试做 B：`feat/i5-first-screen@3d7242d` + `e1da828` | **4 文件 6 hunk 冲突**（`app_shell` 1、`headless` 1、`main` 2、`screens/mod.rs` 2）；`session/mod.rs` 自动合并（保留 `art_thumbnail`+`walkable` 修复 + fix 的 `highwater`）；解 6 hunk + 1 测试断言后 `cargo test -p wb_app --no-default-features --locked` → **55 lib + 1 集成 passed** |
| **合并试做 C（现行 main `a074593`）+ `e1da828`** | 冲突：4 源文件 6 hunk + `tests/screenshots/01..10_*.png` 10 张 + `v0_first_screen_metrics.json`（main 已用 1024 Watershed 重录）；人工解 6 hunk（+ `run_headless` 改 `CpuUiBackend::with_art(real_art())` + 测试 `hits 7→8`）并把冲突截图暂取本分支版本后：`cargo test -p wb_app --no-default-features --locked` → **55 lib passed + 1 集成（`save_roundtrip`）passed**；`cargo clippy -p wb_app --all-targets --no-default-features --locked -- -D warnings` **exit 0**；`bash scripts/check_deps_gate.sh` → **通过**（`依赖门禁通过：13 active + wb_script 保留未创建 … R0 v0.3 依赖方向合规`） |
| 截图对照 | `01_main_menu`=`v0_10_main_menu`、`04`=`mid_z1`、`07`=`fit` 等 8 对 sha256 全等；旧 `e41b7fb` 04/06/07 已 `git show` 到 `E:/rust/review-v010b/old/` 逐张对比（见 §2②） |
| unsafe/TODO 扫描 | `#![forbid(unsafe_code)]`（`lib.rs:28`、`main.rs:8`）；`assets.rs` 非测试区 0 `unwrap/expect/TODO`；`git diff 44060fb..e1da828 -- Cargo.lock Cargo.toml crates/wb_app/Cargo.toml crates/wb_render assets/art tools/art content` 为空 |

---

## 2. 检查项逐条结论

### ① 功能正确性 —— **PASS（真实、正确）+ 回退路径与升级适配有缺口（P1-2/P1-3）**

| 子项 | 证据 | 结论 |
|---|---|---|
| 自研 PNG 解码（inflate/filter/CRC/Adler） | `assets.rs:126-539`：`BitReader`、规范 `Huffman`、`fixed_tables`、`inflate_zlib`（stored/fixed/dynamic、LEN/DIST 表、重叠拷贝、`len != !nlen`、`di>=30` 拒绝、输出上限、Adler32）、`decode_png_rgba`（签名/逐块 CRC/IHDR 8-bit RGBA 非隔行/IDAT 拼接/filter 0–4/`paeth`）。审校独立向量 f0–f4/mixed/fixed/stored/HUFFMAN_ONLY **逐字节正确**；坏 filter/坏 Adler/截断均 `Err`；真实 6 页解码后全像素 alpha∈{0,255} 且 ∈64 色板（套件亦断言） | **正确**；极端尺寸溢出 panic（P2-2） |
| 资产根解析与回退 | `find_art_dir`（`assets.rs:765`）：`WB_ART_DIR` → `CARGO_MANIFEST_DIR/../../assets/art` → cwd 5 级 → exe 7 级；`real_art()` `OnceLock` 缓存、失败 `eprintln` + `FirstAtlas`；`world_art()`/`resolve_world_art` 可注入 | ✅（回退画面错位见 P1-2） |
| `ArtBank::load`（元数据/6 页/合并页/调色板） | `AtlasMeta::from_json_str`（main `wb_render::atlas`）解析 1,290 帧/6 页；逐页解码校验尺寸=元数据；按页 `index` 排序纵向拼接 1024×2688（帧 `y += page_y[page]`、帧序=`meta.frames`）；`palette.json` 64 hex 逐项 `== wb_render::palette::PALETTE`（P60 `#ff3b30`、P02 `#2a1a12`）；`Palette::world()` | ✅（未调 `validate()`，P2-5） |
| 26 生境→真实瓦片映射 | `WW_TO_ASSET_BIOME`（`assets.rs:66-93`）对照 `crates/wb_world/src/gen/biomes.rs:73` `BIOME_KEYS` 与 `content/biomes.ron`（0 rocky_wasteland … 15 volcano、16..24 水/冰、25 swamp）逐项正确；资产序 `ASSET_BIOME_NAMES` 与 `wb_render/src/tiles.rs:371` `BIOME_BASE_COLORS` 注释一致；实测 `tile_<name>_v00..03` 全部存在于 `atlas.json`；水陆集合互斥（陆地 15 种、水体 6 种）；未用资产瓦片 ocean/sea_ice/boreal/wetland 报告已列 | **正确**；旧 first-screen 把内容序 ID 直接当资产序（`walkable` 8..=25 排除 6 同样错位）确实被修：`session.rs:206` `c.water == 0 && (c.biome <= 15 || c.biome == 25)`，`scene.rs:93` `art.ground_frame(tv.biome, variant)` 经映射；截图 04/08 显示正确草甸/沙滩/林/浅水/深水（旧 04 为棕/灰/绿乱色） |
| 装饰（树/小装饰） | `ArtBank::decor`（`assets.rs:1344`）：水体/冰 16..=24 无装饰；树按 `TREE_RENDER_PM` 稀疏化 + `pick_tree_kind`（6 树种按生境权重）+ 双变体/翻转/`FLAG_SWAY`；小装饰按 `DECOR_PM` + `pick_small_decor`（15 帧按生境权重）+ `jitter_x` ±2；尺寸/锚点取 `sourceSize`/`effective_anchor`（树 32×48 锚点 (16,46)；小装饰 16×16）；`scene.rs:105` `foot=(cx*16+8+jitter, cy*16+15)`、`tl = foot - anchor`（修正旧 `top_left_for_foot` 半格偏移） | ✅（树冠/花/蘑菇/岩/仙人掌/芦苇/枯树/雪松在截图与测试中均出现） |
| 45 物种动画映射+取帧器 | `assets.rs:925-968`：按 `group="species/<id>"` + `anim` 分桶、`index` 排序，得 4 动画帧/时长/loop/events；`AnimSeq::frame_at`（整数 ms，循环取模/一次性钳末帧）；`species_frame`/`species_sprite`/`species_anims`/`species_ids`；测试逐物种断言 idle4/walk4×100ms+footstep@0,2/hurt2×50+hurt@0/dead3+death@0+corpse@2、deer 24×16 锚点 (12,14)、缺失物种 None | ✅ 就绪；**当前无实体消费**（`entity()` 不用物种，P1-4 已披露） |
| 人物/实体回退 | `ArtBank::entity`（`assets.rs:1388`）：`Person`→`icon_spawn_person`（16×16 锚点 (8,15)，`size=[16,16]` 实测）、其余→`icon_spawn_animal`、图标缺失→帧 0；`flip` 由 `hash2(x,y,seed^…^id)`；`scene.rs:137` `foot=(ex*16+8, ey*16+15)`、`tl=foot-anchor` → 正好占满一格 | ✅（全同静态图标，见 P1-4/P2-6） |
| HUD/主菜单图标 | `screens/mod.rs:33` `button_icon`；主菜单 `icon_panel_world`/`icon_speed_play`/`icon_panel_settings`（QUIT 纯文字）；HUD 暂停按状态切 `icon_speed_pause`/`icon_speed_play`、`icon_nav_zoom_out`/`icon_nav_zoom_in`；共 6 个（与报告一致）；`DrawOp::Icon`（`ui/mod.rs:327`）+ `UiFrame::icon` + `raster.rs:150` 烘焙（`blit_frame_scaled` 最近邻+alpha 混合）+ `CpuUiBackend::with_art`；命中/文字契约不变 | ✅ 有资产时；**无资产时窄按钮空白（P1-2）** |
| 8×8 像素字体 | `ui/font.rs:478` `draw_text_atlas`：取 `ui_font_ascii_*`（8×8 帧、墨迹 x=1..5、步进 6 px 与 `text_width` 一致、`px0 = cx - scale + col*scale` 对齐）、按 UI 颜色 tint（alpha 相乘）、空格推进、非 ASCII 跳过；`bake_ui_frame_with` 有资产走 atlas、无资产走内置 5×7；截图/复跑证明清晰可读（大小写数字标点齐全） | ✅ 主字体=资产 8×8；与 `assets/fonts`（Fusion Pixel 12/24，D46 真源，未合）**存在双源**，中文未接（报告 open #6 已披露）；文档“缺字形回退 5×7”未实现（P2-3）；边界见 P2-9 |
| 远景缩略图 | `session.rs:160` `art_thumbnail`：对 26 生境取 `ground_frame(b,0)` 不透明像素均色（缓存），按格 `avg[biome%26]`；`raster.rs:326` 与 `main.rs:573` 均改用它；Bevy 缩略图纹理同步 | ✅ 与近景同色调（旧 `bake_thumbnail` 资产序错位已弃用）；观感见 P2-6 |
| FX/调色板换色 | `fx_frames(group)` 索引 9 组 46 帧就绪；PaletteSwap/受击闪白未接 | 报告 open #4/#8 已披露 |
| `walkable` 修复影响 | 改动使 `state_hash` 基线变化（旧 `794297e0…` → 新 `b4ef3dbb…`）；Bevy/headless/双跑/测试均一致；报告 §6 已声明可回退 | ✅ 合理且诚实 |

### ② 画面质量（U40）—— **显著提升，但仍非一流（7.4/10）**

逐张目检（1280×720；并 3× 最近邻放大裁片检查）：

| 截图 | 观察 |
|---|---|
| `v0_10_main_menu` | 真实 8×8 字体（标题/按钮/提示均清晰锐利、比旧 5×7 更有像素游戏味）；NEW WORLD 带地球图标、CONTINUE 带播放三角、SETTINGS 带齿轮（16×16 图标在 2× 放大下：播放最清晰，齿轮/地球略糊但可辨）；版式与旧一致。无中文。 |
| `v0_10_new_world` | 真实字体；仍显示 **`LAND 52P`**（继承错字，应为 `52%`；main 已修）；其余版式正常。 |
| `v0_10_loading` | 真实字体；仍 `STEP 9/17 9 CLIMATE (CLIMATE)`（继承重复；main 已修）。 |
| `v0_10_world_mid_z1`（=重录 04） | **对比旧 04（纯色块+噪点、人物色块）是质变**：草甸绿+草簇、沙滩、浅海/深海波纹白点、`temperate_forest` 绿底棕斑、橡树/松树/红秋叶树（32×48 带描边与树干）、花/蘑菇/石/灌木、16×16 蓝衣小人（可辨人形）；HUD 图标（暂停/放大镜/放大镜）生效；层次清楚。**问题**：水体每格一个深色圆斑 → 1× 即可见重复；森林棕斑像翻耕泥地；生境/水陆边界硬切（无角块）；人物全同且静态；右下 `FPS 0 FRAME 0.0MS TICK 0.00MS`（继承，main 已改 DET）。 |
| `v0_10_world_near_z2`（=重录 08） | 2× 像素完美：树冠/树干/沙滩/浅水波纹/小人图标清晰，观感最好；水斑与沙/水硬边仍明显。 |
| `v0_10_world_zoom_0_5`（=重录 05） | 8 px/格：整岛草甸/森林/沙滩/水系/树/人物可读，3,746 实例；水面深蓝斑块重复在 0.5× 最显眼（报告 open #1 已披露）；陆地大片绿+棕斑仍像地图而非“地表”。 |
| `v0_10_world_far_0_25`（=重录 06） | OVERVIEW 缩略图（真实瓦片均色）：灰蓝/棕/绿大块 + 深蓝河网线，观感**平淡且河线突兀**；与旧 06（错误配色但有沙/绿层次）相比“更真但更不美”。 |
| `v0_10_world_fit`（=重录 07） | 全大陆：灰中心（高山/雪峰/荒原均色）+ 橙棕环（丘陵/荒原）+ 绿边缘（林/草甸）+ 蓝河网；色调与近景一致（诚实）但**灰占主体、河线像血管**；`ENT 48 DC 2`（概览仍绘 48 个 1.2 px 人物点）。 |
| `v0_10_world_entities_t50`（=重录 10） | 2× 后 T50：人物位置变化、2X 选中态、`Y1 SPRING D13 05:00`，正确。 |
| `09_world_paused_z1` | `PAUSED` 徽标 + 暂停按钮切 `icon_speed_play`（三角）+ `PAUSED T30`，正确。 |

**与旧 e41b7fb 程序化截图对比提升**：近/中景是**从“占位色块”到“可辨识像素游戏场景”的跃升**（真实瓦片纹理、树/装饰、图标、字体）；UI 质感提升（字体/图标）；但**动画、朝向、角块过渡、光照/四时段 tint、天气/FX、聚落建筑/道路、中文**全部仍缺，人物多样性反而下降（旧 16 色程序化人物 → 新单一蓝衣图标）。**与“星之海/WorldBox ProMax 级”差距**：需 T1 人形 16×24 动画（A1x 已有 `person` 69 帧）、dual-grid 角块过渡、水体多帧/降重复、人物/生物动画与朝向、四时段 tint/昼夜、FX、聚落建筑、中文字体、图标 32×32 与更强语义。

### ③ “不造假 / 诚实” —— **PASS（无假数据，open 项披露充分）+ 未披露继承项**

- 无硬编码假渲染数据：所有像素来自 `assets/art` 解码；场景/光栅/缩略图/图标/字体均由真实资产与真实世界数据驱动；测试无“假绿灯”（真实断言像素∈64 色板、与程序化渲染不同、逐帧/逐物种/逐生境核对）。
- Open 项如实披露（§9）：角块未接、物种实体未接、动画/朝向未接、FX/拾取/高亮未接、四时段 tint 未接、中文未接、图标仅用 6/45、九宫格/theme.ron 未接、默认聚落随 walkable 修复移位、合并页 11 MiB（10.5 MiB）单纹理。`walkable` 修复会改 `state_hash` 也主动声明。
- **未披露项**：继承的 F5 P0（本分支 F5 仍失败，报告未提）、继承的 deps gate FAIL（报告只写“wb_app→wb_render::atlas 分层不变”未提 `wb_app→wb_world` 门禁）、无资产回退按钮空白、A1x 不适配、`draw_text_atlas` 回退 5×7 文档失实、3 处数字失准（P2-1/P2-3/P2-7）。无“把未做写成已做”的实质夸大（“HUD 6 图标/45 物种映射就绪/取帧器就绪”措辞准确）。

### ④ 测试有效性与门禁 —— **PASS（真实）+ 覆盖缺口（P2-2）**

- `wb_app` **49 passed**（+11：`assets::` 7、`scene::` 1、`raster::` 2、`screens::` 1；原 38 全保留）；`assets::` 测试细节见 §2①；`raster::t0_cpu_real_art_world_render_uses_real_palette` 逐像素断言∈64 色板且≠程序化（强断言）；`scene::` 断言 UV 可反查、实体=人物图标、装饰尺寸∈{32×48,16×16}、两次构建逐位一致；`screens::` 断言 3 菜单图标/3 HUD 图标/暂停切换/命中数。
- workspace **0 failed**；fmt/clippy（含 `bevy_view`）全过；Bevy 9 图复跑逐字节一致；headless 双跑逐字节一致且 `state_hash` 与 Bevy 一致（审校独立复现）。
- **缺口**：① 真实资产 PNG 全为 filter 0 + dynamic Huffman → filter 1–4 / fixed / stored 未入套件（审校外部验证正确，建议把生成向量纳入单测）；② `huge dims` 无拒绝/上限（panic 实测）；③ 无回退路径测试（无资产时 HUD 按钮空白、FirstAtlas 群系序错位均无测试）；④ `v0_10` Bevy 截图回归 `#[ignore]` 未入 CI（仅默认 `--screenshot` 单张）；⑤ `ArtBank::load` 未断言 `meta.validate()`/`ART_VERSION`；⑥ 性能（0.5× 帧时间）未测。

### ⑤ 合并兼容性 + A1x 升级适配 —— **可合（需 reconcile）**

**与现行 main `a074593`（含 i5-first-screen 修复）**：
- 文本冲突：`crates/wb_app/src/app_shell.rs`（1 hunk：`WorldArt` vs `FirstAtlas`+audio imports）、`headless.rs`（1：`run_headless_with` 已有 `ui` 参数 vs 本分支 `let mut ui = CpuUiBackend::with_art(...)`）、`main.rs`（2：`real_art` vs `first_atlas`+`display_path`；`Box::new(CpuUiBackend::new())` vs `CpuUiBackend::with_art(real_art())`）、`screens/mod.rs`（2：5 档速度条 vs 4 档；`let x = 150.0` + `button(` vs `x += 118.0` + `button_icon(`）；外加 `tests/screenshots/01..10_*.png` 10 张 + `v0_first_screen_metrics.json` 二进制/内容冲突（main 已按 1024 Watershed 重录）。
- `session/mod.rs`、`tour.rs`、`ui/mod.rs`、`lib.rs`、`atlas.rs`、`raster.rs`、`scene.rs`、`ui/font.rs` 自动合并；`session/mod.rs` 自动保留 `art_thumbnail` + `walkable` 修复 + fix 的 `highwater/save`。
- 审校已在临时 worktree 实测解冲突（6 hunk + `run_headless` 改 `CpuUiBackend::with_art(real_art())` + `screens` 测试 `hits.len() 7→8` 及注释 `1X/2X/4X→1X/2X/5X/10X`），**结果**：`cargo test -p wb_app --no-default-features --locked` → 55 lib passed + `save_roundtrip` 1 passed；`cargo clippy -p wb_app --all-targets --no-default-features --locked -- -D warnings` exit 0；`bash scripts/check_deps_gate.sh` **PASS**。
- 合并后**必须**：① 重录 `01..10`（main 新默认 1024² Watershed / 1/2/5/10 / DET / `LAND 52%` / 步骤名修正 / `Box<dyn UiBackend>`）；② `v0_10_*` 9 图可选保留 512 Continent 固定集（需显式 `--size 512 --style continent` 才可复现；不显式则按新默认 1024 Watershed）或按新默认重录并同步 metrics（main 新 `metrics.rs` 多 `ai_actors/story_events` 字段，旧 `v0_10_metrics.json` 缺）；③ 清理冲突截图选择（取 main 版后重录，或重录后覆盖）。
- **注意**：合并后 `v0_10` 的 `world_mid_z1` 等场景若用 1024² 需验证性能（debug 1024² gen ~1.2 s、单步 step15 ~326 ms 阻塞主线程一帧，main 已披露）；512² 固定集可保留作为快速视觉回归。

**与 A1x（`feat/i6-real-assets-a1-extra @ 2168c9c`，7 页 2,907 帧）升级适配**（实测）：
| A1x 变化 | `ArtBank` 现状 | 需要的适配 |
|---|---|---|
| 图标改名 `art_icon_<cat>_<id>`（135×32²）+ `art_icon16_<cat>_<id>`（45×16²），无 `icon_*` | `icons` 仅收 `name.strip_prefix("icon_")` → **icons=0**；`entity()`→frame 0=`tile_deep_sea_v00`；`DrawOp::Icon` 全不画 | 收 `art_icon16_*`（→`icon_*` 别名）与 `art_icon_*`（32²）；`PERSON_FALLBACK_ICON` 映射到 `art_icon16_spawn_person`；或改用 `person` 物种 |
| 131 物种（content 101+legacy 45）；5 人形 `person/goblin/orc/dwarf/elf` 每物种 69 帧（idle4/walk6/work4/fight4/hurt2/dead3 × e/n/s） | 按 `(group,anim)` 分桶不看 `dir` → humanoid `idle=12/walk=18/hurt=6/dead=9` 三向混排；`work/fight` 跳过 | 过滤 `f.dir == Some(E)`（或按方向分表，`w` 翻转）；支持 walk6（100 ms，footstep@0,3）/work/fight 新枚举或忽略并记录；非人形 126 物种 e 向不变（deer 4/4/2/3 实测正确） |
| 7 页：terrain 1024²、decor 128×256、creatures 1024×2048、icons 512²、icons16 128²、fx 256×512、font 128² | 合并页 1024×4608 = **18.0 MiB**（>16 MiB low 预算；非 POT 高） | 评估按页纹理/多页合批（`WbInstance.page` 已有）或预算重裁；`total_h≤u16::MAX` 仍满足 |
| fx 29 组 130 帧（含 `wx_*`、`select_ring`、`preview_circle`、`cursor_*`） | `fx` 按 `group.strip_prefix("fx/")` 收 → 自动兼容 | 无 |
| `font.png` 94 帧标 deprecated（真源 `assets/fonts/`） | 仍作主字体 | 随 fonts 任务收口（P2-9） |
| `ART_VERSION` 常量 `art-v0.1.0-a1` 写死 | 仅 `summary()` 用 | 读 `manifest.asset_version` 或更新常量 |

### ⑥ 代码质量 / 分层 / 依赖 / 健壮性 —— **PASS（总体）+ P2**

- 分层：`wb_app`（L4）→ `wb_render::atlas`/`palette`，`WorldArt` trait 在 `wb_app`，选择/映射策略留应用层（符合 D38）；`wb_render` 零改动；零第三方依赖；`Cargo.lock` 未变；`#![forbid(unsafe_code)]`。
- 确定性：映射/装饰/翻转全整数 hash；无 HashMap 迭代序进入渲染；`OnceLock` 仅缓存；headless 双跑逐字节一致。
- 可替换/可测：`WorldArt` 注入（`resolve_world_art`、`build_world_scene(..., &dyn WorldArt)`、`render_world_rt(..., &dyn WorldArt)`）；`CpuUiBackend::with_art`。
- **性能**：`ArtBank::load` 220–249 ms（debug opt1，一次）；合并页 10.5 MiB 上传一次；`update_world_sprites` 仅在 `scene_key` 变化时重建（拖拽/缩放/每 tick），但每实例调用 `frame_index_for_uv` 线性扫 1,290 帧（`lib.rs:559`）→ 0.5× 3,746 实例 ≈ 4.8M 次/帧；1.0× 复跑 avg 8.88 ms（112.7 FPS），0.5× 未测（P2-4）。
- **健壮性**：`assets.rs:508` 极端尺寸溢出 panic（P2-2）；其余边界（帧越界/页缺失/未知图标/缺字形/缺物种/资产目录缺失）均安全返回 `None`/`Err`/忽略，无 panic；非测试代码 0 `unwrap/expect`。
- 结构：`assets.rs` 1,876 行（含 ~420 行测试）偏大，可拆 `png.rs`/`artbank.rs`/`mapping.rs`（P2-10）。

### ⑦ 报告一致性 —— **PARTIAL（主体诚实准确；3 处数字失准 + 继承项未提）**

| 报告声明 | 复核 | 结论 |
|---|---|---|
| 9 张 `v0_10_*.png` + 10 张重录，字节数/尺寸/指纹表 | Bevy 复跑 9 图 sha256 与提交物全等；字节数与报告/JSON 全对 | ✅ |
| 指标（gen 391.6 / load 393.1 / tick 0.0193 / 986 实例 / 3 DC / 7.56 ms / 132.3 FPS / state_hash b4ef3dbb0dd0c191） | 复跑 411.3 / 417.7 / 0.0327 / 986 / 3 / 8.88 / 112.7 / 同 hash；同量级 | ✅ |
| Bevy 与 headless 同 `state_hash`；headless 9 图逐字节确定 | 复现：同 hash；双跑 sha256 全等 | ✅ |
| wb_app 49 passed（+11）；fmt/clippy（ws+bevy）/`--locked` 全过；`screenshot_regression --ignored` 1 passed（316,199 B / `be91f738436b1a7a`） | 全部复现 | ✅ |
| workspace **1,362 passed / 0 failed / 11 ignored（37 个测试二进制）** | 实测 **1,749 passed（含 21 doc）/ 0 failed / 12 ignored**（58 结果 = 45 测试二进制 + 13 doc；非 doc 1,728/12/45）。数字明显偏低，疑似早先快照或口径混用 | ❌ 数字失准（P2-1；0 failed 成立） |
| 资产加载“debug opt-level 1 下 < 100 ms” | 实测 `ArtBank::load` 220–249 ms（3 次） | ⚠️ 偏乐观（P2-1） |
| 合并页 `1024×2688`（11.0 MiB） | 11,010,048 B = **10.5 MiB**（11.01 MB 十进制） | ⚠️ 单位小误（P2-1） |
| 26 生境映射表/树表/小装饰表/物种 45/图标 6/字体 94/调色板 64/未用瓦片 4 个 | 与代码逐项核对一致；`walkable` 修复描述准确；§6 脚点/缩略图修复描述准确 | ✅ |
| Open 项 10 条 | 与代码一致（角块/物种实体/动画/FX/拾取/tint/中文/图标/九宫格/默认聚落/合并页） | ✅ 诚实 |
| 未提：继承 F5 P0、deps gate FAIL、回退按钮空白、A1x 不适配、`draw_text_atlas` 回退 5×7 失实、`LAND 52P`/步骤名/`FPS 0` 继承项 | 均实测存在 | ⚠️ P2-1/P2-3/P2-7 |
| `v0_10_metrics.json` 路径 | 相对路径 `tests/screenshots\...`（反斜杠，相对，较旧版改进） | ✅（小瑕 P2-1） |

---

## 3. 问题清单

### P0（1 条，继承自 `e41b7fb`；合入现行 main 自动消解）

| ID | 问题 | 证据 | 修复 |
|---|---|---|---|
| **P0-1** | **F5 存档必失败（继承未修）**：`GameSession::save_to` 未设 `meta.highwater[0]`，`SaveBuilder::build` 拒 `last.id(48) > highwater[0](0)`；分支 `crates/wb_app/src/session.rs:743-770` 与 `e41b7fb` 相同，`grep highwater crates/wb_app/src/` 为空 | `session.rs:743-770`；`wb_save/src/container.rs` 校验（first-screen 审校 P0-1 已实测）；报告未提 | **不合分支独立态到 main**：在现行 main `a074593` 上合并（`session/mod.rs` 自动合并保留 main 的 `meta.highwater[0]=max entity id` 与 `save_roundtrip` 集成测试；审校临时合并实测 55 lib + 1 集成通过） |

### P1（4 条）

| ID | 问题 | 证据 | 建议 |
|---|---|---|---|
| **P1-1** | **`wb_app → wb_world` 不在 R0/CI 依赖白名单 → 分支上 deps gate FAIL（继承）** | 实测 `bash scripts/check_deps_gate.sh` → `FAIL: wb_app -> wb_world 不在 R0 v0.3 允许依赖内`（`scripts/check_deps_gate.sh:117`；分支合 main `1f5be7e` 尚未含 D44）；报告未提 | 随现行 main `a074593` 的 D44 门禁解决（临时合并实测门禁 PASS）；若需分支独立绿，cherry-pick `46b9f3e` 的 `scripts/check_deps_gate.sh` 改动 |
| **P1-2** | **无真实资产回退路径退化**：① HUD 暂停/缩放按钮空白——`button_icon` 窄按钮（w<64）只发 `DrawOp::Icon` 不发文字，`bake_ui_frame` 无资产忽略 `Icon`；② `FirstAtlas` 回退仍按资产序给内容序 biome 上色/放小装饰（`generate_first_atlas` 用 `biome_base_color(biome)`；`FirstAtlas::decor` 仍用旧 `8..=25` 排除 `16..=24` 区间） | `screens/mod.rs:33-70`、`raster.rs:70-77,150`、`atlas.rs:103-155,186-193`；测试 `t0_cpu_ui_icons_and_font_use_real_art_when_present` 只断言无资产时图标不画、未断言按钮有字 | ① `button_icon` 窄按钮也保留文字回退：或让 `UiFrame` 同时携带 fallback 文本/在 `bake_ui_frame_with(art=None)` 时对窄按钮画 label（例如 `Icon` op 增加 `fallback: Option<String>` 或退化后端画短符号）；加“无资产 HUD 帧含 PAUSE/± 文本”测试；② `FirstAtlas` 的 `ground_frame`/`decor` 经 `WW_TO_ASSET_BIOME` 映射（或 `generate_first_atlas` 按内容序生成），加回退生境色测试 |
| **P1-3** | **A1x 资产（`2168c9c`，7 页 2,907 帧）不适配**：icons=0（`art_icon_*`/`art_icon16_*` 前缀）→ 人物回退 frame 0=`tile_deep_sea_v00`、HUD 图标消失；人形物种 3 向混排（person idle 12/walk 18/hurt 6/dead 9）；`work/fight` 跳过；合并页 18.0 MiB | 审校探针实测（§1 表）；`assets.rs:970-987`（icon 前缀）、`925-968`（未滤 `f.dir`）；extra 审校 P1-2 | 升 A1x 前在 `ArtBank::load`：① 图标索引兼容 `art_icon16_*`→`icon_*` 别名 + `art_icon_*`（32²），`PERSON_FALLBACK_ICON` 映射；② 物种分桶过滤 `dir`（`e` 主表 + 可选 `n/s`），支持 `work/fight` 枚举/帧数（walk6 100 ms footstep@0,3）；③ `person` 物种直接作 Person 实体（16×24 锚点 (8,22) 等）；④ 评估 18 MiB 合并页（按页纹理或重裁预算）；⑤ `ART_VERSION` 读 manifest；⑥ 补 A1x 兼容测试与重录截图 |
| **P1-4** | **V0-10 规格未闭合项（已披露的 MVP 边界，非缺陷）**：实体静态单一 16×16 图标（45 物种动画/取帧器就绪但无消费方；无朝向/行走/受击/死亡；48 人全同）；无 FX 粒子/拾取/悬停/选中环/预览圈；无四时段 tint/昼夜；无 dual-grid 角块；中文未接；0.5× 水体重复 | 报告 §9 open #1–#6；截图 04/05/08；`assets.rs:1388`；`scene.rs:137` | 立 follow-up（优先序）：① A1x 适配 + `person`/物种实体 + 动画/朝向（walk6 idle4）+ 角块 dual-grid；② FX/选中环/悬停/拾取；③ 四时段 tint/光照；④ 中文 Fusion Pixel 12（fonts 任务）；⑤ 水体降重复/多帧 |

### P2（10 条）

| ID | 问题 | 证据 |
|---|---|---|
| **P2-1** | 报告数字失准：workspace 测试（报 1,362/11 ignored/37 bins；实测 1,749 incl. doc / 1,728 non-doc，0 failed / 12 ignored / 45 test bins）、`ArtBank::load` “<100 ms”（实测 220–249 ms）、合并页“11.0 MiB”（实 10.5 MiB）；`v0_10_metrics.json` 路径反斜杠 | §1 表；`docs/V0_10B_REAL_ASSETS_BIND_REPORT.md` §4/§8/§2；`tests/screenshots/v0_10_metrics.json` |
| **P2-2** | PNG 解码健壮性：`huge dims`（0xFFFFFFFF²）在 `assets.rs:508` `(stride+1)*height` 溢出 panic（debug；release 容量溢出/OOM）；`inflate_zlib` `Vec::with_capacity(expected_len)` 无上限；套件未覆盖 filter 1–4/fixed/stored（审校外部已验证正确） | 探针 `huge.png → PANIC`；真实 PNG 全 filter 0 + dynamic；`assets.rs:304,508` |
| **P2-3** | `draw_text_atlas` 文档称“缺资产字形回退内置 5×7”，代码仅跳过（`let _ = glyph(ch)`）；非 ASCII 静默丢字（中文未接已披露） | `ui/font.rs:475-528` |
| **P2-4** | 性能：`update_world_sprites` 每实例调用 `frame_index_for_uv`（线性扫 1,290 帧）；0.5× 3,746 实例 ≈ 4.8M 比较/次重建（拖拽/缩放/每 tick）；0.5× 帧时间未测（1.0× 复跑 8.88 ms/112.7 FPS） | `main.rs:646-655`、`lib.rs:559-574`；`scene.rs` 已持有 `frame` 索引但 `WbInstance` 未携带 |
| **P2-5** | `ArtBank::load` 未调 `meta.validate()/issues()`；未核 `ART_VERSION` vs manifest；`WorldData::art_thumb` 缓存不按 art 源区分；`frame_index_for_uv` 跳过 ≤1 px 帧 | `assets.rs:813-1012,1436`；`session.rs:160-201` |
| **P2-6** | 画面打磨：水体 4 变体深色圆斑重复（1×/0.5× 明显）；`temperate_forest` 棕斑像泥地；远景缩略图灰平+深蓝河线突兀（`ENT 48` 概览画人物点）；16px 齿轮/放大镜图标语义弱；人物全同（旧 16 色→单一图标，多样性下降） | 截图 `v0_10_world_{mid_z1,zoom_0_5,fit,far_0_25}.png`；放大裁片 `E:/rust/review-v010b/crop05.png`、`cropmid.png` |
| **P2-7** | 继承 `e41b7fb` 未修的 first-screen P2：`LAND 52P`、`STEP 9/17 9 CLIMATE (CLIMATE)`、`FPS 0 FRAME 0.0MS TICK 0.00MS`、默认 512² Continent、速度 1/2/4×、`MAX_CATCHUP=8`、`bevy_view` 默认关；报告未列 | 截图 `v0_10_new_world`/`v0_10_loading`/`v0_10_world_mid_z1`；`screens/mod.rs`、`state.rs`；均已在 main `a074593` 修复（合并后重录截图即消） |
| **P2-8** | `v0_10_*` 9 图与 `01..10` 中 8 张内容重复（sha256 相同），~3.6 MB 冗余 | §1 截图对照 |
| **P2-9** | 字体/图标双源边界：当前主字体=`assets/art/atlas/font.png`（8×8 ASCII）、图标=`icon_*` 16×16；与 `feat/i6-fonts-ui-assets @ b484d9e`（Fusion Pixel 12/24 + Noto 子集 + `assets/ui/atlas_ui.png` 102 帧 `ui_icon_*` 32×32）及 A1x（`art_icon_*`、font deprecated）冲突；需按 D46 收口（art font 降级/移除、图标名映射） | `assets/art/README.md`；A1x README；fonts 分支 commit `b484d9e`；报告 open #6/#8 |
| **P2-10** | 小项：宽按钮文字 `+8.0` 偏移；`DrawOp::Icon` 退化静默；`real_art()` 失败仅 eprintln；测试 `bank()` 依赖仓库内资产路径（打包后缺资产 panic）；`assets.rs` 1,876 行偏大；`ART_VERSION` 写死 | `screens/mod.rs:48-55`、`raster.rs:150`、`assets.rs:1420-1433,1460-1462` |

---

## 4. 合并/修复建议（给主进程）

1. **不要 fast-forward / 独立态直接合入 main**（分支独立态仍有 F5 P0 + deps gate FAIL，均为旧基线继承）。**推荐路径**：现行 main 已含 `i5-first-screen` 修复（`a074593`），直接派 `merge-main` / `reconcile-v0-10b-assets-bind` 子任务在 `main@a074593` 上合并本分支：
   - 解 4 文件 6 hunk（见 §2⑤；审校已验证解法的结果：55 lib + 1 集成 passed、clippy 0 warning、deps gate PASS）：
     - `app_shell.rs`：保留 `use crate::atlas::WorldArt;` + audio imports；
     - `headless.rs`：删 `run_headless_with` 内本分支插入行，改 `run_headless` 为 `let mut ui = CpuUiBackend::with_art(crate::assets::real_art()); run_headless_with(cfg, &mut ui)`；
     - `main.rs`：`use wb_app::assets::real_art; use wb_app::metrics::{ShotMetric, display_path};` + `ui_backend: Box::new(CpuUiBackend::with_art(real_art()))`；
     - `screens/mod.rs`：保留 main 的 5 档 `speed_rects`（`let x = 6.0;`）与 `let x = 150.0;`，缩放控件用 `button_icon(..., Some("icon_nav_zoom_out"/"icon_nav_zoom_in"), ...)`；测试 `hits.len()` `7→8`、注释改 `1X/2X/5X/10X`。
   - 冲突截图/指标：`01..10` + `v0_first_screen_metrics.json` 取 main 版后在合并后二进制上**重录**（1024 Watershed / 1/2/5/10 / DET / `LAND 52%` / 新 metrics 字段）；`v0_10_*` 9 图决定：保留 512 Continent 固定集（报告命令显式 `--size 512 --style continent`，重录 metrics 以带新字段）或按新默认 1024 Watershed 重录（注意 debug 1024² 生成 ~1.2 s/单步 ~326 ms）。
   - 合并后重跑：`cargo fmt --check`、`cargo clippy --workspace --all-targets --no-default-features --locked -- -D warnings`、`cargo clippy -p wb_app --features bevy_view --all-targets --locked -- -D warnings`、`cargo test --workspace --locked`、`cargo test -p wb_app --features bevy_view --test screenshot_regression --locked -- --ignored`、`bash scripts/check_deps_gate.sh`、Bevy `--shot-set v0_10` + 默认 10 图复跑比对。
2. **同时修 P1-2**（小改，建议并入 reconcile 或紧接 fix 任务）：`button_icon` 窄按钮保留文字回退（`Icon` op 带 fallback 文本或无资产时烘焙 label）；`FirstAtlas` 回退经 `WW_TO_ASSET_BIOME` 映射 + 补测试。
3. **P2 快速修**（可同批）：`decode_png_rgba` 尺寸上限 + `checked_mul`（P2-2）；`draw_text_atlas` 文档改“跳过/占位”或真正回退 5×7（P2-3）；`frame_index_for_uv` 改场景携带帧索引或 UV→索引映射（P2-4）；把审校 PNG 向量（filters 1–4/fixed/stored/huge）纳入 `assets.rs` 单测；报告修订（P2-1/P2-7）。
4. **A1x 升级另立任务**（P1-3）：按 §2⑤ 表适配 `ArtBank`（图标前缀/方向过滤/humanoid 动画/`person` 实体/18 MiB 合并页评估/`ART_VERSION`），与 extra 分支合入协调；同时与 `feat/i6-fonts-ui-assets` 收口字体/图标真源（P2-9）。
5. **follow-up（V0-10 闭合，P1-4）**：实体物种+动画/朝向、dual-grid 角块、FX/拾取/悬停/选中环、四时段 tint/光照、中文 Fusion Pixel、水体降重复；随后重录 `v0_10` 集作为视觉回归基线（建议纳入可选 `bevy_view` CI job）。

---

## 5. 证据索引

- 分支源码：`E:/新worldbox项目调查/game-worktrees/v0-10b-assets-bind/crates/wb_app/src/{assets.rs,atlas.rs,scene.rs,raster.rs,session.rs,screens/mod.rs,main.rs,headless.rs,app_shell.rs,tour.rs,lib.rs,ui/font.rs,ui/mod.rs}`、`crates/wb_app/tests/screenshots/v0_10_metrics.json`、`tests/screenshots/*`、`docs/V0_10B_REAL_ASSETS_BIND_REPORT.md`。
- 对照文档：`E:/新worldbox项目调查/参考项目/synthesis/blueprint/{V0_PLAYABLE_SLICE.md,GAME_DEV_REQUIREMENTS.md}`、`synthesis/qa/{impl-review-i5-first-screen.md,impl-review-i6-real-assets-a1.md,impl-review-i6-real-assets-a1-extra-SUMMARY.md}`、`game-worktrees/v0-10b-assets-bind/assets/art/README.md`、`docs/I5_FIRST_SCREEN_REPORT.md`（main `a074593`）。
- 对照分支/提交：`e41b7fb`（first-screen 旧基线）、`a074593`（现行 main，含 `a93e4ce` i5 修复 + `19dc5ce` 重录 10 图）、`3d7242d`（修复分支树，wb_app 与 `a074593` 相同）、`2168c9c`（`feat/i6-real-assets-a1-extra` A1x 7 页 2,907 帧）、`b484d9e`（`feat/i6-fonts-ui-assets`）、`9061d24`（A1 资产）。
- 审校实跑日志与产物：`E:/rust/review-v010b/logs/{branch-clippy-ws,branch-test-wbapp,branch-test-ws,branch-clippy-bevy,branch-build-wbapp,branch-build-bevy,headless1,headless2,bevy-run,mergemain-test-wbapp,mergemain-clippy-wbapp,i5fix-test-wbapp,main2-test-wbapp,main2-deps,main2-clippy}.log`、`summary*.txt`；复跑截图 `E:/rust/review-v010b/{hl1,hl2,bevy_shots}`；旧截图 `E:/rust/review-v010b/old/`；放大裁片 `crop05.png`/`cropmid.png`；探针 PNG 向量 `E:/rust/review-v010b/probe_png/`；A1x 解包 `E:/rust/review-v010b/a1x/assets/art`；`CARGO_TARGET_DIR=E:\rust\target-review-v010b` 保留缓存，临时 target（`-merge`/`-i5fix`/`-main2`）与临时 detached worktree（`E:/rust/review-v010b/wt-merge-{main,i5fix,main2}`）已清理。
- 审校未修改 `game` 仓库任何跟踪文件、未合并/推送/建分支；分支 worktree `git status --porcelain` 为空；`git worktree list` 无残留审校 worktree。

---

## 6. 修复复验（`fix/v0-10b` @ `99c987f`，worktree `game-worktrees/v0-10b-assets-bind`，2026-12-18）

> 修复子任务 `v0-10b-fix`；分支 `feat/v0-10b-assets-bind` 提交链：`d9d2666`（merge main）→ `360bbb5`（merge `feat/i6-real-assets-a1-extra`）→ **`99c987f`**（修复/P1/P2/截图/报告）。未 push、未 merge main。

| 审校项 | 处理结果 | 复验证据 |
|---|---|---|
| **P0-1** F5 highwater/save（继承） | **闭合（merge main）**：`session/mod.rs` 自动合并保留 main 的 `meta.highwater[0] = max entity id`；`save_roundtrip` 集成测试通过 | `cargo test -p wb_app --locked` → 57 lib + **1 集成（save_roundtrip）passed**；`session::t0_save_highwater_and_restore_hash_roundtrip` ok |
| **P1-1** deps gate（继承） | **闭合（merge main D44）** | `bash scripts/check_deps_gate.sh` → PASS（13 active + wb_script 保留；R0 v0.3 合规） |
| **P1-2①** 无资产 HUD 窄按钮空白 | **修复**：`DrawOp::Icon` 增 `fallback: Option<String>`；`button_icon` 窄按钮传 label（暂停 `||`、缩放 `-`/`+`），宽按钮 `None`；`bake_ui_frame_with` 无资产/缺图标时在图标框内居中画 fallback 文本 | `screens::t0_menu_and_hud_emit_real_asset_icon_ops` 断言 3 个 fallback 值且宽按钮无 fallback；`raster::t0_cpu_ui_icons_and_font_use_real_art_when_present` 断言无资产 fallback 有像素、有资产画图标 |
| **P1-2②** FirstAtlas 回退群系序 | **修复**：`generate_first_atlas` 经 `WW_TO_ASSET_BIOME` 取基色/纹理风格（帧索引仍内容序）；`FirstAtlas::decor` 水体 16..=24 不装饰（含 tree>0）、陆地 0..=15/25 才出装饰 | 新增 `atlas::t0_first_atlas_fallback_colors_follow_content_order_biomes` 通过（生境色距 + 水陆装饰） |
| **P1-3** A1x 不适配 | **修复（已合入 `feat/i6-real-assets-a1-extra @ 2168c9c`，零冲突）**：7 页 / **2,907 帧** / **131 物种** / 5 人形（69 帧/物种、e/n/s；主表仅收 e 向）/ 135 `art_icon_*` 32² + 45 `art_icon16_*` 16²；`art_icon16_*` → `icon_*` 别名、`art_icon_*` 保留 + `icon32_*`、旧 A1 `icon_*` 兼容；`EntityAnim` 增 `Work`/`Fight`（`ALL`=6）；人形 walk6 100ms footstep@0,3、work impact@1、fight hit@1；Person 实体用真实 `person` 物种 idle 首帧（16×24 锚点 (8,22)），缺失回退 `icon_spawn_person` 再回退草甸瓦片，**移除 `unwrap_or(0)` 深海帧回退**；`meta.validate()` + 版本读 `manifest.json`（`art-v0.2.0-a1x`） | `assets::t0_artbank_loads_pages_atlas_and_palette`（7 页/2,907 帧/图标别名 16² 与 32²/UV O(1) 全帧一致）；`t0_species_animation_mapping_10fps_and_fallback`（131 物种/人形计数/e 向过滤/walk6/work/fight）；`t0_entity_binding_person_uses_real_icon_fallback`（`person_idle_e_00`、16×24、锚点 (8,22)；物种+图标清空→草甸瓦片≠帧 0）；`scene::t0_world_scene_real_art_...` |
| **P1-4** V0-10 未闭合项 | **保持 open（已在报告 §0.1.7 列出）**：实体按状态动画/朝向、dual-grid 角块、FX 粒子/选中环/悬停/拾取、四时段 tint、中文字体、水体降重复/缩略图打磨 | 报告 §0.1.7；无假称完成 |
| **P2-1** 报告数字 | **修订**：报告新增 §0.1（合并/A1x/修复/新截图指标/最终门禁）；workspace=1,907 passed/0 failed/15 ignored（64 result 行）、wb_app=57 lib+1 集成、合并页 1024×4608=18.0 MiB、load 耗时口径更正、metrics 路径 `/` 相对 | `docs/V0_10B_REAL_ASSETS_BIND_REPORT.md` §0.1；`tests/screenshots/v0_10_metrics.json` / `v0_first_screen_metrics.json` |
| **P2-2** PNG 尺寸 panic + 覆盖缺口 | **修复**：`decode_png_rgba` 增 `MAX_PNG_SIDE=16384`、`MAX_PNG_PIXELS=4096²` 与 `checked_mul`（stride/raw_len/rgba_len）；`inflate_zlib` 预分配上限 1 MiB；新增单测覆盖 filter 1–4、fixed Huffman、huge 0xFFFFFFFF²/超边/超预算均 `Err` | `assets::t0_png_decode_filters_1_to_4_stored_and_fixed_huffman` 通过 |
| **P2-3** `draw_text_atlas` 文档失实 | **修复**：文档改为“未覆盖字符仅推进不绘制、无 5×7 内回退（无资产走 `draw_text`）”，删除死 `let _ = glyph(ch)` | `ui/font.rs` |
| **P2-4** UV 线性扫描 | **修复**：`ArtBank::load` 建 `uv_map`（f32 位模式→帧索引，跳过 ≤1 px）；`WorldArt::frame_for_uv`（默认线性、ArtBank O(1)）；Bevy `update_world_sprites` 改走 `art.frame_for_uv` | `t0_artbank_loads...` 2,907 帧逐一 `frame_for_uv == Some(i)`；`scene` 测试 O(1)==线性 |
| **P2-5** validate/版本/缩略图缓存 | **修复**：`meta.validate()`；版本读 manifest；`WorldData::art_thumb_sig=(is_real,w,frames)` 变化即重建 | `assets.rs`、`session/mod.rs` |
| **P2-6** 画面打磨 | **部分（A1x 新地形/图标/人形）+ 余项 open**：水变体重复/角块/远景缩略图/四时段/动画仍未接 | 重录截图目检；报告 §0.1.7 |
| **P2-7** 继承 first-screen P2 | **闭合（merge main）**：重录截图确认 `LAND 58%`、`STEP 9/17 CLIMATE`、`DET`、1024 Watershed 默认、1/2/5/10 档、`Box<dyn UiBackend>` | `tests/screenshots/02_new_world.png`、`03_loading.png`、`04_world_hud_z1.png` |
| **P2-8** 两套截图重复 | **闭合**：`01..10` 重录为默认 **1024 Watershed**（10 张），`v0_10_*` 固定 **512 Continent**（9 张）；仅菜单/新世界/加载 3 张静态画面字节相同属预期 | 见下表 |
| **P2-9** 字体/图标双源 | **保持 open**（报告 §0.1.7 第 5 条）：`art` font deprecated，待接 `assets/fonts` Fusion Pixel + `assets/ui` `ui_icon_*` | 无假称完成 |
| **P2-10** 小项 | 宽按钮图标+文字偏移 `+8.0→+6.0`；`Icon` 退化由 fallback 承接；`ART_VERSION` 从 manifest 读；`assets.rs` 拆分/测试 `bank()` 路径依赖仍为 open 小项 | `screens/mod.rs`、`assets.rs` |

**合并 main 冲突处理复核（4 文件 6 hunk + 10 图 + metrics）**：`app_shell.rs` 保留 main audio imports + `WorldArt`；`headless.rs` 保留 main `run_headless_with(cfg, &mut dyn UiBackend)`（P1-7）并 `run_headless` 用 `CpuUiBackend::with_art(real_art())`；`main.rs` 合 `real_art` + `display_path` 与 `Box::new(CpuUiBackend::with_art(real_art()))`；`screens/mod.rs` 保留 main 5 档速度条 + `let x=150.0` + `button_icon` 缩放；测试 `hits 7→8`、注释 `1X/2X/5X/10X`。冲突截图先取 main 版后在合并二进制上全部重录。

**截图重录（Bevy 实窗口 1280×720，debug opt-level 1）**：
- `v0_10_*` 9 张（`--seed 3271 --size 512 --style continent --ticks 30 --shot-set v0_10`）：25,618 / 30,290 / 21,926 / 295,026 / 104,775 / 939,561 / 43,345 / 199,576 / 295,356 B；`state_hash=8abaed73058fdcc3`、`content_hash=3a3ee360…cfb0f6`、`instances=986`、`DC=3`、`pop=48`、`frames=238`、`avg_frame_ms=7.205`、`fps=138.79`；metrics 含 `ai_actors=48`/`story_events=0`/`ai_decisions=2400`。
- `01..10` 10 张（`--seed 3271 --ticks 30` 默认 1024 Watershed）：25,618 / 30,428 / 22,068 / 300,256 / 1,004,726 / 35,485 / 397,289 / 104,990 / 299,769 / 300,308 B；`state_hash=5a6c05abd99a5cb2`、`content_hash=30067415…b02f8ea4`、`instances=992`、`gen_ms=1358.6`、`load_ms=1361.4`、`tick_avg=0.0279`/`max=0.1381`、`frames=255`、`avg_frame_ms=10.817`、`fps=92.44`。
- headless CPU 同参（`--headless … --shot-set v0_10`）双跑：9 张 1280×720 逐字节一致，`state_hash=8abaed73058fdcc3` 与 Bevy 相同、`instances=986`；目检 CPU 光栅与 Bevy 同画面（`person` 16×24 多色人形/NEW 图标/HUD 图标）。

**最终门禁（`CARGO_TARGET_DIR=E:\rust\target-v010b`，`--locked`）**：
- `cargo fmt --all -- --check`：PASS
- `cargo clippy --workspace --all-targets --locked -- -D warnings`：PASS
- `cargo clippy -p wb_app --features bevy_view --all-targets --locked -- -D warnings`：PASS
- `cargo test -p wb_app --no-default-features --locked`：57 lib + 1 集成 passed / 0 failed
- `cargo test -p wb_app --locked`（默认 `bevy_view`）：57 lib + 1 集成 passed / 0 failed
- `cargo test --workspace --locked`：**1,907 passed / 0 failed / 15 ignored**（64 条 `test result`，含 doc-tests）
- `cargo test -p wb_app --features bevy_view --test screenshot_regression --locked -- --ignored`：1 passed（310,036 B、`state_hash=7a8639dade6c9e48`）
- `bash scripts/check_deps_gate.sh`：PASS
- 日志：`E:/rust/fix-v010b-logs/{clippy_ws2,test_wbapp,test_ws,bevy_v010,bevy_v010_2,bevy_first,bevy_first_2,hl1,hl2}.log`

**结论**：审校 P0×1、P1×3（P1-1/2/3）与 P2×8（P2-1/2/3/4/5/7/8/10）已闭合；P1-4（V0-10 闭合项）与 P2-6/P2-9 及 P2-10 残余小项按 follow-up 保留并诚实披露。**可合并**（`feat/v0-10b-assets-bind @ 99c987f`；需主进程评审后合并至 main 并按流程推送）。
