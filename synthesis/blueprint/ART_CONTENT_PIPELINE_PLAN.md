# 25-美术素材规格与像素动画管线 · 种子文档（ART_CONTENT_PIPELINE_PLAN）

> **文档性质**：R1 第 25 章《美术素材规格与像素动画管线》与 R4 美术工程的施工种子（汇总，不改蓝图正文）。**读者**：R1-25 章节子进程、R4 美术/渲染工程、R2/R3 审校。
> **版本**：v1.0（2026-12-17）。**输入**：`art-baseline-research.md`（下称 [ART-B]，ART-01…36）、`ext-research-art-tools-assets.md`（[X-AT]，AT-01…32、M-01…M-28、Q-AT-01…10）、`ext-research-rendering-animation.md`（[X-RA]，RD-01…24、B1–B12）、`research-content-creature-rules.md`（[R-CR]，148 候选、六轴、LOD 0–3、CR-01…22）、`research-weather-disaster-powers.md`（[R-WX]，13 天气、灾害、41+ 神力、WX-01…42）、`research-worldgen-climate-gridphysics.md`（[R-WG]，26 生境、24 元素、WG-01…45）、`prototype-results.md`、`CONFLICT_ADJUDICATION.md`（[裁决] A-01…A-03、D-01…D-10）、`SHARED_CONTEXT.md`、草案 `10-渲染与像素美术.md`、`11-UI与图标设计规范.md`。
> **编号约定**：沿用既有编号不重排——`ART-01…36`（基线修改建议）、`AT-01…32`（工具/许可/量产建议）、`RD-01…24`（渲染建议）、`M-01…M-28`（量化指标）、`WX/CR/WG`（各研究建议）；**新增** `ART-T01…T26`（可脚本化验收测试，其中 `ART-T01…T10` 即 [ART-B] §6.4 的 10 项，`ART-T11…T26` 为合并扩展）、`D-ART-01…12`（本文建议决策）、`Q-ART-01…10`（待裁决）。证据以 `[依据: 文件 §节]`、`[实测]`、`[官方]`、`[推断]`、`[待验证]` 标注。
> **一句话**：用 16 px/格 + 640×360 虚拟世界画布保持“低像素密度”，用五轴复用 + T0–T3 分级 + 模板把内容量做到 148→300+ 物种、26 生境、250+ 图标，用“单一调色板 + Aseprite CLI + 自研 pack_atlas + 全脚本化验收门”把一致性与许可合规变成 CI 可见的红绿。

---

## 0. 定位、范围与不变量

### 0.1 本章做什么、不做什么

| 做（第 25 章 = 规格书 + 管线书 + 验收书） | 不做（由 10/11/20/21/02 章负责） |
|---|---|
| 素材尺寸/锚点/调色板/描边/动画帧数表/事件帧的**可测规格**；`assets/` 目录与文件命名；Aseprite 源与 CLI 导出；图集预算；变体批产；许可/AI/credits；分阶段生产计划 | 渲染器实现与着色器源码（10 章 + `wb_render`）；UI 布局与交互（11 章）；生物行为规则与 Schema 主体（20 章）；天气/灾害模拟规则（21 章）；系统架构与 crate 依赖（02 章） |

### 0.2 十二条不变量（R1/R4 必须原样吸收）

1. **学原则、不抄素材**：WorldBox、Sea of Stars、Stardew Valley、Octopath、Eastward、Hades、Kingdom、RimWorld、Songs of Syx、Tiny Glade 等商业游戏的贴图/帧/UI 严禁下载、解包、描摹、像素化重绘、作为 AI prompt 或 init image；只可读公开规格与原则并原创实现 `[依据: X-AT §3.4；AT-04]`。
2. **基线密度 = 16 px/格，不默认 2×**：高精度观感来自“低像素密度 + 极高内容量 + 强轮廓 + 可换色组合 + 统一光照/粒子/后期”，不是把瓦片改成 32 px；若做高精度档，做成可替换素材源（`*_hd`），不改 `px_per_cell` 语义 `[依据: ART-B §0 结论 2；Q-AT-03]`。
3. **不做 3D 几何/深度图**：允许 2D 法线光照、视差、高档体积光/雾；禁止 DoF/移轴/高斯模糊破坏像素格 `[依据: 00-baseline-review C-18；X-AT §5.6]`。
4. **源/数据/构建/产物四层分离**：`src/`（可编辑 .aseprite，Git LFS）、`data/`（手写 RON 注册表）、`build/`（可丢弃中间件）、`atlas/`（入包 PNG+RON+manifest+lock）；**禁止手改生成物**，产物必须可由 `make art` 一键重建并带 `source_hash` `[依据: X-AT §6.1、AT-05、AT-23]`。
5. **单一真源**：调色板 `palette.ron`、动画映射 `anim_map.ron`、生物 `species_art.ron`、图标 `icon_registry.ron`、帧事件 `*.events.ron`；注册表 ↔ 图集 ↔ 数据表三向覆盖，缺图/孤儿图 = **构建失败** `[依据: X-AT §7.5；ART-28；AT-16]`。
6. **事实动作由模拟事件驱动，装饰动作由显示时钟驱动**：命中帧/落锤帧/交接帧对齐裁决 tick；循环动画、水纹、火苗、风摆由 `DisplayClock`（限速 4×）推导，不用真实 `Time`，不累加帧计数 `[依据: X-RA §5.1、§5.6；10 章 §0 时间三源]`。
7. **10 fps（100 ms）为默认帧率**：idle 4–6 fps；walk 8–12 fps；攻击/死亡用逐帧可变时长；12 fps 的 83/84 ms 在 60 Hz 上会漂移，只作可选档 `[依据: X-AT §4.2；AT-08]`。
8. **锚点只来自 Aseprite slice pivot**：固定画布、不 `--trim`、禁旋转；每动画可独立声明 `canvas/anchor`（如 `rest` 24×16）；`anchor ∈ rect`、`anchor.y ≥ 内容最高点` 由打包器断言 `[依据: X-AT §2.2.6、AT-11；RD-07]`。
9. **许可白名单 = CC0 / OGA-BY 3.0+ / CC-BY 4.0**；CC-BY-SA、GPL 默认禁入主线（仅独立 mod 包 + 主进程批准）；CC-BY-NC 一律禁；外部素材 100% 登记 `SOURCES.csv` 且发版生成 `THIRD_PARTY_NOTICES.txt` `[依据: X-AT §3.1、AT-03、AT-29]`。
10. **AI 仅作草稿**：不得裸入仓；须限色/重描边/改轮廓/重摆关键帧后登记 `ai_assisted`；T0 关键轮廓 AI 直接像素占比 0%，全项目 AI 直接像素 ≤30%；按 Steam/itch 要求披露 `[依据: X-AT §2.8.4、AT-28；M-26]`。
11. **图标由注册表派生、像素直出**：Aseprite/像素源为正式来源（SVG 仅草稿）；32×32 网格、28×28 内容、四边 2 px 留白、1 px `#2a1a12` 描边、每图标 ≤16 色、一物一图；同步做 WCAG 3:1/4.5:1、24 px 与 16 px 缩略、色盲模拟 `[依据: ART-B §4.6、ART-30/31；X-AT §5.7、AT-14/15/16]`。
12. **锁定 60 Hz 显示时按累计毫秒查帧**：用 `Σduration_ms` 定位帧号而非固定 fps 计数器；所有动画时长与事件在 `atlas_*.ron` 中可查询、可测试 `[依据: X-AT §4.2；ART-08]`。

---

## 1. 美术总规范（可量化验收）

### 1.1 虚拟分辨率与显示模型（D-ART-01）

| 项 | 规格 | 理由 |
|---|---|---|
| 世界虚拟画布（主） | **640×360**（16:9；×2 = 1280×720 默认窗口、×3 = 1920×1080、×4 = 2560×1440） | 与原型默认窗口 1280×720 成**精确整数倍**；40×22.5 格可见（16 px/格），上帝视角足够“看得见一片地” `[推断]` |
| 世界虚拟画布（低/性能回退） | **480×270**（×4 = 1920×1080；×3 = 1440×810；×2 = 960×540 带黑边） | 与 `prototype/render-demo` B8 口径一致；低端机与 1080p 全屏时 4× 整数放大；**B8 需补 640×360 对照** `[待验证]` |
| 渲染模式 | 模式 B（低分辨率 RT，`Bgra8UnormSrgb`/`Rgba8UnormSrgb`，`Msaa::Off`，外相机 `2×/3×/4×` 整数放大）为主；模式 A（逐精灵 `scale=1/zoom` + 相机/实体吸附，zoom∈{1,2,3,4}）为 LOD 切换与 QA 对照 | 两种模式均须在 R4 实现并可切换 `[依据: X-RA §2.1、RD-06]` |
| 逻辑像素密度 | 世界层固定 **16 px/格**（=4 px/m）；竖立物 10 px/m；近景只允许 ×1/×2/×3 整数放大（16/32/48 px/格） | 10 章 §7.1；`[依据: ART-B §1.1、§1.2]` |
| UI 渲染 | 独立相机按**屏幕原生分辨率**绘制，不随世界整数放大；`UiScale = clamp(min(w/1440,h/900),0.75,1.25)`；窗口 6 视口（1440×900 / 1024×768 / 760×1024 / 390×844 / 320×640 / 740×360） | 11 章 §1.11；RD-21 |
| 采样与吸附 | 图集纹理 `nearest`、无 mipmap、`ClampToEdge`、`Msaa::Off`、无各向异性；相机平移量化到 `1/zoom` 世界单位；缩放后实体位置吸附；`Tonemapping` 与 `DebandDither` 固定 | X-RA §2.3；B11 |
| 画质档 | `low / medium / high` 三档（见 §6.3）；只降画质，不降模拟精度、不改可见实体数量 | 10 章 §9.3；铁律 2 |

**可见格数换算**：640×360 在 16 px/格（zoom ×1）下可见 40×22.5 格（900 格）；zoom ×2 = 20×11.25 格；zoom ×4 = 10×5.6 格（局部特写）。480×270 对应 30×16.9 格。UI 面板占屏（顶栏 40、左 160、右 360、底 56）后中央世界视口仍 ≥ 640×420 逻辑像素 `[推断]`。

### 1.2 尺寸、占格、锚点、碰撞盒（五元组）

**统一换算**：`1 格 = 4 m = 16 px`；`地面 4 px/m`；`竖立物 10 px/m`；`人物 1.7 m → 17 px 可见高`；`树 4–8 m → 40–80 px`；`建筑高 = 占地深(格)×16 + ceil(檐高(m)×10)`（平铺类港口/桥/船/农田按例外表）`[依据: ART-B §6.2 ART-02/ART-19]`。

| 类别 | 画布（w×h px） | 占格 | anchor（脚点像素） | 命中盒（相对脚点，格） | 备注 |
|---|---|---|---|---|---|
| 人物（成人） | 16×24（可见身高 17 px，余 7 px 给帽/举手/浮动） | 1×1 | (8, 22) | 圆 r=0.25 或 Rect(−0.2,−0.2,0.4,0.4) | 4 肤色×4 发色×8 衣色靠 ramp 换色，不增帧 |
| 幼童/老人 | 12×18 / 16×22 | 1×1 | (6,16) / (8,20) | 同上 ×0.7 | 与成人共用动画，画布组独立 `[ART-07]` |
| 小型动物（兔/鸡/田鼠） | 10×8（最小 8×8） | 0.5–0.6 格碰撞 | 底中 (5,7) | 圆 r=0.15 | 10 章 §7.2 |
| 中小型兽（猫/狐/狼） | 12×8 / 16×12 | 0.6–0.9 | (6,7) / (8,11) | Rect(±0.3, ±0.25) | 狼 16×12 为基准；与 02 章 `frame_size(24,16)` 冲突以本表为准 `[ART-03]` |
| 大型兽（鹿/熊/马/牛） | 20×14 / 24×16 / 28×20 | 1–1.5 | 底中 | Rect(±0.5, ±0.4) | 熊 24×16 |
| 巨型兽（猛犸/巨鲸/巨龟/巨猿/巨鹰/利维坦） | ≤64×48；>64×48 拆为主体+附属段 | 2×2–4×4 | 主体底中；分段各给 anchor | 多段 Rect；翼尖/触腕不算命中 | 10 章 §7.2；`hit_body[]` |
| 神话生物（龙/海怪/鹏/蛟/凤凰等） | 主体 ≤64×48（龙 64×48、海怪 64×48、鹏 64×48、蛟 64×32、凤凰 48×48、麒麟 32×32、海蛇 64×32） | 2×2–4×4 | 底中；翅膀/触腕/尾分段独立 | 分段 Rect（仅躯干 + 头） | 见 §3.5 |
| 鱼群/鸟群（LOD1 代理） | 8×8 三点品字 或 1 帧紧凑图 | — | 中心 | 无 | 中景用 1 帧紧凑精灵 + 状态色点 |
| 建筑 | 按 10 章 §7.3 表：民居 32×92、仓库/工坊 48×112、港口 48×24、城心 64×184、农田 32×32、营火 16×24、帐篷 32×56、桥 16×72、船 32×80 | 见 10 章 | 底中（桥/农田/港口为格心） | 占地矩形 | 高度公式统一为 `占地深×16 + ceil(檐高×10)`，港口/桥/船/农田为例外 `[ART-02]` |
| 树 | 32×48（成树，含 4–8 m 高）；苗/小/中 各 1 档 | 占 1 格 | 底中 (16,46) | 树干 r=0.2 | 阔叶 4 季 4 套树冠；针叶/雨林/棕榈不换季 `[ART-22]` |
| 瓦片/角块/装饰 | 16×16（fx 8×8–32×32；图标 32×32） | 1×1 | 瓦片无锚点；装饰底中 | — | 角块 16×16 贴边可平铺 `[ART-11]` |

**锚点常见统一规则**：同一动画所有帧 `anchor` 为同一像素；`anchor ∈ rect`；站立/作业动画各帧脚底不透明像素最低 `y` 的极差 ≤1 px；`rest`（24×16 躺卧）、巨兽分段、建筑灯位（`light_anchor`、`hp_bar`、`door`）用独立 slice/画布组声明 `[依据: ART-B §3.3、ART-07；X-AT §4.5、§4.7]`。同格多实体允许 `hash(id)` 决定的 ±0.3 格**纯显示**微偏移，不进模拟坐标与排序键 `[ART-26]`。

### 1.3 调色板体系

**世界主调色板 P01–P64（单一真源 `assets/art/data/palette.ron`）**：

| 族 | 颜色范围 | 用法 | 约束 |
|---|---|---|---|
| 中性/描边 | P01–P08（P01 `#0d0604`、P02 `#2a1a12`、P07 `#d8ccb0`、P08 `#ffffff`） | 描边、暗部、UI 分隔、高光 | 描边固定 P02 `#2a1a12` 1 px；**禁止大面积纯黑/纯白**（≤2% 像素作眼睛/金属高光） |
| 肤色/毛发/布衣/金属与火/草/土木/石/水沙 | P09–P64（9 色族） | 世界层源素材 albedo | 每族预生成 3–5 阶（建议 5 阶）ramp |
| 修复项 | **P60 由 `#318a99`（与 P22 重复）改为灾异/警示色 `#ff3b30`**，确保 64 个唯一值 | 闪电/血月/火山/预警 | D-ART-02；改后 `palette_lint` 唯一色 = 64 `[ART-01，ART-18]` |
| 作用范围 | **只约束世界层源素材（L0–L5）**；UI 主题 9 令牌（`#efd196`、`#ffe9b4`、`#b28c5c`、`#6e5331`、`#2c7f6d`、`#6fc7aa`、`#0d2422`、`#efe0bd`、`#b9cbbe`）与点光色、季节色偏、受击闪白是**着色参数**，分属 `palette.ron` 的 `ui` 段 | 避免“全图 ≤64 色 vs 主题色不在盘内”矛盾 | D-ART-10；`[ART-17/ART-31]` |
| 图标调色板 | P01–P64 子集（描边 P02）+ 至多 8 个釉色（gold `#efd196`、jade `#2c7f6d` 等）；每图标 ≤16 色 | `atlas_ui` 图标 | `palette_lint --scope ui` |
| 换色规则 | 每个 ramp 5 阶（阴影/暗/主/亮/高光）；制作期用 Aseprite `--palette` 精确替换整条 ramp；**描边 `#2a1a12` 与高光白不参与换色**；成品预烘入图集 | 表型色系、旗帜/阵营色、季节、群系适应 | 运行期实时换色仅用 1D LUT/通道遮罩，且不得用于 T0 成品 `[AT-22]` |

**hue-shift 与明度**：色相随亮度向暖（黄）偏移、暗部更饱和并向冷偏移；相邻色阶色相偏移 6–10°、总偏移 ≤20°；每族 ≥5 个可分辨明度级，明暗极差 ≥25 L*；亮度单调；饱和度峰值居中且不达 100%（“高饱和+高亮度”是最大错误）`[依据: X-AT §5.3；Slynyrd 9 阶/+20° 参数；ART-18]`。10 章“亮度×0.62/×1.25 + 色相 ±8/6°”的运行时公式**改为预生成 ramp**，不做运行时计算。

**单帧色数上限**（含透明，不含运行时 tint/光照）：生物/人 ≤16、建筑 ≤24、瓦片 ≤8、特效 ≤16、图标 ≤16；全盘 ≤64 `[M-01]`。

### 1.4 抖动、描边与轮廓可读性

| 项 | 规范 | 验收 |
|---|---|---|
| 抖动允许范围 | 天空/水面/沙地/大面积墙面/夜色叠加的 2–3 阶过渡；首选板式（Bayer 4×4/2×2 或 3–4 个自定义 4×4 图案），禁用误差扩散噪点簇 | 抖动像素占所在渐变区 5%–35%；整图 ≤25%；渐变带 ≤4；相邻带 ΔE(76) ≤18；循环内相位固定（不闪） |
| 抖动禁止 | 角色轮廓与描边处、图标内部、50% 棋盘满铺、每帧变相位 | 人工 + 脚本 |
| 描边 | 外轮廓 1 px `#2a1a12`、无抗锯齿；内部用**选择性描边**（只描暗侧/交界）；金属可加 1 px 高光边；轮廓像素占角色不透明像素 ≥25%（WorldBox 实测纯黑占 36.3%） | M-03 ≥90% 轮廓像素为 P02；无抗锯齿 |
| 轮廓对比 | 轮廓像素均色对草地/沙地/夜底 WCAG 对比度 ≥3:1 | M-05 |
| 轮廓唯一 | 同类别二值轮廓哈希（alpha>128）两两不同；换色变体允许同轮廓但须有色系哈希；Mythic 必须用配件/分段改变轮廓 | M-06 |
| 缩略可读 | 24 px 最近邻 + alpha>128 二值化后轮廓哈希唯一、连通域 ≤3、最小特征 ≥1 px；图标补 16 px 类别可分测试 | M-07；`[ART-32]` |
| 最小特征 | 32 px 源下 ≥1.5 px，24 px 缩略下 ≥1 px | 10 章 §7.5；[ART-32] |
| 透明边 | 每帧四边 ≥1 px 全透明（图标 ≥2 px）；透明像素 RGB 填 0 或描边色防白边；图集 gutter ≥2 px（fx ≥1） | M-09 |
| 光照方向 | 统一**左上暖主光、右下冷阴影**（上面亮、下面暗、右下最暗）；同一角色不同帧明暗面不得相反；左上 3×3 均亮 ÷ 右下 3×3 均亮 >1.15；金属左上高光、水面左上亮纹 | M-24；人工抽检 30 帧一致率 100% |
| 夜间可读 | 窗灯/火光/萤火/月面/闪电为 emissive，不参与夜色乘法；光照 pass 后发光像素亮度 ≥ 同位置环境 1.8×；火场 3×3 合并点光后仍可见 | `[ART-20]`；夜景截图 |
| 细节密度（16×16 基瓦） | 非透明率 55%–85%；色簇（连通域）3–7 个、单簇 ≤40 px；相邻像素异色率 0.20–0.45；禁止均匀噪声与 >1 px 随机噪点 | M-17 `[依据: X-AT §5.8]` |
| 后处理 | 顺序：低分辨率场景 → 2D 光照（HDR `Rgba16Float`）→ 点光/自发光 → tonemap → 天气雾/光束（仅 high）→ L8 选中环 → 整数放大 → UI 相机；Bloom 仅对超阈值发光像素、半径 ≤2 px（仅 high）；默认关 CRT/色差 | 后处理产生的半透明/中间色像素占世界层 ≤3% |

### 1.5 中文像素字体与字体栈

| 用途 | 字体 | 许可 | 字号档 | 约束 |
|---|---|---|---|---|
| 像素 UI 主字体（首选） | **Fusion Pixel Font 缝合像素字体** | OFL-1.1（构建程序 MIT） | 12 / 24 px 两档 | `FontSmoothing::None`、整数坐标、`Msaa::Off`；随包附 `OFL.txt`；支持简/繁/日/韩与泛拉丁 `[依据: X-RA §6.4；RD-13/14]` |
| 像素字体备选 | Ark Pixel（OFL，10/12）、Cubic 11（OFL，繁体） | OFL-1.1 | 12 px | 仅当 Fusion Pixel 缺字时按缺字回退 |
| 正文/长文本（图鉴、编年史） | Noto Sans SC / Noto Serif SC（**子集化**） | OFL | 13 / 16 px | 整包单手重 OTF 实测 7.95 / 11.23 MiB，必须按 UI 文案子集化并 CI 测字形覆盖 `[ART-36]` |
| 数字/表格 | JetBrains Mono / Sarasa Mono SC | OFL | 13 px | 强制等宽、千分位 |
| 不使用 | Zpix（商用 $1000/产品）、任何未授权商业字体、SDF 字体、BMFont（Bevy 不原生支持） | — | — | `[RD-13]` |
| 字体句柄上限 | 同屏 ≤2 个字体句柄；每个（字体, 缩放后字号）组合各建一张字体图集；B9 目标字体图集 ≤4 张、>8 张即砍字号档 | — | — | `[X-RA §6.4；B9]` |

---

## 2. 像素动画规格

### 2.1 时钟、帧率与相位（铁律）

1. **三时钟**：模拟时间（位置插值/太阳相位）、显示时间 `DisplayClock`（步态/当前循环/闪烁；`display_time += min(sim_rate, 4.0)×dt_real`）、真实时间（UI 过渡/即时特效）。高倍率降帧枚举 `AnimLod`：`Full`（1×–4× 全帧）、`KeyframesOnly`（≥10× 只播关键帧/命中帧）、`BoundaryOnly`（≥50× 只在动作边界切姿态）`[依据: X-RA §5.1；10 章 §6.5]`。
2. **默认 10 fps = 100 ms/帧**（恰好 6 个 60 Hz 刷新）；推荐整刷新帧时长：33/50/67/83/100/167/250 ms；12 fps 在 Aseprite 毫秒整数中只能写 83 或 84 ms，60 Hz 上长期漂移 → **默认用 10 fps**，高速档用 50 ms（20 fps）成对帧或显示层累计毫秒取整 `[依据: X-AT §4.2；AT-08]`。
3. **播放位置由累计时长决定**：`frame = 满足 Σduration[0..k] ≤ t 的最大 k`，不用固定 fps 计数器；暂停时 `display_time` 不减；截图回归固定 `display_time`。
4. **距离驱动步态**：`phase = floor(dist_m / stride_m × N) mod N`；`d ≤ 0.001` 相位冻结；成人 `stride_m = 0.75`（1.4 m/s → 11.2 帧/秒，落 8–12 fps 区）；`run` 用 `stride_run = stride/1.3–1.6`（不写“帧率×1.6”），帧率上限 15 fps；朝向取最近一次水平位移符号并缓存，原地作业不翻转；`n/s` 由 `heading.y` 阈值 ±0.4 滞回 `[ART-06；X-AT §4.5]`。
5. **事实动作同步**：近战命中/落锤进度/交付/受击/死亡按模拟 `fx_events` 的 tick 驱动，动画切到目标状态并把起始帧对准关键帧；挥空也播完整收招 `[依据: X-RA §5.6]`。装饰动作（张望、眨眼）按 `hash(id) % 64` 错相，禁止按槽位下标同步（教训 L07）。
6. **循环无缝**：循环动画首帧↔末帧像素差 ≤ 相邻中间帧最大差 ×1.5；`idle` 呼吸做对称（上 2 帧/下 2 帧），眨眼为独立 2 帧叠加层按 `hash(id, display_time)` 触发；首尾接不上时 tag 用 Ping-pong `[X-AT §4.3]`。
7. **逐帧时长范围 40–300 ms**；`idle/walk` 80–250 ms；任何帧 <40 ms 视为数据错误 `[M-12；ART-T14]`。
8. **受击闪白不新增帧**：shader `mix(albedo, vec3(1.0), flash)`，0.1 s（60 Hz 下 6 帧）；受击只叠 tint + 1 px 后仰，不重置 walk 相位 `[X-AT §4.6]`。
9. **残影/拖尾**：仅高速动作（冲刺、挥砍、龙翼、闪电）用 1–2 帧半透明拷贝（50%/25% 沿运动方向偏移 1–2 px）或 1 帧专用弧形拖尾帧；不常驻 `[X-AT §4.6]`。
10. **接触阴影**：脚下一枚 3–5 px 宽、40%–50% 透明度扁椭圆（用 P01 或调色板最暗色 + alpha），不画软边模糊；树/建筑用 L2 斜切剪影；`altitude`（飞行 0–120 m）改阴影偏移而非改锚点。

### 2.2 状态帧数表（默认值；`dir` 不计入，仅出 e/n/s，w 水平翻转）

| 状态（tag） | T0 核心种 | T1 常见种 | T2 图鉴种 | 循环 | 帧时长（ms） | 关键事件 `events` | 说明 |
|---|---|---|---|---|---|---|---|
| `idle` | 4（人形可 +眨眼 2） | 4 | 2 | 是 | 250×4（4 fps）或 166×4（6 fps） | — | 按 `hash(id)%64` 错相；人形 6 帧（呼吸 4+眨眼 2） `[ART-09]` |
| `walk` | 8（T0 可 6） | 6 | 4 | 是 | 100（10 fps；高速 83） | `(0,"footstep"),(4,"footstep")`（8 帧版） | 距离驱动；8 帧 = contact/down/pass/swing + 镜像 4 帧 |
| `run`（Flee） | 8（可复用 walk 6） | 6 | 4 | 是 | 80–100 | 同 walk | `stride_run = stride/1.6`；≤15 fps |
| `fight`（近战攻击） | 5 | 4 | 3 | 否 | 预备 100、蓄力 100、打击 50、停顿 50–80、收招 80–100 | `(2,"hit")`（5 帧版；4 帧版 `(1,"hit")`） | 命中帧固定并唯一；对齐裁决 tick；远程/施法 4 帧：`(1,"cast"),(2,"projectile")` |
| `hurt` | 2 | 2 | 1 | 否 | 50+50 | `(0,"hurt")` | 第 0 帧后仰 1–2 px + 闪白；第 1 帧回正 |
| `dead` | 3（倒地 2+遗骸 1） | 2 | 1 | 否 | 80/100/120 | `(0,"death"),(last,"corpse")` | 保留 200 tick（20 s）后 60 tick 线性或 16 级抖动淡出；淡出后不参与拾取/排序 |
| `work_gather` / `work_build` | 4 | 4 | — | 是（仅静止作业） | 250（4 Hz 节拍） | `(3,"impact")`（或 `(1,"contact"),(3,"impact")`） | 举—落—触—收；行走时一律播 walk（行走优先） |
| `eat` | 4（两帧吃相循环） | 4 | — | 是 | 166–250 | — | 4–6 fps |
| `rest` | 2 | 2 | — | 否 | 250 | — | 独立画布 24×16 躺卧，独立 anchor |
| `swim` | 4 | 4 | — | 是 | 125–166 | — | 水生/可涉水种；与 `Layer` 一致 |
| `fly` | 4 | 4 | — | 是 | 100–125 | — | 鸟/飞行神话；`altitude` 影响影子偏移 |
| `spawn` / `emerge` | 4 | 2 | — | 否 | 80–100 | `(3,"emerge")` | 投放/孵化/召唤出场；预算紧可省 |
| 巨兽/神话附属肢体（翼/尾/触腕） | 4–8/段 | — | — | 是 | 80–125 | — | 独立图层或独立段，`phase + Δ` 相位差摆动（龙/海怪追猎与袭击 16 相位必须逐帧不同） |
| 神话状态（Circle/Approach/Attack/Rest 等） | 每状态 4–8 | — | — | 视状态 | 80–150 | 状态相关 | 来自 05 章 6 个 `StateMachineDef`（dragon/kraken/cyclops/roc/jiao/vulture）+ R-CR 扩展 12–20 种 |

**关键帧分解**：
- 步态 8 帧（侧/斜俯视）：0 `contact`（前脚跟触地、身体最低、手臂与腿在摆动极限）→ 1 `down`（前脚掌放平、重心后移）→ 2 `pass`（双腿交叉、身体最高）→ 3 `swing`（后腿最前摆）→ 4–7 为 1–4 的镜像（微调透视）；手臂与对侧腿同相；头部起伏呈三角波而非正弦；脚步事件落 contact 帧 0 与 4 `[X-AT §4.4；Slynyrd]`。俯视版：walk 4 帧 / run 8 帧可取 run 子集。
- 攻击 5 帧：0 预备（反向蓄势 100 ms）→ 1 蓄力/起手（100 ms）→ 2 打击（50 ms，**命中帧**）→ 3 停顿/随挥（50–80 ms）→ 4 收招（80–100 ms）。重击：蓄势 150×2、预备 100、打击 50×2、停顿 100、收招 100×3。轻击可压缩到 4 帧/3 帧（T1/T2）。
- 死亡 3 帧：0 踉跄（80 ms）→ 1 倒地（100 ms，身体压扁 1 px，武器脱手可单独粒子）→ 2 遗骸（120 ms，停住）。
- 12 原则在像素下的落点：挤压拉伸用 1–2 帧整像素轮廓变化（落地压扁 1 px、起跳拉长 1 px，不改锚点）；缓入缓出靠逐帧时长（起势 120、加速 60、极限停 80、回落 60）；弧线用 1 px 台阶 + 1–2 帧 smear；跟随重叠（尾巴/披风/帽子晚 1 帧）；次要动作幅度不得大于主动作；夸张靠轮廓/头身比/姿态幅度，不做滤镜变形 `[X-AT §4.1]`。

### 2.3 Spritesheet 布局与元数据

**源文件规范**：`assets/art/src/<category>/<name>.aseprite`；图层自底向上 `L0_shadow`（可选，不入实体图集）、`L1_body`、`L2_shade`、`L3_light`、`L4_highlight`、`L5_contour`，纸娃娃组 `body/ head/ hat/ back/ weapon/ carry/ feet/`（组内再分 L1…L5）；`PIVOT` 图层仅作兜底，正式锚点用 **slice pivot**；每动画一个 tag，名 = `AnimState` 枚举的 `lower_snake`，tag 顺序固定（`idle` 最前）；逐帧设时长，不用全局 Speed；`PIVOT` 层导出前 `--ignore-layer` 或隐藏 `[X-AT §4.7；AT-10；RD-07]`。

**导出命令（唯一路径，`tools/art/export.sh` 封装）**：

```sh
"$ASEPRITE_BIN" -b assets/art/src/creatures/species/wolf.aseprite \
  --sheet build/art/sheets/wolf.png --data build/art/sheets/wolf.json \
  --format json-hash --sheet-type packed --sheet-pack \
  --shape-padding 2 --border-padding 2 \
  --ignore-empty --merge-duplicates \
  --list-tags --list-layers --list-slices \
  --filename-format '{tag}_{frame01}'
# 批量换色：同一模板多色系
"$ASEPRITE_BIN" -b assets/art/src/creatures/parts/torso_peasant.aseprite \
  --palette assets/art/src/palette/ramps/cloth_blue.png --save-as build/art/parts/torso_peasant_cloth_blue.png \
  --palette assets/art/src/palette/ramps/cloth_red.png  --save-as build/art/parts/torso_peasant_cloth_red.png
```

约束：`ASEPRITE_BIN` 环境变量指向已安装程序（EULA 禁再分发二进制，CI/美术机各一份许可，建议 ≥1.3.7、基线 1.3.18.x；缺失即失败）；**禁止 `--trim` 后按统一 anchor 推理**（固定画布或 `--trim-by-grid`；裁过则按 `spriteSourceSize/sourceSize` 换算）；**禁旋转**（`rotated=false`）；帧名由打包器按业务规则生成，不依赖 `--filename-format` 展开 `[X-AT §2.2.6、AT-01/AT-11]`。

**json-hash 字段与用途**：`frames`（hash：帧名→帧对象）或 `json-array`；每帧 `frame{x,y,w,h}`、`rotated`、`trimmed`、`spriteSourceSize{x,y,w,h}`、`sourceSize{w,h}`、`duration`(ms)；`meta{app,version,image,format,size,scale,frameTags[{name,from,to,direction}],layers[],slices[{name,keys[{frame,bounds,center,pivot}]}]}`。`duration←帧时长`、`canvas←sourceSize`、`anchor←slice.pivot`、`events←*.events.ron`（Aseprite 不原生导出事件，打包器合并；user_data 可作可选来源）`[X-AT §2.2.4；ART-B §3.2]`。

**入包图集清单 `atlas_*.ron`（生成物，禁止手改）**：

```ron
Atlas(
  name: "atlas_entities", texture: "atlas_entities_0.png", size: (2048, 2048), version: 3,
  source_hash: "sha256:…",
  frames: [
    Frame(
      name: "wolf_walk_e_03", group: "species/wolf", anim: "walk", frame: 3, dir: "e",
      rect: (0, 0, 16, 12), rotated: false, trimmed: false,
      canvas: (16, 12), anchor: (8, 11), duration_ms: 100, loop: true,
      events: [(0, "footstep"), (4, "footstep")],
      hit: [Rect(2, 3, 12, 8)], light_anchor: None, normals: false, ai_assisted: false,
    ),
  ],
)
```

**命名规范（正则，CI 强制）**：源文件 `^(base|part|species|person|tile|corner|deco|bld|fx|ui|icon)_[a-z0-9_]+\.aseprite$`；帧名：生物/人 `<id>_<anim>_<dir>_<frame:02>`（`dir ∈ {e,n,s}`，**不落盘 w**）；建筑 `bld_<type>_<stage>_<damage>_<dir>_<frame>`（`stage ∈ base/frame/shell/roof/done`，`damage ∈ d0/d1/d2` 对应耐久 75/36 阈值）；地形 `tile_<biome>_v<nn>`、`tile_<biome>_corner_<mask:02>`；装饰 `deco_<kind>_<variant:02>`；特效 `fx_<name>_<frame:02>`；图标 `icon_<category>_<id>`；UI `ui_<widget>_<state>_<slice>`；变体后缀 `_v01`、`_juv/_adult/_elder`、`_spring…`、`_elite/_boss`、`_snow/_desert`，维度顺序固定 `[X-AT §7.2、AT-26]`。变体索引键 `<id>@<anim>/<dir>/<variant>#<frame>`。

**朝向与翻转**：只画 `e` + `n` + `s`，`w` 运行时水平翻转；删除 `Instance.flip` 的 bit1（垂直翻转）仅留 bit0 `[ART-10；AT-13]`。非对称挂载物（武器、背包、盾、纹章）必须独立叠层，按朝向决定 x 偏移与是否镜像，防“换手”；镜像后出现文字/圣徽的需单独画 w 替换件 `[X-AT §4.5]`。8 向 move 用 4/8 向阈值映射（`|dx|>|dy|` 取 e/w，否则 n/s，±0.4 滞回）`[Q-AT-09 倾向 3+镜像]`。

### 2.4 程序化补间、切片与表现层

| 技术 | 规格 | 禁止 |
|---|---|---|
| 位置补间 | 仅位置插值（快照三缓冲，整数累计 `dist_mm`）与相机跟随平滑（响应 ∝ √实测倍率；切换对象/暂停/帧间隔≥160 ms/距>3 格立即对齐）；不改动画相位公式 | 用补间伪造缓动位移 |
| 部件/切片组合 | 高频组合（人形×服装色、T0 模板）**离线预烘**；低频部件（武器/货物/头饰）**运行期叠层**；`parts.ron` 字段 `{id, slot, priority, z, bodies[], canvas, anchor, frames, palette_ramps[], credits[]}` | 运行时对像素做非整数旋转/缩放 |
| 次级运动 | 翼/尾/触腕/旗帜/藤蔓/风车：主体帧 + 附属件按 `sin(2π(t·f + hash))` 相位差摆动；只改显示 | 全肢同相位（木偶感）；16 相位全等 |
| 巨兽分段 | 龙：主体+双翼+尾；海怪：主体+触腕×4；鹏：主体+双翼；触腕/翼每段独立 4–8 帧或按角度预烘 8 方向；无骨骼运行时（不用 Spine） | 连续旋转破坏像素格 |
| 值驱动帧 | 施工四阶段、农田四阶段、树 4 生长阶段、耐久 d0/d1/d2：按数值映射帧/叠加层 | 每阶段整屋重画 |
| 阴影/描边/闪白/残影 | 见 §2.1 第 8/9/10 条；选中环 2 帧脉动 + 描边膨胀（4/8 邻域，1 设备像素），不参与 y 排序与光照；被 L5 遮挡 >60% 的选中对象覆盖精灵降到 0.45 不透明度 | 预烘白图帧；常驻残影；选中即改调色板 |
| 风摆/草叶 | 顶点着色器按 UV 顶部权重 `sin` 位移，只作用 L1/L5 覆盖层，不改 L4 脚点；`topWindExposure≈0.25` | 改脚点锚 |
| 高倍率 | `AnimLod`：Full/KeyframesOnly/BoundaryOnly；≥10× 只播命中等关键帧，保证“拍数少但不拍错” | 高倍率补帧 |

---

## 3. 生物素材体系（支撑 148 候选 → 300+ 物种）

### 3.1 五轴复用模型与九体型模板

**五轴**（`species.ron` 的 `art` 扩为 `{template, palette_series, parts, scale, anims, hit_body}`，并同步到 `species_art.ron`，`wb_data::validate()` 启动期校验：模板/色系/部件/动画任一缺失即失败并报 `species.id` + 字段名，教训 L19）`[ART-12；AT-19/AT-21]`：

| 轴 | 机制 | 字段 | 外部依据 / 约束 |
|---|---|---|---|
| ① 体型模板 | 9 类骨架：`biped_s / biped_m / quadruped_s / quadruped_m / avian / serpent / aquatic / swarm / giant`；共享整套动画帧；每种模板给出默认画布/锚点/帧数/方向数 | `template` | WorldBox 动物与文明进化种共用结构（42 对成对页）；RimWorld 体型×朝向×服装 |
| ② 表型色系 | 每色系 5 阶 ramp（阴影/暗/主/亮/高光）；身体/毛/花纹/翼/角各引一个 ramp；8–12 个 ramp ×5 阶 = 40–60 色 | `palette_series{body,fur,accent,…}` | WorldBox 52 表型、每表型 5 色阶；`palette.ron` |
| ③ 部件叠加 | 槽位：`head/horn/ear/crest/wing/tail/shell/saddle/crown/back/weapon/carry`；只画增量帧或静态偏移 | `parts[(slot,id,offset)]` | WorldBox 头/身/王冠/头盔；RimWorld 头饰 3+1、服装 15+1 |
| ④ 缩放 | `scale ∈ {0.6(幼), 0.75, 1.0, 1.25, 1.5}` 与 `species.size`（米）联动；像素高 ≈ `ceil(size_m×10)×scale`；整数档优先，非整数只用最近邻导出的独立帧 | `scale` | WorldBox Creature Size 0–17 档；`[ART-13]` |
| ⑤ 状态/阶段/角色 | 幼体/成年/长老；文明化兵种/王/领袖/工人；精英/首领；群体代理态 | `life_stages`、`roles`、`variants[]` | WorldBox 动物与 animal child；王/领袖/战士/男/女/童 |

**六轴分类 → 美术映射**（来自 [R-CR] §1.1 的 `niche / body_class / sapience / faction_kind / habitat / myth_tier`）：`body_class tiny/small` → quadruped_s/swarm；`medium` → quadruped_m；`large` → quadruped_m(biped?)/giant；`huge/colossal` → giant 或 mythic；`habitat` 含 Water/Bed → aquatic；`Air/Sky` → avian；`myth_tier 3–4` → mythic 独立模板+分段；`sapience: sapient` 的 11 个智慧种族**复用 `biped_m` + 部件/ramp**（精灵长耳、矮人矮壮、鱼人水生部件、半人马四足躯干等，均通过模板+部件表达，不新建 11 套全身帧）`[依据: R-CR §1.1、§6.3 K 类]`。

### 3.2 两套“LOD”必须区分（R4 最容易混淆处）

| 概念 | 归属 | 档位 | 视觉/资产含义 |
|---|---|---|---|
| **渲染 LOD**（10 章 §4） | `wb_app`/`wb_render` | 近景 `≥16 px/格`（进 16/出 12.8）→ 全动画 + 叠加层；中景 `6–16 px/格`（进 6/出 4.8）→ 1 帧紧凑精灵 + 状态色点（1–2 px，P01–P64 取色：饥饿/受伤/工作/逃跑）；远景 `<6 px/格` → 不画个体，4×4 格聚合块/密度图（Alpha `0.22+count×0.09` 上限 0.85）+ 缩略图；选中者始终单独绘制 | LOD 阈值**唯一来源**就是本表（收敛 10 章 §4/§9.3/13 章 §7 三套冲突数值）；low 档可整体上移一档（8/24）并标 `[待验证]` `[ART-05；AT-24]` |
| **模拟 LOD 0–3**（[R-CR] §1.2） | `wb_sim` | LOD0 纯统计 / LOD1 群代理 / LOD2 完整个体 / LOD3 英雄级（龙/海怪/神祇永不降级） | 视图映射：LOD3 实体在视野内**恒用近景全动画且不参与聚合**；LOD1 群代理画群心精灵×1（1 帧）+ 数量点；LOD0 不画个体（并入聚合/统计层）；由逻辑决定，不由相机决定 `[C-03]` |
| **资产分级 T0–T3**（生产预算） | `species_art.ron` | T0 核心 ≤40 种（~34 帧×3 向）、T1 常见 ≤80 种（~18 帧）、T2 图鉴 180 种（~7 帧，共享模板+换色）、T3 仅数据/图鉴文本（0 帧，共用 T2 模板 + 图标） | 300 种总计 ≈4,060 帧 ≈1.5–2.5 页 2048²；若全按 T0 画则 ≈30,600 帧、20+ 页，不可行 `[AT-27；X-AT §7.6]` |

**映射规则**：`myth_tier 4`（8 个神祇/神使）与 `myth_tier 3`（14 个龙/海怪+骨龙/九头蛇等）一律至少 T0 规格+独立图标；`elite/boss` 用 ramp 提 1 阶 + 1–2 个配件（角/披风/冠）+ fx 光环（不新增帧）；`rare/epic/legendary/mythic` 视觉区分靠“配件 + 色阶 + 粒子/光环 + 图鉴底框”，不重画全套 `[R-CR §6.4；X-AT §6.3]`。

### 3.3 变体、成长阶段、稀有度与群系/行为标志

| 维度 | 取值 | 适用 | 存储 | 上限 |
|---|---|---|---|---|
| 表型/色系 | 8–12 ramp ×5 阶 | 人、家畜、广布兽 | ramp 文件共享 | 不占图集 |
| 成长阶段 | `juv`（scale 0.6）/`adult`/`elder` | 可驯养/可繁殖动物、树、作物、神话幼体 | juv 共用帧+缩放，或 2–4 专用帧 | 每物种 ≤2 阶段增帧 |
| 稀有度外观 | `elite`=ramp+1 配件；`boss`=+1 配件+fx；`mythic` 独立物种 id | 全部物种 | 组合，不新增帧 | 每物种 ≤2 变体 |
| 季节 | 春/夏/秋/冬 | 仅 4 种阔叶树冠 + 2 套草簇 + 雪盖 mask + 农田/作物；针叶/雨林/仙人掌不换 | 4 套树冠帧或 ramp 替换 | 仅植被 |
| 群系适应 | `_snow/_desert/_swamp/_volcanic` | 少数广布种（狼、鹿、人） | 1–2 个 ramp 替换，轮廓不变 | 稀疏声明 |
| 个体微差 | 2–3 个叠加层（疤痕/斑点/毛色斑） | 人形、常见动物 | `hash(world_seed, id, "appearance")` 选 | 每类 2–3 |
| 群系/稀有度/AI 行为视觉标志 | 状态色点（中景 1–2 px）：饥饿=金、受伤=珊瑚红、逃跑=白、工作=玉；群心标记=3 点品字；夜间/冬眠=月亮小点；领地/敌对=旗色描边；`elite`=金边 1 px；`boss/mythic`=光环 fx；不可用/不存在=去饱和 60%+alpha 0.45（不另画） | 全渲染层 | 着色器/叠层 | 颜色取 P01–P64；不得仅靠红/绿区分（色盲） |

**稀疏声明**：所有变体必须在 `species_art.ron` 的 `variants[]` 白名单声明，运行时不得随机生成未声明变体；同种子同外观，保证截图回归可复现 `[X-AT §6.3]`。同一物种不同变体的二值轮廓可相同，但单帧 RGBA 哈希必须唯一 `[X-AT §7.4]`。

### 3.4 Mythic 生物设计规格（14 神话 + 8 神祇/神使 + 扩展 12–20 种）

| 生物 | 主体画布 | 附属分段 | 方向/帧 | 专属状态（RON 状态表） | 特效与表现 | 命中分段 |
|---|---|---|---|---|---|---|
| 赤龙/蓝龙/冰龙/黑龙（四色龙） | 64×48（躯干+头） | 双翼 32×32×2、尾 24×16、角/鬃 | e/n/s 3 向；每状态 4–8 帧；翼 8 帧相位差摆动 | Circle / Approach / Attack（吐息）/ Rest；`breath_kind` 着色（火/雷/冰/酸） | 吐息 4–6 帧锥形 fx + 余烬粒子；低飞恐惧：地面大影（altitude 偏移）；龙鳞 emissive 微弱 | 躯干 Rect(±1.2, ±0.6 格)+头；翼尖不算 |
| 海怪 kraken | 64×48（头+躯干） | 触腕×4（每段 32×24，4–8 帧） | 浮出/缠绕/拍击 各 4–6 帧；触腕 8 相位 | Lurk / Emerge / Grapple（缠船）/ Slam / Submerge | 漩涡贴花（4 帧旋转）、墨雾粒子、船体摇晃 | 头+躯干；触腕不命中 |
| 利维坦 leviathan | 64×48 | 尾鳍 32×24、背鳍 | 游弋 6 帧、吞噬 5 帧（`(2,"hit")`）、鲸歌 4 帧 | Roam / Call / Swallow / Dive | 声波环 3 帧、漩涡、巨浪 6 帧 | 躯干+口 |
| 鹏 roc / 峰巅鹫 vulture | 64×48（鹏）/ 48×32（鹫） | 双翼 32×32×2 | 滑翔 6 帧、俯冲抓取 5 帧、振翅 8 帧 | Soar / Circle / Dive（抓羊）/ Rest | 下落阴影按 altitude 缩/移；风线粒子 | 躯干/爪 |
| 蛟龙 jiao / 海蛇 sea_serpent / 娜迦 naga | 64×32 / 64×32 / 24×32 | 体节 3–5 段（每段 16×16）或尾 | 游动 6–8 帧 S 形波动（按节相位差 0.15 s） | Lurk / Coil / Bite / Constrict | 水花 4 帧、缠绕船体叠层 | 头节 + 中段 1–2 |
| 凤凰 phoenix | 48×48 | 双翼 24×24×2、尾羽 24×32 | 飞行 6 帧、浴火 4 帧、重生 6 帧 | Fly / Rebirth / Burn | 火焰拖尾 4 帧、涅槃爆炸 6 帧、治疗光环 | 躯干 |
| 麒麟 qilin | 32×32 | 角/鬃 | 行走 6 帧、踏地 4 帧 | Walk / Bless | 祥瑞光环、土地复苏粒子 | 躯干 |
| 九头蛇 hydra / 骨龙 bone_dragon / 巫妖 lich / 树精 treant 等 | 48×48 / 64×48 / 16×24 / 48×64 | 九头×多段 / 翼 / 法杖 / 树冠 | 复用龙/亡灵石/树模板；`undead` 套用骨色 ramp | 复用对应模板状态表 | 断头再生（2 帧+粒子）、亡灵绿火、树精伪装切换 | 分段 |
| 8 神祇/神使（山神/河神/海神/太阳神使/雷神使/森林之母/瘟疫使者/丰收守护） | 64×64 或 32×48（半抽象） | 领域光环、神体轮廓（非常规四肢） | 每神仅 2–4 状态：Dormant / Manifest / Wrath / Bless，每状态 4–6 帧 | 事件驱动；无常规行走 | 领域粒子（雨/日/雷/叶/孢子/麦穗）、场地染色、天气提示；`myth_tier 4` 恒 LOD3、全图 ≤6 | 仅神体中心（且半神可被 `holy` 克制） |

**统一要求**：主体 ≤64×48（仅神祇可 64×64，超限拆分段）；全部 Mythic 有专属图标 `icon_species_<id>`（32×32，剪影+1 特征器官）；全动画含 `idle/walk(游/飞)/fight(含 hit)/hurt/dead` 5 个必备 tag（神祇可省 walk/dead，但须 `manifest/wrath/bless`）；`altitude` 0–120 m 只影响影偏移与落点；`hit_body` 分段必须给；特效层单独占 `atlas_fx`，不烘进主体帧 `[依据: 10 章 §7.2；ART-13；R-CR §1.3 第 8/9 类；R-WX §5]`。工时估算：每条龙/海怪/鹏 48–80 h，每个神祇 30–60 h，骨龙/九头蛇/巫妖/树精 24–48 h `[推断，±50%]`。

### 3.5 148 候选分类清单骨架与素材需求示例

**清单骨架（按 R-CR §6.3 的 11 类，A–K；括号内为候选数、资产分级建议、模板）**：

| 类 | 内容 | 数量 | 资产分级 | 主模板 / 特殊 |
|---|---|---:|---|---|
| A | 普通动物·食草与小型 | 28 | T1 为主（鹿/羊/野牛/驯鹿等 10 个 T0；田鼠/跳鼠等 LOD0 可 T2） | quadruped_s/m；鸟禽用 avian（鸵鸟/企鹅/火烈鸟） |
| B | 捕食者 | 18 | T0 8（狼/熊/狐/狮/虎/豹/北极熊/金雕）+ T1 10 | quadruped_m；鹰/隼/鸮用 avian |
| C | 群居/飞鸟/水生/洞穴 | 13 | T1 8（蜂/蝗/鱼群/鲨/鳄/章鱼/洞螈/盲鱼）+ T0 5 | swarm/aquatic/serpent（鳄） |
| D | 幻想生物（独角兽/狮鹫/史莱姆/小妖精/树精/九头蛇/奇美拉/陆行鸟…） | 20 | T0 4（狮鹫/树精/九头蛇/史莱姆）+ T1 10 + T2 6 | 复用 quadruped_m/avian + 部件；九头蛇用 serpent 多段 |
| E | 亡灵（骷髅/僵尸/幽灵/巫妖/骨龙…） | 10 | T0 4（骷髅/僵尸/巫妖/骨龙）+ T1 6 | biped_m + 骨色/幽绿 ramp；骨龙用龙模板 |
| F | 元素生物（火/水/土/气/冰/雷/熔岩/毒/光/暗元素） | 10 | T0 3（火/水/土）+ T1 7 | swarm/blob 模板 + 粒子层（元素体无固定肢） |
| G | 巨兽（猛犸/巨鲸/巨龟/巨猿/巨鹰/利维坦/巨鹿/巨蟒） | 8 | 全部 T0（giant/aquatic） | 64×48 上限或分段 |
| H | 龙/海怪等神话生物 | 14 | 全部 T0+神话规格 | 见 §3.4 |
| I | 半神/神祇/神使 | 8 | 全部 T0+神话规格 | 见 §3.4 |
| J | 恶魔（小恶魔/魔犬/恶魔/魅魔/炎魔/暗影魔/领主/召唤师） | 8 | T0 3（小恶魔/魔犬/领主）+ T1 5 | biped/quadruped + 暗红/紫 ramp；领主带光环 |
| K | 智慧种族（精灵/黑精灵/矮人/兽人/哥布林/半身人/半人马/鱼人/蜥蜴人/鼠人/巨人族） | 11 | T0 全量（文明种族=玩家可投放） | 全部复用 `biped_m` + 部件/ramp；鱼人用水生部件、半人马用 quadruped_m 上身、巨人族 scale 1.5 |

**素材需求表示例（16 条，字段：模板 / 画布 / 方向 / 必备 tag / 变体 / 图标 / 预估工时）**：

| id | 名称 | 分级 | 模板 | 画布 | 向 | 必备 tag（帧数） | 变体/部件 | 工时 h |
|---|---|---|---|---|---|---|---|---|
| `deer` | 斑鹿 | T0 | quadruped_m | 20×14 | e,n,s | idle4 walk8 run6 fight4 hurt2 dead3 eat4 | 雪地 ramp；成年雄性角部件 | 6–8 |
| `hare` | 白兔 | T1 | quadruped_s | 10×8 | e,n,s | idle4 walk6 hurt1 dead2 | 白色 ramp（稀有 0.02）；无 | 3–4 |
| `sheep` | 绵羊 | T0 | quadruped_m | 18×12 | e,n,s | idle4 walk8 eat4 hurt2 dead3 | 剪毛/未剪毛（叠加层）；群心标记 | 6–8 |
| `wolf` | 灰狼 | T0 | quadruped_m | 16×12 | e,n,s | idle4 walk8 run8 fight5 hurt2 dead3 eat4 | 灰/白化/冬毛 ramp；精英=暗毛+颈甲 | 8–10 |
| `polar_bear` | 北极熊 | T0 | quadruped_m(scale1.25) | 28×18 | e,n,s | 同 T0 全套 | 雪地 ramp；无 | 8–10 |
| `eagle` | 金雕 | T1 | avian | 20×16 | e,n,s | idle4 fly6 walk4 fight4 hurt2 dead2 | 翼 8 帧相位；无 | 5–6 |
| `shark` | 灰鲨 | T1 | aquatic | 24×12 | e,n,s | idle4 swim6 run8 fight4 hurt2 dead2 | 无 | 5–6 |
| `crocodile` | 沼鳄 | T0 | serpent/aquatic | 28×12 | e,n,s | idle4 walk6 swim6 fight5 hurt2 dead3 | 无 | 7–9 |
| `bee` / `locust` | 蜜蜂/蝗虫 | T1 | swarm | 8×8 | e,n,s | idle4 fly6 | 2 套外观；群心 3 点品字 | 2–3 |
| `slime` | 史莱姆 | T0 | swarm/blob | 12×10 | e,n,s | idle4 walk6 fight3 hurt2 dead2 | 绿/蓝/红 ramp（元素变体） | 5–6 |
| `griffin` | 狮鹫 | T0 | quadruped_m+avian翼 | 32×24 | e,n,s | idle4 walk6 fly6 fight5 hurt2 dead3 | 翼部件复用鹏；精英=金羽 | 12–16 |
| `treant` | 树精 | T0 | 树/giant 混合 | 48×64 | e,n,s | idle4 walk6 fight5 hurt2 dead3 | 3 季树冠；伪装态=静态树帧 | 14–18 |
| `skeleton` | 骷髅 | T0 | biped_m | 16×24 | e,n,s | idle4 walk8 run6 fight5 hurt2 dead3 | 骨色 ramp；兵种=武器部件 | 6–8 |
| `fire_elemental` | 火元素 | T0 | swarm/blob + fx | 16×20 | e,n,s | idle4 move6 attack4 hurt1 dead2 | 元素色 ramp；常驻火苗 fx 叠加 | 6–8 |
| `mammoth` | 猛犸 | T0 | giant | 48×32 | e,n,s | idle4 walk8 run6 fight5 hurt2 dead3 | 雪地 ramp；精英=象牙更长 | 16–20 |
| `red_dragon` | 赤龙 | T0 神话 | mythic dragon | 64×48 + 翼/尾 | e,n,s | 见 §3.4 | 4 色龙共用骨架换 ramp+息 fx | 48–80 |
| `kraken` | 海怪 | T0 神话 | mythic aquatic | 64×48 + 触腕×4 | e,n,s | 见 §3.4 | 无 | 48–80 |
| `sea_god` | 海神 | T0 神话 | mythic divine | 64×64 | 4 状态 | Dormant/Manifest/Wrath/Bless 各 4–6 | 领域光环 fx | 30–60 |

> 其余 130 个候选按 R-CR §6.3 同表展开（可直接把 `species_art.ron` 的 `tier/base/canvas/anims` 字段由该表批量 seed）。所有 `id` 与 `wb_data` 物种表一致；未列入 T0 的默认 T1/T2 规则。

**批量预算与工时**（沿用 [X-AT] §6.8，误差 ±50%）：T0 40 种 240–400 h（模板复用后 3–5 h/种）、T1 80 种 240–400 h、T2 180 种 90–180 h、人形 base+部件 60–100 h、地形 260–360 h、建筑 420–840 h、图标 60–110 h、特效 40–120 h、管线 60–100 h；**合计 ≈1,470–2,610 h**（2 名美术全职 5–8 个月）。叠加本种子新增的 14 神话（≈600–900 h）与 8 神祇（≈240–480 h）后，**全量路径 ≈2,300–4,000 h**；因此 §8 把神话列在 M4，并用共用骨架换色（4 龙一套骨架）压缩到 300–500 h `[推断]`。

---

## 4. 地形、天气、灾害特效素材

### 4.1 地形 tileset 规格

| 资产 | 规格 | 帧数 | 说明 |
|---|---|---|---|
| 基瓦（26 生境） | 16×16，每生境 ≥4 变体（T0）→ 4（3 变体可作 T1）；每帧 ≤8 色；内容贴边可平铺 | 26×4 ≈ 104（高频生境 6 变体） | 材质语法沿用 10 章 §7.6：草 3–5 簇、土 2–3 粒+1 裂、石 1 主裂+2 亮棱、木 2 顺纹+1 节疤、水 2 波纹、雪 1–2 亮点+1 淡蓝影；同屏 12×12 格内同变体重复 ≤8 次（`hash(cell,salt)%4` 选变体） `[X-AT §5.8、M-19]` |
| 生境角块（dual-grid） | 每生境 16 帧 ×16×16，4-bit 邻域掩码 0–15（对齐 Tiled Corner Set / Godot peering bits） | **26×16 = 416** | 取代“两两生境 ×4 = 1,300 帧”；角块中心落格点、每格取 4 邻域生境拼掩码；主地表仍可顶点色平均+细节瓦片，地貌边界（水/沙/石/雪/路）用角块叠加 `[ART-11；AT-17]` |
| 水/岸/崖 blob | 47-tile blob ×3 组；位权 `N=1,NE=2,E=4,SE=8,S=16,SW=32,W=64,NW=128`；旋转 90° = 索引×4 mod 256；排布 6×8 或 7×7 | **3×47 = 141** | 水岸线/崖壁/道路；与双网格互补 |
| 高频相似生境过渡 | 草甸↔阔叶林↔疏林↔稀树草原等 4–6 对 ×4 帧 | **24** | 仅用于“同类但色/质不同”的柔和混合带 |
| **过渡合计** | | **416+141+24 = 581 ≈ 580** | 由 `biomes.ron` 驱动重建脚本：生境 id 数量变化时角块总数自动更新 `[ART-11]` |
| 水面动画 | 河面 8 向流动纹理 ×2 变体（`flow_dir` 低 5 位映射 8 个 UV 旋转档）、瀑布 4 帧、岸线泡沫 4 帧、浅滩泡沫 4 帧、结冰边缘 16 帧（dual-grid）、熔岩 4 帧 | ≈ 44 | 水深 α：≤2 dm 0.55、2–20 dm 0.80、>20 dm 不画地面；冰面换材质不参与波纹；波纹用片元滚动 UV + 2 帧交替，时间来自 DisplayClock |
| 植被 | 树种约 33 种（针叶 3/阔叶 4/雨林 4/稀树 2/棕榈+仙人掌 2/苔原 2/竹 1/灌木 4/芦苇 2/花 6/蘑菇 3）：每树种 2 变体×4 生长阶段=8 帧；阔叶 4 种 ×4 季=64 帧 | ≈ 328 | 32×48 画布；L1 草簇/花/卵石/芦苇位置由 `hash(seed,cell,salt)` 决定，不耗模拟随机；风摆只作用 L1/L5 |
| 建筑/船/桥/帐篷/营火/农田 | 4 族 ×10 类：施工 4 阶段 + 完工 1 + 损坏 2（d0/d1/d2 对应耐久 75/36）；民居 +2 套随机外观；船 3 型×3 状态+帆 4 帧；桥木/石 2 材质×4 段 | ≈ 213 | 局部帧动画：烟/转轮/旗帜/烟囱烟做成独立 `fx_*` 叠层 4 帧，不整屋重画；建筑 slice 给 `hp_bar`/`door`/`light_anchor`（窗灯、烟囱） `[AT-30]` |
| 道路/资源图标/地表叠加 | 道路（土/石/铺石）用 16 帧角块或 47-blob；地表雪盖 mask 4 帧；资源点图标（矿/渔/果/木）小图 16×16 | ≈ 50 | 资源点与矿脉在地表 L0/L1 叠加 |

**细节与装饰配额（每生境）**：基瓦 ≥4 变体、角块 16、装饰 ≥8（T0）/4（T1）、地表到 3 个常见邻居（水/沙/石或雪）的过渡；草甸默认开局生境按 T0 满配 `[X-AT §5.8]`。

### 4.2 天气叠加（13 种 `WeatherKind`）与视觉映射

| WeatherKind | 视觉素材 | 帧/参数 | 引擎层 |
|---|---|---|---|
| Clear / Cloudy / Overcast | 无贴图/轻云影；`sun_mult = 1 − cloud×k` 调光；云影可 2 层滚动噪声（medium+） | uniform 驱动 | L6 全屏 |
| Fog | 2 层滚动噪声雾（low 用纯色叠加；high 加体积光） | 1 张 256×128 可平铺噪声，2 速度 | 全屏 pass |
| Rain | 斜线雨丝 2–3 帧（8×8/16×16 条带）+ 落地水花 4 帧；全屏雨 shader | 雨丝 3 帧、水花 4 帧 | L7 无状态 shader 粒子 `f(display_time, view_hash)` |
| Snow | 3 种雪片 ×4 帧 + 积雪覆盖材质由 `state.snow` 驱动 + 大地雪盖 mask | 12 帧 | 同上 |
| Blizzard | 雪 + 横向风切 + 屏幕白噪叠加（强度 uniform）+ 能见度降低的雾层 | 复用 Snow + 雾 | 全屏 + L7 |
| Thunderstorm | 雨 + 乌云 + 闪电：全屏闪白 2 帧（`hash(cell, floor(display_time×8))` 决定，不耗模拟随机）+ 分叉折线 3 帧 + 落点焦痕贴花 1 帧 | 闪白 2、折线 3、焦痕 1 | L6/L7 |
| Sandstorm | 沙尘横向条带 2 层 + 黄褐全屏 tint + 能见度 uniform（0.35） | 2 层滚动 | 全屏 + L7 |
| HeatWave / ColdWave | 屏幕色偏（热浪橙/寒潮蓝，仅 L0–L5）+ 高温热扭曲可选（high，≤2 px 幅度，整像素步进） | uniform | L6 |
| Drought | 地表龟裂 overlay mask（16×16 2 变体）+ 干枯草色 shift | 2 帧 | L1/L6 |
| 局部天气体（≤24 个 `WeatherCell`） | 云团阴影 blob（椭圆，随半径缩放、随强度调透明度）+ 降水范围圈（读快照只读投影） | 2 帧脉动可选 | L6/L7；`weather_snapshot` 只读 `[WX-37]` |

所有天气粒子与雨雪闪光**无状态**（位置/相位 = 函数(显示时间, 视图哈希)），暂停时即时特效仍播完；粒子上限 low/medium/high = 128 / 512 / 2048，同屏粒子批次 ≤2；每格 <6 px/格 时简化为灰尘/水花 `[X-RA §4.4、RD-18；ART-21]`。

### 4.3 灾害特效与元素视觉清单（对应 [R-WX] §3 与 [R-WG] 24 元素）

| 对象 | 素材规格（帧/尺寸） | 表现与层 | 备注 |
|---|---|---|---|
| 火（tile `Burns`/`state.fire`） | 火苗 4 帧（16×16，4 档强度可按帧/染色）、火星 4 帧、烟 6 帧（上飘，灰阶 ramp 变色）、焦土 overlay 2 变体 | L7 叠加 + L6 点光；连片火按 3×3 合并点光 | 火光闪烁 `hash(cell, floor(display_time×8))` |
| 熔岩（Lava 元素） | 4 帧（亮橙/暗红循环）+ 冷却成岩 2 帧 + 蒸汽 6 帧 + 热浪扭曲（high） | 在瓦片之上、精灵之下（半透明） | 与 Water 接触生成 Steam 的视觉 |
| 烟/蒸汽/灰/孢子 | 烟 6 帧、蒸汽 6 帧（偏白蓝）、火山灰 4 帧（高频轻粒子）、孢子/魔力 4 帧 | 元素层叠加；会随风场偏移 | 与 19 章 24 元素一一对应（见下表） |
| 闪电 | 折线 3 帧（4 种分叉变体）、闪白全屏 2 帧、击中焦痕 1 帧 | L7 + L6 一闪 | `PowerOp::Lightning`/雷暴共用 |
| 陨石 | 火球 4 帧 + 尾焰 4 帧 + 地面落点预警圈 2 帧（`fall_ticks` 期间）+ 撞击爆炸 6 帧 + 弹坑贴花 3 变体 + 冲击波环 4 帧 | L7；预警在 L8（不受夜色影响） | `Meteor`/`MeteorShower` 间隔 55 tick |
| 火山 | 喷发柱 6 帧 + 火山弹 3 帧 + 熔岩舌 4 帧 + 落灰粒子 + 火山口发光 | 复用熔岩/烟/灰 | 子状态 Swell/Erupt/Cool 可只换强度 |
| 海啸/洪水 | 浪墙 6 帧（4 向镜像按浪向）+ 浪花泡沫 4 帧 + 退水泡沫 4 帧 + 淹没水面材质 | L3 水面扩展 + L7 | 海啸 `strength` 缩放浪高 |
| 龙卷风/飓风 | 漏斗 4 帧（旋转循环，按风向偏转）+ 卷起碎片 4 帧 + 风线 2 帧；飓风=雨+风+浪组合 | L7；核心区读 `Hazard` | 路径由快照只读 |
| 地震 | 镜头抖动（≤3 px 整像素，衰减 1 s）+ 地面裂纹贴花 4 变体（按 magnitude 选/叠）+ 落石 4 帧 | L8 抖动（可由“减少动效”关闭） | 裂纹保留为地震疤痕 |
| 雪崩/滑坡 | 雪浪 6 帧 + 滚石 4 帧 + 尘雪 4 帧 | L7 | |
| 蝗灾/瘟疫 | 蝗群 2 帧点阵（群代理）+ 作物啃食 overlay；瘟疫=聚落旗帜/人物 tint（黄绿）+ 病媒点 1 px | L1/L4 tint | 不新增角色帧 |
| 洪水/干旱地面变化 | 泥泞 overlay 2 变体、龟裂 2 变体、盐碱/焦土 ramp | L0/L1 | `ground_mod` 驱动 |

**19 章 24 元素 → 视觉资源映射**（v1：`Stone, Soil, Sand, Wood, Leaf, Ice, Snow, Ash, Wall(8 结构)` + `Water, Lava, Oil, Acid, Mud` + `Steam, Smoke, Gas` + `Ember, Spark, Magic`）：结构类用瓦片/overlay 静态图；5 液体与 3 气体用 4–6 帧循环 + 半透明染色；`Ember/Spark/Magic` 用 fx 4 帧 + 点光/自发光；每种给 `color_ramp` 与 `fx_id` 两条注册表字段，新增元素只需补 ramp+可选 fx 帧，不写新代码 `[依据: R-WG §4.2；WG-35g]`。

**粒子/着色器清单（统一在 `wb_render/src/lighting/` 与 `shaders/`）**：`lighting`（法线+太阳+点光+阴影+HDR→tonemap，输出 `Rgba16Float`；0.20 用 `.wesl`，0.18 用 `.wgsl`；WebGL2 时 128 点光与 SSBO 不能同时默认成立 `[RD-15]`）、`outline`（离线烘描边为主，运行时仅 L8 高亮 alpha 膨胀）、`palette_swap`（1D LUT 或通道遮罩+实例 tint 解释为“色系索引+强度”）、`hit_flash`、`day_night`（四时段表+季节色偏，只作用 L0–L5，先光照后染色）、`shadow`（斜切 alpha 四边形 low/medium；high 可选 SDF）、`water`（双层滚动噪声+深度 α+泡沫帧+冰面换材质）、`wind_sway`（L1/L5 顶点）、`weather`（雨/雪/雾/沙尘全屏）、`bloom`（仅 high，半径 ≤2 px）。**不采用**：全屏 DoF/移轴、CRT/色差默认、GPU 权威 CA（GPU 仅可选视觉叠加）`[X-RA §4；R-WG §4.8；RD-16/RD-18]`。

---

## 5. UI 与图标

### 5.1 HUD、面板与九宫格

- **HUD 结构**（沿用 11 章 §1，R1 只补素材规格）：顶栏 40 px（世界名/种子、年季日时段、人口、建筑、生物）；左侧图层 160 px（8 个图层开关 + 图标 32 px）；右侧观察器/聚落面板 360 px；底栏 56 px（观察/投放/神力三组 + 速度条 1/2/5/10/25/50/100× 与实测值 + 小地图 200×200 + 比例尺）；提示条高 28 px、宽 ≤420 px。
- **九宫格资源**：窗口面板、标题栏、页签、按钮（normal/hover/pressed/focus/disabled 5 态）、图标按钮、下拉、滑块、滚动条（轨/滑块）、复选框、单选、数字徽章、tooltip 箭头、吐司、分隔线、遮罩——全部用 Aseprite slice 的 9-patch `center` 导出（`ui_<widget>_<state>_<slice>`），颜色来自 9 个主题令牌（见 §1.3），玻璃面用九宫格贴图 + 噪点纹理 + 两层边框，不依赖 CSS `[依据: 11 章 §6.1；ART-B §4.7；X-AT §4.7]`。
- **像素对齐**：UI 层按逻辑像素 + `UiScale`（RD-21）；图标以 32/48/64 整数倍显示；字体用 Fusion Pixel 12/24 px。若 UI 也需像素完美，用 `scale_factor_override(1.0)` + 整数 `UiScale` 并实测高分屏 `[RD-21]`。
- **动效**：选中环 2 帧脉动（4–6 fps）、提示 150–250 ms；尊重“减少动态效果”：过渡时长降为 0、关闭脉动、关闭镜头抖动；不改世界信息。

### 5.2 神力工具栏（40+ 能力图标）与图标清单

**清单由注册表并集派生**（不是写死数字）：`toolbar.ron`（工具/投放/图层/面板/速度/导航）+ `species.ron`（物种）+ `biomes.ron`（生境）+ `powers.ron`（神力）+ 资源 5 + 建筑 10 + 状态徽章（文本数字，不画图）。现状约 128 个（47+40+26+5+10）；加上 148 物种 → 每新增物种/生境/神力自动 +1，目标 v1 ≈ 250–320 个 `[ART-28；AT-16；X-AT §7.6]`。

**神力图标分组（对应 [R-WX] §4.2 的 A–E 清单，约 51 项；其中必装 41 项）**：

| 组 | 能力 | 数量 | 图标 id 例 |
|---|---|---:|---|
| A 地形画笔 | raise, lower, flatten, smooth, paint_ground, forest | 6 | `icon_power_raise` … `icon_power_forest` |
| B 天气与水气 | rain, snow, fog, lightning, lightning_storm, heatwave, coldwave, drought, sandstorm, set_weather | 10 | `icon_power_rain`（已有 14 项之一）、`icon_power_sandstorm` … |
| C 灾变 | fire, quake, volcano, tsunami, flood, meteor, meteor_shower, tornado, tornado_swarm, hurricane, plague, locust, avalanche, nuclear(默认禁用), combo | 15 | `icon_power_meteor` … |
| D 生物/文明 | spawn_person, spawn_tribe, spawn_herd, spawn_tree, spawn_building, summon_myth, inspire, abundance, heal, harm, fund, mediate | 12 | `icon_spawn_person`、`icon_power_heal` … |
| E 信仰/神话/时间 | bless, curse, consecrate, relic_grant, ruin_relic, doom_start, pause/step/speed(复用速度图标), undo | 8+ | `icon_power_bless`、`icon_power_undo` … |

**工具条素材规格**：下拉网格 4 列、图标 32 px、标签 11 px；禁用/不可用 = 去饱和 60% + alpha 0.45（WorldBox “不存在物种图标变淡/灰显”先例），不另画；选中 = 鎏金 2 px 外框 `#ffe9b4`；悬停 = 亮度 +10% 或 1 px 内描边；冷却 = 8 段离散环形遮罩（不走平滑渐变，保像素格）；有强度/半径参数的神力在图标下加 1 px 小角标（`icon_power_strength`、`icon_brush_size`）`[ART-29/ART-35；11 章 §4.4]`。

### 5.3 图标制作与检查流程

1. **来源**：正式图标用 Aseprite/像素工具直出 32×32（`.aseprite`）；SVG 仅作概念稿（若保留 SVG：usvg 解析 + resvg 光栅化 + alpha 阈值 128 二值化 + 量子化到图标调色板 + 禁渐变/滤镜 + 断言 alpha∈{0,255}）`[RD-12；ART-30；AT-15]`。
2. **版式**：32×32 网格、内容区 28×28、四边各 2 px 全透明；1 px `#2a1a12` 描边；左上光源；五级色阶（阴影/主体/受光/高光/描边）；每图标 ≤16 色、不新增盘外色（釉色 ≤8 个令牌）；连通域 ≤3；最小特征 32 px 源下 ≥1.5 px。
3. **三类视觉语法**：工具 = 圆/珐琅底盘 + 手/器械 + 动作线；物种 = 纯侧身剪影 + 1–2 特征器官（角/鳍/翼/獠牙/冠）；生境 = 方/六边形底盘 + 斜视土层剖面 + 地表纹理。三类须一眼可分。
4. **五道门 + 三道量化门**：五道门（RGBA 唯一、二值轮廓唯一、四边 ≥2 px 透明、24 px 缩放后唯一、注册表覆盖完整且无孤儿）；三道量化门：非文字对比度 ≥3:1、正文 ≥4.5:1（算法 `(L1+0.05)/(L2+0.05)`，渲染到主题底色上计算）、色盲（deuteranopia/protanopia）模拟后三类语法与选中/禁用仍可分；补 16 px 缩略“类别可分”测试 `[X-AT §5.7；AT-14]`。
5. **流程**：需求（注册表新增条目）→ 草图 → 32×32 像素稿（Aseprite）→ `export.sh` 导出 → `pack_atlas` 进 `atlas_ui` → `icon_check`（五道门+对比度+24/16 px+色盲）→ contact sheet（1×/2×/4× + 24 px 条 + 黑/白/草地底色）→ 每周人工评审签字 → 写入 `icons.lock.json`（扩为 `art.lock.json`）。漏图 = 构建失败；改图 = 显式 `make art-accept` `[11 章 §5.4；X-AT §6.6、§6.7]`。
6. **唯一性/可读性/一致性检查**：不只查像素哈希，还要“同主题成组”评审：同一组神力图标共享底盘/色相不影响辨识；物种图标之间轮廓不可共用；`icon_<category>_<id>` 与注册表 id 1:1；同色系哈希记录在 lock 中防止“换色复用”`[依据: 11 章 §4.1 前作 71 支画笔只有 55 种像素的教训]`。

---

## 6. 生产管线与目录结构

### 6.1 `assets/` 目录约定（R4 按此建树）

```text
assets/
├─ art/
│  ├─ src/                      # 可编辑源（Git LFS）
│  │  ├─ palette/               master.png/.gpl/.ron, ramps/{skin,hair,cloth,fur,wood,stone,water,season,element}.ron
│  │  ├─ creatures/{base,parts/{head,horn,ear,crest,wing,tail,shell,saddle,crown,back,weapon,carry,feet},species}/
│  │  ├─ humans/                person.aseprite, clothing/
│  │  ├─ tiles/                 <biome>.aseprite, corner_<biome>.aseprite, water*.aseprite
│  │  ├─ deco/  bld/  fx/  ui/  icons/
│  ├─ data/                     # 手写注册表（非生成物）
│  │  ├─ palette.ron, anim_map.ron, anim_sets.ron, parts.ron
│  │  ├─ species_art.ron, biome_art.ron, icon_registry.ron
│  │  └─ events/*.events.ron
│  ├─ build/                    # 中间导出（可丢弃，git 忽略/CI 缓存）
│  │  ├─ sheets/<group>.png/.json
│  │  └─ parts/<id>_<ramp>.png
│  ├─ atlas/                    # 入包产物
│  │  ├─ atlas_{entities,terrain,fx,ui}.png/.ron, atlas_*_n.png（法线）
│  │  ├─ art_manifest.json, art.lock.json
│  ├─ licenses/                 SOURCES.csv, LICENSES/<source_id>/*, THIRD_PARTY_NOTICES.txt（生成）
│  ├─ preview/                  contact_*.png, anim_*.gif, shots/（12 基准）
│  └─ CREDITS.csv               # 生成：author, license, url, modified, attribution_text
├─ fonts/                       fusion-pixel-12px/（ttf+OFL.txt）, noto-sans-sc-subset/, jetbrains-mono/
├─ audio/                       （音频，非本章范围）
└─ data/                        （游戏内容 RON 根，与 art/data 分开：wb_data 加载）

tools/art/                      export.sh, pack_atlas, check_art, make_preview, gen_tiles, gen_variants, gen_icon_placeholder, accept
```

**层级原则**：`src` 与 `atlas` 分层；`data` 手写、`atlas`/manifest/lock 生成；**禁止手改生成物**；每个产物带 `source_hash`；`art-vX.Y` tag 标记每个 content drop `[AT-05、AT-23、AT-25]`。与 10 章草案的差异：拆出 `data/`、`build/`、`atlas/` 三层，避免源/生成物混放导致手填 UV。

### 6.2 工具链与 Aseprite 导出流程

| 档位 | 编辑器 | 打包/检查 | 成本 | 结论 |
|---|---|---|---|---|
| A 推荐 | Aseprite v1.3.18.x（$19.99/人；每人一份许可；EULA 禁再分发二进制；作品归作者） | 自研 Rust `pack_atlas`（读 `aseprite-loader` 0.4.2 或 Aseprite 导出 JSON）+ `check_art` | $19.99×人数 | 主线 |
| B 零预算 | Pixelorama（MIT）或 LibreSprite（GPL-2.0，工具本身 GPL 不传染作品） | 同上 | $0 | 备选 |
| C 加购 | A + TexturePacker（$49.99/人，试用产出禁发布） | 仅需多边形/pivot 可视化时 | +$49.99×人数 | 可选 |
| AI 辅助 | PixelLab（API/插件，需 Aseprite ≥1.3.7）或 Retro Diffusion | 人工修订 + `ai_assisted` 登记 | 约 $0.01–0.05/图 | 可选，不进构建依赖、API key 不入库 |
| 地图编辑器 | LDtk（MIT）/Tiled（GPL）只作规格参考与演示关，不发布其运行时 | — | $0 | `[Q-AT-07 倾向 LDtk]` |

**导出流程**：`.aseprite`（tag=AnimState、slice pivot、逐帧时长、`L1…L5` 图层）→ `aseprite -b` 导出 packed sheet + json-hash（§2.3 命令）→ `pack_atlas`（汇总、按组排序、重打包到 `atlas_*`，2 px gutter（fx 1 px）、POT 页、禁旋转、断言 anchor/帧名/调色板/描边/透明边/事件）→ 写 `atlas_*.ron` + `art.lock.json` + `CREDITS.csv` + `THIRD_PARTY_NOTICES.txt` → 运行时只读 RON。**开发期可选**：`bevy_aseprite_ultra` 直接加载 `.aseprite` 热重载（feature 开关，不进基准与发布）。双轨见 `[RD-07；X-RA §5.2]`。

### 6.3 图集打包与大小预算

**内存算术（RGBA8）**：1024²=4 MiB、2048²=16 MiB、4096²=64 MiB。收敛 10 章 §9.2/§9.3 与 13 章 §7 为一表（D-ART-08）：

| 档 | 实体 | 地形 | 特效 | UI | 图集合计 | 法线/字体 | 总纹理预算 |
|---|---|---|---|---|---|---|---|
| low | 1024²(4) | 1024²(4) | 512²(1) | 512²(1) | 10 MiB | 0（关法线）+ 字体 ~2 | **≤16 MiB** |
| medium | 2×2048²(32) | 2048²(16) | 1024²(4) | 1024²(4) | 56 MiB | 法线 1024²×2(8) + 字体 4 → 68，超 64：实体收为 2048²+1024²(20) 或允许 medium 总 80 MiB `[待裁决 Q-ART-04]` | **≤64 MiB（目标）** |
| high | 3×2048²(48) | 2048²(16) | 2048²(16) | 1024²(4) | 84 MiB | 法线 2048²(16) + 字体 4 = 104 MiB | **≤128 MiB**（与 10 章 §9.2、RD-17 一致） |

- **预算口径**：`atlas_budget` 以“PNG 页尺寸×4 字节”计；法线另计并单列；字体图集（每字体×字号一张）计入总纹理预算；`pack_atlas --report` 输出每页占用率（目标 ≥75%，T0 实装后 ≥80%）与实测 MiB `[ART-04；AT-18；M-20/M-21]`。
- **打包规则**：border 2 px、shape 2 px（fx 1 px）、inner 0；**禁旋转**；`--extrude` 可选（UV 仍按原 rect，多写 1 px 边供采样）；POT 页；同组资产同页；透明像素 RGB 清零或填描边色防白边；`extrude`/gutter 与“四边 1 px 透明”互补 `[X-AT §6.5]`。
- **压缩**：PNG 8-bit 索引色或 RGBA8；不用 16-bit；不保留 ICC/垃圾元数据；`oxipng -o 4 --strip safe` 或 zopfli 无损再压；**禁止 pngquant 类有损量化**（改调色板产生噪点）；硬件压缩（ASTC/ETC2/BC）默认不用，仅大图集实测无可见损伤时启用 `[X-AT §6.5]`。
- **变体/换色落在哪**：ramp 只占 LUT 文本不占图集；预烘成品进图集；5 阶 ramp × 12 色系 ≈ 60 色仅进 `palette.ron`；旗帜/阵营色 16–24 色走实例 tint 或独立小图集。

### 6.4 变体批量生成脚本规格（R4 实现清单）

| 脚本 | 输入 | 输出 | 规则/确定性 |
|---|---|---|---|
| `tools/art/export.sh` | `src/**/*.aseprite`、`ASEPRITE_BIN` | `build/art/sheets/*.png/.json` | 逐文件 CLI 调用（§2.3 参数）；缺失 Aseprite 即失败；版本 ≥1.3.7 |
| `gen_variants` | 模板 `.aseprite` + `palette/ramps/*.png`/`.ron` | `build/art/parts/<id>_<ramp>.png` | 每色系 5 阶精确替换（Aseprite `--palette` 多次 `--save-as`）；描边/高光不换；只替换同 ramp；输出清单写 `variants.json` |
| `gen_tiles` | `palette.ron` + `biomes.ron` + 噪声种子 | `build/art/tiles/tile_<biome>_corner_<mask>.png`、基瓦 4 变体、blob 47 | 离线生成 dual-grid 16 帧/生境（4-bit 掩码 0–15）；噪声固定种子；**只产离线 PNG，运行时不随机生成**；人工修 10%–20%（崖/岸线）`[ART-B §5.2]`；`biomes.ron` 增删生境自动重建 |
| `pack_atlas`（Rust） | `build/art/sheets/*`、`data/*.ron`、events | `atlas/*.png` + `atlas_*.ron` + manifest + lock | MaxRects/Skyline 打包、POT、2 px gutter、禁旋转；从 slice pivot 生成 anchor；合并 events；输出 source_hash；重复运行字节一致 |
| `check_art` | `atlas/*`、`data/*`、`licenses/*` | 退出码 + `art_report.html` | 跑 §7 的 `ART-T01…T26`；阻断项失败退出非 0 |
| `make_preview` | `atlas_*.ron` + `data/anim_map.ron` | contact sheet（1×/2×/4× + 24 px 条 + 三底色）、按真实时长的 GIF、色盲模拟图 | 供每周评审 `[AT-31]` |
| `accept` | 当前产物 vs 基线 | 新基线 + diff 图 + lock 更新 | **禁止一键覆盖基线**；必须显式提交 diff `[AT-24/AT-25]` |

**`make art` 流水线顺序**：`export → gen_variants → gen_tiles → pack_atlas → check_art → preview → report`；`make art-check` 只跑静态检查（无需 Aseprite，CI 每次提交）；`make art` 跑全链（content drop/发版）。注册表驱动与 CI 校验（缺图=失败、孤儿=失败、未知模板/色系/部件=启动失败）`[X-AT §6.1、§7.5；AT-23]`。

### 6.5 许可与 credits 清单

**白名单**：CC0 1.0（第一梯队）；OGA-BY 3.0/4.0（须署名，无 ShareAlike，允许 DRM 平台）；CC-BY 4.0（须署名+注明修改+许可链接）；OFL 1.1（字体，随包附 OFL 文本）。**默认禁**：CC-BY-SA 3.0/4.0、GPL 2.0/3.0（衍生素材同许可、与 App Store/DRM 冲突；仅独立 mod 包且主进程批准例外）；CC-BY-NC；无许可/自定义不清的包。**itch 免费包逐包读正文**：Tiny Swords 免费包可商用不可再分发；Sprout Lands、Mystic Woods 免费版仅非商用；LimeZu 付费可商用须署名；Pixel Adventure、DungeonTileset II、Kenney 为 CC0。**商业游戏素材只作风格参考**（禁止清单见 §0.2 第 1 条）`[X-AT §3.1–§3.4；AT-03/AT-04]`。

**五步核查法**：① 留证（抓页面/包内 `LICENSE*`/`README*` 原件到 `assets/art/licenses/LICENSES/<source_id>/`，记 `source_url/fetched_at/author`）；② 读许可字段（标准化字段 + 正文 License/Attribution 段；多许可能选其一者优先 OGA-BY，记明采用哪一个）；③ 过白名单；④ 登记 `SOURCES.csv` + `CREDITS.csv`；⑤ 验证（CI：每个外部资产有 `source_id` 且许可 ∈ 白名单；`CREDITS.csv` 含全部 `attribution_text`；生成 `THIRD_PARTY_NOTICES.txt`；游戏内 Credits 屏文本包含测试）`[X-AT §3.5；AT-02/AT-29]`。

**`SOURCES.csv` 字段**：`source_id, asset_paths, title, author, source_url, download_url, fetched_at, license_listed, license_chosen, drm_clause_waived, attribution_text, modified, modification_note, ai_assisted, sha256, snapshot_dir, approved_by, notes`。**署名格式**（OGA 通用）：`<asset name> by <author> licensed <license>: <url>`；多作者全列；CC-BY 4.0 必注“是否修改”。**外包合同要点**：著作权转让/独占许可、交付 `.aseprite` + slices/tags/palette ramp + 分层 PNG、不得复用/转售、AI 使用声明、验收以 M 指标为准、付款节点 `[AT-32]`。

### 6.6 AI 生成素材登记规则

- **允许**：概念草图、背景/天空/纹理底、图标初稿、变体/配件初稿、非 T0 物种的 idle/walk 基础帧。**禁止 AI 定稿**：T0 物种关键轮廓与图标（T0 关键轮廓 AI 直接像素 = 0%）、所有命中帧/事件帧（人工摆）、描边与调色板（脚本化处理）`[AT-28]`。
- **入仓前流程**：原创描述 prompt（不含他人 IP/角色）→ 生成 3–5 候选 → 人工筛选（剪影/比例/光源三看）→ 限色到 ramp → 重绘轮廓与 1 px `#2a1a12` 描边 → 对齐 16×24/16×12 网格与锚点 → 打 tag/帧时长/事件 → 跑 M 指标 → 登记。
- **登记字段**（`art_manifest.json` 与 `species_art.ron` 的 `credits[]`）：`ai_assisted: bool`、`ai_tools: ["pixellab:xxx@2026-12"]`、`ai_prompt_digest`（存哈希摘要，不存全文）、`ai_date`、`human_edit_note`（如“重绘 60% 像素、重描边、限色、重摆关键帧”）、`ai_reviewer`；关键轮廓帧额外标 `human_redrawn: true`。
- **红线**：总 AI 直接输出像素占比 ≤30%（M-26）；不得作为商标/核心卖点；发行时按 Steam 内容调查表申报、itch 页面按实际勾选；禁止把他人的商业游戏素材作为 prompt/init image/参考图 `[X-AT §2.8.4；Q-AT-02]`。
- **版权留痕**：保留“AI 草稿 → 人工修改稿”两版源文件与修改说明，形成“人类创造性修改”证据链 `[美国版权局 2025-01-29 报告要点，转引 X-AT §2.8.4]`。

### 6.7 版本、锁与变更规则

- `art.lock.json`：每个帧名 → `(w,h,rect,anchor,duration_ms,events,palette_hash,silhouette_hash,frame_hash,ai_assisted)`；CI 对变更输出“新增/修改/删除”清单 `[ART-B §5.1]`。
- `atlas_*.ron.version` 与 `source_hash` 每次 `make art` 更新；改图 → 重导出 → 重打包 → lock 变 → 截图回归基线**必须** `make art-accept` 显式更新并附 diff 图；每个 T0 物种记录 `owner`（画师/日期）；外部资产 `source_id`；变体记父模板 id。二进制入 Git LFS（`.gitattributes`），单文件源 ≤2 MB，PNG ≤4 MB/页（M-28）`[AT-25]`。

---

## 7. 验收测试（可脚本化）

### 7.1 编号与闸门

- **统一编号**：`ART-T01…T10` = [ART-B] §6.4 原有 10 项；`ART-T11…T26` = 合并 [X-AT] §4.9/§5.9/§7.5、[ART-B] §6.1 与草案 10 章 §10 后的扩展项；指标门槛沿用 `M-01…M-28`（[X-AT] §5.9 表，本文不重复抄录，只建立映射）。
- **三道闸**：① 自动闸（每次提交，`make art-check`，无需 Aseprite）：M-01/M-02/M-03、M-06～M-15、M-18～M-23、M-27 与 ART-T01～T07、T11～T19、T21～T24、T26；失败阻断合并。② 构建闸（每次 content drop，`make art`）：生成图集/清单/contact sheet/GIF，跑 ART-T10 截图回归（M-25），输出 `art_report.html`。③ 人工闸（每周评审，12 项清单，见 [X-AT] §6.7）：M-04/M-05/M-16/M-17/M-24/M-26 + 观感项；签字后方可打“可发布”标签 `[X-AT §5.10]`。
- **已有测试沿用**：草案 10 章 §10.2 的 `stationary_person_keeps_phase`、`gait_phase_is_distance_over_stride`、`foot_anchor_does_not_move_while_working`，§10.3 的 `dragon_wing_tip_does_not_hit`，§4 的 `aggregate_count_equals_roster` 保留原名，分别并入 ART-T04、T14、T18 组。

### 7.2 测试清单（ART-T01…T26）

| ID | 名称 | 断言/计算 | 通过标准 | 对象 | 脚本 / 闸 | 来源 |
|---|---|---|---|---|---|---|
| ART-T01 | `palette_lint` | 世界素材不透明像素 ∈ P01–P64；UI 作用域 ∈ UI 调色板；唯一色计数 | 世界 100% 闭合；唯一色 = 64；无重复色 | 全部 PNG | `check_art` / 自动闸 | [ART-B §6.4 #1；ART-01/17] |
| ART-T02 | `atlas_pack_and_bounds` | 帧无重叠、无越界、gutter ≥2、帧名唯一、`anchor ∈ rect`、`anchor.y ≥ 内容最高点`、`anim ⊆ AnimState`、`rotated=false`、`trimmed=false` | 0 错误 | 图集 | `pack_atlas --check` / 自动闸 | #2 |
| ART-T03 | `art_events_align_hit` | 近战裁决 tick 与播放的 `hit` 事件帧同一 tick（窗口 ≤1 tick）；挥空也播收招 | 100% 对齐 | 战斗 | 模拟+视图集成 / 构建闸 | #3；ART-08；M-14 |
| ART-T04 | `gait_phase_from_distance` | 静止 100 tick 相位不变；走一步 phase+1；100 个随机速度下帧率 ∈ [6,15] 或触发降帧；同帧相邻两只相位不同 | 全过 | 动画 | 单测 / 自动闸 | #4；10 章 §10.2 |
| ART-T05 | `anim_frame_counts_match_table` | `anim_map.ron`/`anim_sets.ron` ↔ `atlas_*.ron` ↔ 本章 §2.2 表帧数一致 | 逐 tag 相等 | 全部 | `check_art` / 自动闸 | #5；M-11 |
| ART-T06 | `icon_count_equals_registry` | 物种/生境/资源/建筑/神力/工具图标数 == 注册表并集；无孤儿、无重复 | 100% 覆盖；孤儿 0 | 图标 | `check_art` / 自动闸 | #6；ART-28；M-23 |
| ART-T07 | `icon_unique_rgba_silhouette_24px` | 每图标 RGBA 哈希、二值轮廓哈希、24 px（最近邻+alpha>128）哈希两两不同；四边 ≥2 px 透明；连通域 ≤3；alpha∈{0,255} | 100% 通过 | 图标 | `icon_check` / 自动闸 | #7；ART-32；M-07 |
| ART-T08 | `transitions_cover_biome_pairs` | 每个 `biomes.ron` 生境有 16 个角块（mask 0–15）；水/岸/崖 3×47 blob 完整；高频 24 帧存在；总帧数 = 预算式 26×16+141+24 | 100%；总数 = 581（26 生境） | 地形 | `check_art` / 自动闸 | #8；ART-11；M-18 |
| ART-T09 | `species_art_validate` | 未知模板/色系/部件/动画/图集/图标 → 启动失败并报 `species.id` + 字段名；`species.ron` 与 `species_art.ron` 双向覆盖 | 失败用例必报错 | 数据 | `wb_data::validate` / 自动闸 | #9；L19；ART-12 |
| ART-T10 | `screenshot_matrix` | 4 时段 × 3 缩放（3.5 / 14 / 48 px/格，避开滞回边界）× 固定 LOD 档 + 夜灯 + 春季 + 雨天；固定种子/tick/相机/display_time/画质档/粒子关闭 | MAD ≤2/255；变化像素 ≤0.5%；参考渲染器固定 | 场景 | `wb_app --features screenshot` / 构建闸 | #10；ART-24；M-25 |
| ART-T11 | `tag_whitelist_and_coverage` | 每个 T0/T1 物种具备必备 tag 集（§3.2；T0 加 gather/build/eat/rest）；无未知 tag、无空 tag | 100% | 源/图集 | `check_art` / 自动闸 | M-10；[X-AT §4.9] |
| ART-T12 | `duration_bounds` | 所有帧 `duration_ms ∈ [40,300]`；idle/walk 80–250；无 1 fps 级 | 100% | 帧 | `check_art` / 自动闸 | M-12；AT-08 |
| ART-T13 | `event_frames_exist` | 每个 `fight` 有且仅有一个 `hit` 且帧号 < 帧数；`gather/build` 有 `impact`；`dead` 有末帧 `corpse`；`walk` 有 2 个 `footstep` | 100% | 帧事件 | `check_art` / 自动闸 | M-14；ART-08 |
| ART-T14 | `foot_anchor_drift` | 站立/作业动画各帧脚底最低不透明 y 极差 ≤1 px；`anchor` 全帧同一像素且在 rect 内；`rest` 等多画布动画显式声明 | ≤1 px | 动画 | 单测 / 自动闸 | M-08；ART-07 |
| ART-T15 | `loop_seam` | 循环动画首↔末像素差 ≤ 相邻中间帧最大差 ×1.5；非循环不检 | 100% | 循环动画 | `check_art` / 自动闸 | M-13；§2.1 #6 |
| ART-T16 | `no_vertical_flip_no_rotation` | 图集 `rotated=false`；落盘方向 ⊆ {e,n,s}；`Instance.flip` 仅 bit0；不存在 w 向帧；非对称叠层标记 `flip_with_body=false` | 100% | 图集/代码 | `check_art`+grep / 自动闸 | M-15；ART-10；AT-13 |
| ART-T17 | `frame_naming_regex` | 帧名/源文件名/图标名匹配 §2.3 正则；无空格、无大写、无重复 | 100% | 全部 | `check_art` / 自动闸 | AT-26 |
| ART-T18 | `registry_bidirectional_coverage`（缺图检查） | `wb_data` 物种/生境/工具/神力 ↔ `species_art/biome_art/icon_registry` ↔ 图集帧名三向覆盖；孤儿检测（旧版白名单 `_deprecated/`） | 缺失 0；孤儿 0 | 全部 | `check_art` / 自动闸 | [X-AT §7.5]；AT-16 |
| ART-T19 | `atlas_budget_and_utilization` | 各页尺寸×4 字节之和 ≤ 档位预算；POT；利用率 ≥75%；`source_hash` 与 lock 一致；单页 PNG ≤4 MB | 100% | 图集 | `pack_atlas --report` / 自动闸 | M-20/M-21/M-28；D-ART-08 |
| ART-T20 | `license_compliance_and_credits` | 每个外部资产有 `source_id` 且许可 ∈ 白名单；`CREDITS.csv` 含全部 `attribution_text`；`THIRD_PARTY_NOTICES.txt` 与 Credits 屏文本测试 | 100%；白名单外 0 | 外部资产/UI | `check_art` + UI 测试 / 自动闸 | M-27；AT-02/AT-29 |
| ART-T21 | `ai_registration_and_ratio` | 每个 `ai_assisted=true` 帧有工具/日期/人工修改说明；T0 关键轮廓 AI 直接像素 = 0%；总 AI 直接像素 ≤30% | 100% 登记；比例达标 | 全部 | `check_art` / 自动闸 + 人工复核 | M-26；AT-28 |
| ART-T22 | `icon_contrast_and_colorblind` | 非文字 ≥3:1；正文 ≥4.5:1；deuteranopia/protanopia 模拟后三类语法与选中/禁用可分；16 px 缩略类别可分 | 100% 文本节点；图标主体 ≥3:1 | UI/图标 | `icon_check` / 自动闸 + 人工 | M-22；AT-14 |
| ART-T23 | `density_and_detail_metrics` | 16×16 基瓦非透明率 55%–85%、边密度 0.20–0.45、色簇 3–7；抖动区 5%–35%、图案 ≤4、循环内相位固定；每生境变体/装饰配额 | 抽检 100% 通过 | 地形/特效 | `check_art` / 构建闸 + 人工 | M-16/M-17/M-19 |
| ART-T24 | `light_direction_and_night_emissive` | 逐帧左上/右下 3×3 均亮比 >1.15；主光方向人工抽检一致率 100%；夜景发光像素亮度 ≥ 环境同位置 1.8×；emissive 不被夜色乘暗 | 达标 | 角色/建筑/灯光 | `check_art` / 构建闸 + 人工 | M-24；ART-20 |
| ART-T25 | `variant_whitelist_and_determinism` | 所有变体在 `variants[]` 声明；`hash(world_seed,id,"appearance")` 同种子同外观；T0 ≤6、T2 ≤2；同变体单帧 RGBA 哈希唯一 | 100% | 变体 | `wb_data::validate`+单测 / 自动闸 | [X-AT §6.3、§7.4] |
| ART-T26 | `display_clock_determinism` | 静止对象帧不变；暂停冻结；水面/火苗相位随 `display_time` 而非 `Time`；固定 dt 跑 120 帧截图 3 次逐像素一致；图集相邻帧不渗色（高饱和边测试图集） | 3 次一致；渗色 0 | 渲染 | 集成测试 / 构建闸 | B10/B11；M-25 |

**CI 命令约定**：`make art-check`（静态全量，<30 s）、`make art`（全链，产出 `art_report.html` 与 `atlas/`）、`make art-accept BASELINE=<name>`（显式更新截图基线并写 diff）、`cargo test -p wb_render --features art-check`（运行 ART-T02/T04/T09/T14/T18/T25/T26 中需 Rust 运行时的部分）。失败输出统一为 `ART-Txx <asset> <expected> <actual>`，便于脚本聚合。

---

## 8. 分阶段美术生产计划（M0–M6）

> 里程碑编号与 16 章一致；每个阶段以 `art_report.html` 的 M 指标 + 截图回归为出口条件。工时为 `[估算，±50%]`，按 1 名全职美术 ≈ 40 h/周 × 80% 有效；并行时按人数线性折算（管线/评审不可压缩）。

| 阶段 | 目标（出口条件） | 新增素材量（帧/个） | 工时（h） | 优先级 | 并行/依赖 |
|---|---|---|---:|---|---|
| **M0 管线奠基**（1–2 周） | 目录树 + `palette.ron`（P60 修复、UI 段）+ 字体包（Fusion Pixel 12/24 + Noto 子集 + OFL）+ `export.sh`/`pack_atlas`/`check_art` 骨架 + ART-T01…T26 至少 12 项可跑；虚拟分辨率 640×360 决策并补 B8 测；`art.lock.json`/LFS 就绪 | 0 帧（占位 1 张调色板测试图 + 10 个图标占位） | 60–100（含脚本） | P0 | 依赖 02 的 crate 结构；R4 |
| **M1 垂直切片** | 1 套人形 base（6 动画×3 向，≈105 帧）+ 10 类部件（头/发/帽/背/武器/负重等）+ 8 体型模板骨架；12–20 个 T0 物种（狼/鹿/兔/羊/熊/鹰/鱼/史莱姆等）；2 个生境满配（草甸、森林：基瓦 8+角块 32+装饰 16）；1 族 10 类建筑（施工 4+完成+损坏 2）；30 个图标（工具 5、投放 5、图层 8、面板/速度/导航、生境 2、神力 14 至少 10）；核心 fx 6 组（雨、火、水花、受击、烟、敲击）；2 套 ramp ×5 阶 | ≈1,400–1,700 帧 / 30 图标 | 260–420 | P0 | R4 渲染 + 10 章；验证图集页数 |
| **M2 世界可读** | 26 生境基瓦 ≈104 + dual-grid 416 + blob 141 + 高频 24；植被 ≈328；建筑扩到 2 族 ≈110；天气 6 种素材（雨/雪/雾/闪电/沙尘/水花）；图标到 ≈160（+物种 20、生境 26、资源 5、建筑 10）；水面动画 44；道路/雪盖/资源点 50 | ≈1,300 帧 | 520–800 | P0 | 依赖 §4.1 模板；`gen_tiles` |
| **M3 内容扩展** | 物种扩到 120（补齐 T0 40 + T1 80）；148 候选物种图标全量；神力图标 ≈51 与 148 物种图标齐；灾害 fx（火山、地震、陨石、海啸、龙卷风、蝗灾、瘟疫、雪崩、干旱、洪水）；季节 4 套树冠/草簇；色盲/24 px/16 px 全检；无障碍评审 | ≈2,300 帧 / 图标 +150 | 480–800 | P1 | 依赖 R-CR §6.3 清单；R-WX §3 |
| **M4 规模化** | T2 180 种（共享模板+换色+图标变体）；14 神话生物（4 龙共用骨架换 ramp + 海怪/利维坦/鹏/鹫/蛟/海蛇/娜迦/凤凰/麒麟/骨龙/九头蛇/巫妖/树精/神祇按 §3.4）；8 神祇/神使；精英/boss 变体与群系适应；神话专属 fx（吐息、触腕、漩涡、涅槃、光环） | ≈2,600 帧（含约 800–1,200 神话帧） | 700–1,300 | P1 | 依赖共用骨架；4 龙合并可省 30% |
| **M5 打磨与高档** | 法线图（崖/山/建筑/巨兽手绘 + 其余 Sobel 自动生成）；high 档体积光/雾/极光/Bloom；高精度档 `*_hd` 可行性评估（不换轴，仅评估）；全量 contact sheet 评审；纹理预算达成（≤档位）；旧图重描边/调色板闭合复检；性能档验收 | 以返修为主（新增 ≈100–200） | 200–380 | P2 | 依赖 R4 渲染 + B1–B12 实测 |
| **M6 发布收口** | `CREDITS.csv`/`THIRD_PARTY_NOTICES.txt`/Credits 屏测试；Steam/itch AI 披露表；`art-v1.0` 标签与 lock 冻结；许可终审；截图基线终版；外包补洞与验收签字；Mod 素材规范页 | 返修/补漏 | 80–160 | P0 | 全章出口 |
| **合计** | 26 生境 + 300 物种 + 14 神话 + 8 神祇 + 250–320 图标 + 全套地形/建筑/特效 | ≈7,600–9,600 帧（基线表）+ 神话扩 ≈800–1,200 → **≈8,400–10,800 帧** | **≈2,300–3,860 h** | | 2 名美术全职约 8–14 个月 |

**降级/裁剪顺序（预算不足时从后往前砍）**：① 神祇减为 4 个核心领域（山/河/海/日）；② 4 色龙合并为 2 色换 ramp；③ T2 从 180 减到 120（图鉴用共享帧 + 图标）；④ 阔叶树季节从 4 套减为 2 套（春/秋）+ 着色器色偏；⑤ high 档体积光/极光后置到 M6 之后。**不可砍**：T0 40 种、26 生境角块 416、148 候选图标、P0 验收门。

---

## 9. 决策记录（建议采纳）与开放问题

### 9.1 本文建议决策 D-ART（主进程确认后写入 25 章）

| 编号 | 决策 | 被否方案与最强论据 | 重访触发 |
|---|---|---|---|
| D-ART-01 | 虚拟世界画布主用 **640×360**、低档回退 480×270；模式 B 为主、模式 A 可切 | 480×270 单一方案：对 1280×720 需 2.67× 非整数或黑边；640×360 对 1280×720 精确 2× `[推断，B8 补测]` | B8 实测 480×270 明显更快或 640×360 显存/性能超预算 |
| D-ART-02 | P60 改为 `#ff3b30`；世界盘 64 色唯一 | 保留“63 色 + 1 预留”：与“64 色去重”验收矛盾，且缺灾异高饱和色 | 新主盘整体替换时 |
| D-ART-03 | 地形过渡用 dual-grid 416 + blob 141 + 高频 24 = 581 帧 | 两两配对 1,300 帧：作者工时与三生境交界不可维护；3×3 角块 1,040 帧：收益不抵成本 | 需要“每生境可盖任意底”叠加层时（改用 47-blob） |
| D-ART-04 | 默认 10 fps（100 ms）；逐帧时长 40–300 ms | 12 fps：Aseprite 毫秒存储漂移；2 fps idle：观感僵 | 角色尺寸增大到 32 px 以上时 |
| D-ART-05 | 动画帧数用 T0/T1/T2 三档（34/18/7 帧）而非统一 34 帧 | 300 种统一 34 帧 ≈30,600 帧、20+ 页 2048²，不可行 | 图集预算上调到 256 MiB 且团队扩编时 |
| D-ART-06 | 图标正式来源为 Aseprite 像素直出，SVG 仅草稿；图标 ≤16 色 | 继续 SVG 烘焙：抗锯齿/盘外色/两套美术语言 | 需要矢量缩放到 64/128 px 时改用 2× 手绘 |
| D-ART-07 | AI 直接像素 ≤30%、T0 关键轮廓 0%、逐帧登记 | 全禁 AI：成本与周期不可承受；不限 AI：版权与平台披露风险 | 平台政策或法域变化 |
| D-ART-08 | 纹理总预算收敛：low ≤16 MiB、medium ≤64 MiB（目标）、high ≤128 MiB（含法线/字体/UI） | 10 章“图集总内存 64 MiB + high 4096²”：数学冲突 | B12 实测或目标机显存变化 |
| D-ART-09 | 不做 2× 高精度档为默认；只留 `*_hd` 源替换评估 | 直接 32 px/格：与 16 px/格基线、图集预算、R-CR 资产估算同时冲突 | M5 评估证明高清屏收益显著且预算允许 |
| D-ART-10 | 世界盘与 UI 调色板分段（`palette.ron` 的 `world`/`ui` 段）；描边色 P02 共用 | 强并为一盘：主题令牌与点光/季节色偏是着色参数，不是源素材色 | — |
| D-ART-11 | 许可白名单 CC0/OGA-BY/CC-BY 4.0；CC-BY-SA/GPL 主线禁 | 允许 CC-BY-SA：LPC 等库可用但衍生同许可+DRM 冲突 | 主进程裁决 Q-AT-01 改变 |
| D-ART-12 | LOD 阈值唯一表：近 ≥16（16/12.8）、中 6–16（6/4.8）、远 <6；low 档可 8/24 | 10 章 §9.3 的 4/20/32、4/16/16、3.2/12/12：与 §4 冲突 | B1–B12 与场景实测校准后 |

### 9.2 开放问题 Q-ART（送主进程裁决，建议同步写入 INBOX）

| 编号 | 问题 | 倾向 |
|---|---|---|
| Q-ART-01 | 虚拟画布 640×360 vs 480×270（需 B8 补测） | 640×360 主、480×270 回退 |
| Q-ART-02 | medium 档纹理预算 64 还是 80 MiB（实体 2 页 vs 1.5 页） | 允许 medium ≤80 MiB 或实体 2048²+1024² |
| Q-ART-03 | 14 神话 + 8 神祇是否全部进 v1 美术范围，还是首版 6 神话 + 4 神祇 | 首版 6 神话（龙/海怪/鹏/蛟/鹫/独眼）+ 4 神祇，其余 M4 |
| Q-ART-04 | 148 候选图标是否全部 v1 必画，还是 T2/T3 用“模板剪影+色系”派生 | 148 全画（图标成本低、图鉴需要），T3 可派生 |
| Q-ART-05 | 神力 41 必装 vs 51 清单是否全部配图标 | 41 必装；可选 10 项在 `powers.ron` 标 `enabled=false` 且用灰显子集 |
| Q-ART-06 | 是否允许 CC-BY-SA/GPL 素材进独立 mod 包 | 允许（隔离、不合入主线） |
| Q-ART-07 | 高精度档 `*_hd` 是否投入 | 仅评估，不排期 |
| Q-ART-08 | 外包比例与合同模板 | M2 后启动外包（建筑/特效/图标优先） |
| Q-ART-09 | 群系适应变体（雪地/沙漠毛色）是否 v1 | 仅 4 个广布种（狼/鹿/人/野猪） |
| Q-ART-10 | 季节 4 套 vs 2 套树冠 | 4 套（阔叶 4 种）优先，预算不足降到 2 套 |

---

## 10. 交接清单（给 R1 第 25 章与 R4）

### 10.1 R1 第 25 章建议章节结构（≥6000 字下限；本文 §1–§8 直接映射）

§0 定位/观感 8 维/学原则不抄素材 → §1 尺寸与占格五元组表 → §2 调色板/明度/抖动/描边/光照/字体 → §3 地形与过渡（dual-grid 581 帧计算式）→ §4 动画状态表/帧率/关键帧/事件帧/锚点/翻转/程序化表现 → §5 生物五轴与 T0–T3 分级/ Mythic 规格/148 分类骨架 → §6 天气/灾害/元素特效与粒子/着色器清单 → §7 图标与 UI 素材规格/无障碍 → §8 工具链/Aseprite CLI/目录/图集预算/许可/AI/credits → §9 验收 M-01…M-28 + ART-T01…T26 + 三道闸 → §10 分阶段计划 M0–M6 → 决策记录与开放问题。

**必须原样落章的编号与表**：`ART-01…36` 与 `AT-01…32` 的采纳/部分/否决清单（可放 fusion-notes，主文件给摘要表）；`M-01…M-28` 全表；`ART-T01…T26` 全表；581 帧计算式；300 种 ≈4,060 帧 / 1,470–2,610 h 估算表；许可白名单/禁例表；`make art` 步骤；`assets/` 目录树；`species_art.ron` 与 `atlas_*.ron` 样例；640×360 虚拟画布规格。**禁止**：不写“默认 2× 高精度档”；不照搬商业素材；不默认 CC-BY-SA/GPL/NC；不把 AI 原图直接入库；不把 64×48 当统一上限；不复制 10 章完整像素圣经（引用 10 章）。

### 10.2 R4 美术工程首批任务（按依赖排序）

1. 建 `assets/art/{src,data,build,atlas,licenses,preview}` 与 `tools/art/`；`palette.ron` 修复 P60 并为 `world`/`ui` 两段；`palette_lint`（ART-T01）。
2. 实现 `export.sh` + `pack_atlas`（Rust；读 `aseprite-loader` 或 JSON；禁旋转、slice pivot→anchor、events 合并、`source_hash`、`art.lock.json`）；实现 ART-T02/T05/T11–T19。
3. 接 `wb_data::validate`：`species_art/biome_art/icon_registry/anim_sets/parts/anim_map` 六张 RON 的 schema 与启动校验（ART-T09/T25）；`wb_app` 只映射当前 LOD 档实体（不把 20 万乡民 spawn 成 Bevy 实体）。
4. 视图层：`DisplayClock`、`AnimPlayer`（累计毫秒取帧、事件帧、`AnimLod`）、距离驱动 Gait、受击闪白/描边/阴影/风摆/天气无状态粒子；`Rgba16Float` 光照 pass。
5. 图标：`icon_registry.ron` 由 `toolbar/species/biomes/powers` 派生；`icon_check`（五道门+对比度+24/16 px+色盲）；`atlas_ui` 进 `ImageNode+TextureAtlas`。
6. 资产生成：`gen_tiles`（dual-grid 16 帧/生境）、`gen_variants`（`--palette` 批量换色）、`make_preview`（contact sheet/GIF/色盲图）、`accept`。
7. 许可/AI：`SOURCES.csv`/`CREDITS.csv`/`THIRD_PARTY_NOTICES.txt` 生成与 CI 校验（ART-T20/T21）；Credits 屏文本测试。

### 10.3 需其他章节配合的改动（跨章，写 INBOX）

- **02 章**：`species.ron` 的 `art` 扩为 `{template, palette_series, parts, scale, anims, hit_body}`（ART-12）；`wb_render` 子 crate 与版本锁定见 RD-01/RD-22。
- **10 章**：按 ART-01…27 与 RD-01…24 修订（P60、图集预算、LOD 唯一表、dual-grid、Aseprite CLI、动画表补 hurt/swim/fly/神话、截图画幅改 3.5/14/48、flip bit1 删除、idle 4–6 fps、阴影仰角公式自洽）。
- **11 章**：按 ART-28…36 与 AT-14/15/16 修订（图标注册表派生、像素源替代 SVG、对比度/色盲、`toolbar.ron` 对齐、字体子集化与 Fusion Pixel、禁用态着色）。
- **13 章**：纹理预算与图集页数表统一（D-ART-08）；过绘/可见实体/LOD 联动（RD-23）。
- **20 章**：`species_art.ron` 与六张 RON 的 id 双向覆盖；`myth_tier 3/4` 的素材分级映射（§3.2）；`variants[]` 稀疏声明。
- **21 章**：13 `WeatherKind` → 视觉映射（§4.2）；灾害 `HazardKind` → fx 清单（§4.3）；`weather_snapshot` 供视图只读（WX-37）。
- **19 章**：24 元素 → `color_ramp`/`fx_id` 注册字段（§4.3）。
- **26 章**：把 ART-T01…T26 与截图矩阵、素材校验用例纳入 V4 用例；`make art-check`/`make art` 作为 CI 入口。

---

## 11. 来源与局限

- 主要依据：[ART-B] §1–§6（WorldBox 实测、10 参考作品、动画/着色器/过渡/生物五轴/图标/验收/ART-01…36）；[X-AT] §2–§8（Aseprite CLI/JSON/Lua、PixelLab/Retro Diffusion ToS、许可五步法、itch 六包对照、LPC 数据模型、动画默认表、M-01…M-28、目录/RON schema/T0–T3、AT-01…32）；[X-RA] §4–§9（Bevy 0.20.1、像素相机、光照、aseprite-loader、Fusion Pixel、RD-01…24、B1–B12）；[R-CR] §1/§6（六轴、LOD 0–3、148 候选、稀有度、群系）；[R-WX] §2–§5（13 天气、灾害、神力清单）；[R-WG] §4（26 生境、24 元素）；草案 10/11。
- **未核实/待验证**：640×360 虚拟画布性能（B8 仅覆盖 480×270）；`--filename-format` 展开依 Aseprite 版本；Fusion Pixel 整包体积与缺损字；Aseprite 1.3.18.x 的 `--extrude`+packed 行为；M-04/M-16/M-17/M-24 阈值需实物校准；[ART-B] 标注的 Sea of Stars 分辨率 640×360 仅社区说法；WorldBox 帧时长未公开（GIF 无 duration）；工时均为 ±50% 估算。
- **明确不做**：3D/HD-2D 几何与深度图、骨骼运行时（Spine 等）、逐墙遮挡、GPU 权威 CA、全屏 DoF/移轴/CRT 默认、有损 PNG 量化、商业素材与未授权字体、AI 原图入库。

---

## 12. Art Pack 接口预留（D52，2026-12-21）

> **裁决**：I-10 Art Pack / Theme Swap（`synthesis/ideas/I-10-art-pack-swap/verdict.md`，`adopted_partial`；`workspace/state/directives.csv` D52；`SHARED_CONTEXT.md` §18）。**本节为追加注记**，不改本稿 §0–§11 的编号、阈值与验收表（`ART-T01…T26`、`M-01…M-28`、`D-ART-*`、`Q-ART-*` 原样保留）；新增建议编号 `V-01…V-16` 为 Art Pack 校验点，由 `wb_headless artpack validate` 唯一权威实现（V1）；V0 以只读校验脚本（`tools/art/validate_artpack.mjs` 或并入 `validate_assets.mjs`）过渡。与 §6.1 目录约定、§6.5 许可、§6.6 AI 登记、§6.7 版本锁交叉引用。

### 12.1 分阶段（V0 / V1 / V2 门控）

| 阶段 | 做什么 | 不做什么 |
|---|---|---|
| **V0（最小替换）** | 以在飞 `feat/art-pack-swap` 为唯一事实收敛合入：`--art-pack <dir>` / `WB_ART_PACK` overlay 目录 + 可选 `pack.json`（`name`/`version`/`license`/`credits`/`art_version`/`overrides`）；只读校验脚本输出 `artpack_report.json`；1 个 palette-swap 夹具包（`tests/fixtures/artpacks/`）；「同存档同 tick 序列 core 与夹具包下 `world_hash` 逐字节一致」单测 | 不做 `artpack.ron` 完整 schema/`kind`/`extends`；不做设置界面、不新增 crate、不申请 V0 新派（D43）；挂 V0 既有资产/字体/CI 任务 |
| **V1（Theme Overlay + validate）** | `wb_render::atlas::pack`（std-only：清单最小 schema 解析/写出、V-01…V-16 的 V1 子集校验、回退表、`artpack_hash` 输入拼接——不读文件、不依赖 Bevy）+ `wb_app::artpack`（在飞 `art_pack.rs` 演进：目录发现、`ArtPackSet`、加载期 64 项索引→索引 remap 查表、`artpack_report.json`、警告/错误分级、CLI/环境变量切换、进程重启生效）+ `wb_headless artpack validate <dir>`（唯一权威校验器）+ 演练子集（core + palette-swap + slate-theme，只跑 4–8 张基准截图 + diff 报告，**不进 V1-P09 72 截图矩阵**） | 不做设置界面下拉、运行时原子切换、`WorldArt` 泛化（`Arc<dyn WorldArt>`）、实体「帧名→索引」间接层、`wb_mod` 加载序集成、`ModManifest` 推荐外观包；**不新增 V1-P 编号、不占 V1a 关键路径、不新增 crate**；V1b Iter-10 美术全量顺带项（约 2.5–4 人日 `[估算]`）；V1-P09 只认 core 包渲染结果 |
| **V2 门控** | V2a 运行时原子切换（staging 全量构建 → 帧边界 swap → 旧包延迟释放，失败保留旧包 + 诊断 toast）+ 设置页「美术包/主题」下拉；V2b 社区包本地导入/禁用（不联网）、局部覆盖（`EditImage` 类）、AI 包审查流、逐帧/文件监听热重载、`kind: Overlay` 改名 `ModPack`/`Patch` 与 `wb_mod` 加载序集成 | 六条门控全过才启动（见 §12.5）；V2a / V2b 各自独立 go/no-go；D49 下运行时切换仅 `bevy_view` 构建可测 |
| **驳回** | 在线包市场/自动下载/账号评分、包内脚本/代码、美术包改内容定义（物种/规则/物品/群系）、包签名/PKI、AI Live-Generated、`artpack_hash` 进入任何模拟/存档/回放哈希 | 与 I-01（不建 `wb_script`）、I-09（在线/赛季驳回）一致；美术包是纯数据 |

### 12.2 核心包与清单格式（D46 零迁移 + 一种清单格式）

- **核心包（`id: "core"` 固定）** = 现有 `assets/art` + `assets/ui` + `assets/fonts`，路径、`ui_icon_*`/`art_icon_*` 命名空间（D46）、字体回退链 Fusion Pixel → Noto 子集 → bitmap8 **零迁移**；替代包沿用同一语义 ID，不得重命名物种/群系/图标/令牌 ID。
- `assets/art/manifest.json`（及 `atlas/art.lock.json`）仍是生成器产物（§6.1/§6.7）；校验器对其**只读**，不互相替代。
- **一种清单权威**：V0 只认在飞 `pack.json`（可选；`version` 缺失记 Warn）；**V1 一次迁并为 `artpack.ron` 唯一权威**（`pack.json` 兼容读入带 deprecation 警告，或直接废弃）；仓库内不得长期并存两套清单权威。
- 探索稿的三层模型（Base / Theme Overlay / Overlay）与 `kind: Overlay` 在 V1 只做 Theme Overlay；`kind: Overlay` 改名 `ModPack`/`Patch` 归 V2，`overlay` 一词专指在飞的文件覆盖语义（单文件覆盖 + 其余回退 core）。
- 替代包目录只放想替换的文件；单文件缺失/损坏回退 core 并计数（在飞语义，对应 §12.3 的 L2）。

### 12.3 校验点 V-01…V-16 与 Error/Warn 分级（V1 权威；V0 脚本先覆盖 core 子集）

| 编号 | 检查 | 级别 | 复用/来源 |
|---|---|---|---|
| V-01 | `artpack.ron` 可解析、`schema == 1`、`id` 合法、`version` 为 semver | Error | 新（仿 `wb_mod::ModId` 规则） |
| V-02 | `pack_api` 受宿主支持；`game_version`/`content_api` 区间满足 | Error（不激活） | 新（Minecraft `pack_format`、Factorio `factorio_version`） |
| V-03 | `kind` 与必需字段匹配（Base 需 palette+world_atlas；Theme 需 theme+extends；Overlay 需 extends） | Error | 新 |
| V-04 | `extends` 的 base 存在且版本满足 range；依赖环拒绝 | Error | 新 |
| V-05 | `lock` 逐文件 sha256 与磁盘一致；`atlas.json` 的 `source_hash` 与 `art.lock.json` 一致（§6.7） | Error | 现有 `art.lock.json`、`manifest.json` |
| V-06 | `AtlasMeta::validate()`：越界/重叠/gutter/重名/缺页/旋转/裁剪/锚点/时长/POT/方向 | Error | `wb_render::atlas::atlas_meta` |
| V-07 | 页尺寸 POT、≤2048、单页 PNG ≤4 MiB、总纹理 ≤ **VRAM 预算 low 16 / medium 64 / high 128 MiB**（取代 `max_pages: 8` 硬计数；§6.3、ART-09/NFR-11） | Error | `AtlasBudget`；§6.3 |
| V-08 | 64 色板：count=64、P60=`#ff3b30`、outline=`#2a1a12`、世界层像素色 ∈ 包内 64 色、单帧色数上限、`palette_hash` 与 lock 一致（§1.3） | Error | `wb_render::palette`；`tools/art/validate_assets.mjs` |
| V-09 | 图标覆盖：`ui_icon_*` 覆盖必需集（或声明 `UseCore`）；`art_icon_*` 覆盖 `IconSources::placeholder(0)` 并集或声明回退；命名空间不混用（D46） | Error/Warn | `IconRegistry`；D46 |
| V-10 | 九宫格：slice 名覆盖或 `UseCore`；`left+right ≤ w`、`top+bottom ≤ h` | Error | `ui_slices.ron` |
| V-11 | 主题：9 令牌齐全；`min_hit_*` 不低于 core；`ui_scale` 区间合法；`fonts` 引用可解析 | Error | `theme.ron`（ART-39） |
| V-12 | 字体：声明的字体文件存在；OFL 文件随包；`ui_text_corpus.txt` 字形覆盖（或 `UseCore`）；`fallback_chain` 至少含一个内置角色 | Error/Warn | `assets/fonts/`；§1.5 |
| V-13 | 许可：`license.spdx` ∈ 白名单；`credits_file`/`sources_file` 存在；每个外部素材有 `source_id` 且许可 ∈ 白名单；禁 CC-BY-SA/GPL/NC（§6.5） | Error（官方/随包分发）/ Warn + UI 红标（玩家本地自用独立 mod 包） | §6.5 |
| V-14 | AI 披露：`ai.assisted=false` 时 `tools`/`direct_pixel_ratio` 必须为空/0；`assisted=true` 时 `tools` 非空、`direct_pixel_ratio ≤ 30`、T0 关键轮廓 `t0_human_redrawn=true`（§6.6） | Error | §6.6；Steam Pre-Generated 披露 |
| V-15 | 回退声明合法：`fallbacks` 只引用内置策略（`UseCore`/`UseTemplateBase`/`UseCanonicalScaled`），不允许跨包任意路径 | Error | 新 |
| V-16 | 运行时完整性：所有被内容引用的物种/图标/主题令牌解析后无 L4 命中；L2 命中比例 ≤20%（否则 Warn） | Error/Warn | 新 |

> 说明：V-01…V-16 为探索稿（`I-10-art-pack-swap/exploration.md` §3.7）建议编号；`verdict.md` 提到「含 V-17 清单/目录一致性与 `art_version` 对账、V-18 `pack_api`/`schema` 兼容矩阵」为回填时并入 V-01…V-16 的扩展点（`art_version` 不一致按 Warn；清单/目录一致性并入 V-05/V-16），**V1 实施时以 `wb_headless artpack validate` 的最终编号为准并回写本节**。

### 12.4 五级回退、激活语义与 `artpack_hash`

| 级别 | 名称 | 触发条件 | 可观测性 |
|---|---|---|---|
| **L0** | 激活包精确帧 | 激活包提供该帧名/图标 ID/slice/字形 | 正常 |
| **L1** | 包内别名/模板回退 | 激活包声明 `fallbacks`（缺帧→同 archetype 模板；缺 16px LOD→32px 最近邻缩放；图标别名） | 诊断计数 `fallback_l1` |
| **L2** | 核心包同名帧 | 激活包缺该条目且声明 `UseCore`，或 Theme 包未覆盖；单文件缺失/损坏回退 core | 诊断计数 `fallback_l2`；命中比例 >20% → Warn |
| **L3** | `FirstAtlas` 程序化回退 | 核心包也不可用或 V0 世界层未接真实资产 | 诊断计数 `fallback_first_atlas` |
| **L4** | 占位 + 诊断 | 以上都失败（core 也缺） | 诊断 `error` 级；**禁止静默**；`artpack_report.json` 列出全部命中；禁止静默回退帧 0；core 包与官方发行包禁止任何 L4 |

- **Error**（清单/schema/安全/许可声明缺失/atlas 非法/路径逃逸）= 拒绝激活；**Warn**（单文件缺失/损坏回退 core、`art_version` 不一致、L2 命中比例 >20%、缺可选字段）= 可激活 + 诊断 + 报告。
- **路径安全**：包内路径必须为包根内相对路径（禁 `..`/绝对路径/盘符/符号链接逃逸）；社区包导入前须完成路径穿越/zip 炸弹负例测试（V2 门控④）。
- **调色板 remap（Theme Overlay）**：仅允许加载期 64 项 `u8→u8` 确定性索引查表 + 可选 62 色值替换，无浮点、无运行时 hue-shift（§3.5 的 `PaletteSwap` 既有语义）；remap 后**不得用原 `palette_hash` 冒充包声明色板**，单列 `remap_hash`/`effective_palette_hash`，remap 计入 `artpack_hash`。
- **`artpack_hash`（确定性红线）**：`artpack_hash = blake3("wb_artpack.v1" ‖ pack_id ‖ pack_version ‖ sorted(path ‖ sha256))`，复用 `wb_core::blake3`（不新增哈希实现）；**只属表现层，永不进入 `world_hash`/`content_hash`/`overlay_hash`/`shape_hash`，不进存档段/回放校验/联机匹配**；`wb_sim`/`wb_world`/`wb_save` 不知道包存在（D44 依赖方向不变）。验收必须含「同一存档、同一 tick 序列在 core 包与替代包下 `world_hash` 逐字节一致」（ART-PACK-T11）。
- **许可/AI（按分发链分级）**：白名单 CC0 / OGA-BY 3.0、4.0 / CC-BY 4.0 / OFL 1.1（§6.5）；官方/随游戏发行包 **Error 拒载**；玩家本地自用独立 mod 包 **Warn + UI 红标**（沿用 §6.5「独立 mod 包且主进程批准例外」）；校验器是字段闸门、不是法律保证；Lospec 调色板无全站许可，须逐盘确认并登记 `SOURCES.csv`。AI 字段必填：`ai_assisted`/`ai_tools`/`direct_pixel_ratio ≤ 30`/`t0_human_redrawn`/`prompt_digests`（仅摘要）/`human_edit_note`，明确为「自报 + 抽检」；AI 只在离线制作期使用（映射 Steam Pre-Generated 披露），不引入 Live-Generated（§6.6）。

### 12.5 V2 六条门控与重访信号

- **V2 六条门控（全部满足才启动）**：① V0/V1 可玩闭环稳定且 V1 发布；② V1 Art Pack 经历 ≥1 次真实替换（内部第二套 base 或 ≥3 套 theme/overlay 并实际用于审校/截图）；③ 架构巡检无 P0/P1 相关未关闭项；④ 路径穿越 / zip 炸弹 / 超大页 / 坏 PNG / 深嵌套 RON 负例测试全过（若支持 zip）；⑤ 有可测需求（内部走查或外部作者反馈记录，**不用不可采集遥测**）；⑥ 主进程新裁决。V2a（运行时切换）/ V2b（社区包·热重载·局部覆盖）各自独立 go/no-go。
- **重访信号**：任何把 `artpack_hash` 写入 `world_hash`/`content_hash`/`overlay_hash`/`shape_hash` 或存档/回放校验的提案；出现第二套 `ui_icon_*` 权威或第二套包清单格式长期并存；L2 回退命中 >20% 的包流入发布；替代/AI 包被用于替代 V1-P09 成品线验收；实测 low 档纹理 >16 MiB 或切换丢帧超 1 帧；社区包导入前未完成路径穿越/zip 炸弹测试；Steam 审查或社区投诉涉及 AI/第三方素材许可。
- **止损**：若 V1b 美术全量排期吃紧，V1 最小版可再降级为「只做 palette remap 加载 + 校验脚本」，演练子集后移 V1.x；在飞 `feat/art-pack-swap` 合入后若出现回归，以「未设 `--art-pack`/`WB_ART_PACK` 时与现状逐字节一致」为准。
- **与 §6/§7 的交叉引用**：§6.1 目录（核心包零迁移）、§6.3 纹理预算（VRAM 字节预算取代 `max_pages` 硬计数）、§6.5 许可、§6.6 AI 登记、§6.7 `art.lock.json`/`source_hash`（V-05）；§7.2 `ART-T01…T26` 对 core 包照常执行，替代/theme 包只跑演练子集（4–8 张），**不进 V1-P09 72 截图矩阵**。
- **相关文档指针**：`V1_SCOPE_PLAN.md` §4.3 / §8.1；`GAME_DEV_REQUIREMENTS.md` §3「ART 注记（D52/D53）」与 §8.5 v2.4；`SHARED_CONTEXT.md` §18；`workspace/state/directives.csv` D52。

---

*（完）*
