# 摘要：扩展来源调研——像素渲染 / 动画 / UI 技术栈（2026-12-17）

> 全文：`synthesis/blueprint/ext-research-rendering-animation.md`（约 1.53 万中文字，12 章 + 结语）。留档：`web_refs/ext-rendering/`（约 60 个 crate 元数据、依赖表、README/发布说明/迁移指南/文档页、抓取脚本）；源码：`repos/ext-rendering/`（Bevy v0.18.1 与 main 稀疏克隆、bevy_pixel_camera、bevy_pancam、bevy_light_2d、aseprite-loader）。

## 一句话结论
蓝图的总体架构判断成立，但**版本基线、Bevy UI 代码样例与像素相机选型需要修正**；渲染层首选「Bevy 内置 Sprite + 自研像素相机/分块 mesh/单一光照 pass」，用 `prototype/render-demo` 的 B1–B12 实测来决定是否写自研实例批次。

## 关键事实（均为 2026-12-17 实测）
1. **Bevy 版本**：0.18.0=2026-01-13，0.18.1=2026-03-04（蓝图所锁）；0.19.0=2026-06-19；**0.20.1=2026-10-28（最新稳定，MSRV 1.97.1）**。未动工建议直接 0.20.1；已动工锁 `=0.18.1` 并按兼容矩阵锁生态版本。
2. **0.18→0.20 关键变化**：RenderGraph 改为 `Core2d` ECS 调度（0.19）；着色器 `.wgsl`→`.wesl`（0.20）；Sprite 材质扩展 `SpriteMaterial`/`ExtendedMaterial2d` 与后端统一（0.20）；文本栈 cosmic-text 0.16 → parley 0.11 + swash 0.2.6（0.20.1）；`UiAntiAlias`、`EditableText` 自 0.19 起。
3. **像素相机**：`bevy_pixel_camera` 停更于 0.13（2024-02，仅 Bevy 0.13）不可用；自研 ~150 行（移植其 `pixel_zoom.rs` + `scale=1/zoom` + 相机/实体像素吸附 + 可选 480×270 RT 模式）；备选 `bevy_modern_pixel_camera` 0.5.1/0.6.0、`bevy_pixcam` 0.18.0/0.20.1。
4. **精灵合批**：内置 sprite 每帧重建 80 B/实例（20k=1.6 MB/帧）、6 索引共享、按 `Transform.z` 排序（0.18 radsort 基数排序）、相邻同图集合并；自研紧凑实例 48 B。20k×16×24 px 覆盖 7.68M px≈3.7×1080p，与 10 §9.2「过绘 ≤2.5×」冲突，须在原型中实测并回写预算。
5. **瓦片**：保留蓝图自研 32×32 分块 mesh（共享角点顶点色 + 水面子索引）；内置 `TilemapChunk`（0.17+）与 `bevy_ecs_tilemap` 0.18.1/0.20.0（默认 64×64 chunk，带 `y_sort`）作 A/B。
6. **2D 光照**：`bevy_light_2d` 0.9.0/0.11.0 仅可作参考（SDF pass + light map `Rgba16Float`，82 点光/128 遮挡/48 步 raymarch，衰减 `intensity·(1−s²)²/(1+falloff·s²)`），无法线/昼夜/季节；光照仍需自研，建议 HDR 输出 + 桌面 SSBO（128 光×32 B=4 KiB 卡 WebGL2 上限）。
7. **动画**：`aseprite-loader` 0.4.2 原生解析 tags/slices（含 pivot、9-patch）/layers，建议构建期烘焙 `atlas.png+ron`，开发期可选 `bevy_aseprite_ultra` 0.8.2/0.10.0 热重载；自建 FSM + 模拟事件驱动关键帧；骨骼（Spine）不采用。
8. **UI 与中文**：主 UI 用 `bevy_ui`，`bevy_egui` 0.39.1/0.43.2 仅 debug；中文正文 Noto Sans SC/Serif SC（OFL；单字重 OTF 实测 8.33/11.77 MB）；像素字体首选 Fusion Pixel（OFL，8/10/12 px），备选 Ark Pixel、Cubic 11，Zpix 商用收费不采用；`FontSmoothing::None` + 限制字号档位（每「字体×字号」一张图集）。
9. **音频**：`bevy_kira_audio` 0.25.0/0.27.1（须关闭 Bevy 默认 `audio` feature）或内置 `bevy_audio`（rodio）。

## 对蓝图最要紧的 RD（共 24 条，全文 §10）
- **RD-01** 校正 Bevy 0.18 日期并加版本锁定 ADR。
- **RD-10/11/12** 重写 11 §8.3–§8.5：`Node.border_radius`、`BoxShadow::new(5 参)`、`ImageNode`、`Button`、`TextReader`、`.observe(On<Pointer<Click>>)`；`usvg` 只是解析器，需 `resvg`+`tiny-skia`。
- **RD-04/05/06** 补 Y 排序的 z 映射精度风险、以实测阈值取代「2000 个切自研批次」、写明像素完美两方案（整数缩放 vs RT）。
- **RD-15/16/17/18** 光照 HDR/SSBO、阴影斜切 vs SDF 取舍、纹理预算对账（4×4096²=256 MiB 超 128 MiB）、粒子改无状态确定性实现。
- **RD-13/14** 中文像素字体选型与字体图集/字号约束写入 11 §6.2。
- **RD-07/08/09/20/21/22/23/24** Aseprite slice pivot、动画映射 RON 化、音频 feature、截图回归固定项、DPI/UI 缩放、wb_render 子 crate 依赖、过绘预算、内置 picking/IME。

## 原型 `prototype/render-demo`（全文 §9）
窗口 1280×720（可至 1920×1080），16 px/格；模式 A（`scale=1/zoom` 整数缩放 + 吸附）与模式 B（480×270 RT + 整数放大 + UI 原生分辨率）；场景含 2×64×64 chunk（8,192 格）、5k/10k/20k 精灵（单张 2048² 图集）、64/128 点光、中文 UI。基准 B1–B12：空场景、地形、脏块重建（≤0.25 ms/块）、20k 内置 Sprite（整帧 P95 ≤8.8 ms、1% low ≥55 FPS）、20k 自研批次对照、y 排序耗时、光照（≤1.5 ms）、模式 B 对比、UI（≤1.0 ms）、截图回归（3 次逐像素一致，MAE ≤2/255）、像素对齐断言、纹理内存（≤128 MiB）。退出即回答：20k 可见精灵是否需自研批次；结果回写 10 §9 预算表。

## 主要开放问题
公开的 Bevy 精灵性能基准数字未取得（须实测）；0.20 文本栈中文表现未实测；Spine 许可条款未直接抓取；cr31.co.uk 的 Wang/blob 参考页 TLS 失败未引用；`art-baseline-research.md` 调研当日不存在，产出后需复核调色板/尺寸/风格。
