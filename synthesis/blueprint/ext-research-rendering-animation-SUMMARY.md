# 摘要：像素渲染/动画/UI 技术栈调研（2026-12-17）

全文 `synthesis/blueprint/ext-research-rendering-animation.md`（约1.53万中文字）；留档 `web_refs/ext-rendering/`、`repos/ext-rendering/`。

**结论**：蓝图架构成立，但版本基线、11 §8 UI 样例、像素相机选型需修正。渲染层首选「Bevy 内置 Sprite + 自研像素相机/分块 mesh/单一光照 pass」，由原型 B1–B12 决定是否写自研实例批次。

**关键事实**
- Bevy：0.18.0=2026-01-13、0.18.1=2026-03-04、0.19.0=2026-06-19、0.20.1=2026-10-28（最新，MSRV 1.97.1）。未动工上 0.20.1，已动工锁 `=0.18.1` 并锁生态版本。0.18→0.20：RenderGraph 改 ECS 调度、`.wgsl`→`.wesl`、Sprite 材质扩展/后端统一、文本栈换 parley+swash、`UiAntiAlias`/`EditableText` 自 0.19 起。
- 像素相机：`bevy_pixel_camera` 停更于 0.13，改为自研约 150 行（移植算法+像素吸附+可选 480×270 RT）；备选 `bevy_modern_pixel_camera` 0.5.1/0.6.0。
- 精灵：内置每帧重建 80 B/实例（20k=1.6 MB/帧）、6 索引、按 `Transform.z` 排序、同图集相邻合批；自研紧凑实例 48 B。20k 精灵覆盖 7.68M px≈3.7×1080p，与「过绘≤2.5×」冲突，需实测回写。
- 瓦片：保留自研 32×32 分块 mesh（共享角点顶点色+水面子索引）；`bevy_ecs_tilemap` 0.18.1/0.20.0 与内置 `TilemapChunk` 作对照。
- 光照：`bevy_light_2d` 0.9.0/0.11.0 仅作参考（SDF+light map，82 点光/128 遮挡/48 步），无法线/昼夜/季节；光照自研，HDR 输出+桌面 SSBO。
- 动画：`aseprite-loader` 0.4.2 原生解析 tags/slices（pivot、9-patch）；构建期烘焙 `atlas.png+ron`，开发期可选 `bevy_aseprite_ultra` 0.8.2/0.10.0；自建 FSM+模拟事件驱动关键帧；Spine 不采用。
- UI/中文：主 UI 用 `bevy_ui`，`bevy_egui` 0.39.1/0.43.2 仅 debug；正文 Noto Sans/Serif SC（OFL）；像素字体首选 Fusion Pixel（OFL），备选 Ark Pixel、Cubic 11，Zpix 商用收费不用；`FontSmoothing::None`+限制字号档位。
- 音频：`bevy_kira_audio` 0.25.0/0.27.1（须关 Bevy `audio` feature）或内置 `bevy_audio`。

**关键 RD（共 24 条）**：RD-01 版本日期与锁定；RD-10/11/12 重写 11 §8（`Node.border_radius`、`BoxShadow::new` 5 参、`ImageNode`、`Button`、`TextReader`；usvg 仅解析器需 resvg）；RD-04/05/06 排序 z 映射、实测阈值、像素完美两方案；RD-15/16/17/18 光照/阴影/纹理预算（4×4096²=256 MiB 超 128 MiB）/确定性粒子；RD-13/14 中文像素字体与字号约束。

**原型 `prototype/render-demo`**：1280×720、16 px/格；模式 A（`scale=1/zoom`+吸附）与 B（480×270 RT+整数放大）；2×64×64 chunk、5k/10k/20k 精灵、64/128 点光、中文 UI。基准 B1–B12；退出标准：20k 内置 Sprite 整帧 P95≤8.8 ms、1% low≥55 FPS，截图回归 3 次逐像素一致（MAE≤2/255），纹理≤128 MiB。

**开放问题**：Bevy 精灵性能基准无公开数字须实测；0.20 文本栈中文表现未测；Spine 许可未抓取；cr31.co.uk TLS 失败未引用；`art-baseline-research.md` 当日不存在。
