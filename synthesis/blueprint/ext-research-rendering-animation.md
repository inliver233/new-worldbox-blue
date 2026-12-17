# 扩展来源调研：像素渲染 / 动画 / UI 技术栈（Rust + Bevy 视图层；对照 wgpu 自研与 Web/TS 原型）

> 产出：为蓝图《02-技术栈与架构》《10-渲染与像素美术》《11-UI与图标设计规范》以及最小渲染原型 `prototype/render-demo` 提供选型依据。
> 调研日期：**2026-12-17**（所有版本号、发布日期、下载量、GitHub 状态均为当日经 `crates.io` API、GitHub API/raw、docs.rs、官方 release notes 实测抓取；网页与元数据存于 `web_refs/ext-rendering/`，源码克隆存于 `repos/ext-rendering/`）。
> 证据等级：**【A】**= 直接读到源码 / 官方文档 / 发布说明原文；**【B】**= crates.io 元数据、依赖声明、下载量、仓库状态；**【C】**= 推断或按公式计算，均标 `[推断]`；**【D】**= 二手材料（本项目 `reports/` 摘要）。
> 克隆清单（均为 2026-12-17 浅克隆）：`repos/ext-rendering/bevy-0.18.1/`（tag v0.18.1，稀疏检出 2D/UI/文本/相机相关 crate 与 `examples/2d`）；`repos/ext-rendering/bevy/`（main 分支，0.20.0-dev，用于 0.20+ 对照）；`repos/ext-rendering/bevy_pixel_camera/`；`repos/ext-rendering/bevy_pancam/`；`repos/ext-rendering/bevy_light_2d/`；`repos/ext-rendering/aseprite-loader/`。下文写 `bevy-0.18.1:crates/...` 指前者，`bevy-main:crates/...` 指后者。

---

## 0. 执行摘要（先看结论）

1. **版本基线必须校正**：蓝图 02 §1.2 写「Bevy 0.18（2026 年 3 月）」。实测 Bevy **0.18.0 发布于 2026-01-13**、**0.18.1 于 2026-03-04**；此后 0.19.0（2026-06-19）、0.20.0（2026-10-08）、**0.20.1（2026-10-28，当前最新稳定，MSRV 1.97.1）** 均已发布【B：`web_refs/ext-rendering/crates/bevy.json`、`pages/bevy-0-18.txt:51`】。截至调研日，蓝图所锁的 0.18 已落后两个 minor 版本，且绝大多数生态 crate 的「最新版」已迁到 0.20。**建议二选一：未动工则直接采用 0.20.1；已动工则精确锁定 `bevy = "=0.18.1"` 并按下表锁配套版本**（§1.2）。
2. **蓝图 11 §8.3–§8.5 的 Bevy UI 代码样例基于更老的 API，按 0.18.1 实测无法编译**：`UiImage` 已不存在（改为 `ImageNode`）、`ButtonNode` 不存在（为 `Button`）、`TextUiWriter` 不存在（为 `TextReader`）、`BorderRadius` 已并入 `Node` 字段而不再是独立组件、`BoxShadow::new` 是五参数函数且没有 `CssBoxShadow` 类型（见 RD-10）。同理 11 §5.2 的 `usvg::render_to_png` 并不存在（usvg 0.51 只是解析器，见 RD-12）。
3. **像素完美相机：`bevy_pixel_camera` 不可作为首选**。其最后版本 0.13.0（2024-02-19）只支持 Bevy 0.13，仓库 2024-07 后无提交【B】。应改为「Bevy 内置 `OrthographicProjection`/`ScalingMode` + 约 150 行自研整数缩放/视口系统」（可直接移植其 `pixel_zoom.rs` 的算法，MIT/Apache 双许可），或评估 `bevy_modern_pixel_camera` 0.5.1（0.18）/0.6.0（0.20）。两条技术路线（逐精灵整数缩放 vs 低分辨率离屏纹理整数放大）在 Bevy 官方 `examples/2d/pixel_grid_snap.rs` 均有范例【A】。
4. **精灵合批：Bevy 0.18/0.20 内置 sprite 渲染器已经相当「像自研」**：每帧清空并重建实例缓冲，`SpriteInstance` 80 B/实例（3×vec4 变换 + color + uv_offset_scale），6 个索引共享一个四边形，按 `Transform.translation.z` 排序（0.18 用 `radsort` 稳定基数排序），相邻同图集精灵合并成批，一次 `draw_indexed(0..6, 0, batch_range)` 画完一批【A：`bevy-0.18.1:crates/bevy_sprite_render/src/render/mod.rs:188,414,542,622,653,824,922`】。20,000 精灵仅实例缓冲约 1.6 MB/帧【C】。**首选先用内置 `Sprite`，原型实测 20k 可见精灵不达标再写自研实例批次**（自研布局可压到约 48 B/实例）。
5. **瓦片层**：Bevy 0.17 起内置 `TilemapChunk`（0.18.1 已带 `tilemap_chunk_material.wgsl`：`texture_2d_array<f32>` 图集 + `texture_2d<u32>` 每格数据纹理，整块一次 draw）【A：`bevy-0.18.1:crates/bevy_sprite_render/src/tilemap_chunk/tilemap_chunk_material.wgsl:7-9`】；第三方 `bevy_ecs_tilemap` 0.18.1（2026-01-16）/0.20.0（2026-10-21，MIT，1,298 star）默认 `CHUNK_SIZE_2D = 64×64` 并带 `y_sort` 开关【A/B】。蓝图「自研 32×32 分块网格 + 共享角点 + 顶点色」仍然成立，且与「地面/水面共用顶点缓冲」「角点平均消棋盘格」的设计兼容；建议原型中把「自研 chunk mesh」与「内置 `TilemapChunk`」做一次 A/B。
6. **2D 光照**：`bevy_light_2d` 0.9.0（Bevy 0.18，2026-03-16）/0.11.0（Bevy 0.20，2026-10-09，MIT，319 star）是最接近蓝图需求的成熟参考实现：SDF 全屏 pass + light map 全屏 pass（`Rgba16Float`）+ 合成，`MAX_POINT_LIGHTS = 82`、`MAX_OCCLUDERS = 128`、raymarch 最多 48 步，点光衰减 `intensity·(1-s²)²/(1+falloff·s²)`【A：`bevy_light_2d/src/render/light_map/light_map.wesl:15-16,112-119`】。但它**不支持法线贴图光照、昼夜色表、季节色调**，且 WebGL2 下受 4 KB UBO 限制；蓝图「单一 `lighting.wgsl`（法线 + 点光 + 阴影 + 昼夜 + 季节）」仍需自研，可借用其 SDF 软阴影与衰减公式（RD-15）。
7. **动画**：`aseprite-loader` 0.4.2（2026-02-19，MIT/Apache，无 Bevy 依赖）是零拷贝 `.aseprite` 解析器，原生解析 **tags（帧区间/方向/重复/名称/user_data）、slices（含 pivot 与 nine-patch）、layers、逐帧合成**，比蓝图「PIVOT 图层 + 手写导出 JSON」更完整【A：`aseprite-loader/src/loader/mod.rs:230,399`、`src/binary/chunks/slice.rs:11-47`】。Bevy 侧接入用 `bevy_aseprite_ultra` 0.8.2（Bevy 0.18）/0.10.0（Bevy 0.20），或继续走「PNG 图集 + RON」自建管线。**骨骼动画（Spine）生态不成熟且有许可问题，不采用**（§5.4）。
8. **UI 与中文**：Bevy 0.18.1 的 `bevy_ui` 用 **taffy** 做布局，文本栈为 **cosmic-text 0.16**（`bevy_text`）；**0.20.1 的文本栈已整体换成 parley 0.13 + swash 0.2.6**（`bevy_text` 依赖变化，0.20 新增 `UiAntiAlias`、`Val::Em/Rem`、`FixedNode` 等）【A/B】。Bevy 字体加载器只认 `ttf`/`otf`，且**每个（字体, 字号）组合各建一张字体图集**（`TextFont` 文档明确警告性能影响）；`FontSmoothing::None` 会把字体图集采样器设为 nearest，适合像素字体【A：`bevy-0.18.1:crates/bevy_text/src/text.rs:252-275,724-738`、`font_atlas.rs:35-52`、`font_loader.rs:37-39`】。中文像素字体首选 **Fusion Pixel Font（缝合像素字体，OFL-1.1，8/10/12px）** 或 **Ark Pixel Font（方舟像素字体，OFL-1.1+MIT，10/12px；16px 已废弃、字符尚缺）**；Cubic 11（OFL，繁体为主）备选；**Zpix 商用需 USD 1000 授权，不采用**【A：`pages/fusion_pixel_README.md`、`pages/ark_pixel_README.md`、`pages/cubic11_README.md`、`pages/zpix_README.md`】。正文/标题用 Noto Sans SC / Noto Serif SC（OFL；单字重 OTF 实测 8.33 MB / 11.77 MB）。
9. **音频**：`bevy_kira_audio` 0.25.0（Bevy 0.18）/0.27.1（Bevy 0.20，kira 0.12.1，MIT/Apache，477 star）可用，但**必须关闭 Bevy 默认 `audio` feature**（否则与内置 rodio 版冲突）；不引入则直接用内置 `bevy_audio`（0.18 用 rodio 0.20、0.20 用 rodio 0.22）【A/B】。
10. **对照路线**：纯 wgpu + winit 自研（Veloren `voxygen` 已验证可行，但 UI/文本/拾取全自写）；Web/TS 原型可用 PixiJS 8.23.0（MIT，WebGL+WebGPU 双渲染器）或 Phaser 4.3.0（MIT）快速验证美术与交互，不作为最终视图层【B：`pages/npm_pixi.json`、`pages/npm_phaser.json`】。

---

## 1. 版本基线与生态兼容矩阵（2026-12-17 实测）

### 1.1 Bevy 发布节奏（为什么「每版破坏 API」是事实而非印象）

| 版本 | 发布日期 | MSRV | 备注（与 2D/UI 相关） |
|---|---|---|---|
| 0.17.3 | 2025-11-17 | 1.88 | 引入 `TilemapChunk`、UI 渐变、`Text2d` 阴影、事件/观察者大改 |
| 0.18.0 | 2026-01-13 | 1.89 | 字体变体/字重/OpenType 特性、`Pickable` 文本区段、自动方向导航、`EasyScreenshotPlugin`、`Fullscreen Material` |
| **0.18.1** | **2026-03-04** | 1.89 | 蓝图所锁版本（patch） |
| 0.19.0 / 0.19.1 | 2026-06-19 / 2026-08-13 | 1.95 | **RenderGraph 改为 ECS 调度（`Core2d` 等）**、BSN 场景、`Text Input`、暗角/镜头畸变后处理、部分 bindless |
| 0.20.0 / **0.20.1** | 2026-10-08 / **2026-10-28** | **1.97.1** | **着色器全面 WESL（`.wesl`）**、Sprite 材质扩展与 2D `ExtendedMaterial2d`、**Sprite 渲染后端统一**、文本栈换 parley+swash、`Val::Em/Rem`、`UiAntiAlias`、`FixedNode`、批量反生成加速 |

证据：`web_refs/ext-rendering/crates/bevy.json`（crates.io 版本与日期）、`pages/bevy-0-17.txt:289-310`（TilemapChunk）、`pages/bevy-0-18.txt:344-350`（截图/录屏）、`pages/bevy-0-19.txt:649-672`（Render Graph as Systems）、`pages/bevy-0-20.txt:289-383`（WESL / Sprite Materials / 2D Extended Materials / Sprite Render Backend Unification）。0.17→0.18 迁移指南仅标题就 900 行（`pages/mig_0-17-to-0-18.txt`），含「`RenderTarget` 变为组件」「`BorderRadius` 并入 `Node` 不再是组件」「Per-RenderPhase Draw Functions」「`TextLayoutInfo::section_rects` 换成 `run_geometry`」等破坏性变更【A】。

**对蓝图的含义**：02 §1.2 的「每个版本都会破坏 API」判断正确；但「Bevy 0.18（2026 年 3 月）」的日期应改为「0.18.0 于 2026-01-13、0.18.1 于 2026-03-04」；并应在 02 写明「**Bevy 版本锁定策略**：`Cargo.toml` 用 `=x.y.z` 精确锁 + `Cargo.lock` 入库 + 升级走独立 PR 并重跑截图回归」。另外 0.18→0.20 之间有两处对渲染层影响极大的变更：**自定义 pass 的写法**（0.18 是 RenderGraph `ViewNodeRunner` 节点，见 `bevy-0.18.1:crates/bevy_core_pipeline/src/core_2d/mod.rs:111-118`；0.19+ 改为向 `Core2d` 调度加系统，见 `bevy-main:crates/bevy_core_pipeline/src/core_2d/mod.rs:80-90`）与**着色器语言**（0.18 为 Bevy 扩展 WGSL 方言 `.wgsl`；0.20 起 `.wesl`，纯 WGSL 无预处理指令仍可编译）【A】。

### 1.2 生态 crate 兼容矩阵（首选相关）

| 用途 | crate | Bevy 0.18.1 可用版本（日期） | Bevy 0.20.1 可用版本（日期） | 许可 | 维护/热度（2026-12-17） | 结论 |
|---|---|---|---|---|---|---|
| 引擎 | `bevy` | 0.18.1（2026-03-04） | **0.20.1（2026-10-28）** | MIT OR Apache-2.0 | 50,538 star；累计 1,000 万下载 | 首选（二选一，见 §0-1） |
| 瓦片图 | `bevy_ecs_tilemap` | 0.18.1（2026-01-16） | 0.20.0（2026-10-21） | MIT | 1,298 star；32.2 万下载 | 备选/对照 |
| 粒子 | `bevy_hanabi` | 0.18.0（2026-02-01，wgpu 27） | 0.20.0（2026-11-01，wgpu 30） | MIT OR Apache-2.0 | 1,464 star；26.4 万下载；README 自述「重度开发中，适合中等规模特效」 | 备选（非基准特效） |
| 粒子（2D 轻量） | `bevy_enoki` | 0.6.0（2026-01-25） | 0.8.0（2026-10-11） | MIT（crate 元数据）/Apache-2.0（仓库） | 135 star；3.5 万下载 | 备选 |
| 音频 | `bevy_kira_audio` | 0.25.0（2026-01-14，kira 0.10.8） | 0.27.1（2026-10-13，kira 0.12.1） | MIT OR Apache-2.0 | 477 star；59.4 万下载 | 首选（需关 `audio` feature） |
| 即时 UI/调试 | `bevy_egui` | 0.39.1（2026-02-06，egui 0.33） | 0.43.2（2026-12-11，egui 0.36） | MIT | 1,453 star；327 万下载 | 首选（调试 + 复杂面板候选） |
| 检查器 | `bevy_inspector_egui` | 0.36.0（2026-01-14） | 0.38.0（2026-10-17） | MIT OR Apache-2.0 | 1,659 star；170 万下载 | 仅 debug 构建 |
| Aseprite 解析 | `aseprite-loader` | 0.4.2（2026-02-19，无 bevy 依赖） | 同左 | MIT OR Apache-2.0 | 51,202 下载 | 首选（解析层） |
| Aseprite 接入 | `bevy_aseprite_ultra` | 0.8.2（2026-02-21） | 0.10.0（2026-10-11） | MIT | 207 star；3.9 万下载；0.8.2 的 docs.rs 构建失败（可用 0.6.1 文档） | 备选（热重载方便） |
| Aseprite 接入 | `bevy_mod_aseprite` | 0.14.0（2026-01-20） | 0.15.0（2026-06-22，bevy 0.19） | MIT OR Apache-2.0 | 1.84 万下载 | 备选 |
| 帧动画 | `bevy_spritesheet_animation` | 6.1.0（2026-01-21） | 8.0.1（2026-10-21） | MIT | 127 star；3.2 万下载；支持事件点 | 备选（仅需图集动画时） |
| 补间 | `bevy_tweening` | 0.15.0（2026-01-31） | 0.17.0（2026-11-01） | MIT OR Apache-2.0 | 582 star；19.2 万下载 | 首选（UI/相机/装饰补间） |
| 相机平移缩放 | `bevy_pancam` | 0.20.0（2026-01-22） | 0.22.0（2026-10-16） | MIT OR Apache-2.0 | 230 star；11.9 万下载 | 备选（可直接读源码抄逻辑） |
| 帧率限制 | `bevy_framepace` | 0.21.0（2026-02-09） | 0.23.0（2026-11-05） | MIT OR Apache-2.0 | 386 star；52 万下载 | 可选（限帧/基准用） |
| 2D 光照 | `bevy_light_2d` | 0.9.0（2026-03-16） | 0.11.0（2026-10-09） | MIT | 319 star；3.9 万下载 | 参考实现（不直接依赖，见 §4.1） |
| 2D 光照 | `bevy_lit` | 0.10.0（2026-06-21，bevy ^0.18.1） | 0.11.0（2026-06-22，bevy 0.19） | MIT | 1.38 万下载 | 备选对照 |
| 2D 光照 | `bevy_firefly` | 0.18.4（2026-06-11） | 0.19.0（2026-06-20，bevy 0.19） | MIT OR Apache-2.0 | 4,278 下载 | 不采用 |
| 2D 光照 | `bevy_2d_screen_space_lightmaps` | 0.19.0（2026-06-20，bevy 0.19） | 0.20.0（2026-10-10） | **non-standard（非标准许可）** | 5,966 下载 | 不采用（许可风险） |
| 像素相机 | `bevy_pixel_camera` | **不支持（仅到 0.13）** | 不支持 | MIT OR Apache-2.0 | 155 star；2024-07 后无提交 | 不采用（仅参考源码） |
| 像素相机 | `bevy_modern_pixel_camera` | 0.5.1（2026-01-22） | 0.6.0（2026-10-21） | MIT OR Apache-2.0 | 13 star；8,499 下载 | 备选（体量小，需自审） |
| 像素相机 | `bevy_pixcam` | 0.18.0（2026-01-14） | 0.20.1（2026-10-24） | MIT | 10 star；2,196 下载 | 备选（同上） |
| 像素相机 | `bevy_smooth_pixel_camera` | 无 0.18 版 | 0.6.0（2026-11-13，MSRV 1.97.1） | MIT OR Apache-2.0 | 49 star；8,520 下载 | 仅 0.20 路线可选 |
| 矢量 2D | `bevy_prototype_lyon` | 0.16.0（2026-01-14） | 0.18.0（2026-11-10） | MIT OR Apache-2.0 | 816 star；39.3 万下载 | 可选（选中环/路径/矢量调试） |
| 输入映射 | `leafwing-input-manager` | 0.20.0（2026-01-07） | 0.22.0（2026-10-15） | MIT OR Apache-2.0 | 73.1 万下载 | 可选（02 §6 已列） |
| 资源加载态 | `bevy_asset_loader` | 0.26.0（2026-04-02） | 0.28.1（2026-10-13） | MIT OR Apache-2.0 | 718 star；71.3 万下载 | 可选 |
| UI 样式 | `bevy_flair` | 0.7.0（2026-02-03） | 0.9.0（2026-10-14） | MIT | 175 star；1.4 万下载 | 不采用（主 UI） |
| 布局引擎 | `bevy_lunex` | 0.6.0（2026-01-22） | 0.7.0（2026-08-31，bevy 0.19） | MIT OR Apache-2.0 | 4.4 万下载 | 不采用（主 UI） |
| 拾取 | `bevy_mod_picking` | 不支持（最后 0.20.1，2024-07，bevy 0.14；仓库已归档） | 不支持 | MIT OR Apache-2.0 | 836 star | 不采用（改用内置 `bevy_picking`） |
| UI 导航 | `bevy_ui_navigation` | 不支持（2023-11，bevy 0.12） | 不支持 | MIT OR Apache-2.0 | — | 不采用（0.18 起内置自动方向导航） |
| 骨骼 | `bevy_spine` | 不支持（最后 0.10.1，2024-07，bevy 0.14） | 不支持 | **NOASSERTION** | 130 star | 不采用 |
| 骨骼 | `spine_bevy` / `spine2d-bevy` | 无 | 0.3.0 / 0.6.0（2026-12） | MIT | 53 / 93 下载，2026-12 才出现 | 不采用（观察） |
| 植被风摆 | `bevy_feronia` | 0.8.4（2026-06-22） | 0.10.0（2026-12-14） | MIT | 3,114 下载 | 可选参考 |

> 数据来源：`web_refs/ext-rendering/crates/*.json`、`deps.json`、`gh_meta.json`、`search1.json`–`search3.json`（均 2026-12-17 抓取）。「维护/热度」中 star 数与 pushed 时间来自 GitHub REST API（匿名配额用尽前抓到的部分）或 crates.io `updated_at`。

### 1.3 选型结论：锁 0.18.1 还是上 0.20.1？

- **推荐（未动工）**：直接 **Bevy 0.20.1**。理由：① 0.20 的 Sprite 后端统一与 `SpriteMaterial`/`ExtendedMaterial2d` 让「自定义精灵着色器（受击闪白、调色板、昼夜 tint）」不再需要绕开内置 sprite；② 生态 crate 最新版全部指向 0.20，长期维护成本最低；③ 文本栈换 parley+swash 后中文排版/可变字重能力更强。代价：WESL 语法（`.wesl` + `#import`）、RenderGraph 已是 ECS 调度（0.19 起）、部分 0.18 资料过时。
- **推荐（已按 0.18 动工）**：`bevy = "=0.18.1"`，并按上表「0.18.1 可用版本」列锁死全部依赖；在 02 §1.2 写明「不跟随 minor 升级，升级需重跑截图回归 + 原型基准」。
- **不推荐**：0.19.x（处于 RenderGraph→调度迁移期，且生态 crate 多数直接跳到 0.20）。

---

## 2. 像素完美渲染（对应 10 §2/§4/§7、11 §7）

### 2.1 Bevy 0.18.1 的相机与缩放机制（源码事实）

- `Camera2d` 是零大小组件（`bevy-0.18.1:crates/bevy_camera/src/components.rs:16`），默认要求 `Projection`（正交为 `OrthographicProjection`）与 `Camera`。`OrthographicProjection` 有三个决定画面比例的字段：`viewport_origin: Vec2`（默认 `(0.5, 0.5)`，中心缩放）、`scale: f32`（默认 1.0，「scale 越大物体越小」，缩放应改它而不是改 `scaling_mode` 参数）、`area: Rect`（由 `update()` 自动算出，不应手改）【A：`bevy-0.18.1:crates/bevy_camera/src/projection.rs:598-630`】。
- `ScalingMode` 共 6 个变体（`projection.rs:520-554`）：`WindowSize`（默认，视口多大就映射多少世界单位，scale=1 且窗口缩放因子为 1 时 1 世界单位 = 1 像素）、`Fixed { width, height }`（忽略窗口尺寸，画面拉伸）、`AutoMin { min_width, min_height }`、`AutoMax { max_width, max_height }`（保比例且不小于/不大于给定世界尺寸）、`FixedVertical { viewport_height }`、`FixedHorizontal { viewport_width }`（固定高/宽，另一边随宽高比变化）。
- `update(width, height)` 的公式（`projection.rs:690-735`）：先按模式算出投影的 `(projection_width, projection_height)`，再取 `origin = projection_size * viewport_origin`，最后 `area = Rect::new(scale·(−origin_x), scale·(−origin_y), scale·(projection_width−origin_x), scale·(projection_height−origin_y))`。**因此「整数倍放大」最直接的写法是：`ScalingMode::WindowSize` + `projection.scale = 1.0 / k`（k∈{1,2,3,4}），此时 1 个世界像素 = k 个屏幕像素；要固定虚拟分辨率则用 `FixedVertical { viewport_height: 270.0 }` 或 `Fixed { width: 480.0, height: 270.0 }`**。注意窗口 DPI 缩放（Windows 125%/150%）下逻辑像素 ≠ 物理像素，文档只保证「窗口缩放因子为 1 时 1:1」，原型必须实测 DPI 场景（可用 `WindowResolution::with_scale_factor_override(1.0)` 消除歧义，`bevy-0.18.1:crates/bevy_window/src/window.rs:921`）。
- **官方两相机方案**（`bevy-0.18.1:examples/2d/pixel_grid_snap.rs:15,18,29,118-133,141-157`）：内相机 `order: -1`、`RenderTarget::Image` 渲染到 160×90 的低分辨率纹理（`Msaa::Off`），外相机（`Msaa::Off`）把该纹理当作 `Sprite` 放大显示并叠加高分辨率内容（如 UI、文字），窗口尺寸变化时 `projection.scale = 1.0 / (min(w/160, h/90).floor())`——**只允许整数倍**；采样用 `ImagePlugin::default_nearest()`。这一例子同时给出「逐精灵整数缩放」与「离屏纹理整数放大」两种路线的取舍（见 §2.2）。

### 2.2 `bevy_pixel_camera` 源码剖析与替代品

- 机制：`PixelZoom` 枚举有 `Fixed(i32)`、`FitSize { width, height }`、`FitWidth`、`FitHeight` 四种（`repos/ext-rendering/bevy_pixel_camera/src/pixel_zoom.rs:11-25`）。`auto_zoom()` 用**逻辑像素**做整数除法：`zoom_x = logical.x as i32 / width.max(1)`、`zoom_y` 同理，取 `min(zoom_x, zoom_y)` 并至少为 1（`pixel_zoom.rs:128-150`）；随后把 `ScalingMode::WindowSize(zoom)` 写进投影（0.13 时代 `WindowSize` 还带 zoom 参数；0.18 已改为 `scale = 1.0/zoom`，**直接抄代码会编译不过**）。`PixelViewport` 则按物理像素把相机视口居中裁成 `target×zoom` 大小（`pixel_zoom.rs:152-184`）。
- 维护状态：最后版本 **0.13.0（2024-02-19）**，`Cargo.toml` 依赖 `bevy = "0.13"`，仓库最后一次提交 2024-02-19、最后 push 2024-07-05，**与 0.18/0.20 完全不兼容**【B/A】。
- 它 README 里对两种路线的总结仍然很有价值（`bevy_pixel_camera/README.md`）：**逐精灵整数缩放**的优点是允许「暂时破坏虚拟像素对齐」的平滑滚动、容易混入高分辨率图形（文字、粒子、特效）；缺点是虚拟像素对齐不保证。**离屏纹理**的优点是永远严格对齐虚拟像素、通常更省；缺点是难混用高分辨率内容（需双相机 + RenderLayers，如官方例子）。另外 README 提醒：**宽或高为奇数的精灵用默认中心锚点会落在半个虚拟像素上，必须改锚点**。
- 替代品（均需自行审阅，下载量很小）：`bevy_modern_pixel_camera` 0.5.1（Bevy 0.18，2026-01-22）/0.6.0（Bevy 0.20，2026-10-21，MIT/Apache，13 star，累计 8,499 下载）；`bevy_pixcam` 0.18.0（0.18）/0.20.1（0.20，MIT，10 star）；`bevy_smooth_pixel_camera` 只有 0.19/0.20 版本（0.6.0 要求 MSRV 1.97.1）【B】。
- **结论**：`bevy_pixel_camera` 不采用为依赖，但可把 `pixel_zoom.rs` 的 150 行逻辑移植进 `wb_render::camera`（MIT/Apache 双许可，保留版权声明即可），改为 `scale = 1.0 / zoom` 并增加「相机平移吸附到整数屏幕像素」与「可选离屏 RT 模式」。

### 2.3 纹理采样：nearest 的正确用法与渗色防治

- Bevy 默认 `ImagePlugin::default_linear()`；像素画必须 `DefaultPlugins.set(ImagePlugin::default_nearest())`（`bevy-0.18.1:crates/bevy_image/src/image.rs:174-199`）。注意一个易误读的细节：`ImageFilterMode` 的 `#[default]` 是 `Nearest`（`image.rs:692-702`），但那是「`ImageSamplerDescriptor` 内部的默认」，而 `ImagePlugin::default()` 选的是 `default_linear()`——**不显式设置就会线性过滤**。
- 单张纹理可覆盖采样器：`ImageSampler::Default` 或 `ImageSampler::Descriptor(ImageSamplerDescriptor)`（`image.rs:618-624`）；`ImageAddressMode` 有 `ClampToEdge`（默认）/`Repeat`/`MirrorRepeat`（`image.rs:663-675`）。
- 图集渗色（texture bleeding）在 nearest + 非整数缩放时最明显，整数缩放 + 2 px gutter（10 §3.1 已规定）基本消除；仍建议：**图集不生成 mipmap、`ClampToEdge`、每个图集帧四边留 1 px 透明（10 §7.9 第 10 条）、所有缩放走整数倍**。文字方面，`FontSmoothing::None` 时 Bevy 自动把字体图集采样器设为 `ImageSampler::nearest()`（`bevy-0.18.1:crates/bevy_text/src/font_atlas.rs:45-49`），但 `UiAntiAlias` 组件在 0.18.1 中并不存在（只在 0.20 的 `bevy_ui_render` 里，见 `bevy-main:crates/bevy_ui_render/src/lib.rs:97,159`）——0.18.1 的 `FontSmoothing::None` 文档注释提前引用了 0.20 API，属于文档与实现的小错位【A】。

### 2.4 像素网格对齐、锚点与亚像素抖动

- **锚点**：0.18 起 `Anchor(pub Vec2)` 是独立组件而不是 `Sprite` 字段（`bevy-0.18.1:crates/bevy_sprite/src/sprite.rs:255-267`，`#[doc(alias = "pivot")]`，常量含 `BOTTOM_CENTER = (0, −0.5)`、`CENTER = (0, 0)` 等）。提取阶段 `sprite_center = −anchor × sprite_size`（`sprite.rs:84,111`），即锚点被烘进实例变换；图集帧的 `rect` 只决定 UV，不改变锚点语义。**蓝图的「脚点」可直接映射为 `Anchor(Vec2::new(0.0, -0.5))`（底中）或按帧像素算 `(px/w − 0.5, 0.5 − py/h)` 的归一化锚点**；巨兽分段时每段各自带锚点即可。
- **相机吸附**：`bevy_pancam` 0.20/0.22 的拖拽与滚轮缩放是连续浮点（`repos/ext-rendering/bevy_pancam/src/lib.rs:128-200`：`proj.scale *= 1.0 − zoom_delta`，并以光标为锚点反算 `cursor_world_pos`，再用 `clamp_to_safe_zone` 把视口夹在边界内），它**不做像素吸附**。若追求像素完美，应在相机系统之后加一个「吸附系统」：把 `Transform.translation.x/y` 量化到 `1/zoom` 世界单位（即 1 屏幕像素）的整数倍；缩放档位量化到 `{1,2,3,4}`（或 10 §4 的 LOD 档）。
- **实体吸附与亚像素抖动**：模拟位置经插值后是 f32，直接以小数像素位置渲染时，nearest 采样会在相邻两帧间来回取到不同纹素，产生「抖动/爬行」（pixel crawl）。建议在提取阶段做**只影响画面、不回写模拟**的吸附：`render_pos = round(interp_pos × px_per_cell × zoom) / (px_per_cell × zoom)`（[推断/建议]）。取舍：吸附后运动在低速时呈阶梯感（每 k 屏幕像素跳一次），但静态截图完全确定；不吸附则慢速移动更顺滑但截图回归对 0.01 像素级差异敏感。原型 B11 应同时量化两种策略的边缘像素抖动。`bevy_subpixel`（0.1.0，2026-10-10，14 次下载）是社区尝试的亚像素平滑着色器，过于早期，不纳入选型【B】。
- **奇数尺寸与奇偶锚点**：按 §2.2 的提醒，16×24、16×12、32×92 等偶数画布用 `BOTTOM_CENTER` 天然落在整数像素；10×8 等奇数宽精灵需把锚点设在整数像素上（如 `(4.5/10 − 0.5, …)` 取整到像素中心）[推断/建议]。

### 2.5 选型结论（像素完美）

| 方案 | 结论 | 依据 |
|---|---|---|
| 自研 `wb_render::pixel_camera`（移植 `pixel_zoom.rs` + `scale=1/zoom` + 像素吸附 + 可选 RT 模式） | **首选** | 停更 crate 不可用；逻辑仅 ~150 行；完全掌控吸附与 DPI 行为 |
| `bevy_modern_pixel_camera` 0.5.1 / 0.6.0（vendor 后审阅） | 备选 | 与 0.18/0.20 同步、API 延续 pixel_camera；但 13 star、下载量低 |
| `bevy_pixcam` 0.18.0 / 0.20.1 | 备选 | 同上，10 star |
| 官方 `pixel_grid_snap` 双相机 + RT 模式 | 作为原型的模式 B | 官方示例，严格虚拟像素对齐；UI 走外相机 |
| `bevy_pixel_camera`、`bevy_tiled_camera`、`bevy_retro_camera` | **不采用** | 分别停在 Bevy 0.13 / 0.13 时代 / 2022 年 |

---

## 3. 2D 渲染与批量（对应 02 §6、10 §2/§3/§9）

### 3.1 Bevy 内置 sprite 渲染管线拆解（0.18.1 与 0.20 对照）

**数据流**：`Sprite`/`GlobalTransform`/`Anchor` → `extract_sprites`（只取 `ViewVisibility` 为真的实体；合并 `texture_atlas` 帧矩形与 `sprite.rect`）→ `queue_sprites`（对每个可见 sprite 生成 `Transparent2d` 阶段项，`sort_key = FloatOrd(transform.translation.z)`）→ 透明阶段排序 → `prepare`（清空实例缓冲、按排序结果顺序生成 80 B 实例、相邻同图集合并成 `SpriteBatch`）→ `DrawSprite`（`draw_indexed(0..6, 0, batch.range)`）【A：`bevy-0.18.1:crates/bevy_sprite_render/src/render/mod.rs:188,414,458-464,542,622,653,824-829,922`；`bevy-0.18.1:crates/bevy_core_pipeline/src/core_2d/mod.rs:358-420`】。

关键细节与对蓝图的含义：

1. **排序键就是 z**：0.18.1 与 0.20 都是 `FloatOrd(extracted_sprite.transform.translation().z)`（`render/mod.rs:542`）。内置 sprite **无法直接使用蓝图的 `SortKey(i64, u8, u64)`**；要用内置 sprite 做 y 排序，必须把排序结果映射到 z（例如每帧按脚点排序后写回 `Transform.translation.z = rank as f32 × 1e-3`，并保证相机 near/far 覆盖）。更稳妥的做法是自研批次把 `sort_key: u64` 放进实例并在 CPU 侧基数排序（蓝图 10 §3.4 的设计）。
2. **排序算法**：0.18.1 的 `Transparent2d::sort` 用 `radsort::sort_by_key`（稳定基数排序，注释说明比 `sort_by_key`/`sort_unstable_by_key` 更快，`core_2d/mod.rs:417-420`）；0.20 改为对 `IndexMap` 做 `items.sort_by_key(|_, item| item.sort_key())`（`bevy-main:crates/bevy_core_pipeline/src/core_2d/mod.rs:369-370`）。20k 项排序成本很低【推断：基数排序 O(n)，约 0.2–0.5 ms 桌面 CPU】。
3. **每帧全量重建实例**：`prepare` 每帧 `sprite_instance_buffer.clear()` 后按序 push（`render/mod.rs:622`），没有「保留式批次缓存」。20,000 精灵 × 80 B = **1.6 MB/帧**上传【C】；10,000 精灵 0.8 MB/帧。对 PCIe 3.0/4.0 是小事，但 CPU 端提取 + 构建 20k 个实例的耗时是原型必测项（B4）。
4. **合批条件**：同视图内相邻阶段项若 `image_handle_id` 相同则并入同一 `SpriteBatch`，遇到非 sprite 阶段项或换图集即断批（`render/mod.rs:648-659`）。**因此「所有实体共用一张图集（或纹理数组）」是合批前提**；蓝图 4 张图集（地形/实体/特效/UI）对应至少 4 个断点，若实体图集分 4 页则最多 4 批（与 10 §3.2「实体类批次 ≤ 8」一致）。
5. **混合与深度**：sprite 管线固定 `BlendState::ALPHA_BLENDING`，深度只读不写（`CompareFunction::GreaterEqual`），半透明排序完全依赖 CPU 排序（`bevy-main:crates/bevy_sprite_render/src/render/mod.rs:270-300`）。
6. **视锥剔除**：`extract_sprites` 只提取 `ViewVisibility` 为真的实体，即由 Bevy 的可见性/视锥系统先筛过一遍；蓝图只需把不可见实体不 spawn 或不更新即可。
7. **0.20 的两个增量**：`SpriteMaterial` + `MaterialExtension2d` 允许在 sprite 着色器里调用 `sample_final_color(uv, instance_index)`、`sample_sprite_texture`、`get_final_color`（`pages/bevy-0-20.txt:337-356`）；「Sprite Render Backend Unification」把 sprite 后端并入 3D 渲染基础设施，官方称「在许多情况下提升性能」【A】。**若走 0.20，受击闪白、调色板替换、昼夜 tint 可以做成 `SpriteMaterial` 而不是自研整条管线**；0.18 则需 `Mesh2d` + 自定义 `Material2d` 或改写批次。

**填充率提醒**：16×24 px 精灵在 ×1 时每只覆盖 384 像素，20,000 只 = 7.68M 像素 ≈ 3.7× 1080p 屏幕（2.07M 像素）；若 60% 像素不透明，实际混合约 4.6M 像素【C】。10 §9.2 的「过绘 ≤ 2.5× 屏幕像素」意味着 **20k 可见精灵与 2.5× 过绘预算本身冲突**，除非这些精灵大量被遮挡/透明或处于低分辨率 RT 模式（480×270 下 20k×384=7.68M 像素 = 59× 虚拟屏幕，但 RT 只有 129,600 像素，过绘发生在低分辨率上，带宽骤降）。原型必须分别在「原生 1080p」与「480×270 RT」下测 20k。

### 3.2 瓦片层：内置 `TilemapChunk` vs `bevy_ecs_tilemap` vs 蓝图自研分块网格

- **Bevy 内置 `TilemapChunk`（0.17 起，0.18.1 已含）**：组件 `TilemapChunk { chunk_size, tile_display_size, tileset, alpha_mode }` + `TilemapChunkTileData(Vec<Option<TileData>>)`，`TileData { tileset_index: u16, color: Color, visible: bool, orientation }`（`bevy-0.18.1:crates/bevy_sprite_render/src/tilemap_chunk/mod.rs:93,113`；`examples/2d/tilemap_chunk.rs` 演示 64×64 chunk、8 px 瓦片、每 0.1 s 随机改 50 格）。材质着色器绑定 `tileset: texture_2d_array<f32>` 与 `tile_data: texture_2d<u32>`，片元用 `textureLoad(tile_data, coord, 0)` 取 `tileset_index`、`color`、`visible`，`textureSample(tileset, sampler, local_uv, tileset_index)` 采样，`0xffff` 或不可见则 `discard`（`tilemap_chunk_material.wgsl:7-52`）。**特点**：整块一次 draw、支持逐格 tint、图集是纹理数组（需把 tileset 排成行/层并配 `ImageArrayLayout`）；**局限**：每格是规则网格，没有「共享角点顶点色」与「水面独立子索引」，因此蓝图的 L0（角点平均色 + AO 烘顶点色 + 地面/水面共用顶点）仍需自研 chunk mesh；内置 `TilemapChunk` 更适合 L1 装饰、L3.5 叠加层或作为 A/B 对照。
- **`bevy_ecs_tilemap` 0.18.1 / 0.20.0**：每格一个 ECS 实体、按 chunk 合网格、默认 `CHUNK_SIZE_2D = 64×64`（`web_refs/ext-rendering/pages/ecs_tilemap_src/src_map.rs:17`），`TilemapRenderSettings { render_chunk_size, y_sort }` 注释明确「chunk 越大越适合少变更的图，越小越适合频繁变更的图」（`src_map.rs:24-36`）；逐 chunk 视锥剔除（`src_lib.rs:137-138`）；0.20 版着色器已迁 WESL 并使用 `texture_2d_array`。若采用它，蓝图 32×32 分块预算需改成 64×64 或显式配置 `render_chunk_size`。
- **蓝图自研分块网格**（10 §2）：33×33 顶点/块（1089 顶点）、顶点色 = 四邻格基色平均、`ground`/`water` 共享顶点缓冲、每帧重建预算 2 ms 且单块 ≤ 0.25 ms、最多 8 块。这套设计与 Bevy 的 `Mesh2d` + 自定义 `Material2d`（或 `Mesh2d` + `ColorMaterial` 顶点色）完全兼容，且能实现「水面只重建子索引」；**建议保留为 L0 主方案**，在原型 B2/B3 中实测单块重建耗时是否真的 ≤ 0.25 ms（33×33 顶点 + 2048 索引的 CPU 生成 + 上传，预计远低于 0.25 ms，风险低【推断】）。
- **同类项目证据**：Mindustry 用 30×30 分块渲染缓存（`ChunkMesh` 地块 + `SpriteCache` 静态建筑），地形/建筑变更走单一入口 + `TilePreChange/TileChange` 双事件驱动缓存失效（`reports/12-mindustry/SUMMARY.md:20,23,69`）【D】；Gaia Maker（Bevy 0.15）用「脏标记 + 只重建屏幕可见瓦片范围」的全量重建，默认 7/15/30 FPS 刷新，3×3 角块拼贴 + 群系 z 叠层 + 图集单色化叠加层（`reports/02-gaia-maker/SUMMARY.md:25,37`、`REPORT.md:725-730,774`）【D】——说明在 8k 格规模下「全量重建可见区」在 Bevy 里都扛得住，蓝图的「增量脏块」是更稳的升级。

### 3.3 自定义渲染管线（Bevy 内）

- **`Material2d`**：0.18/0.20 均支持（`ColorMaterial`、自定义 `Material2d` + WGSL/WESL）；**`ExtendedMaterial2d`** 与 **`SpriteMaterial`/`MaterialExtension2d`** 是 0.20 新增（`pages/bevy-0-20.txt:337-376`）。
- **手工管线**：官方 `examples/2d/mesh2d_manual.rs`（0.18.1 存在）展示「mid level render apis + 自定义 pipeline」：自定顶点缓冲（加顶点色）、`Transparent2d`、`AddRenderCommand`、`DrawFunctions`、`ViewSortedRenderPhases`、`SpecializedRenderPipeline`、`PipelineCache`（文件头注释 `examples/2d/mesh2d_manual.rs:1-6`）。若自研实例批次，这就是模板；但要注意 0.19 起 RenderGraph 节点改为 `Core2d` 调度系统（§1.1）。
- **全屏后处理**：`examples/2d/bloom_2d.rs:23-33` 给出 2D Bloom 的最小写法：相机加 `Tonemapping::TonyMcMapface`（注释推荐用会去饱和到白的 tonemapper）+ `Bloom::default()` + `DebandDither::Enabled`，并让高亮物体颜色分量 > 1.0（HDR）。0.19 起后处理新增 `Vignette` 与 `LensDistortion`（`pages/bevy-0-19.txt:595-633`）；0.20 新增 2D 的 `ExtendedMaterial2d` 可做全屏材质。
- **九宫格/切片**：`SpriteImageMode::Sliced(TextureSlicer { border: BorderRect::all(..), center_scale_mode: SliceScaleMode::Stretch | Tile { stretch_value }, sides_scale_mode })`（`examples/2d/sprite_slice.rs:40-78`）——UI 面板的「九宫格贴图 + 噪点纹理 + 两层边框」（11 §6.1）可直接用 `ImageNode` 的 `image_mode` 或 `SpriteImageMode::Sliced` 实现，不必手写九宫格布局。
- **CRT/像素化后期**：社区有 `bevy_retro_shaders` 0.3.0（2026-12-04，151 下载）、`crtsim-bevy` 1.8.4、`bevy-realistic-crt` 0.1.0 等，均为小体量新项目；蓝图并未把 CRT 列为需求（10 §8 只要求「暖色光、材质层次、清晰轮廓」），**建议不引入，需要时自写 60 行全屏 WGSL**。

### 3.4 wgpu 直接渲染（备选对照路线）

- 版本：`wgpu` 最新 **31.0.1（2026-12-05，MIT/Apache，6,405 万下载）**；Bevy 0.18.1 的 `bevy_render` 依赖 `wgpu ^27`（naga 27），Bevy 0.20.1 依赖 `wgpu ^30`（`bevy_hanabi 0.20` 亦声明 `wgpu ^30`）【B】。若自研 wgpu 2D 渲染器，直接依赖 wgpu 31 与 winit 0.30.13（2026-12-08）即可，不必跟 Bevy 的 wgpu 版本绑定。
- **批量四边形的最小设计**（对照蓝图 10 §3.2 的 `Instance`）：每实例 `pos: [f32;2]`（8 B）+ `uv: [f32;4]`（16 B）+ `tint: [f32;4]`（16 B）+ `flip: u32` + `key: u32`（8 B）= **48 B/实例**；20,000 实例 = 960 KB/帧；索引缓冲只需 6 个 `u32`（`[0,1,2, 2,3,0]`）配合 `draw_indexed(0..6, 0, first..last)` 与实例步进（与 Bevy 内置做法同构，`bevy-0.18.1:crates/bevy_sprite_render/src/render/mod.rs:824-829,922`）。顶点着色器用 `vertex_index & 3` 生成四角（`sprite.wesl` 注释所述：`10 11 / 00 01`，`render/mod.rs` 索引注释）。比 Bevy 内置 80 B/实例省 40% 带宽【C】。
- **硬件/API 上限（wgpu 默认 limits，docs.rs `wgpu_types::Limits`，2026-12-17 抓取）**：`max_texture_dimension_2d = 8192`、`max_bind_groups = 4`、`max_bind_groups_plus_vertex_buffers = 24`、`max_vertex_buffers = 8`、`max_vertex_attributes = 16`、`max_uniform_buffer_binding_size = 64 KiB`、`max_storage_buffer_binding_size = 128 MiB`、`max_buffer_size = 256 MiB`、`max_storage_buffers_per_shader_stage = 8`、`max_sampled_textures_per_shader_stage = 16`；**`downlevel_defaults` 把 2D 纹理上限降到 2048、UBO 降到 16 KiB**；`downlevel_webgl2_defaults` 更低【A：`pages/wgpu_limits.txt:404-470,480+`】。→ 4 张 2048² 图集（每张 RGBA8 = 16 MiB）共 64 MiB，在默认 limits 内；4096² 单张即 64 MiB（`4096×4096×4 B`）【C】，high 档若 4 张全上 4096² 就是 256 MiB，与 10 §9.2 的「纹理内存总预算 128 MiB」冲突（见 RD-17）。
- **对照项目**：Veloren 用 Rust + wgpu + winit 自研 `voxygen` 渲染器（`reports/16-veloren/SUMMARY.md:4`）【D】，证明 wgpu 直写 3D/2D 可行，但代价是 UI、文本、拾取、输入全部自写——这正是蓝图把 wgpu 直写列为「M14 之后可选优化」的原因。Powder Toy 则给出另一个极端：612×384 像素网格、纯软件光栅、无 GPU 计算，渲染线程基于只读 `RenderableSimulation` 副本出帧（`reports/20-powder-toy/SUMMARY.md:4,14`）【D】——说明「模拟—渲染只读副本」的边界设计比 GPU 技术选型更根本。
- **结论**：**首选 Bevy 内置 `Sprite`（0.20 可加 `SpriteMaterial`）**；仅当原型 B4/B5 证明 20k 可见精灵在内置路径下达不到帧预算，或需要「每实例排序键 + 自定义打包」时，再在 `wb_render` 内写一个 wgpu 实例批次（约 400–600 行）并保持与 Bevy 渲染器共存（用 `RenderCommand`/自定义阶段项，而不是另起窗口）。

### 3.5 性能数字与上限速查表

| 项 | 数值 | 性质 | 来源 |
|---|---|---|---|
| Bevy `SpriteInstance` 大小 | 80 B/实例（3×vec4 + color + uv_offset_scale） | A | `bevy-0.18.1:.../render/mod.rs:188,414` |
| 自研紧凑实例 | 48 B/实例（pos8+uv16+tint16+flip/key8） | C | 按 10 §3.2 字段计算 |
| 20k 精灵实例上传量 | 1.6 MB/帧（内置）/ 0.96 MB/帧（紧凑） | C | 上两行相乘 |
| 索引缓冲 | 6 个 u32 共享（每批 `draw_indexed(0..6, 0, range)`） | A | `render/mod.rs:824-829,922` |
| 透明排序 | 0.18 `radsort` 基数排序；0.20 `sort_by_key`（稳定） | A | `core_2d/mod.rs:417-420` / `bevy-main:.../core_2d/mod.rs:369-370` |
| 排序键 | `Transform.translation.z`（f32） | A | `render/mod.rs:542` |
| wgpu 默认 limits | 2D 纹理 8192；UBO 64 KiB；SSBO 128 MiB；顶点属性 16；顶点缓冲 8 | A | `pages/wgpu_limits.txt:404-470` |
| wgpu downlevel limits | 2D 纹理 2048；UBO 16 KiB | A | `pages/wgpu_limits.txt:480+` |
| `bevy_light_2d` 上限 | 点光 82、聚光 64、遮挡体 128、raymarch 48 步、light map `Rgba16Float` | A | `bevy_light_2d/src/render/light_map/light_map.wesl:15-16`、`sdf.wesl:10`、`pipeline.rs:106` |
| 图集内存 | 2048² RGBA8 = 16 MiB；4096² = 64 MiB | C | 像素数×4 B |
| 字体图集 | 每个（字体句柄, 缩放后字号）组合各一张 | A | `bevy-0.18.1:crates/bevy_text/src/text.rs:262-268` |
| 20k 精灵 ×1 覆盖像素 | 7.68M px ≈ 3.7× 1080p（16×24 px） | C | 20,000×384 |
| 同类项目瓦片缓存 | Mindustry 30×30 chunk；bevy_ecs_tilemap 默认 64×64 chunk；Gaia Maker 8,192 格可见区全量重建 @7/15/30 FPS | D | `reports/12-mindustry/SUMMARY.md:23,69`；`pages/ecs_tilemap_src/src_map.rs:17`；`reports/02-gaia-maker/REPORT.md:725-730` |

---

## 4. 像素美术表现力（对应 10 §4–§8）

### 4.1 2D 光照生态：`bevy_light_2d` 源码拆解与同类对比

`bevy_light_2d`（0.9.0 对 0.18；0.11.0 对 0.20；MIT；319 star；累计 3.9 万下载）是当前 Bevy 生态最完整的通用 2D 光照 crate。克隆源码（`repos/ext-rendering/bevy_light_2d/`，main 分支 = 0.11.0 / Bevy 0.20）读出的事实：

- **组件模型**（`src/light.rs`）：相机标记 `Light2d { ambient_light, z_sorting }`；`PointLight2d { color, intensity, radius, falloff, cast_shadows }`（默认 1×1 白、radius 0.5、falloff 0.0）；`SpotLight2d { …, direction, inner_angle, outer_angle, source_width, cast_shadows }`；`LightOccluder2d` 提供矩形遮挡体（`src/occluder.rs`）。衰减采用 lisyarus 的「平方衰减」变体：`s = dist/radius`，`s>1` 返回 0，否则 `intensity·(1−s²)²/(1+falloff·s²)`（`src/render/light_map/light_map.wesl:112-119`）。
- **三段全屏 pass**：① SDF pass——每个片元遍历全部遮挡体求矩形 SDF 最小值，输出 `Rgba16Float`：`r = 有符号距离`、`g = 遮挡体最高 z`（`src/render/sdf/sdf.wesl:27-49`、`pipeline.rs:53`）；② light map pass——输出 `Rgba16Float`，从环境光起累加点光/聚光，对每个光做 SDF raymarch 软阴影，步长 `max(|sdf|, world_units_per_pixel)`、最多 **48 步**（`light_map.wesl:147-180`、`pipeline.rs:106`）；③ 合成 pass（`src/render/lighting/`）。
- **硬上限与 WebGL2 妥协**：`MAX_POINT_LIGHTS = 82`、`MAX_SPOT_LIGHTS = 64`（注释说明是为适配 WebGL2 的 4 KB `BatchedUniformBuffer`），`MAX_OCCLUDERS = 128`（每个遮挡体 32 B，4096/32 = 128）（`light_map.wesl:15-16`、`sdf.wesl:10`）。有 storage buffer 时用 SSBO，没有时退回定长 UBO 数组。
- **z 排序**：可选读取深度纹理，把遮挡体 z 与片元所在精灵的 z 比较，实现「树后的人不被照亮」类效果（`light_map.wesl:121-139`）。
- **能力缺口**：没有法线贴图、没有昼夜色表、没有季节色调、没有 AO；只有「环境光 + 点光/聚光」的加法光照。这正是蓝图 10 §5 需要而它不提供的部分。

其他候选：`bevy_lit` 0.10.0（Bevy 0.18.1）/0.11.0（0.19），提供 `PointLight2d`/`SpotLight2d`/`TextureLight2d`、任意 `Mesh2d` 可挂 `LightOccluder2d`、按相机调阴影软度、类 Terraria 的「光穿透」效果，仅 WebGPU 的 Web 支持（README，`pages/bevy_lit_README.md`）；`bevy_firefly` 0.18.4/0.19.0；`bevy_fast_light` 0.10.0（0.18）/0.11.0-rc.3（0.19）；`bevy_2d_screen_space_lightmaps` 0.19/0.20 许可证为 **non-standard**，不采用。

**对蓝图 `lighting.wgsl` 的落地建议**：
1. 0.18 用 `.wgsl`（Bevy 扩展方言），0.20 改 `.wesl`；逻辑可保持 10 §5.1 的 `albedo + normal + shadow + lights` 四输入。
2. 输出目标用 `Rgba16Float`（与 `bevy_light_2d` 一致），再 tonemap；这样 Bloom（`bloom_2d.rs` 的 HDR 颜色 >1.0）和昼夜高光才有余量。
3. 点光数据在桌面用 storage buffer（wgpu 默认每阶段 8 个 SSBO、单绑定 128 MiB），WebGL2 回退 UBO；**128 盏 × 32 B = 4 KiB 恰好卡在 WebGL2 4 KB 上限**，桌面无此约束【C】。蓝图的 64（high 128）上限在桌面可行，但需在原型 B7 实测 uniform 打包与循环开销。
4. 阴影：蓝图选择「斜切 alpha 四边形 + 半分辨率 shadow buffer，8 步 ray-march」，`bevy_light_2d` 给出的是 SDF 软阴影（48 步）。二者可二选一或分档（low：斜切；high：SDF）。注意蓝图明确「不做逐墙遮挡，点光穿墙是已知取舍」，而 SDF 方案默认就是遮挡光照——这是设计取舍，不是实现细节（RD-16）。

### 4.2 法线贴图、昼夜、季节与调色板

- **法线光照**：生态内没有开箱即用的「2D 法线贴图 + 点光」Bevy crate（`bevy_light_2d`/`bevy_lit` 都不读法线），必须自研。10 §5.1 的着色器骨架（`diffuse = max(dot(n, sun), 0)`，`c = a·(ambient + sun_color·diffuse·sh)`，点光按 `(1 − d/radius)·intensity` 累加）在 0.18 的 WGSL 方言下可直接使用；但要注意 **sRGB/线性**：albedo 纹理若是 sRGB 采样则自动转线性，光源色应在线性空间相加后再 tonemap（[推断/建议]）。法线贴图来源：瓦片手绘高度图 → 烘焙（可用 `image` 0.25.10 自行做 Sobel 差分），精灵按 alpha 边缘 + 亮度自动生成，巨兽/建筑手绘（与 10 §5.1 一致）。
- **昼夜与季节**：属于纯视图状态。10 §5.2 的四时段表与 §5.5 的季节色偏表可全部做成 uniform（`sun_dir: vec3`, `sun_color: vec3`, `ambient: vec3`, `season_tint: vec4` + `season_mode: u32`），在片元末尾做一次 soft-light/multiply 混合，并且**只作用于 L0–L5**；实现上可用 `RenderLayers` 把 L8/L9 与 UI 放到不经过光照/季节 pass 的层（与 10 §1 的「季节色不叠在人身上」一致）。
- **调色板 swap / LUT**：在 crates.io 搜索「bevy palette swap」未发现可用的维护中 crate【B】。两条可行路线：① **索引色 + 调色板纹理**：美术导出 8-bit 索引图 + 64 色 LUT（256×1 `Rgba8Unorm`），片元 `color = textureSample(palette, pal_idx)`；换季/换阵营只换 LUT 或做 `pal_a→pal_b` 插值。优点是天然满足「全图 ≤ 64 色」检查；缺点是图集不能直接混用 RGBA 帧。② **3D LUT 调色**：渲染后对全屏做 17³/33³ LUT（像 HD-2D 的调色），不改变美术资产格式。建议：资产仍出 RGBA 图集（10 §7.4 的 64 色表作为画师约束 + CI 检查），运行期用 LUT/调色板纹理做换色与受击闪白；0.20 可用 `SpriteMaterial` 在 sprite 着色器里直接换色，0.18 则放进自研批次或 `Material2d`。
- **描边/受击闪白**：描边（`#2a1a12`、1 px、不抗锯齿）按 10 §7.5 直接画进资产；受击闪白两种做法：`Sprite.color` 乘性 tint 只能压暗/染色，要「闪白」需在着色器里 `mix(sample, vec4(1), flash)`（0.20 `SpriteMaterial` 的 `sample_final_color` 正好合适）或在 0.18 用 `Material2d` 版本；不推荐预烘焙白色剪影帧（图集翻倍）。`bevy_edge_detection_outline` 0.4.1（2026-07-12，1,023 下载）是屏幕空间描边后处理，可选但非必需。

### 4.3 阴影、水波与后期

- **阴影**：见 §4.1；斜切投影公式 `shadow_len = height_m / tan(elevation)` 与 45° 上限（10 §5.4）是纯 CPU/顶点生成，不依赖任何 crate。
- **水面/流动**：蓝图的水面方案（与地面共用顶点 + `water` 子索引 + 深度分段 alpha + 岸线泡沫 + 冰面换材质，10 §2.4）与 Bevy 的 `Mesh2d` 完全兼容；波纹用片元着色器滚动 UV（`uv.x += display_time * speed`）+ 2 帧波形交替即可，不需要独立 crate。若要「每格独立动画帧」，可参考 `bevy_ecs_tilemap` 的做法：把 `anim_start/anim_end` 写进实例的 `texture.z/w`，在着色器里按时间取模（`pages/ecs_tilemap_src/src_render_extract.rs:264-274`）。注意**动画时间必须来自「显示时钟」uniform 而不是 `Time`**，否则高倍率与截图回归不可控（10 §0 时间三源）。
- **后期**：Bloom 用 Bevy 内置（`bloom_2d.rs`）；CRT/扫描线/像素化社区 crate 都很小（`bevy_retro_shaders` 0.3.0 等），蓝图未要求 CRT，不引入；若要「全屏像素化」可直接把世界渲染到低分辨率 RT（§2.1 模式 B）。0.19+ 自带 Vignette/LensDistortion，若升级 0.20 可直接用相机组件开暗角。

### 4.4 粒子

- **`bevy_hanabi`**（0.18.0 对 0.18，wgpu 27；0.20.0 对 0.20，wgpu 30；MIT/Apache；1,464 star；26.4 万下载）：GPU compute 粒子，CPU 干预极少；README 自述「仍处于重度开发中，适合中等规模特效」；wasm 仅 WebGPU 可用（自 v0.13 起）；特性表支持恒定/爆发/重复爆发、圆/球/锥形初始化、欧拉积分、重力/径向/切向力、阻力、生命周期内尺寸与颜色变化、带贴图 quad、拖尾/缎带、2D 与 3D 相机、HDR+bloom；**不支持碰撞**（`pages/bevy_hanabi_README.md:18-20,135-190`）。
- **`bevy_enoki`**（0.6.0 对 0.18；0.8.0 对 0.20；135 star）：2D 粒子系统，带自定义材质 trait，主打 wasm/移动端可用【B】。
- **对蓝图的建议**：L7 的雨/雪/烟/火/浪花若要求「与快照一致、可截图回归」，应写成**无状态着色器粒子**（位置 = f(显示时间, 视图哈希)，不累积状态），这样暂停/倍率/截图都确定；`bevy_hanabi` 的粒子状态累积在 GPU 上，截图回归只能按 10 §10.1 的规定「粒子关闭」时进行。因此：MVP 用自研无状态粒子（1 个 quad 实例批次 + 解析轨迹）；hanabi 仅作为非基准的装饰特效可选（RD-18）。

### 4.5 半透明与 Y 排序（与 §3.1 呼应）

- 蓝图 `SortKey(i64, u8, u64)` 量化到 1/256 格，先比脚点 y、再比 Layer、再比稳定 ID；每帧对可见实例做插入排序（近有序 O(n)），顺序写入 `Batch.order`（10 §3.4）。
- 在 Bevy 内置 sprite 路径下必须映射到 f32 z。按 10 §1 的 10 个图层各占一个 z 带（如 L4 = 4000，L5 = 5000），层内 20k 个名次 × 1e-3 = 20 个 z 单位，仍在正交相机 near/far（默认 ±1000 量级）内；但 f32 在 z≈5000 处的分辨率约 5e-4，名次间隔 1e-3 只剩 1–2 个 ULP，**存在精度风险**（[推断] 建议实测；或把层带压到 0–100 范围，并保证相机 near/far 覆盖）。更稳的是自研批次用整数排序键。
- 半透明特例：L5 树冠/屋顶 0.92；被 L5 遮挡 >60% 的选中对象把覆盖精灵降到 0.45（10 §1）——需要视图侧做一次「遮挡检测」（可用脚点与覆盖精灵矩形相交面积估算，[建议]）。Bevy 的 alpha 混合按阶段项顺序进行，L4/L5 分层排序即可自然实现。

### 4.6 程序化地形瓦片与 autotile

- **三种主流做法**：① **角块拼贴（3×3 corner / 5 角型）**：Gaia Maker 的实测方案——每格按自身与 8 邻的群系层级（z）决定叠哪些层，每层按四角与邻居同层连通性从 5 种角块变体里选索引，资产只需 6×8 图集即可得到平滑过渡（`reports/02-gaia-maker/REPORT.md:730`）【D】；② **Terrain Set 位掩码**：Godot 4 的三种模式「Match Corners and Sides / Match Corners / Match Sides」对应旧的 bitmask autotile，每块瓦片配置 peering bits 决定与邻格的匹配关系（`pages/godot_tilesets.txt:377-383,408-425`）【A】；③ **blob / 47 格与 Wang tiles**：8 邻域位掩码 256 种在旋转/翻转对称归并后是 47 种（业界称 blob tiles，[归纳]），边缘 Wang tiles 按每边「同/异」组合（16 种，对称后更少）。本次调研尝试抓取 cr31.co.uk 的 Wang/Blob 参考页时 TLS 握手失败（见 §11 缺口），故未取得该页直接引用。
- **与蓝图对照**：蓝图规定「每材质 3 变体 + 与相邻生境 4 个过渡帧，过渡用角点平均而非硬边」（10 §7.6）——这是**顶点色双线性 + 4 帧过渡贴图**的轻量混合方案，比 47 格 blob 省资产得多；建议保留，并只在「同一生境边界需要清晰轮廓」时引入 4-bit 角掩码（16 变体）。原型中建一个 3 生境交界的小块验证接缝与棋盘格（配合 10 §2.1 的共享角点）。
- **工具**：`bevy_ecs_tilemap` 不内置 autotile；`bevy_entitiles` 0.12.0（2024-11，停更）与 `bevy_map_autotile` 0.6.0（2026-02-25，1,329 下载，Tiled 兼容）可参考【B】；我们的 autotile 索引在 CPU 侧生成（每格一个 u16 图集索引），与渲染库无关。

### 4.7 地图分层与 LOD 的渲染实现

- 蓝图 LOD 三档（远景 <4 px/格：512² 缩略图 + 4×4 聚合块；中景 4–16 px/格：4×4 chunk 合并网格 + 紧凑精灵；近景 ≥16 px/格：全细节）带滞回（4.0/3.2、16.0/12.8）。渲染侧要点：① LOD 切换是**换表示**（despawn 个体、spawn 聚合块/合并网格），不只是改 `Visibility`；② 聚合块 `AggCell { members: SmallVec<[PersonId; 8]> }` 保证 `drawn == roster.len()`；③ 中景 4×4 chunk 合并网格需要监听子块 `revision`，任一子块脏则整张合并网格重建（成本是单块的 16 倍，必须纳入 §2.2 的 2 ms/帧预算）。
- 参考实现：Gaia Maker 用 `InScreenTileRange`（相机居中时按缩放与窗口算可见矩形）+ 脏标记全量重建可见区，默认 7/15/30 FPS；说明在数千格规模下 Bevy 直接 spawn `Sprite` 完全可行（`reports/02-gaia-maker/REPORT.md:725-730`）【D】。Mindustry 用 30×30 chunk + 静态建筑 `SpriteCache` + 空闲建筑休眠（`reports/12-mindustry/SUMMARY.md:23`）【D】。蓝图 32×32 分块与它们同量级。
- Bevy 侧的「可见性」：`ViewVisibility` 由 Bevy 的视锥/可见性系统维护，`extract_sprites` 只提取可见实体（`bevy-0.18.1:crates/bevy_sprite_render/src/render/mod.rs:337-352`）；但 **Bevy 不会替你 despawn 不可见实体**——若把 20 万乡民全部 spawn 成 `Sprite`，ECS 开销与提取成本照样存在。蓝图「远景不画个体、中景紧凑精灵、近景全细节」的实体池策略必须在 `wb_app` 的 SnapshotSync 层实现（只把当前档位需要的实体映射为 Bevy 实体）。

### 4.8 选型结论（美术表现力）

| 能力 | 首选 | 备选 | 不采用 | 依据 |
|---|---|---|---|---|
| 2D 光照 | 自研单一 `lighting` pass（法线+昼夜+季节+点光+阴影），SDF/衰减借用 `bevy_light_2d` 公式 | `bevy_light_2d` 0.9/0.11 直接依赖（若砍掉法线/昼夜需求） | `bevy_2d_screen_space_lightmaps`（许可非标准） | §4.1 |
| 阴影 | 斜切四边形（low）/ 半分辨率 shadow buffer（medium）/ SDF raymarch（high，可选） | `bevy_light_2d` 的 SDF 方案 | 逐墙遮挡 | §4.1、10 §5.4 |
| 调色板/LUT | 资产 64 色约束 + 运行期 LUT/调色板纹理 | 3D LUT 全屏调色 | 无维护中的专用 crate | §4.2 |
| Bloom | Bevy 内置 `Bloom` + HDR + `Tonemapping::TonyMcMapface` | — | 第三方 bloom | `examples/2d/bloom_2d.rs` |
| 粒子 | 自研无状态着色器粒子（确定性） | `bevy_hanabi` 0.18/0.20（装饰）、`bevy_enoki` 0.6/0.8 | 需要物理碰撞的粒子系统 | §4.4 |
| autotile | 顶点色角点平均 + 4 过渡帧（蓝图原方案） | 4-bit 角掩码 16 变体；`bevy_map_autotile` 参考 | 47 格 blob（资产成本高） | §4.6 |
| LOD | 蓝图三档 + 实体池（只 spawn 当前档位） | — | 用 `Visibility` 假装 LOD | §4.7 |

---

## 5. 动画（对应 10 §3.3、§6）

### 5.1 帧动画机制与三种时钟

- Bevy 官方 `examples/2d/sprite_animation.rs` 给出最小实现：`AnimationConfig { first_sprite_index, last_sprite_index, fps, frame_timer: Timer }`，每帧 `frame_timer.tick(time.delta())`，到点则 `sprite.texture_atlas.as_mut().index` 前进/回绕（`bevy-0.18.1:examples/2d/sprite_animation.rs:33-71`）。它用 `Time`（真实帧时间），只适合演示——蓝图 10 §0 规定「时间三源」：模拟时间（位置插值、太阳）、显示时间（步态、闪烁，限速）、真实时间（即时特效）。**实现上必须自建 `DisplayClock` 资源**（例如 `display_time += min(sim_rate, 4.0) × dt_real`，与 10 §5.2 光照相位同源），所有循环动画（idle、水纹、火苗、风摆）由 `display_time` 推导；事实动画由快照事件 tick 触发（§5.6）。
- 蓝图 Gait（10 §6.2）：相位 = 累计位移 ÷ 步幅；实现要点是视图侧保留 `last_display_pos`，`d = (pos − last).length() × CELL_M`，`d ≤ 0.001` 直接返回（相位冻结），`phase = ((dist_m / stride_m × 6.0) as u32 % 6)`；朝向由最近一次水平位移符号决定并缓存。**节拍绝不能加到实体位置上**（前作教训，10 §6.1）。
- 高倍率降帧（10 §6.5）是一个从实测倍率派生的 `AnimLod`：`Full`（1×–4×）、`KeyframesOnly`（≥10×）、`BoundaryOnly`（≥50×）。它是纯视图枚举，不进入内核。
- 确定性：动画相位应是「快照 + 显示时钟」的纯函数；不要用 `frame_count += 1` 的逐帧累加（帧率不同结果不同），否则截图回归与回放对不上。

### 5.2 Aseprite 管线：`aseprite-loader` 源码事实与双轨建议

- **格式规范**（`pages/ase_file_specs.md`，2026-12-17 抓取）：Tags Chunk（`0x2018`，第 315 行）、Slice Chunk（`0x2022`，第 463 行）；slice flags 中 `1 = 9-patches slice`、`2 = has pivot information`（467-468 行），pivot X/Y 相对 slice 原点（485-486 行）。
- **`aseprite-loader` 0.4.2**（2026-02-19；MIT OR Apache-2.0；零拷贝、禁 unsafe；3,510 行 Rust）：
  - 入口 `AsepriteFile::load(&[u8])`，访问器 `size()`、`tags()`、`layers()`、`frames()`、`image_count()`、`slices()`（`repos/ext-rendering/aseprite-loader/src/loader/mod.rs:130,226-242,399`）；
  - `render_frame(frame, &mut rgba, &LayerSelection)` 逐帧合成（`:287`）；`select_layers_by_name(&["L1_body", …])` 可按蓝图 10 §7.8 的图层命名选层（`:259`）；`combined_frame_image` 合并帧（`:268`）；
  - `Tag { frames: RangeInclusive<u16>, animation_direction, animation_repeat, color, name, user_data: Option<UserDataChunk> }`（`src/binary/chunks/tags.rs:19-27`）；
  - `SliceChunk { name, flags, slice_keys }`，`SliceKey { frame_number, x, y, width, height, nine_patch: Option<NinePatch>, pivot: Option<Pivot> }`（`src/binary/chunks/slice.rs:11-37`）。
- **Bevy 接入**：`bevy_aseprite_ultra` 0.8.2（Bevy 0.18，2026-02-21；MIT；207 star；3.9 万下载）直接加载 `.aseprite` 二进制、支持热重载、slices 带 pivot 偏移（docs.rs 0.8.2 构建失败，可查 0.6.1 文档；0.10.0 对 0.20）；`bevy_mod_aseprite` 0.14.0（Bevy 0.18）/0.15.0（0.19）为另一选择【B】。
- **建议采用双轨管线**：
  1. **发布管线（确定性、零运行时解析）**：`.aseprite` 源 → 构建期 `tools/pack_atlas`（用 `aseprite-loader` 读帧/图层/tag/slice pivot，或读 Aseprite 导出的 PNG+JSON hash）→ `atlas_*.png + atlas_*.ron`（2 px gutter、POT、帧名与锚点）。好处：可跑 10 §7.8 的四项图集校验；运行时只依赖 RON；图集可跨文件重新打包。
  2. **开发管线（可选 feature）**：运行时直接加载 `.aseprite` 热重载（bevy_aseprite_ultra），只用于美术迭代，不进基准与发布构建。
  3. 把「PIVOT 图层」升级为 **Aseprite slice 的 pivot**（解析器原生支持），PIVOT 图层保留为画师兜底；九宫格面板也可用 slice 的 9-patch 信息（RD-07）。

### 5.3 状态机驱动动画

- 蓝图 10 §3.3 的 `Action → AnimState` 映射表应落成数据文件（如 `assets/art/anim_map.ron`）：每个 Action 映射到 `anim` 名、帧数、播放规则（循环/距离驱动/事件驱动）、关键帧索引、事件帧；`wb_data::validate()` 校验 `anim` 在 `atlas_entities.ron` 中存在且帧数一致。这样新增物种/动作只改 RON（铁律 7）。
- **`bevy_spritesheet_animation`** 6.1.0（Bevy 0.18，2026-01-21）/8.0.1（Bevy 0.20，2026-10-21；MIT；127 star；3.2 万下载）：`AnimationBuilder` 支持 `AnimationDuration::{PerFrame, PerRepetition}`、`AnimationRepeat`、`AnimationDirection`（含 PingPong）、`Easing`、多 `Clip` 串联（每段独立参数）、在指定点或结束时触发 `AnimationEvent`、进度查询（`pages/bevy_spritesheet_animation_README.md:19-20,101-154,369-373`）。若美术只出规则 spritesheet，它可省掉手写播放器；若走 Aseprite 管线则功能重叠。
- `micro_banimate` 最新 0.14（0.19）/0.15（0.20），无 0.18 最新版；`bevy_animation_graph` 0.10.0（0.18）/0.11.0（0.19）是节点图动画，过重；`bevy_animations`（2024-11，停更）不用。
- **结论**：自建小型 FSM（`enum AnimState` + 每实体 `AnimPlayer { state, frame, t, key }`，约 200 行）为主；`bevy_spritesheet_animation` 作为「纯图集动画」的备选。

### 5.4 骨骼 / 切片动画

- **Spine 生态现状**：`bevy_spine` 0.10.1（2024-07-04，Bevy ^0.14，许可 `NOASSERTION`，130 star）不可用；`spine_bevy` 0.3.0（2026-12-13，Bevy ^0.20，MIT，仅 53 次下载，MSRV 1.99）与 `spine2d` / `spine2d-bevy` 0.6.0（2026-12-09，非官方纯 Rust Spine 4.3 运行时）都是调研当周才出现的新项目；Spine 运行时受 Esoteric Software 商业许可约束（[归纳]，未抓取其许可页，列入 §11 开放问题）。**结论：不采用**。
- **替代方案（蓝图已具备）**：10 §7.2 规定巨兽「主体 ≤ 64×48，翼/触腕分段单独出图，按相位差摆动」——这是切片动画；再加程序化呼吸缩放、受击抖动、朝向翻转即可覆盖 MVP。`catchlight` 0.13.0（2026-12-16，2.5D 网格变形，61 下载）过新；`bevy_2d_inverse_kinematics` 0.5.0（2025-10，5,467 下载）只在需要 IK（如挥砍手臂指向目标）时考虑。
- 若未来确需骨骼：优先自研 2D 网格蒙皮（顶点着色器按骨骼矩阵加权），避免商业运行时许可与生态锁定。

### 5.5 程序化动画（补间、弹性、相机）

- `bevy_tweening` 0.15.0（Bevy 0.18，2026-01-31）/0.17.0（Bevy 0.20，2026-11-01；MIT/Apache；582 star；19.2 万下载）：`Tween<T>` + `Lens`，带 `EaseFunction`（含 Elastic/Back 等）。用于 UI 面板滑入/淡出、提示条、选中环脉冲、相机聚焦过渡。
- **相机跟随**（11 §2.4）：指数平滑，响应速度 ∝ sqrt(实测倍率)；切换对象、暂停、帧间隔 ≥160 ms、距离 >3 格时立即对齐模拟位置。边界钳制可参考 `bevy_pancam` 的 `clamp_to_safe_zone`（把视口四角夹在 AABB 内）与 `max_scale_within_bounds`（`repos/ext-rendering/bevy_pancam/src/lib.rs:183-225`）。`smooth-bevy-cameras` 0.14.0 停在 Bevy 0.16，不采用。
- 弹性效果可直接用 `EaseFunction::Elastic*`，或自写阻尼弹簧（半隐式欧拉两行）。
- 帧率控制：`bevy_framepace` 0.21.0（0.18）/0.23.0（0.20）用于限帧（低功耗/后台）；基准与截图回归时关闭。

### 5.6 事件帧（命中帧 / 音效帧）

- **权威顺序**（10 §6.3）：事实动作的起止以模拟事件为准——收割从「接触」到 `custody::transfer` 回执；卸下从「到达容器且回执提交」到 `carrying` 清空；敲击从「到达工地」到「进度变化」；交接瞬间才换手持物；受击/命中帧对齐裁决 tick。**因此事件帧不是从动画时间轴反推动作，而是模拟事件驱动动画从关键帧开始/结束**。
- 实现：`SnapshotSyncPlugin` 把快照里的 `fx_events: Vec<FxEvent>`（含 `tick、entity、kind、phase`，如 `HitLanded`、`TransferCommitted`、`JobProgress`）转成 Bevy 事件；`AnimDriver` 收到后把对应实体切到目标 `AnimState` 并设起始帧为关键帧（接触/落锤/受击帧），播放速度按 tick 时长换算。高倍率下直接跳到终点帧（与 10 §6.5 一致），保证「拍数少但不拍错」。
- **纯装饰事件**（脚步声、挥砍风声）与模拟无关：用 `frame → sfx` 表（RON）在帧号变化时触发，按实测倍率限频；若用 `bevy_spritesheet_animation` 可挂 `AnimationEvent`。Aseprite tag 的 `user_data` 已被 `aseprite-loader` 解析（`tags.rs:27`），可作为每帧事件标记的来源（[建议]）。
- 示例（建议的 RON 形态）：

```ron
// assets/art/anim_map.ron（建议）
AnimMap(
  entries: [
    (action: "Harvest", anim: "work_gather", frames: 4, clock: EventDriven, key_frames: [1, 2],
     sfx: [(frame: 1, sound: "hoe_hit")]),
    (action: "Fight",   anim: "fight",       frames: 4, clock: EventDriven, key_frames: [2],
     sfx: [(frame: 2, sound: "blade_hit")]),
    (action: "Idle",    anim: "idle",        frames: 4, clock: DisplayClock(2.0), stagger: 64),
  ],
)
```

### 5.7 选型结论（动画）

| 能力 | 首选 | 备选 | 不采用 | 依据 |
|---|---|---|---|---|
| 帧动画播放 | 自建 `AnimPlayer` + 数据驱动 `anim_map.ron` | `bevy_spritesheet_animation` 6.1/8.0 | `micro_banimate`（无 0.18 最新版）、`bevy_animations`（停更） | §5.1–5.3 |
| Aseprite 解析 | `aseprite-loader` 0.4.2（构建期） | `bevy_aseprite_ultra` 0.8.2/0.10.0（开发期热重载） | 手写解析器 | §5.2 |
| 锚点/脚点 | Aseprite slice pivot（导出进 atlas.ron） | PIVOT 图层（像素标记） | 运行时每帧测量 | §5.2 |
| 事件帧 | 模拟事件驱动关键帧 + 帧→音效表 | `AnimationEvent` | 动画时间轴反推事实 | §5.6 |
| 骨骼 | 切片动画 + 程序化相位（蓝图方案） | 自研 2D 网格蒙皮（远期） | `bevy_spine`、`spine_bevy`/`spine2d`（2026-12 新项目 + 许可风险） | §5.4 |
| 补间 | `bevy_tweening` 0.15/0.17 | 自写弹簧 | `smooth-bevy-cameras`（停在 0.16） | §5.5 |

---

## 6. UI 与中文文本（对应 11）

### 6.1 `bevy_ui` 现状（0.18.1 实测 API 与 0.20 增量）

- **架构**：`bevy_ui` 是 ECS 实体节点树（保留式），布局用 **taffy**（crates.io 依赖表实测 `bevy_ui 0.18.1` 与 `0.20.1` 均依赖 `taffy`）；0.18.1 已拆成 `bevy_ui`、`bevy_ui_render`、`bevy_ui_widgets` 三个 crate，另有实验性的 `bevy_feathers` 主题控件；无障碍经 `accesskit`（0.18：0.21；0.20：0.24）。**「bevy_ui v2」不是 0.18/0.19/0.20 发布说明中的官方名称**，建议蓝图 02 §1.2 改写为准确表述（RD-10）。
- **0.18.1 实际类型**（蓝图 11 §8 代码需按此修正）：
  - `Node` 结构体字段含 `border_radius: BorderRadius`（`bevy-0.18.1:crates/bevy_ui/src/ui_node.rs:741`）——**`BorderRadius` 不再是独立组件**（0.17→0.18 迁移指南明确列出）；
  - `BorderColor::all(color)` 仍是组件辅助函数（`ui_node.rs:2266`）；
  - `BoxShadow::new(color, x_offset, y_offset, spread_radius, blur_radius)`，参数 5 个，`ShadowStyle` 为字段结构（`ui_node.rs:2780-2828`）——**没有 `CssBoxShadow` 类型**；
  - `ImageNode { color, image, texture_atlas: Option<TextureAtlas>, flip_x, flip_y, rect: Option<Rect>, image_mode }`（`crates/bevy_ui/src/widget/image.rs:15-38`）——**没有 `UiImage`**；
  - `Text::new(impl Into<String>)`（`widget/text.rs:110-117`）、`TextShadow`（`widget/text.rs:147`）；
  - `Button` 组件（`widget/button.rs:9`）——**没有 `ButtonNode`**；
  - `UiScale(pub f32)` 资源（`crates/bevy_ui/src/lib.rs:119`）；`TextReader`（`crates/bevy_text/src/text_access.rs:51`）——**没有 `TextUiWriter`**；
  - 指针事件用观察者：`.observe(|ev: On<Pointer<Click>>, ...| …)`（`crates/bevy_picking/src/lib.rs:20,60`、`crates/bevy_ui_widgets/src/button.rs:49`），而不是 `On::<Pointer<Click>>::run(...)`。
- **0.19/0.20 增量**：0.19 新增基础文本输入 `EditableText`（`pages/bevy-0-19.txt:491-500`）；0.20 新增 `Val::Em/Rem`（`EmSize`/`RemSize`，默认字号改为 `rem(1)`，`pages/bevy-0-20.txt:428-437`）、`FixedNode`、椭圆圆角、`InlineBox`/`InlineImage`、`UiAntiAlias`、上下文主题。
- **内置控件覆盖**：`bevy_ui_widgets` 在 0.18 提供 Button、Checkbox、Radio、Menu 等；文本输入要到 0.19 的 `EditableText` 才进核心，0.18 若需要搜索框/改名框，需 `bevy_ui_text_input` 0.7.0（2026-01-29，2.27 万下载）或 `bevy_simple_text_input` 0.15.0（2026-06-19，6.6 万下载）或自写；IME 事件 `Ime` 在 `bevy_window` 已有（`crates/bevy_window/src/lib.rs:41,117`），11 §6.3「组合中的按键不触发快捷键」需自行在输入处理里过滤 IME 组合态。

### 6.2 `bevy_egui`：定位与真实案例

- 版本：0.39.1（Bevy 0.18，egui 0.33，2026-02-06）/0.43.2（Bevy 0.20，egui 0.36，2026-12-11）；MIT；1,453 star；327 万下载；桌面/Web、剪贴板、多窗口/分屏、paint callback、accesskit、移动端虚拟键盘（README 自述仍粗糙）。
- **Gaia Maker 实测经验**（Bevy 0.15 + bevy_egui 0.33，`reports/02-gaia-maker/REPORT.md:777-793,824`）【D】：17 个面板全部用 egui（工具栏、统计曲线、地图/小地图、帮助、存档等）；字体从 `.otf.gz` 解压后注入 egui（`:779`）；每个 egui 窗口把占用矩形写入 `OccupiedScreenSpace`，地图输入据此判断「鼠标是否在 UI 上」，并用于相机居中偏移（`:774,824`）；小地图以 `egui::ColorImage` + NEAREST 纹理刷新。它证明了 egui 做「重数据面板」的效率，也说明要自己处理 UI 遮挡与字体。
- **取舍**：egui 是即时模式、自带 tessellation 与独立 pass，做「珐琅玻璃 + 黄铜双线 + 羊皮纸噪点」这类定制 HUD 样式比 `bevy_ui` 更费劲；其文本栈独立于 Bevy 文本，中文字体需另行注册；IME 支持有限。**建议：玩家可见 HUD/工具栏/观察器/聚落面板用 `bevy_ui`（与 11 的 8 px 栅格、六视口、图标图集、theme.ron 对齐）；`bevy_egui` 只用于 debug 构建的检查器与性能面板（`bevy_inspector_egui` 0.36.0/0.38.0 已依赖 egui），或开发期快速原型。**

### 6.3 其他 UI 框架

- `bevy_flair` 0.7.0（0.18）/0.9.0（0.20，MIT，175 star）：用 CSS 文件给 `bevy_ui` 上样式；若团队想用 CSS 思维写主题可考虑，但本项目主题只有 9 个颜色令牌 + 圆角 + 间距（11 §6.1），自写 `Theme` 资源（11 §8.2）更轻。
- `bevy_lunex` 0.6.0（0.18）/0.7.0（0.19，4.4 万下载）：自研保留式布局引擎，脱离 `bevy_ui`，不采用为主 UI。
- 结论：**不引入第三方 UI 框架作为主 UI**。

### 6.4 字体与中文文本

- **Bevy 文本栈**：0.18.1 为 **cosmic-text 0.16**（`shape-run-cache`，`bevy-0.18.1:crates/bevy_text/Cargo.toml:35`）；0.20.1 换成 **parley 0.13 + swash 0.2.6**（`bevy_text` 依赖；主仓库 `crates/bevy_text/Cargo.toml:44-45`）。`FontLoader` 只接受 `ttf`/`otf`（`font_loader.rs:39-41`），`Font::try_from_bytes` 用 `FontRef` 校验（`font.rs:28`）——**不支持 BMFont `.fnt` 位图字体**；位图字体需 `bevy_image_font`（最新 0.14.0 对应 Bevy 0.20，较新）或自绘。
- **`TextFont` 字段**（`bevy-0.18.1:crates/bevy_text/src/text.rs:252-275`）：`font`、`font_size`、`weight`（仅可变字重字体）、`font_smoothing`、`font_features`（OpenType）。文档两条关键警告：① `font_size` 会乘窗口缩放因子与 `UiScale`，但不乘实体 `Transform` 与相机投影；② **每个（字体句柄, 缩放后字号）组合都会新建一张字体图集，可能严重影响性能**。字体图集以 `cosmic_text::CacheKey`（含亚像素偏移）为键（`font_atlas.rs:25`）→ 非整数坐标/多字号会放大图集条目。
- **像素风文字**：`FontSmoothing::None`（`text.rs:724-738`），且 Bevy 在该模式下把字体图集采样器设为 nearest（`font_atlas.rs:48-49`）；注释建议配合 `UiAntiAlias::Off`（0.20 才有）与 `Msaa::Off`。`TextLayout { justify, linebreak }`（`text.rs:118-126`）控制对齐与换行。
- **中文像素字体对比**（均 2026-12-17 抓取 README）：

| 字体 | 许可 | 字号 | 覆盖/特点 | 结论 |
|---|---|---|---|---|
| **Fusion Pixel Font 缝合像素字体** | OFL-1.1（构建程序 MIT） | 8/10/12 px，等宽/比例两版 | 泛拉丁 + 泛 CJK（简/繁/日/韩）；以 Ark Pixel 为基础，缝合 Misaki、MisekiBitmap、BoutiqueBitmap7x7/9x9、Cubic 11、Galmuri；自述为 Ark Pixel 的「过渡方案」 | **首选（UI 小字/像素标题）** |
| **Ark Pixel Font 方舟像素字体** | OFL-1.1（构建 MIT） | 10/12 px（16 px 已废弃，最后含 16 px 版本 2026-09-01） | 自述「仍缺少大量字符、积极开发中」；等宽版半宽/全宽固定、可严格对齐；10/12 px 建议过渡到 Fusion | 备选（偏好等宽对齐时） |
| Cubic 11 俐方體11號 | OFL-1.1 | 12 px | 基于 M+ gothic 12r；常用国字 4808、Big5 第一字面 5401、GB2312 L1；繁体为主 | 备选（繁体/注音） |
| Zpix 最像素 | **商业授权（商用 USD $1000/单产品）** | 12 px（11+1 padding） | 22,237 字 | **不采用** |
| Noto Sans SC / Noto Serif SC | OFL | 矢量任意字号 | 实测单字重 OTF：8,331,336 B（Sans Regular，约 7.95 MiB）/ 11,771,476 B（Serif SemiBold，约 11.23 MiB） | **首选（正文/长文本）** |
| JetBrains Mono / Sarasa Mono SC | OFL（11 §6.2 已列） | 矢量 | 数字等宽 | 保留 |

- **建议**：若 UI 走「像素完美」路线，主字体用 **Fusion Pixel 12 px**，字号只开 `12 / 24` 两档（`FontSmoothing::None`，整数坐标，避免多档字号撑爆字体图集）；若走「高分辨率矢量 UI」，正文用 **Noto Sans SC 13/16 两档**，数字用等宽字体。两者不要在同一界面混用超过 2 个字体句柄。
- **SDF 字体**：生态空缺——`kayak_font` 0.5.0（2024-02，为 Kayak UI 的 SDF 字体）停更，`bevy_instanced_text` 0.1.2（2026-12-06）极早期，Bevy 0.20 文本栈（parley+swash）不是 SDF。**结论：不采用 SDF 字体**（中文 SDF 图集生成与内存成本高，像素风与常规 UI 都不需要任意缩放）。

### 6.5 图标体系与烘焙

- 11 §5 的「SVG 源 32×32 → 烘焙 RGBA → 打包 1024² → 四道自动检查 → 入仓」流程可行，但 11 §5.2 的 Rust 伪代码调用了不存在的 `usvg::render_to_png(&path, 32, 32)`：**usvg 0.51.0 只是 SVG 解析器**（docs.rs：「usvg (micro SVG) is an SVG parser」），光栅化在 **resvg 0.51.0**（配 **tiny-skia 0.12.0** 的 `Pixmap`）【A：`pages/usvg_docs.txt:73-80`；B：crates 元数据】。正确流程是 `usvg::Tree::from_str(&svg, &opt)` → `resvg::render(&tree, Transform::identity(), &mut pixmap.as_mut())`（或先 2× 光栅化再最近邻降到 32 px）。
- **抗锯齿问题**：SVG 光栅化天然带抗锯齿，而 11 §4.2 要求「1 px 深色描边、无抗锯齿、每图标至少 5 个色阶、像素唯一」。两条路：① 烘焙后做 alpha 阈值二值化 + 量化到 64 色调色板，再断言像素/轮廓唯一（[建议]）；② 直接用像素画工具/Aseprite 画 32×32 图标（`aseprite-loader` 可批量导出），SVG 仅作矢量草稿。**推荐 ② 为正式来源，SVG 草稿仅辅助**，因为「无抗锯齿的 1 px 描边」在 SVG 里很难稳定复现。
- **Bevy 侧**：图标入 `atlas_ui` 后，用 `TextureAtlasLayout` + `ImageNode { texture_atlas: Some(TextureAtlas { layout, index }), .. }` 即可（0.18），比 11 §8.5 的 `UiImage { texture, rect }` 更贴合现行 API；`ImageNode.rect` 仍可用但需自己算 UV（RD-11）。
- **CI 四道门**（RGBA 哈希、二值轮廓哈希、24 px 缩放后哈希、四边透明、注册表覆盖）是纯 CPU 逻辑，用 `image` 0.25.10（MIT/Apache）读写 PNG 即可；`icons.lock.json` 记录哈希。

### 6.6 缩放与 DPI

- `UiScale`（`bevy-0.18.1:crates/bevy_ui/src/lib.rs:119`）是全局 UI 缩放；`TextFont.font_size` 同时乘窗口 scale factor 与 `UiScale`。`Val::Px` 是逻辑像素，物理像素 = 逻辑 × scale factor。
- **建议**：世界层做整数缩放与像素吸附（§2），**UI 层不强行像素完美**，而是按窗口逻辑尺寸算 `UiScale = clamp(min(w/1440, h/900), 0.75, 1.25)` 并用断点切换 11 §1.11 的六种布局（1440×900 / 1024×768 / 760×1024 / 390×844 / 320×640 / 740×360）。若 UI 也要像素对齐，可用 `WindowResolution::with_scale_factor_override(1.0)`（`window.rs:921`）把逻辑=物理，但高分屏上 UI 会变小，需配合 `UiScale` 整数倍放大。
- 六视口测试（11 §9.2）在 Bevy 里可用 `Window` 尺寸注入 + 收集 `ComputedNode` 的屏幕矩形实现；`ComputedNode` 提供布局后的尺寸/位置（0.18 起 UI 节点拆分为 `Node` 与 `ComputedNode`，[归纳/建议以实际 API 为准]）。

### 6.7 选型结论（UI 与文本）

| 能力 | 首选 | 备选 | 不采用 | 依据 |
|---|---|---|---|---|
| 玩家 HUD/面板 | `bevy_ui`（0.18.1 实际 API；0.20 可用 `Val::Em/Rem`） | `bevy_flair`（想用 CSS 时） | `bevy_lunex`、`bevy_egui`（作主 UI） | §6.1–6.3 |
| 调试/检查器 | `bevy_egui` 0.39.1/0.43.2 + `bevy_inspector_egui` 0.36/0.38（仅 debug） | — | 发布构建带 egui | §6.2 |
| 中文正文 | Noto Sans SC / Noto Serif SC（OFL） | 系统回退（仅日志警告） | 未授权商业字体 | §6.4 |
| 像素 UI 字体 | Fusion Pixel Font（OFL，12/24 px，`FontSmoothing::None`） | Ark Pixel Font、Cubic 11 | Zpix（商用收费） | §6.4 |
| 位图字体 | 自绘或 `bevy_image_font`（0.20 路线） | — | 期待内置 BMFont 支持 | §6.4 |
| SDF 字体 | 不采用 | — | `kayak_font`（停更） | §6.4 |
| 图标烘焙 | Aseprite/像素工具直出 + Rust 检查四门 | resvg 0.51 + tiny-skia 0.12 光栅化 SVG 草稿 | `usvg::render_to_png`（不存在） | §6.5 |
| 图标显示 | `ImageNode` + `TextureAtlas` | `ImageNode.rect` | `UiImage`（已移除） | §6.5 |

---

## 7. 音频（简述，对应 02 §6 `AudioPlugin`）

- **`bevy_kira_audio`**：0.25.0（Bevy 0.18，kira 0.10.8，2026-01-14）/0.27.1（Bevy 0.20，kira 0.12.1，2026-10-13）；MIT/Apache；477 star；59.4 万下载。支持 ogg/mp3/flac/wav（feature 开关）、通道（每通道独立音量/暂停/停止/声像/播放速率）、补间（`fade_in`、`loop_from`、`with_effect` 低通滤波、`reverse`）、RON 音频设置（`pages/bevy_kira_audio_README.md`）。**关键约束**：必须关闭 Bevy 默认的 `audio` feature，否则与内置 `bevy_audio`（rodio）冲突（README 原文）。
- **内置 `bevy_audio`**：0.18.1 依赖 rodio 0.20，0.20.1 依赖 rodio 0.22【B】；能力是基础播放/音量/循环，足够做「BGM 循环 + 单次音效」，但缺少通道级混音、补间与滤波。
- 生态：kira 0.12.6（2026-10-28）、rodio 0.23.0（2026-10-11）、cpal（rodio 后端）。
- **建议**：保留 `bevy_kira_audio`（蓝图 02 §6 已列）；`Cargo.toml` 里 `bevy` 的 features 去掉 `audio`；音频时钟用真实时间，不随模拟倍率变调；高倍率下按「每类音效限频 + 合并」避免机关枪式叠音（与 10 §6.5 的降帧思路一致，[建议]）。MVP 若想少一个依赖，可先用内置 `bevy_audio`。

---

## 8. 选型总表（首选 / 备选 / 不采用）

| 领域 | 首选（Bevy 0.18.1 版本 → 0.20.1 版本） | 备选 | 不采用 | 一句话理由 |
|---|---|---|---|---|
| 引擎 | `bevy` 0.18.1 → **0.20.1** | — | — | 0.20 有 Sprite 材质/后端统一，生态最新版都在 0.20 |
| 像素相机 | 自研 `wb_render::pixel_camera`（移植 `bevy_pixel_camera` 算法） | `bevy_modern_pixel_camera` 0.5.1→0.6.0；`bevy_pixcam` 0.18→0.20.1 | `bevy_pixel_camera`（停更 0.13） | 停更 crate 不可用；自研仅 ~150 行 |
| 相机输入 | 自研（参考 `bevy_pancam` 源码）或 `bevy_pancam` 0.20.0→0.22.0 | — | `smooth-bevy-cameras`（停 0.16） | 需要像素吸附，pancam 无吸附 |
| 精灵渲染 | Bevy 内置 `Sprite`（0.20 可加 `SpriteMaterial`） | 自研 wgpu 实例批次（48 B/实例） | — | 内置已 80 B/实例 + 基数排序 + 同图集合批 |
| 瓦片 | 自研分块 mesh（蓝图 10 §2） | `bevy_ecs_tilemap` 0.18.1→0.20.0；内置 `TilemapChunk` | `bevy_entitiles`（停更）、`bevy_tilemap`（2021） | 蓝图需共享角点顶点色与水面子索引 |
| 2D 光照 | 自研 `lighting` pass（借用 `bevy_light_2d` SDF/衰减） | `bevy_light_2d` 0.9.0→0.11.0；`bevy_lit` 0.10→0.11 | `bevy_2d_screen_space_lightmaps`（许可非标准） | 需法线/昼夜/季节，crate 都不覆盖 |
| 粒子 | 自研无状态着色器粒子 | `bevy_hanabi` 0.18.0→0.20.0；`bevy_enoki` 0.6.0→0.8.0 | 带碰撞的粒子 | 截图回归要求确定性 |
| 矢量 2D | 可选 `bevy_prototype_lyon` 0.16.0→0.18.0 | — | — | 选中环/路径/调试图形 |
| Aseprite | `aseprite-loader` 0.4.2（构建期） | `bevy_aseprite_ultra` 0.8.2→0.10.0（开发期） | `bevy_aseprite`（2023） | 原生 tags/slices/pivot |
| 帧动画 | 自建 FSM + RON 映射 | `bevy_spritesheet_animation` 6.1.0→8.0.1 | `bevy_animations`、`bevy_sprite_animation`（停更） | 事件帧需由模拟事件驱动 |
| 补间 | `bevy_tweening` 0.15.0→0.17.0 | 自写弹簧 | — | 成熟、582 star |
| 骨骼 | 切片动画（蓝图方案） | 自研 2D 网格蒙皮（远期） | `bevy_spine`、`spine_bevy`/`spine2d` | 生态新且 Spine 有许可风险 |
| 主 UI | `bevy_ui`（0.18.1 实际 API） | `bevy_flair` 0.7.0→0.9.0 | `bevy_lunex`、`bevy_egui` 作主 UI | 与 11 的 HUD/主题/图标对齐 |
| 调试 UI | `bevy_egui` 0.39.1→0.43.2 + `bevy_inspector_egui` 0.36.0→0.38.0 | — | 发布构建带 egui | 仅 debug |
| 中文正文 | Noto Sans SC / Noto Serif SC（OFL） | 系统字体回退 | Zpix（商用收费） | OFL 可随包分发 |
| 像素字体 | Fusion Pixel Font（OFL） | Ark Pixel Font、Cubic 11 | Zpix | 字符覆盖与许可综合最优 |
| 图标烘焙 | Aseprite 直出 + Rust 四门检查 | resvg 0.51 + tiny-skia 0.12 | `usvg::render_to_png` | usvg 只是解析器 |
| 音频 | `bevy_kira_audio` 0.25.0→0.27.1（关闭 bevy `audio` feature） | 内置 `bevy_audio`（rodio） | — | 通道/补间/滤波 |
| 帧率 | `bevy_framepace` 0.21.0→0.23.0（可选） | — | — | 限帧/基准 |
| 输入映射 | `leafwing-input-manager` 0.20.0→0.22.0（可选） | 自研 | — | 02 §6 已列 |
| 拾取 | 内置 `bevy_picking`（0.15+）+ 蓝图自研 `Pickable` | `SpritePickingPlugin`（按 alpha 阈值 0.1，`bevy-0.18.1:crates/bevy_sprite/src/picking_backend.rs:49-72`） | `bevy_mod_picking`（已归档） | 蓝图要求用模拟坐标命中 |
| Web/TS 对照 | PixiJS 8.23.0（MIT）做美术/交互原型 | Phaser 4.3.0（MIT）、Excalibur 1.0.1（BSD-2） | 作为最终视图层 | 只用于验证美术与手感 |

<!-- APPEND-POINT -->
