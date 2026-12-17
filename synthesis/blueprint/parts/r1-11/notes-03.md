
## §G 证据锚点台账（抽检用）

| # | 本章主张 | 锚点 | 核对结果 |
|---:|---|---|---|
| 1 | 71 支画笔仅 55 种像素；16 项共用 = 9 工具 + 7 物种；修复后 82 张唯一；四边至少 1 px 透明（现 ≥2 px） | `E:/worldbox/.agents/notes/implemented/bug-fix/2026-12-15-tool-icons.md:7,28`；`evidence-ledger.md:71`（EV-15） | 已核（Problem/Testing 节） |
| 2 | 497 项测试全绿仍漏测（计数绑定提交） | `evidence-ledger.md:74`（EV-18） | 已核（台账行） |
| 3 | 100× 实测单样本：512² ≈55.90×、1024² ≈17.33×、平均单步 3.70 ms | `E:/worldbox/.agents/notes/implemented/bug-fix/2026-12-15-committed-speed.md:34`；`evidence-ledger.md:59`（EV-03） | 已核（台账行） |
| 4 | bevy_ui 旧 API 不存在：`UiImage`/`ButtonNode`/`TextUiWriter`/`CssBoxShadow`/`BorderRadius` 独立组件/`On::run`；`BoxShadow::new` 5 参；`Node.border_radius`；`ImageNode`/`Button`/`TextReader`；`.observe` | `synthesis/blueprint/ext-research-rendering-animation.md:343-354`（RD-10） | 已核 |
| 5 | `usvg` 只是解析器；`usvg::render_to_png` 不存在；光栅化在 `resvg 0.51` + `tiny-skia 0.12` | `ext-research-rendering-animation.md:390-393`（RD-12） | 已核 |
| 6 | Fusion Pixel（OFL-1.1，8/10/12 px，简繁日韩）；Ark Pixel 备选；Cubic 11 备选；Zpix 商用 USD 1000/单产品；Noto Sans SC Regular 8,331,336 B、Serif SemiBold 11,771,476 B；每个（字体, 缩放后字号）各建图集；`FontSmoothing::None` 自动 nearest；`FontLoader` 只认 ttf/otf | `ext-research-rendering-animation.md:368-386` | 已核 |
| 7 | `bevy_egui` 0.43.2（Bevy 0.20 / egui 0.36）、0.39.1（Bevy 0.18 / egui 0.33）；`bevy_inspector_egui` 0.38.0/0.36.0；Gaia Maker 17 个 egui 面板与 `OccupiedScreenSpace` | `ext-research-rendering-animation.md:358-360`；`reports/02-gaia-maker/REPORT.md:774-793,824` | 已核 |
| 8 | Bevy 0.20.1（2026-10-28）/0.18.1（2026-03-04）；0.20 文本栈 parley+swash；`Val::Em/Rem`；0.19 `EditableText`/`UiAntiAlias` | `ext-research-rendering-animation.md:343,353`；`02-技术栈与架构.md:36-38` | 已核 |
| 9 | `UiScale` 与六视口断点；`UiScale = clamp(min(w/1440,h/900),0.75,1.25)`；`WindowResolution::with_scale_factor_override(1.0)` | `ext-research-rendering-animation.md:395-399`（RD-21） | 已核 |
| 10 | B9：UI ≤1.0 ms、字体图集 ≤4 张、>8 张砍档；纹理 ≤128 MiB | `ext-research-rendering-animation.md:495-498`；`synthesis/themes/19-rendering-ui-god-tools.md:393-406`；`PERF_BUDGET.md:165-185` | 已核；`[待实测 GAP-P02]` |
| 11 | WCAG 2.1 SC 1.4.11 非文字 3:1、SC 1.4.3 正文 4.5:1；24 px 唯一 + 16 px 类别可分；色盲模拟三类语法与选中/禁用可分；状态用着色；每图标 ≤16 色 | `ext-research-art-tools-assets.md:687-705`（§5.7）；AT-14/16 | 已核 |
| 12 | 图标由 `toolbar.ron`/`species.ron`/`biomes.ron` 并集派生（现约 128）；`toolbar.ron` 补 3 项；SVG 烘焙确定性；调色板与主题令牌；24/16 px 阈值；留白 ≥2 px 统一；门数；字体子集化 | `art-baseline-research.md:526-536`（ART-28…36） | 已核 |
| 13 | 图标来源像素直出；Aseprite CLI；图集 gutter 2 px / POT / 无 mipmap；许可台账 CI | `ext-research-art-tools-assets.md:10-24,984-997`；`ART_CONTENT_PIPELINE_PLAN.md:380-412` | 已核 |
| 14 | 主题 9 令牌值；玻璃面渐变；噪点；九宫格贴图 + 噪点纹理 + 两层边框 | `从零开始…/11-UI与图标设计规范.md`（v0.1 §6.1，保留）；`ART_CONTENT_PIPELINE_PLAN.md:384-386` | 沿用草案基线 |
| 15 | 图标调色板 = P01–P64 子集 + ≤8 釉色；P60 改 `#ff3b30`；主题令牌在 `palette.ron` `ui` 段 | `ART_CONTENT_PIPELINE_PLAN.md:77-81`（D-ART-02；ART-31） | 已核 |
| 16 | 神力 `PowerOp`/`PowerDef{icon}`/`Receipt`/`RefuseReason`；A–E 能力清单；预览四件套；冷却/限额 | `research-weather-disaster-powers.md:774-1026` | 已核 |
| 17 | 08 面板字段：`Realm.tax_rate/treasury/stability`、`Treasury`/`TaxLedger`/`Stability`、`TradeRoute`、`Culture`/`Faith` | `research-humans-labor-civ-economy.md:619-690,735-792`；`08-文明经济与政权.md:516-537` | 已核（08 R1 合稿后再对字段名） |
| 18 | 疆域三档：`Chunk.owner` 热层（RealmId）；`TerritoryChunk.settlement_owner` 暖层稀疏（SettlementId）；`dist` 派生不落盘；`Chunk.owner == 0` 无主 | `DECISIONS-BASELINE.md:147-166`（BL-C-04）；`CONTRACTS-R0.md`（C-01） | 已核 |
| 19 | 撤销唯一机制 12 §9：8 KiB 页、`snaps`、`cap_pages=4096`、`on_undo`、`snaps.split_off`、`tick` 不回退 | `12-确定性存档与重放.md:506-541` | 已核 |
| 20 | `wb_ui` 不独立 crate；`wb_app`/`wb_render` 归属；`wb_api` 纯类型列表（`OverlayLayer`/`Tool`/`Pickable`/`DebugPanel`） | `02-技术栈与架构.md:73,87,293`；`CONTRACTS-R0.md:372,415-418` | 已核 |
| 21 | 覆盖层 LUT 烘焙：每格取样 → 0..63/255 → LUT；5 s 节流；静态仅脏；小地图 176 px/1 s/100 ms；HUD 125 ms | `synthesis/themes/19-rendering-ui-god-tools.md:341-360` | 已核 |
| 22 | F3 调试叠加与调试工具清单；`DebugPanel` 只读；DevConsole 类型化命令；`--play` 命令集；释放构建无 egui | `themes/19-rendering-ui-god-tools.md:141-145,505-513`；`CONTRACTS-R0.md:418`；`reports/06-rim-rs/REPORT.md:586-588` | 已核 |
| 23 | `debug_bridge` 仅 debug、127.0.0.1、token、并发 8、2 s 排队超时；外部桥映射为 `PowerOp` | `research-multiplayer-mod-llm.md:849-885` | 已核 |
| 24 | 反例：即时 UI 不消费事件（05-stella-dei）；硬编码宿主 UI 名称（31-neomodloader）；新增神力改 4 处（01-ashfolk）；`MainReason/DetailedFormula`（33-zhulu） | `themes/19-rendering-ui-god-tools.md:131,136,142` | 已核（转引） |
| 25 | 01 U1–U7 与 §2.6 四项必填 | `01-需求与约束.md:66-80` | 已核 |
| 26 | `PB-01…PB-04` 单步/内存/存档档位；统计群体 vs 抽象人口（C-19） | `13-性能工程与基准.md:47-58` | 已核 |
| 27 | 前作悬停提示条 `docs/roster-rendering.md`；跟随对齐 `docs/visuals.md`；`strata/web/style.css` | `E:/worldbox/docs/`（文件存在） | 已核（文件存在） |
| 28 | WorldBox 图标 28×28、48 色、350+ 神力、6 神力页签（第三方观察） | `art-baseline-research.md:72`（ART-B §1.5） | 第三方观察，仅作方向参照不复刻 |
| 29 | 图标容量：1024² 放 28×28=784 个 32×32 图标（2 px gutter，36 px 格） | 计算：`floor(1024/36)=28` → 784 | 【推算】 |
| 30 | 图标并集计数 ≈173（C0）；148 物种 ≈281；300 物种 ≈433 | 主文件 §5.4 逐项求和 | 【推算】 |

## §H 旧 API → 现行 API 完整对照（Bevy 0.18.1 源码实读 / 0.20.1 发布说明）

| 主题 | v0.1 草案（不可编译） | 0.18.1 实读 | 0.20.1（发布说明/文档，以锁定版本实读为准） |
|---|---|---|---|
| 图像 | `UiImage { texture, flip_x, flip_y, rect }` | `ImageNode { color, image, texture_atlas: Option<TextureAtlas>, flip_x, flip_y, rect: Option<Rect>, image_mode }` | 同 `ImageNode`（`TextureAtlas { layout, index }`） |
| 按钮 | `ButtonNode` | `Button` 组件（`bevy_ui_widgets`/`widget/button.rs:9`） | 同 `Button`（`bevy_ui_widgets`） |
| 文本写 | `TextUiWriter` | `TextReader`（`bevy_text/src/text_access.rs:51`） | 同 `TextReader` |
| 文本组件 | `Text::new` + `TextFont { font, font_size, .. }` | `TextFont { font, font_size, weight, font_smoothing, font_features }`；`TextColor`；`TextLayout { justify, linebreak }` | 默认字号 `rem(1)`；`Val::Em/Rem`（`EmSize`/`RemSize`，0.20 新增）；文本栈 parley 0.11 + swash 0.2.6 |
| 圆角 | `BorderRadius` 独立组件 | `Node { border_radius: BorderRadius, .. }` | 同（`Node.border_radius`）；0.20 椭圆圆角 |
| 阴影 | `BoxShadow::new(CssBoxShadow { color, blur, .. })` | `BoxShadow::new(color, x_offset, y_offset, spread_radius, blur_radius)`（5 参）；`ShadowStyle` 字段结构 | 同（以实读为准） |
| 边框 | `BorderColor::all(color)` 组件 | `BorderColor::all(color)`（`ui_node.rs:2266`） | 同 |
| 指针事件 | `On::<Pointer<Click>>::run(closure)` | `.observe(\|ev: On<Pointer<Click>>, ...\| ...)`（`bevy_picking`） | 同 `.observe` |
| 缩放 | — | `UiScale(pub f32)` 资源；`Val::Px` 逻辑像素 | 同 + `Val::Em/Rem`、`FixedNode` |
| 防锯齿 | — | `FontSmoothing::None`（0.18.1 无 `UiAntiAlias`） | 0.19+ `UiAntiAlias`（0.20 可用 `UiAntiAlias::Off`，[待实读]） |
| 文本输入 | — | 核心无；需 `bevy_ui_text_input`/`bevy_simple_text_input` 或自写 | 0.19+ `EditableText`（核心） |
| 布局测量 | — | `ComputedNode`（0.18 起 `Node` 与 `ComputedNode` 拆分，[以实读为准]） | 同 |
| 图集 | `IconAtlas { texture, rects: HashMap<String, Rect> }` + `UiImage.rect` | `TextureAtlasLayout` + `ImageNode { texture_atlas: Some(TextureAtlas { layout, index }) }`；`ImageNode.rect` 需自算 UV | 同 |
| 纹理图集动画 | — | `TextureAtlas`/`TextureAtlasLayout` | 0.20 渲染后端统一（`SpriteMaterial`/`ExtendedMaterial2d`） |
| SVG 光栅化 | `usvg::render_to_png(&path, 32, 32)` | 不存在：`usvg::Tree::from_str` → `resvg::render`（resvg 0.51 + tiny-skia 0.12）；正式来源改为像素直出 | 同 |
| 命名 | 「`bevy_ui` v2」 | 非官方名；称 `bevy_ui` | 同 |

> 说明：本章 §8 的代码示例按 0.20.1 书写；`ChildSpawnerCommands`、`TextFont` 字段、`ComputedNode` API 等需在 M0 首次编译时实读锁定版本后回填（主文件 §13-2）。

## §I 图标调色板 / 主题令牌与容量推算

### I.1 两套色盘

| 色盘 | 内容 | 作用域 | 校验 |
|---|---|---|---|
| 世界 64 色盘 P01–P64 | 世界层源素材（L0–L5）；P01 `#0d0604`、P02 `#2a1a12`、P07 `#d8ccb0`、P08 `#ffffff`；P60 由 `#318a99` 改 `#ff3b30`（灾异/警示）确保 64 唯一 | 生物/建筑/瓦片/特效/生境 | `palette_lint` 唯一色 = 64（ART-01/18；D-ART-02） |
| UI 主题 9 令牌 | `#efd196`/`#ffe9b4`/`#b28c5c`/`#6e5331`/`#2c7f6d`/`#6fc7aa`/`#0d2422`/`#efe0bd`/`#b9cbbe` | 玩家 UI（`theme.ron` / `palette.ron` `ui` 段） | `palette_lint --scope ui` |
| 图标调色板 | P01–P64 子集（描边固定 P02 `#2a1a12`）+ ≤8 个釉色（取自主题令牌） | `atlas_ui` 图标 | 每图标 ≤16 色、无盘外色 |

### I.2 单图标与图集预算

| 项 | 值 | 依据 |
|---|---|---|
| 单图标画布 | 32×32；内容区 28×28；四边 ≥2 px 全透明；连通域 ≤3 | ART-33；X-AT §5.7 |
| 描边 | 1 px `#2a1a12`（P02） | v0.1 §4.2；X-AT §5.7 |
| 色阶/色数 | 五级色阶；每图标 ≤16 色 | X-AT §5.7；ART 计划 §1.3 |
| 缩略测试 | 24 px：最近邻 + alpha>128 二值化，轮廓唯一、最小特征 ≥1 px（源 32 px ≥1.5 px）；16 px：类别可分 | ART-32；X-AT §5.7 |
| 图集 | `atlas_ui` 1024²，POT，无 mipmap，`ClampToEdge`，gutter 2 px；每格 36×36 → 28×28 = **784** 个图标/页 | X-RA §2.3/§6.5；【推算】`floor(1024/36)=28` |
| 当前数量 | ≈173（C0 首批）；148 物种 ≈281；300 物种 ≈433 | 【推算】主文件 §5.4 求和 |
| 分页触发 | > 784 个图标开第二页；图集内存 1024² RGBA = 4 MiB/页 | 【推算】`1024×1024×4 B` |
| 图标笔数/工时参考 | T0 图标 60–110 h（ART 计划总量口径） | ART 计划 §5.2/§6 预算（[估算]） |

### I.3 字体体积/图集

| 字体 | 文件/体积 | 字号档 | 备注 |
|---|---|---|---|
| Fusion Pixel 12px | ttf，数百 KB 级（[推断]，待 B9 实测） | 12 / 24 px | OFL-1.1；`FontSmoothing::None` |
| Noto Sans SC | 整包单字重 OTF 8,331,336 B（约 7.95 MiB）【代码事实】；子集化后显著减小（[推断]） | 13 / 16 px | OFL；子集化保留名称不得改字形 |
| Noto Serif SC | 整包 SemiBold OTF 11,771,476 B（约 11.23 MiB）【代码事实】；子集化 | 16 px（标题） | OFL |
| JetBrains Mono | OFL | 13 / 24 px | 等宽数字 |
| 图集预算 | 每个（字体, 缩放后字号）一张图集；目标 ≤4 张、>8 张砍档 | — | B9 `[待实测 GAP-P02]` |

### I.4 覆盖层 LUT

| 项 | 值 | 依据 |
|---|---|---|
| LUT 深度 | 64 或 256 色索引纹理（NEAREST） | 主题 19 P6/C12 |
| 取样值 | `u8`（0..=63 或 0..=255） | 同上 |
| 烘焙触发 | 切层 / `revision` 变化 / 动态层 5 s；静态仅脏；不每帧逐格 | 同上 |
| 节流 | HUD 125 ms；小地图地形 1 s、覆盖层 100 ms | 主题 19 P6 |
| 上传 | 主线程创建/上传 GPU 纹理 | D-03；主题 19 避坑 5 |
