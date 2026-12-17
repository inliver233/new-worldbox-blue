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
6. **2D 光照**：`bevy_light_2d` 0.9.0（Bevy 0.18，2026-03-16）/0.11.0（Bevy 0.20，2026-10-09，MIT，319 star）是最接近蓝图需求的成熟参考实现：SDF 全屏 pass + light map 全屏 pass（`Rgba16Float`）+ 合成，`MAX_POINT_LIGHTS = 82`、`MAX_OCCLUDERS = 128`、raymarch 最多 48 步，点光衰减 `intensity·(1-s²)²/(1+falloff·s²)`【A：`bevy_light_2d/src/render/light_map/light_map.wesl:16-17,100-108,164-170`】。但它**不支持法线贴图光照、昼夜色表、季节色调**，且 WebGL2 下受 4 KB UBO 限制；蓝图「单一 `lighting.wgsl`（法线 + 点光 + 阴影 + 昼夜 + 季节）」仍需自研，可借用其 SDF 软阴影与衰减公式（RD-15）。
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

<!-- APPEND-POINT -->
