# I5 `wb_render` + `wb_app` 实现审校报告（task `i5-wbrender`，commit `fb3d3e9`）

> 审校对象：worktree `E:/新worldbox项目调查/game-worktrees/i5-wbrender`，分支 `feat/i5-wbrender`，commit `fb3d3e9`（父 `9d94a75`；**`main` 审校时为 `1736fc8`（merge I4 wb_save），任务书写的是旧的 `a7c7d46`**）。`git diff --stat 9d94a75..fb3d3e9`：27 文件 / +13,353 −22 —— `crates/wb_render/**`（12 模块 + 4 WGSL + `examples/bench_render.rs` + `results/run{1,2,3}.txt`）、`crates/wb_app/{Cargo.toml, src/lib.rs, src/main.rs}`、`Cargo.lock`、`docs/I5_WBRENDER_REPORT.md`、`tests/screenshots/i5_wbrender.png`；未改根 `Cargo.toml`、`.github/`、其他 crate。
> 权威依据：`CONTRACTS-R0.md` v0.3.1 §3.1（`C-03/CRATE-08/09`、`C-03/BEVY-01`）、§4.5（`C-04/RENDER-01..06`）、`SHARED_CONTEXT.md` §13 M-10；蓝图 `10-渲染与像素美术.md`（§3、§4、§5、§6、§7.4、§9.5）、`11-UI与图标设计规范.md`（§1.5/§2.1–§2.6/§6.1–§6.2）、`25-美术素材规格与像素动画管线.md`（§5）；`game/docs/{DEV_STANDARDS,TOOLCHAIN_DECISIONS}.md`；对照 `prototype/render-demo/`（`src/ext.rs`、`results/summary_table.md`、`render-ext-zoom_run1.json`）。
> 审校方式：只读审查全部源码/测试/报告/结果；在 worktree 内实跑 fmt / clippy / test（`CARGO_TARGET_DIR=E:\rust\target-review-wbrender`，不写 C 盘）；实跑预编译 Bevy 二进制复现截图到 `E:/rust/tmp-review-i5/` 并比对 SHA-256（临时目录已删除）；实跑当前 main CI 等价的 `cargo tree` 门禁；`git merge-tree`（纯读）比对当前 main。未修改游戏仓库任何文件，未做 git 写操作，未访问 `repos/`。
> 环境：rustc 1.100.1；`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-review-wbrender`。

---

## 0. 结论与评分

**结论：有条件通过（Conditional Pass）｜总评 8.3 / 10｜P0×0、P1×2、P2×14。**

主干质量高、范围克制、诚实度总体好：`wb_render` 12 模块覆盖 M-10 连续缩放/锚点保持/像素完美/非整数切换/全图↔近景、32×32 分块可见性、48 B 实例布局（编译期断言 `size_of==48`，与原型 `ext.rs::WbInstance` 逐字段一致）、稳定 4 趟 16-bit 基数排序与 `BatchPlan`、四时段昼夜色表（与 10 §5.3 完全一致）、64 色板逐项对照 10 §7.4 **0 差异**（P60=`#ff3b30`，P22 不撞色；UI 9 令牌与 11 §6.1 一致）、动画帧表/事件帧/距离步态/AnimLod 与 25 §5.2 对齐、UI 1440×900 布局/缩放/预算常量与 11 §2/§6 对齐、4 份 WGSL 文本常量；`wb_app` 纯逻辑层 + 默认关闭的 `bevy_view` feature（`bevy = "=0.20.1"` 仅出现在 `wb_app`），89+5+1 测试全过；截图**实跑复现**：1280×720、991 实例（900 瓦片+91 实体）、2 draw calls、过绘 1.051×、30 唯一色，SHA-256 与提交物逐字节一致；基准 3 次中位数与 `run1..3.txt` 逐项核对一致、量级合理。

**2 条 P1**：

1. **P1-1 四季色偏表与 10 §5.6 不一致且报告未登记**：`crates/wb_render/src/lighting.rs:70-100` 的 `SeasonTint::for_season` 为 Spring `[0.95,1.05,0.90]`/0.25、Summer `[1.05,1.00,0.86]`/0.20、Autumn `[1.10,0.90,0.66]`/0.35、Winter `[0.86,0.95,1.10]`/0.35；蓝图 10 §5.6 表为 春 `#7fd88a` soft-light 0.12 / 夏 `#ffe08a` 0.08 / 秋 `#e8a05a` multiply 0.14 / 冬 `#a8c8e8` multiply 0.18（且代码未建模混合模式）。报告 §6.1（`docs/I5_WBRENDER_REPORT.md:157`）与 §10 差异清单（`docs/I5_WBRENDER_REPORT.md:266-276`）均未列出此偏差。需按 10 §5.6 改表（或主进程裁决改文档并登记差异）。
2. **P1-2 第三方依赖治理不合 `DEV_STANDARDS.md` §2.4 流程（主进程需同步）**：`crates/wb_app/Cargo.toml:19` 把 `bevy = "=0.20.1"` 直接写在成员 crate，而 `docs/DEV_STANDARDS.md:68,77` 要求“首次引入时版本集中写在根 `Cargo.toml` 的 `[workspace.dependencies]`，成员用 `foo.workspace = true`”，并同步更新 `ci.yml` 白名单与 `docs/TOOLCHAIN_COMPLIANCE_REPORT.md`（本分支均未改）。另报告 Open-1（`docs/I5_WBRENDER_REPORT.md:57-60,331`）称 CI `deps` job “会 FAIL”**已过时**：当前 main `1736fc8` 的 `ci.yml` 改为 `cargo tree -e normal/-e all` 白名单，因 `bevy` 为可选依赖且 `bevy_view` 默认关闭，**实测默认工作区依赖树为 0 个第三方包，deps 门禁通过**（详见 §2 与 §5）。

| 维度 | 评分 | 简评 |
|---|---:|---|
| 1. `wb_render` 与 10/11/25 章 + M-10 对齐 | 8.4 | 相机/缩放/阶梯、可见块、48B 布局、排序/合批、调色板、动画、UI、四时段光照均对上；SeasonTint 偏差（P1-1）；`build_chunk_mesh` 忽略 `art`、tile.wgsl 细节采样占位（P2-1）；Low 档阴影、SortKey 序、若干边界 P2。 |
| 2. `wb_app` 依赖边界 / 截图可复现 / 诚实性 | 8.7 | bevy 仅在 wb_app 且 feature 默认关；`forbid(unsafe_code)` 干净；截图实跑逐字节复现；`--help` 退出码、`build_scene` 每帧重生成图集、无 `bevy_view` CI 覆盖、依赖治理流程（P1-2）等为 P2/待主进程。 |
| 3. 测试（89+5+1）与基准 | 8.8 | 断言具体（数值/边界/对拍/确定性/零分配容量）；3 次中位与报告逐项吻合；与原型差距（64-bit 4 趟 vs 32-bit 2 趟；构建含裁剪+过绘）解释合理。 |
| 4. 报告诚实性与范围 | 8.3 | 占位/未接入项基本披露；Open-1 过时、SeasonTint 偏差与 tile 网格占位未列；未越界改其他 crate（仅 27 文件）。 |
| 5. 可合并性 | 8.8 | 与当前 main `1736fc8` 仅 `Cargo.lock` 一处冲突（1 行）；合并后默认 CI 不受 Bevy 影响；需主进程处理依赖治理与（可选）bevy_view 独立 job。 |
| **总评** | **8.3 / 10** | 可合并；建议先修 P1-1，主进程同步 P1-2 后合并。 |

---

## 1. 独立复核结果（实跑）

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | 通过（exit 0） |
| `cargo clippy --workspace --all-targets --offline -- -D warnings` | 通过（13 crate 全量，exit 0；增量 5.05 s，默认 feature 不编译 Bevy） |
| `cargo test --workspace --offline` | 通过（exit 0，含 doctest） |
| `cargo test -p wb_render -p wb_app --locked --offline` | **wb_render 89 passed + 1 doctest；wb_app 5 passed**（与报告 §8 一致） |
| unsafe 文本扫描（main CI 等价 grep） | 0 命中（`wb_render`/`wb_app` 非属性非注释无 `unsafe`） |
| `cargo tree --locked --offline --workspace -e normal` / `-e all`（默认 feature） | 仅 13 个 workspace crate，**0 第三方包**（bevy 为 optional，未激活） |
| `cargo tree -p wb_app -e normal --depth 1` | `wb_api`、`wb_core`、`wb_render` |
| 实跑预编译 `E:/rust/target-wbrender/debug/wb_app.exe --screenshot E:/rust/tmp-review-i5/shot.png` | exit 0；日志 `spawned=991 instances (ground_batches=1 entity_batches=1 draw_calls=2 overdraw_x=1.051) visible_chunks=4`；PNG **1280×720 RGB 8-bit，361,610 B**，30 唯一色，SHA-256 `38e4545b…eda62dfd` 与 `tests/screenshots/i5_wbrender.png` **完全一致** |
| 基准 3 次中位复核（`results/run1..3.txt`） | `camera_world_to_rt` 12.4 µs；`visible_chunks_1024_fit/2048_fit` 1.7/4.7 µs；`chunk_mesh_build` 107.2/109.0 µs；`instances_build_sort_plan_20k` 866.9 µs、50k 2193.1 µs —— 与报告 §9 逐项吻合（均为三次中位） |
| `git merge-tree 9d94a75 1736fc8 fb3d3e9` | 仅 `Cargo.lock` 一处 `changed in both`，其余无冲突 |

---

## 2. 检查项逐条结论

### 检查项 1：`crates/wb_render/**`（12 模块）与 10/11/25 章 + M-10

**结论：PARTIAL**（主干 PASS；P1-1、P2-1～P2-6、P2-9～P2-11）

| 子项 | 证据 | 结果 |
|---|---|---|
| 12 模块齐全（anim/atlas/camera/instance/layer/lighting/palette/quality/shaders/tiles/ui/vec） | `crates/wb_render/src/lib.rs:59-72`；各行数合计 ~6,800 | PASS |
| M-10 连续缩放、锚点保持、像素完美、非整数切换、近景↔全图 | `camera.rs:37-46`（`ZOOM_MIN=0.005`、`ZOOM_MAX=8.0`、`PIXEL_PERFECT_MAX_ZOOM=3.0`、`ZOOM_LADDER=[0.125,0.25,0.5,1.0,2.0,3.0]` ↔ 2/4/8/16/32/48 px/格）；`camera.rs:288-420`（`rt_scale=max(1,floor(min))`、letterbox、`effective_center` 吸附 1/zoom、`zoom_around` 锚点保持、`fit_zoom` 取 max 覆盖全图、`clamp_center`、`SmoothZoom` `alpha=1-exp(-18dt)`）；`fit_zoom(4096²)=0.00977>ZOOM_MIN`（符合报告 §3.1 的 ≈0.0098） | PASS（文档笔误 P2-6） |
| 非整数倍采样切换 | `camera.rs:294-310`：默认 `PixelPolicy::PixelPerfect` 恒 `Nearest`；`AllowLinearAboveThreshold` 仅 `zoom>3.0` 且非整数倍切 `Linear`，整数倍回 `Nearest`；测试 `camera.rs:816-834` | PASS |
| 分块瓦片可见性 | `tiles.rs:33-42`（CHUNK=32、CHUNK_PX=512）、`tiles.rs:258-300`（候选范围裁剪+块 AABB 相交，行主序）；测试与暴力对拍 `tiles.rs:814-848`（含 1024² 全图、z0.25/z0.5/z2.0/余量/4096² 级 0.02197） | PASS（零块网格下溢 P2-5） |
| 地形网格 24 B `TerrainVertex` / 33×33 顶点 / AO / 水面子索引 | `tiles.rs:413-453`（24 B + 偏移断言）、`tiles.rs:436-535`（顶点色=四邻格基色平均×AO，`ao=1-0.18n`（≥10 dm），地面跳过 `water>20`，水面共享顶点子索引）；测试 `tiles.rs:869-951` | PASS（`art` 参数未使用 P2-1） |
| dual-grid/blob 掩码 | `tiles.rs:545-616`；`rotate_blob_90=rotate_left(2)` 修正蓝图“×4 mod 256”丢位，报告 §10-3 已披露；测试 `tiles.rs:953-1010`（含 256 掩码 4 次回原值） | PASS |
| 渲染 LOD 三档 + 滞回 + 参数表 + 不进逻辑 | `tiles.rs:50-235`（远<4/中4–16/近≥16；滞回 4.0/3.2、16.0/12.8；批次 2/12+8/64+24；`set()` 显式档）；`tiles.rs:1013-1065` 测试不振荡；不改模拟 LOD | PASS |
| 远景聚合 + 缩略图 | `tiles.rs:618-785`（4×4 格 `AggCell`、成员 `PermId` 升序、`build_aggregates_excluding(selected)` 选中者不聚合、`bake_thumbnail` 每 2×2 格主导生境+高度明暗）；测试 `tiles.rs:1067-1122` | PASS |
| 48 B `WbInstance` 布局（`size_of==48`） | `instance.rs:80-117`（`#[repr(C)]`，`size_of==48` 与 8 个偏移编译期断言）；与 `prototype/render-demo/src/ext.rs:43-60` 逐字段/偏移/标志位一致（bit0 flip_x / bit1 sway / bit2 emissive） | PASS |
| 排序键、稳定 16-bit 基数排序、`InstanceBuilder`、`BatchPlan` | `instance.rs:140-310`（`SortKey`、64-bit 打包 `layer:4|y_q:20|sub:4|page:16|tie:20`、4 趟 16-bit LSD 计数排序、`counts[65536]`+`scratch` 复用）；`instance.rs:417-549`（裁剪→`snap_world_px`→48B→过绘交集；`finish` 排序+合批≤4096/实体≤8/地面≤128/过绘 2.5×/10×）；测试 15 项（对拍稳定参考、同键保序、高 16 位、拆批、分页、过绘裁剪、容量零分配、两次构建逐字节同） | PASS（Ord 与打包序不一致 P2-3；`as u16` 截断 P2-4） |
| 光照参数 / WGSL 源 | 四时段表 `lighting.rs:147-242` 与 10 §5.3 逐项一致（`#6a5a7a/#ffb880/20°/2.75×`、`#ffffff/#fff2d0/59°/0.60×`、`#8a5a6a/#ff9a5a/17°/3.27×`、`#2a3a6a/#8fa8d8/68°/0.40×/0.25`；`shadow_len=1/tan`）；`LightingUniforms` 144 B（`lighting.rs:384-409`）与 `lighting.wgsl:11-21` 9×vec4 对齐；`PointLight` 32 B 与 `lighting.wgsl:23-29` 对齐；`select_lights` 确定性截断；`flash_for` 100 ms 线性；WGSL 4 文件字段/入口/属性与 Rust 布局对应（`sprite.wgsl` 6 location、`tile.wgsl` 4 location、UBO、Bayer 同序） | PASS（四时段/布局）；**FAIL → P1-1（SeasonTint 四季值/混合模式与 10 §5.6 不符且未登记）**；P2-2 Low 档阴影；P2-10 day_night_tint 与 ambient 重复；P2-11 WGSL 无编译/解析校验、tile 细节采样占位 |
| 调色板 P60=`#ff3b30` 等 | `palette.rs:14-100`：程序化对照蓝图 10 §7.4 64 项 **0 差异**、两两唯一；`P60_INDEX=59`、`P60_RGB=[0xff,0x3b,0x30]`；`UI_TOKENS` 与 11 §6.1 9 令牌逐项一致且不与世界色重合；`BAYER_4X4` 0..15；`flash_for`；测试 `palette.rs:243-288` | PASS |
| 动画契约 | `anim.rs:38-140`（14 状态 + `tag/from_tag`；9 事件含 25 §5.2 缺口补的 `Death`）；`anim.rs:177-335`（`validate` 规则：帧数 1..=16、时长 40–300、事件帧越界、fight 唯一 hit、walk/run 2 footstep、work_* impact、hurt、dead 末帧 corpse、spawn/emerge emerge）；`frame_at` 按累计毫秒、循环/非循环；`AnimPlayer` 事件一次触发/回绕；`Gait` 整数 mm/静止冻结/朝向缓存；`AnimLod` ≥10×/≥50×、显示钟封顶 4×；`default_frames/default_clip` T0/T1/T2 与 25 §5.2 表一致（walk 8/6/4、fight 5/4/3 命中帧 2/1、hurt 2/2/1、dead 3/2/1 等），全部过 `validate()`；测试 15 项 | PASS（T0 idle=4 未出人形 6 帧、run stride 辅助未提供 P2-9） |
| UI 布局契约 | `ui.rs:16-52`（预算/栅格/命中目标/`MIN_BODY_TEXT_PX`/ASCII 8×8、CJK 16×16 占位）；`ui.rs:238-319`（1440×900：顶 40、左 160、右 360、底 56、小地图 200、提示条高 28 最大宽 420、`UiScale=clamp(min(w/1440,h/900),0.75,1.25)`）；`ui.rs:336-398`（`measure_text` 多行累加）；`UiInstance` 40 B 断言；测试 6 项（含 1440×900 不重叠） | PASS（六视口响应式未实现，报告 Open-6 已声明） |
| 质量档位/图集预算 | `quality.rs:65-200`（High/Medium/Low/Minimal 参数与 10 §4.5/§9.5 表一致：4096²/2048²+1024²/1024²/1024²×2、128/32/8/0 点光、2048/512/128/64 粒子、16 步/8 步/关、预算 128/64/16/8 MiB）；`atlas.rs:150-200`（52/108 MiB 核算） | PASS |

### 检查项 2：`crates/wb_app/**`、Bevy 依赖边界、截图、无头边界、unsafe、CI

**结论：PASS（主干）+ PARTIAL（依赖治理流程 P1-2；若干 P2）**

| 子项 | 证据 | 结果 |
|---|---|---|
| Bevy 0.20.1 仅限 `wb_app`、精确锁 `=0.20.1` | `crates/wb_app/Cargo.toml:19-34`（`bevy = { version = "=0.20.1", default-features = false, optional = true, features = ["bevy_asset","bevy_winit","bevy_window","bevy_camera","bevy_render","bevy_core_pipeline","bevy_sprite","bevy_sprite_render","bevy_image","bevy_color","bevy_log","bevy_state","png","multi_threaded","std"] }`）；未启 `audio`/`dev`/`file_watcher`/`bevy_dev_tools`；`crates/*/Cargo.toml` 仅 wb_app 出现 bevy；`crates/wb_render/Cargo.toml` 仍仅 `wb_core`/`wb_api`；`Cargo.lock` 含 bevy 0.20.1（共 412 个 package ≈399 第三方） | PASS |
| 特性门控 `bevy_view` 默认关 | `crates/wb_app/Cargo.toml:38-40`（`default = []`、`bevy_view = ["dep:bevy"]`）；`src/main.rs:16-32`（无 feature 时打印提示并跑 smoke）；`Cargo.lock` 与 manifest 一致（`--locked` 测试通过） | PASS |
| `--screenshot` 复现（1280×720、991 实例、2 draw calls） | 实跑 `wb_app.exe --screenshot <tmp>` exit 0；`spawned=991 instances (ground_batches=1 entity_batches=1 draw_calls=2 overdraw_x=1.051) visible_chunks=4`；PNG 1280×720 RGB 361,610 B / 30 色；SHA-256 与提交的 `tests/screenshots/i5_wbrender.png` 逐字节相同；代码 `src/main.rs:91-201`（`Camera2d + Msaa::Off + Orthographic scale=0.5` 640×360 虚拟画布 2× 最近邻、`scale_factor_override(1.0)`、AutoVsync、`Screenshot`+`save_to_disk`、600 帧超时、`--frames` 默认 60） | PASS（无自动化回归测试 P2-12） |
| 纯逻辑层/无头边界 | `src/lib.rs:101-174`（CLI 解析：`--screenshot/--frames/--width/--height/--zoom/--seed/--smoke`，未知/缺值/非法值返回 `Err` 且 exit 2）；`src/lib.rs:196-329`（`DemoWorld` 实现 `wb_api::WorldView`，不依赖 `wb_world`，确定性）；`src/lib.rs:358-465`（程序化 512² 图集，26 基瓦+占位+8 实体，颜色取 64 色板）；`src/lib.rs:469-565`（`build_scene` 复用可见块/48B 实例/排序/合批/光照/网格）；`src/lib.rs:568-594`（`run_smoke`）；`--smoke` 不启窗口 | PASS（`--help` exit 2 且 `--screenshot` 无 feature 时 exit 0 不产图：P2-7/P2-13；`build_scene` 每调用重生成图集 P2-8） |
| `#![forbid(unsafe_code)]` 与边界诚实 | `crates/wb_render/src/lib.rs:55`、`crates/wb_app/src/lib.rs:45`、`crates/wb_app/src/main.rs:4`；workspace lints `unsafe_code="forbid"`；unsafe 文本扫描 0 命中 | PASS |
| CI deps 白名单（`Cargo.lock` 含 Bevy） | 当前 main（`1736fc8`）`ci.yml` 的 deps job 用 `cargo tree --locked --offline --workspace -e normal/-e all` 白名单，不是锁文件全量包名；因 `bevy` 为 optional 且默认 feature 未启用，**实跑 normal/all 均为 0 第三方，wb_app depth1 仅 wb_api/wb_core/wb_render → deps 门禁通过**。报告 Open-1 的“会 FAIL”基于旧的 9d94a75 版 ci.yml，已过时。若未来 CI 加 `--features bevy_view` / `--all-features` 的 job，则需：把 ~399 个传递包名加入 normal 白名单（或该 job 跳过 deps 门禁）、`[workspace.dependencies]` 写 `bevy = "=0.20.1"`、成员 `bevy = { workspace = true, optional = true, default-features = false, features = [...] }`、更新 `docs/TOOLCHAIN_COMPLIANCE_REPORT.md` | PASS（默认 CI）/ **PARTIAL → P1-2（流程与独立 job 建议）** |

### 检查项 3：测试（89+5+1 doctest）质量与基准复核

**结论：PASS**

| 子项 | 证据 | 结果 |
|---|---|---|
| 测试数 | `wb_render` 89 = camera 15 + tiles 13 + anim 15 + lighting 10 + instance 15 + ui 6 + palette 5 + quality 3 + atlas 2 + layer 2 + shaders 2 + vec 1；`wb_app` 5；`wb_render` doctest 1；实跑 `89 passed`、`5 passed`、`1 passed` | PASS |
| 质量 | 断言具体、含数值表逐项核对（四时段影长/色值、调色板 64、UI 布局、动画帧时长）、与参考实现对拍（可见块 vs 暴力、基数排序 vs 稳定 `sort_by_key`）、稳定性/同键保序、容量复用零分配、两次构建逐字节一致、边界（空/单元素/负 y 钳制/越界格/水面子索引/深水跳格/AO 角点）；无空壳/仅 `assert!(true)` 类测试 | PASS |
| 测试缺口 | 无 bevy_view 路径（`main.rs` 未测试）、无截图回归自动化、无 `visible_chunks` 空网格/`push` RT 超大回调边界、无 WGSL 解析测试 | PARTIAL（P2-5/P2-11/P2-12） |
| 基准与报告一致性 | `result/run1..3.txt` 三次中位复核：`camera_world_to_rt` 12.4 µs、`screen_to_world_roundtrip` 19.6 µs、`zoom_around` 181.8 µs、`visible_chunks_1024_fit` 1.7 µs、`2048_fit` 4.7 µs、`chunk_mesh_build_1024/2048` 107.2/109.0 µs、`instances_build_20k` 414.2 µs、`sort_20k` 412.0 µs、`build_sort_plan_20k` 866.9 µs（5 draw calls，过绘 2.08×）、`build_sort_plan_50k` 2193.1 µs（13 draw calls，过绘 5.21×） | PASS（全部为真实三次中位） |
| 基准合理性 vs 原型 `render-demo` | 原型 20k：排序 16-bit 2 趟 0.103 ms、构建 48B 0.179 ms、串行 P50 0.741/P95 0.933 ms；本实现 64-bit 4 趟排序 0.412 ms（≈4×：趟数×2 + 每趟 65536 计数清零）、构建 0.414 ms（额外视锥裁剪+过绘 RT 交集+键打包），合计 0.87 ms 同为亚毫秒量级、<16.6 ms 帧预算；报告 §9 已解释取舍，量级合理；`visible_chunks` 1024 块 1.7 µs（≈1.7 ns/块）、相机 10k 次 12.4 µs（≈1.2 ns/次）均合理 | PASS |
| 基准口径 | 手写 `Instant`、release（`opt-level=3, lto=thin, codegen-units=1`）、视图层 release 不启 `overflow-checks`（根 Cargo.toml `[profile.release.package.*]` 仅内核 crate）；本机进程内微基准，不含 GPU 提交/呈现，报告已标 `[实测·开发机]`、未冒领 EV 号 | PASS |

### 检查项 4：报告诚实性、越界改动

**结论：PARTIAL（主体诚实；4 处需修正/补登）**

- **范围**：`git diff --name-only 9d94a75 fb3d3e9` 仅 27 文件：`crates/wb_render/**`、`crates/wb_app/{Cargo.toml,src/lib.rs,src/main.rs}`、`Cargo.lock`、`docs/I5_WBRENDER_REPORT.md`、`tests/screenshots/i5_wbrender.png`。未改根 `Cargo.toml`、`.github/`、`wb_core/wb_api/wb_world/...`、`wb_render/Cargo.toml`。**无越界改动。**
- **诚实项（PASS）**：报告 §10 披露 `wb_render` 不依赖 `wb_world`（经 `wb_api::WorldView`）、`SortKey` 层优先、`blob` 旋转修正、`fit_zoom` 取 max、昼夜关键帧插值、补 `Death`、`bevy_view` 默认关、远景跳过逐格瓦片、占位色表；§11 披露 Bevy 编译参数/耗时、截图实测、SPAWN 数量、未接自研 wgpu 管线（Open-3）、占位图集/字体（Open-2）、未接 `wb_sim`（Open-5）、窗口输入（Open-6）、截图路径/命令；基准为真实三次中位。
- **不实/遗漏项（P2）**：
  1. Open-1（`docs/I5_WBRENDER_REPORT.md:57-60,331`）称 CI deps job 会 FAIL —— 对当前 main 的 tree 型门禁不成立（默认 feature 下 0 第三方、门禁通过）；真正需要主进程做的是 DEV_STANDARDS §2.4 流程（根 `[workspace.dependencies]`、`TOOLCHAIN_COMPLIANCE_REPORT.md`、可选 bevy_view job）。
  2. SeasonTint 四季色偏值与 10 §5.6 不一致且未列入 §10 差异（→ P1-1）。
  3. `build_chunk_mesh` 的 `art: &TerrainArt` 未使用（`tiles.rs:511 let _ = art;`），`TerrainVertex.uv` 为世界格坐标而非图集 UV，`shaders/tile.wgsl:50-51,65-66` 用 `fract(uv) * 1/64` 采样 terrain 图集左上 1/64 区域 —— 生境图块选择尚未接线，报告 §4/§6.5 未列为占位（→ P2-1）。
  4. 小口径：`~280 crate`（§11）与 lock 中 412 包/≈399 第三方略有出入（无害）。

### 检查项 5：可合并性（基于 `9d94a75`，当前 main `1736fc8`）

**结论：PASS**

- **基线变化**：任务书写的 main `a7c7d46` 已前进到 `1736fc8`（merge I4 `wb_save`，含 `wb_core/wb_api/wb_world/wb_sim/wb_path/wb_save` 等实现与 `1b555aa` 的工具链/CI 改动）。自 `9d94a75` 起 main 在本次触达路径上的改动：`Cargo.toml`（注释 + release `overflow-checks` 配置）、`Cargo.lock`（仅 1 行：`wb_save` 包依赖列表加 `"wb_world"`）、`.github/workflows/ci.yml`（tree 型白名单 + rust-cache + nextest 可选），另有 docs/其他 crate 新增文件。本分支未改根 `Cargo.toml`、`.github/`、`docs/DEV_STANDARDS.md`，main 也未改 `crates/wb_app/**`、`crates/wb_render/**`。
- **`git merge-tree 9d94a75 1736fc8 fb3d3e9`**：唯一 `changed in both` = **`Cargo.lock`**（main 加 1 行 `wb_world`；分支加 4,381 行 Bevy 传递依赖）。`Cargo.toml`/`crates/wb_app/Cargo.toml`/`crates/wb_app/src/lib.rs`/`crates/wb_render/src/lib.rs` 均**无冲突**。
- **合并顺序建议**：
  1. 先把 main `1736fc8` 合入 `feat/i5-wbrender`（或 rebase 到 main）；
  2. 解决 `Cargo.lock`：保留分支的 Bevy 条目并确保 `wb_save` 包依赖含 `"wb_world"`（可 `git checkout --ours Cargo.lock` 后补该行，或在合并后的 manifest 上离线运行 `cargo metadata --offline` / `cargo check --workspace --locked --offline` 重新生成，必须 `--locked` 通过）；
  3. 重跑 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked`（默认 feature 不编译 Bevy，速度不受影响）；
  4. 主进程同步 P1-2（根 `[workspace.dependencies]` 集中声明 `bevy = "=0.20.1"`、成员改 `bevy = { workspace = true, optional = true, ... }`；更新 `TOOLCHAIN_COMPLIANCE_REPORT.md`；修正报告 Open-1），并修 P1-1（SeasonTint）；
  5. 合并到 main（`--no-ff`），打 tag。
- **对外部依赖/CI 的影响与建议**：
  - `Cargo.lock` 增加 Bevy 0.20.1 及 ~399 传递包（各自平台的 crate 元数据；默认 feature 不下载/不编译 Bevy 本体所需系统库），`cargo test --workspace --locked` 默认仍不编译 Bevy，CI 现有 fmt/clippy/test/deps 四 job 均不受影响（deps 门禁实跑通过）。
  - **建议保持 `bevy_view` 默认关闭**；若要在 CI 覆盖 Bevy 视图层，**单列 job**（不塞进主 clippy/test）：`cargo check/clippy -p wb_app --all-targets --features bevy_view --locked`（Linux 需 `libxkbcommon-dev`/`libwayland-dev`/`libx11-dev` 等 winit 系统依赖，可能还需要 `libasound2-dev`——本仓关 `audio` 特性下待实跑确认）；该 job 若启用 `--features bevy_view`，deps 门禁的 `cargo tree` 必须加白名单或该 job 不跑 deps 门禁（主进程决定）；建议先以非阻塞/可选方式观察一轮（参考现有 `nextest-optional`）。
  - 截图回归：建议后续加脚本/CI 步骤运行 `wb_app --features bevy_view -- --screenshot tests/screenshots/i5_wbrender.png` 并对 sha/像素 diff（Linux runner 无 GPU 需考虑软件渲染/自托管 runner）。
  - 不要直接把 `default = ["bevy_view"]` 打开（会显著拉长 CI 时间并触发 deps 门禁，报告 §10-7 已说明）。

---

## 3. 问题清单（按严重度）

### P0（无）

### P1（2）

| ID | 问题 | 位置 | 建议 |
|---|---|---|---|
| P1-1 | `SeasonTint::for_season` 四季色偏值/混合模式与蓝图 10 §5.6 不一致（且未建模 soft-light/multiply），报告 §6.1/§10 未登记 | `crates/wb_render/src/lighting.rs:70-100`；10 §5.6 表 | 改为 10 §5.6 表值（#7fd88a 0.12 / #ffe08a 0.08 / #e8a05a 0.14 / #a8c8e8 0.18）并在结构体/着色器注明混合模式，或由主进程裁决并写进报告 §10 差异 |
| P1-2 | 第三方依赖未按 `DEV_STANDARDS.md` §2.4 集中声明与同步：`bevy` 写在成员 `Cargo.toml` 而非根 `[workspace.dependencies]`，`ci.yml` 白名单、`docs/TOOLCHAIN_COMPLIANCE_REPORT.md` 未更新；报告 Open-1 的 CI 会 FAIL 结论已过时（当前 tree 型门禁实测通过） | `crates/wb_app/Cargo.toml:19`；`docs/DEV_STANDARDS.md:68,77`；`docs/I5_WBRENDER_REPORT.md:57-60,331` | 主进程合并时：根 manifest 集中 `bevy = "=0.20.1"` + 成员改 workspace 继承；更新 TOOLCHAIN_COMPLIANCE_REPORT 与报告 Open-1；按需加独立 bevy_view CI job |

### P2（14）

| ID | 问题 | 位置 |
|---|---|---|
| P2-1 | `build_chunk_mesh` 忽略 `art`，`TerrainVertex.uv` 为世界格坐标（非图集 UV）；`tile.wgsl` 以 `fract(uv)*1/64` 采样 terrain 图集左上 1/64 区域，生境帧选择未接线；报告未列为占位 | `crates/wb_render/src/tiles.rs:436,511`；`crates/wb_render/shaders/tile.wgsl:50-51,65-66`；报告 §4/§6.5 |
| P2-2 | Low 档 `ShadowParams` 完全关闭，蓝图 10 §5.5 要求 Low 保留固定方向斜切（仅 Minimal 不投影） | `crates/wb_render/src/lighting.rs:375-383` |
| P2-3 | `SortKey::Ord` 顺序 `(layer,y_q,sub,id)` 与打包键顺序 `(layer,y_q,sub,page,tie)` 不一致；模块头注释写含 page、结构体注释写按 id | `crates/wb_render/src/instance.rs:10-14,153-168,188-200` |
| P2-4 | `InstanceBuilder::push` 过绘裁剪把 `rt_size` 用 `as u16` 截断（>65535 时错） | `crates/wb_render/src/instance.rs:506-507` |
| P2-5 | `visible_chunks` 对 `ChunkGridSpec::for_world_cells(0,..)`（chunks=0）会 `grid.chunks_x - 1` 下溢 panic | `crates/wb_render/src/tiles.rs:271-275` |
| P2-6 | 相机文档注释写 4096² 适配 `≈0.0055`，实际 `640/(4096×16)=0.00977`（报告 §3.1 数值正确） | `crates/wb_render/src/camera.rs:11-12,37` |
| P2-7 | `--help` 返回 `Err` → 主程序 exit 2（惯例 0）；`--screenshot` 在无 `bevy_view` feature 时仅打印提示并 exit 0、不产出 PNG | `crates/wb_app/src/lib.rs:153-157`；`crates/wb_app/src/main.rs:11-31` |
| P2-8 | `build_scene` 每次调用重新 `generate_atlas()`（512²×4=1 MiB + 循环）；当前 setup 只调一次无碍，但按帧调用会浪费 | `crates/wb_app/src/lib.rs:472` |
| P2-9 | 动画契约小缺口：T0 `idle` 默认 4 帧（25 §5.2 人形为 6=呼吸4+眨眼2）；未提供 `stride_run = stride/1.6` 计算辅助（仅注释） | `crates/wb_render/src/anim.rs:563,644-650` |
| P2-10 | `LightingUniforms.day_night_tint` 重复写入 `ambient`，WGSL 中 `c=a*(ambient+...); c*=day_night_tint(=ambient)` 使环境光被乘两次（夜间 ambient² 很暗）；与蓝图伪代码结构一致，但建议确认是否有意 | `crates/wb_render/src/lighting.rs:432-452`；`shaders/lighting.wgsl:85-92` |
| P2-11 | 4 份 WGSL 仅 `include_str!` + 字符串断言，无 naga/wgpu 解析校验（报告已声明 CI 不编译）；tile 细节采样见 P2-1 | `crates/wb_render/src/shaders.rs:3-4,63-89`；`shaders/*.wgsl` |
| P2-12 | 无 `bevy_view`/截图回归自动化测试（`main.rs` 不在测试范围）；提交的 PNG 可静默漂移 | `crates/wb_app/src/main.rs`；`tests/screenshots/i5_wbrender.png` |
| P2-13 | 无 `bevy_view` feature 时传 `--screenshot` 仍 exit 0 不产文件（与 P2-7 相关）；`--frames 0` 视为自动 60 帧（已文档化） | `crates/wb_app/src/main.rs:24-31`；`lib.rs:93-97` |
| P2-14 | 报告 §11 称 Bevy 编译 “~280 crate”，`Cargo.lock` 实为 412 个 package（≈399 第三方）；Open-1 过时（同 P1-2） | `docs/I5_WBRENDER_REPORT.md:285,331` |

---

## 4. 主要证据索引（绝对路径）

- 源码：`E:/新worldbox项目调查/game-worktrees/i5-wbrender/crates/wb_render/src/{camera,tiles,instance,lighting,palette,anim,ui,atlas,layer,quality,shaders,vec}.rs`、`shaders/*.wgsl`、`examples/bench_render.rs`、`results/run1..3.txt`；`crates/wb_app/{Cargo.toml,src/lib.rs,src/main.rs}`。
- 报告：`E:/新worldbox项目调查/game-worktrees/i5-wbrender/docs/I5_WBRENDER_REPORT.md`。
- 截图：`E:/新worldbox项目调查/game-worktrees/i5-wbrender/tests/screenshots/i5_wbrender.png`（1280×720 RGB，SHA-256 `38e4545b60cd84f78b4c537772a648a7ed72f5f274a982ea2646fd47eda62dfd`，实跑复现同哈希）。
- 蓝图：`E:/新worldbox项目调查/参考项目/从零开始的全新worldbox文档大全（也是最初的草案）/{10-渲染与像素美术.md, 11-UI与图标设计规范.md, 25-美术素材规格与像素动画管线.md}`；`synthesis/blueprint/{CONTRACTS-R0.md, SHARED_CONTEXT.md}`；`E:/新worldbox项目调查/参考项目/prototype/render-demo/{src/ext.rs, results/summary_table.md, results/render-ext-zoom_run1.json}`。
- 规范：`E:/新worldbox项目调查/game/docs/DEV_STANDARDS.md`（`main 1736fc8` 版）；`E:/新worldbox项目调查/game/.github/workflows/ci.yml`（`main 1736fc8` 版）。
