# 扩展来源调研：像素美术工具链、素材许可、动画规范与批量生产管线

> 支撑蓝图：`10-渲染与像素美术.md`、`11-UI与图标设计规范.md`、拟新增 `25-美术素材规格与像素动画管线.md`（以及 `01-需求与约束` 中与美术资产相关的约束）。
> 调研日期：2026-12-17。方法：联网直取官方文档/仓库/商店页面 80 余个 URL（代理 `127.0.0.1:7892`，`curl -L -A "Mozilla/5.0"`），原始件与纯文本存于 `web_refs/ext-art/`；来源编号 `[Sxx]` 对应 `web_refs/ext-art/SOURCES.md`（含 URL、抓取日期、许可条款原文要点、本地文件名）。
> 证据标记：`[官方]` = 官方文档/仓库/商店页原文；`[社区]` = 论坛或第三方旁证；`[建议]` = 本文给出的可执行设计；`[推断]`/`[归纳]` = 由证据推导；`[待验证]` = 需原型或人工复核；`[估算]` = 量级估算，误差可达 ±50%。
> 与 `synthesis/blueprint/art-baseline-research.md`（下称“基线调研”）的分工：基线调研已完成 **WorldBox 素材逐像素实测、10 个参考作品的规格拆解、动画/着色器/锚点等内部规格建议（ART-xx 编号）**。本文**不重复**这些实测数据与 ART 条目，只补齐基线调研未展开的**外部工具链、许可合规、公开动画规范证据、批量生产管线、素材清单组织**，并给出与之不冲突的措辞级修改建议（AT-xx 编号）。两者冲突处以外部一手来源为准，并在正文注明。

---

## 0. 一页结论（给蓝图改写子进程的速览）

1. **工具链没有“唯一正确”，但有一条零许可风险的默认路线**：`Aseprite（付费 $19.99，可自编译源码但不可再分发）+ 自研 pack_atlas/检查脚本 + 自建调色板 + 自绘素材`；零预算替代为 `LibreSprite（GPL-2.0）或 Pixelorama（MIT）`。Aseprite 的 CLI（`--sheet/--data/--format json-hash|json-array/--sheet-pack/--tag/--list-tags/--list-layers/--list-slices/--palette/--script`）已能覆盖 10 号 §7.8 的全部需求，问题只是蓝图**还没把命令写全**（AT-01、AT-10、AT-11）[S02][S14][S15]。
2. **Aseprite 不是开源软件，是“源码可见 + 付费二进制”**：EULA 2(b) 禁止向第三方分发软件副本，2(g) 只允许为个人目的或贡献而编译/修改源码；但用 Aseprite 创作的图形可自由用于个人/商业产品 [S03][S04]。团队里**每位开发者需一份许可**（公司场景），不能一人购买全组分发 [S03]。LibreSprite 是 2016-08-26 最后 GPLv2 提交的分支（GPL-2.0，最新 v1.3，2026-10-02），可合法自由分发 [S21]。
3. **“免费下载” ≠ “可商用”**：itch.io 上 Tiny Swords 免费包可商用但不可再分发；Sprout Lands 与 Mystic Woods 的**免费版仅限非商用**（商用需付费版）；LimeZu 付费版可商用但要求署名；Pixel Adventure、0x72 DungeonTileset II、Kenney 才是 CC0 [S63–S69][S52]。外部素材必须逐包读正文许可、留快照、建台账（AT-02、AT-03）；**CC-BY-SA 与 GPL 素材默认不进主线仓库**（DRM/传染/署名成本，AT-03）。
4. **明确红线**：WorldBox、Sea of Stars、Stardew Valley、Octopath Traveler、Eastward、Hades、Kingdom、RimWorld 等商业游戏的任何贴图、动画帧、UI 图都不得下载、提取、描摹、像素化重绘或作为 AI 的 init image/prompt；只能参考公开规格与原则（AT-04）。商业游戏素材受版权保护；AI 生成“看起来像某商业角色”的图同样有侵权风险 [S47]。
5. **AI 像素工具已可用但只适合“草稿与变体”**：PixelLab（“You own the copyrights to your creations… commercial and non-commercial”；程序化使用仅限官方 API；API 单图约 $0.007–$0.017，4 帧动画约 $0.016，8 向旋转约 $0.03；Aseprite 插件需 ≥1.3.7 且 trial 版不支持插件）[S47]；Retro Diffusion（84 风格、16–384 px、$0.03/图起、“You own your outputs”，含免费限色/描边/拆图工具）[S48]。版权层面：美国版权局 2025-01-29 报告认定“纯 AI 生成或人类控制不足的材料不受版权保护；仅 prompt 不足以构成作者；但人类的创造性选择/编排/修改可受保护”[S50]；Steam 内容调查表要求申报随游戏发行的生成式 AI 内容 [S51]。结论：AI 产出**不得裸入仓**，必须限色、重绘轮廓、调锚点、留 `ai_assisted` 记录（AT-28）。
6. **动画规范的外部证据支持“低帧率 + 好节奏”**：Aseprite 帧时长默认 100 ms（10 fps）；Tiny Swords 公开标注 “Animations speed: 10fps or 100ms”；Pixel Adventure 为 “20 FPS or 50 MS” [S63][S64]；Slynyrd 的步态教程给出 8 帧最优、6 帧折中、4 帧只保留关键姿势，关键帧为 contact / down / pass / swing，头部起伏呈三角波而非正弦 [S70]；俯视角色 walk 4 帧 / run 8 帧，侧面反射得左右 [S71]。10 号 §3.3 的 idle “2 fps 循环”偏慢，建议改 4–6 fps 或做“呼吸 + 眨眼”两段式；其余距离驱动步态保留（AT-08、AT-09）[S70][S71]。
7. **高精度观感不是“把像素改大”**：Sea of Stars 官方只说 “Full-on dynamic lighting. Our custom-made render pipeline…”，分辨率仅有社区说法 640×360 [S75][S76]；真正的差异来自**低分辨率渲染 + 整数放大 + 色阶/明度层次 + 统一左上光 + 大面积调子 + 局部高光/自发光 + 粒子与后期 + 内容密度**。可借鉴的是原则与参数，不是素材本身（AT-06、AT-07、AT-15）。
8. **批量生产的成熟模板在 LPC 生成器里**：`sheet_definitions/`（10 类部件：arms/body/feet/hair/head/headwear/legs/tools/torso/weapons）+ `palette_definitions/`（all/body/cloth/eye/hair/metal/wood）；每个部件带 `priority`、`layer zPos`、`animations` 列表（body 有 17 个动画）、`credits[]`（逐文件作者/许可/URL）；换色采用“1 张源图 + palette JSON”，匹配容差 RGB ±1，支持 1–32 色 [S62]。这正是蓝图 25 章“模板 + 换色 + 部件拼装”的可抄模式（AT-21、AT-22）。
9. **许可台账可以自动化且应与 CI 绑定**：LPC 生成器的 `CREDITS.csv` 有 697 行（许可组合前三：CC-BY-SA 3.0+GPL 3.0 共 135 行、OGA-BY 3.0 共 112 行、三者并列 78 行；纯 CC0 仅 58 行），说明“开源素材”大量带署名/传染条款 [S62]。蓝图 11 号已有 `icons.lock.json` 的先例，应把它扩展到全部美术资产：`art_manifest.json + CREDITS.csv + LICENSES/`，CI 校验外部素材 100% 登记（AT-02、AT-29）。
10. **地形过渡按“角块/double-grid”做，别按两两配对做**：Tiled 的 Terrain Sets 给出成熟规格——Corner Set 双地形 16 张、Edge Set 16 张、Mixed Set 256 张（可用 47-tile Blob）[S25]；26 个生境 × 16 角块 = 416 帧，远小于两两配对 1,300 帧（与基线调研 ART-11 一致）。蓝图 10 号 §7.9 第 11 条须改写（AT-17）。
11. **图标仍是 32×32 最稳，但要补三个可量化门**：非文字对比度 ≥ 3:1、正文文字 ≥ 4.5:1（WCAG 2.1 SC 1.4.11 / 1.4.3）[S77][S78]；24 px 下二值轮廓唯一（11 号已有）；色盲模拟下三类语法仍可分（新增）。另外建议图标源直接用像素 PNG/.aseprite，而非 SVG 烘焙，避免“两套美术语言”（AT-14、AT-15、AT-16）。
12. **数百种生物的可行路径是“分级预算 + 模板复用 + 换色 + 稀疏变体”**：T0（≤40 核心种，约 30–38 帧/种）→ T1（约 80 种，约 16–20 帧）→ T2（约 180 种，共享模板 6–8 帧 + 换色）；按此估算首批 300 种总帧数约 4,000–4,500 帧、可放入 2–3 页 2048² 实体图集，工作量约 1,200–1,500 人时（[估算]，见 §6.8、§7.6）（AT-27）。

---

## 1. 调研范围、方法与分工

### 1.1 与任务条的逐项对照

| 任务条要求 | 本文落点 | 关键新增事实 |
|---|---|---|
| 1 工具链：Aseprite / LibreSprite / Pixelorama / Pyxel Edit / Tiled / LDtk / TexturePacker / Free Texture Packer / Lospec / PixelLab 等 AI 工具 | §2，总表 §2.1，选型 §2.10 | 许可、版本、价格、CLI/脚本、能力边界、坑 |
| 2 素材许可：CC0/CC-BY/OGA-BY/GPL、Kenney/OGA/itch/Lospec、核查方法与记录模板、禁止商业素材 | §3 | itch 六包条款对照表、LPC CREDITS 统计、CSV 模板、五步核查法 |
| 3 像素动画规范：12 原则、帧率、关键帧、状态帧数、尺寸/锚点/碰撞盒、朝向翻转、影子/描边/闪白/残影、Aseprite 图层/tag、spritesheet 命名与元数据 | §4 | Slynyrd 关键帧与帧数、LPC 帧动画清单、Aseprite json-hash/array 字段表、事件帧 `events` 建议 |
| 4 高精度像素观感构成与量化验收指标 | §5 | 8 维拆解、28 项量化指标（M-01…M-28）、WCAG 对比度、色盲/缩略/细节密度测试 |
| 5 批量生产管线：模板/换色/部件拼装、程序化变体、自动+人工、图集打包压缩、命名与版本、预览审查 | §6 | LPC 生成器模式、`make art` 流水线、压缩选型、git-lfs 上限、工作量估算 |
| 6 数百种生物/地形/图标清单组织 | §7 | 目录树、ID 体系、RON schema 示例、变体矩阵、注册表 CI、分级预算 |
| 7 修改建议清单与开放问题 | §8 | AT-01…AT-32、Q-AT-01…Q-AT-10 |

### 1.2 证据规则与局限

- 所有外部事实均可在 `web_refs/ext-art/SOURCES.md` 按 `[Sxx]` 找到 URL、抓取日期与原文要点；本地原始件位于 `web_refs/ext-art/raw/`，文本抽取位于 `web_refs/ext-art/txt/`。
- 未能取得全文的来源已在 SOURCES.md 末尾记录：Wikipedia 返回 429（“12 动画原则”与“HD-2D”条目未取正文，文中按 Frank Thomas & Ollie Johnston《The Illusion of Life》(1981) 的公共知识列出并标 `[背景知识]`）；DuckDuckGo/Bing/Mojeek 检索被质询或空结果。因此本文**没有依赖搜索摘要**给出任何硬数字（基线调研中标注“二手: 搜索摘要”的帧率数据，本文改用官方页面原文或作者教程原文佐证）。
- 价格、版本、ToS 均以 2026-12-17 抓取为准，属时效性信息；使用前应在采购/发版前复核。

### 1.3 本次调研相对基线调研的增量

1. Aseprite JSON 导出两种格式的**真实样例字段**（来自官方 gist）与 CLI 的完整选项清单（含 `--extrude`、`--trim-by-grid`、`--filename-format` 占位符、`--script-param`）。
2. Aseprite Lua API 的**方法表**（Sprite/App 对象）与脚本文件访问的安全检查（`security.cpp`）。
3. 商业工具的真实价格/免费档限制：Aseprite $19.99；TexturePacker $49.99 永久、7 天试用（试用产出不得用于发布）、Essential 仅非商用；Free Texture Packer MIT、作者已停止功能迭代；Pyxel Edit 为付费 beta。
4. itch.io 免费像素包的**六种不同许可形态**（CC0 / 可商用不可再分发 / 免费版非商用 / 付费版商用 / 付费+署名 / 旧版 CC0 新版本自定义），是“免费≠可商用”的最好教材。
5. LPC 生成器的**部件/配色/署名数据模型**（697 行 CREDITS、10 类部件、17 个动画名、容差 ±1 的 1 源 N 色换色）。
6. 美国版权局 2025 年 AI 可版权性报告 + Steam 生成式 AI 申报 + itch.io “No generative AI was used” 元数据，三条合起来给出 AI 素材的**合规操作边界**。
7. 动画关键帧与帧数的作者原文（Slynyrd 8/6/4 帧步态、contact/down/pass/swing、头部三角波、walk 4/run 8），以及 10 fps（Tiny Swords）、20 fps（Pixel Adventure）与 Aseprite 默认 100 ms 的直接证据。
8. 可执行的量化验收表（M-01…M-28）与目录/元数据/CI 方案（AT 编号）。

---

## 2. 工具链调研

### 2.1 总表（截至 2026-12-17）

| 工具 | 最新版本（日期） | 许可 | 价格 | 平台 | 核心能力 | 在本项目的定位 | 主要风险/限制 |
|---|---|---|---|---|---|---|---|
| **Aseprite** | v1.3.18.7（2026-12-15）[S06] | EULA（源码可见；不可再分发二进制）[S04] | $19.99 起 [S03]；公司每人一份 | Win/macOS/Linux/Steam | 图层/帧/tag/洋葱皮、索引色≤256、Tilemap 图层（v1.3）、Tile 编辑、Slices（9-patch+pivot）、Shading ink、Pixel Perfect、RotSprite、调色板、GIF/PNG 序列/Spritesheet+JSON、CLI、Lua 脚本、扩展 [S01][S07–S13] | **主编辑器**：所有 `.aseprite` 源文件与命令行导出 | 需付费；不可向组员分发二进制；trial 版不允许插件 [S47] |
| **LibreSprite** | v1.3（2026-10-02）[S21] | GPL-2.0 | 免费 | Win/macOS/Linux/Android | Aseprite 最后 GPLv2 提交的分支：动画预览、洋葱皮、多精灵、调色板、图层+帧、tiled 模式、像素工具 | 零预算编辑器的**合法可分发**替代 | 落后于 Aseprite 1.3 的 tilemap/slices/Lua/CLI 生态（README 未列 Lua/CLI）[S21] |
| **Pixelorama** | v1.2.4（2026-11-03）[S22] | MIT | 免费 | Win/Linux/macOS/Web/Steam | 时间线/标签/洋葱皮/音频同步、indexed mode、cleanEdge/OmniScale/rotxel、tilemap 图层（矩形/等距/六边形）、非破坏性效果、3D 图层、PNG/APNG/spritesheet/GIF/视频、**CLI 批量导出**、项目元数据、扩展 [S22] | 零预算替代 + 程序化/脚本化导出备选 | Godot 4.8 工程；文档站点部分缺失（CLI 文档页 404）；与 Aseprite 源文件互转需经 PNG/导入 |
| **Pyxel Edit** | 付费 beta（2026 仍在售）[S23] | 商业 | 付费（itch.io/Humble；价格未核实） | Win/macOS/Linux | **以 tile 为中心**：tile references、tile 实例旋转/翻转、自动识别图集唯一 tile、逐帧动画+洋葱皮、tilemap 导出 XML/JSON/文本 [S23] | 仅当需要大量手绘瓦片原型时试用 | 非开源；无 CLI/Lua 证据；不适合作为管线中枢 |
| **Tiled** | v1.12.2（2026-05-27）[S24] | 应用 GPL；libtiled BSD-2 [S24] | 免费 | 全平台 | 通用瓦片地图编辑、Terrain Sets（Corner/Edge/Mixed，16/16/256 或 47-blob，≤254 地形）、Automapping、Worlds、JSON/TMX 导出、JS 脚本与 `-e` CLI [S25–S28] | **规格参考与原型工具**：用它的 terrain set 规则验证我们的角块/过渡图集；手工演示关卡 | 应用是 GPL——只作为外部工具使用，**不把其代码链接进仓库**；世界是程序生成的，不把 Tiled 地图当运行时数据 |
| **LDtk** | 1.5.3 [S29] | MIT [S30] | 免费（可自愿付费） | 全平台 | 直接加载 `.aseprite`（热重载）、Auto-layers（规则自动铺瓦）、IntGrid、实体、Super Simple Export、JSON Schema、Tiled TMX 导出 [S29–S32] | 可选：做“手工试玩房间/教程关/UI 布局草图”；其 **auto-layer 规则思想**可借鉴到程序化地形过渡 | 面向关卡而非运行时；Haxe 生态；与我们的数据驱动 schema 无直接集成 |
| **TexturePacker** | 9.0.0 [S33] | 商业 | Single User $49.99 永久（更新 12 个月或 Lifetime）；Docker/CI 另购；Indie 五折 [S34] | Win/macOS/Linux | Grid/Basic/MaxRects/Polygon 打包、trim、别名检测、multipack、smart folders、pivot/9-patch 编辑器、动画预览、pngquant+Zopfli、硬件纹理（ASTC/ETC2/BC 等）、48+ 引擎格式、CLI/.tps/smart update [S33][S37] | **可选**：需要多边形打包/pivot 可视化/9-patch 时购买；否则自研/用免费替代 | 试用期产出不得发布；Essential 免费模式**仅限非商用**；商业需付费 [S35][S36] |
| **Free Texture Packer** | 0.6.7 [S38] | MIT | 免费 | Win/macOS/Linux/Web | 旋转、trim、multipack、JSON/XML/CSS/pixi.js/Godot/Phaser/cocos2d、ZIP 导入、拆图、Mustache 自定义模板；CLI（Node ≥20.9）[S38][S39] | 原型期打包或自研 packer 的对照实现 | 作者声明只修严重 bug；CLI 不支持自定义 exporter；桌面版 TinyPNG 为有损压缩慎用 |
| **Lospec** | 在线（持续更新）[S40] | 调色板页面**无统一 license 字段**；部分描述写明 CC0 | 免费浏览；API 免费 500 次/小时 [S44] | Web | 调色板库（6 种下载格式：PNG/PAL/ASE/TXT/GPL/HEX）、教程索引（586 条）、工具（量化/色板识别/抖动生成）与 API [S40][S44][S45] | **只作参考与灵感**；商用采用限“正文明确写 CC0”的调色板（如 Paleto Vol.01/02）并记录 [S43] | 绝大多数调色板未标许可；提交表单无 CC0 选项 [S45]；API 有小时限流 |
| **PixelLab** | 在线服务（持续更新） | 商业 SaaS（ToS 2026-10-30） | API 按次约 $0.007–$0.134；订阅档位见站内 [S47] | Web、Aseprite 插件（≥1.3.7）、Pixelorama 网页版、MCP、API | 文生像素图、图生像素、inpaint、8 向旋转、文字/骨骼动画（3–15 帧，≤256²）、normal map、VFX、tileset、UI 元素、角色生成 [S47] | **草稿/变体/参考**：先出概念，再人工重绘入仓 | 付费；需联网；ToS 禁止用输出训练模型与绕开 API；版权/披露见 §2.9；输出风格一致性需人工统一 |
| **Retro Diffusion** | 在线服务 | 商业 SaaS | $0.03/图起；$10/月起；新号 $0.50 余额 [S48] | Web、API v2、MCP（41 tools）、Aseprite 插件 | 84 风格、16×16–384×384 真像素、动画、tileset、免费限色/描边/拆图/拼图工具 [S48] | 同上；其**免费辅助工具**（Outline、Color Reducer、Sprite Sheet Slicer）可作产线小工具 | 付费；风格库版权/训练来源不由用户控制；需记录 |
| **PixelDoll** | 开源应用（2026 活跃）[S49] | MIT（依赖 PixelLab key） | 免费 + PixelLab 用量费 | Web/本地 | “纸娃娃”：身体与装备分层、跨帧/朝向对齐、palette ramp 换色、导出到引擎 [S49] | 参考其**分层装备数据模型**；不作为管线依赖 | 依赖第三方 AI 服务 |

### 2.2 Aseprite 深挖

#### 2.2.1 许可与采购（必须写进蓝图的“工具前提”）

- **价格与更新**：官方 FAQ：“$19.99 /USD is the minimum pledge amount to get the convenient .exe and .dmg files of the 1.x version series”；购买后可获得 Windows 安装/便携包、macOS 包、Ubuntu deb 与 Steam key，更新至 v1.9 [S03]。
- **能做什么 / 不能做什么**（FAQ + EULA 原文要点）：
  - 可以：用它创作资产并用于任何个人或商业产品（“Can I sell graphics created with Aseprite? Yes… any product (personal or commercial) you want.”）[S03]；在自己的多台电脑上安装；为个人目的编译/修改源码；向项目贡献代码 [S03][S04]。
  - 不可以：向第三方分发编译后的 Aseprite 副本（“You may not distribute copies of the SOFTWARE PRODUCT to third parties”；FAQ：“From August 2016 you cannot redistribute compiled versions”）[S03][S04]；公司内多人使用需**每位开发者一份许可** [S03]；教育机构需单独教育许可 [S03]。
  - 源码中 laf/clip/undo/observable/ui 等模块为 MIT，但整包仍按 EULA 分发 [S05]。
- **对项目的落点**：CI 机与美术机各需合法安装；`tools/art` 脚本不得内置 Aseprite 二进制，只调用环境变量 `ASEPRITE_BIN` 指向的已安装程序；缺失时应报错退出（AT-01）[建议]。

#### 2.2.2 版本与关键能力（为什么选它做管线中枢）

- 最新稳定版 v1.3.18.7（2026-12-15）；1.3 系列的关键点：**Tilemap 图层与 Tileset**（“Since Aseprite v1.3 you can create tilemaps with tilesets”，tilemap 与索引色同构：tile≈调色板项、tile index 0 为空）[S06][S10]；**Slices**（命名区域 + 9-slice 中心矩形 + pivot，JSON 的 `meta.slices[].keys[].bounds/center/pivot`）[S09]；**Tags**（Forward / Reverse / Ping-pong；文件规范中还有 Ping-pong Reverse，方向码 0–3；Repeat N 次）[S07][S13]；**Extensions**（插件，PixelLab 依赖它）；**Lua 脚本**；**CLI**。
- 调色板与颜色模式：RGBA / Indexed（≤256 色，透明为某索引，通常 0）/ Grayscale [S11]；支持带 alpha 的调色板项、Shading ink（用 shading 墨水画明暗）、Pixel Perfect 手绘、RotSprite 旋转、Tiled 模式、自定义抖动笔刷 [S01]。
- 这些能力正好覆盖 10 号 §7.8 的“源文件 → 导出”链条，并且 **slices 可以替代 10 号草案中手绘的 `PIVOT` 标记层**（`--list-slices` 直接输出 pivot 到 JSON，9-patch 还能复用到 UI 面板）[S09][建议]。

#### 2.2.3 CLI：可直接写入蓝图的命令与选项分组

官方文档（S02）给出的选项按用途整理如下（“默认”与“版本注记”均照原文）：

| 分组 | 选项 | 作用 / 注意 |
|---|---|---|
| 批处理 | `-b, --batch`；`--shell`；`-p, --preview`（v1.2-beta2 起仅打印） | `-b` 不启动 UI，脚本/CI 必用；`--shell` 进入 Lua REPL |
| 导出图集 | `--sheet <png>`；`--data <json>`（`--data=""` 写 stdout）；`--format json-hash`（默认）/ `json-array`；`--sheet-type horizontal/vertical/rows/columns/packed`；`--sheet-pack`（同 packed）；`--sheet-width/--sheet-height/--sheet-columns/--sheet-rows`；`--border-padding/--shape-padding/--inner-padding`；`--merge-duplicates`；`--ignore-empty`；`--extrude`（v1.2-beta21，边复制 1 px 防渗色） | 打包算法与帧间距；`--merge-duplicates` 降帧数但要确认动画时长一致；`--extrude` 与 10 号 §7.9 第 10 条“四边至少 1 px 透明”互补 |
| 裁剪/缩放 | `--trim`/`--trim-sprite`/`--trim-by-grid`；`--crop x,y,w,h`；`--scale <factor>`；`--slice <name>` | **`--trim` 会改每帧矩形并写 `spriteSourceSize/sourceSize`**，anchor 必须换算；稳妥做法是固定画布不裁或 `--trim-by-grid`（AT-11）[建议] |
| 分层/分标签 | `--split-layers`、`--split-tags`、`--split-slices`、`--split-grid`；`--layer`/`--import-layer`/`--ignore-layer`/`--all-layers`；`--tag`/`--frame-tag`；`--frame-range from,to`；`--oneframe`；`--export-tileset`（v1.3-beta21） | `--split-layers` 必须放在 sprite 文件名之前；`--layer "head/hat"` 支持组路径（v1.2-beta2） |
| 元数据注入 | `--list-layers`、`--list-layer-hierarchy`、`--list-tags`、`--list-slices` | 与 `--data` 同用时把 layers/frameTags/slices 写入 `meta`；`--list-tags` 输出示例：`"frameTags": [{"name":"Walk","from":0,"to":3}]`；`--list-slices` 输出示例含 `pivot` |
| 命名 | `--filename-format <fmt>`；`--tagname-format <fmt>` | 占位符：`{fullname}{path}{name}{title}{extension}{layer}{tag}{innertag}{outertag}{frame}{frame1}{frame000}{tagframe}{tagframe000}{duration}` |
| 调色/换色 | `--palette <file>`；`--color-mode rgb/grayscale/indexed`；`--dithering-algorithm none/ordered/old`；`--dithering-matrix bayer8x8/bayer4x4/bayer2x2` | `--palette` 可重复：“aseprite -b ryu-template.png --palette pal1.png --save-as ryu1.png --palette pal2.png --save-as ryu2.png”——**批量换色的官方姿势** [S02] |
| 脚本 | `--script <file.lua>`；`--script-param name=value`（脚本内 `app.params["name"]`） | 适合做批量规则校验/打 tag/批量切片/合成 contact sheet 前的整理 |
| 其他 | `-v/--verbose`；`--debug`；`--noinapp`；`--version`；`--help` | 日志在 `%AppData%\Aseprite\aseprite.log`（Win） |

官方给出的典型用法（照录意图）：
- 单文件导出：`aseprite -b image.ase --save-as image.png`；导出 GIF：`aseprite -b animation.ase --save-as animation.gif`；PNG 序列：`aseprite -b animation.ase --save-as frame1.png`。
- 图集：`aseprite -b *.ase --sheet-pack --sheet atlas-bestfit.png --data atlas-bestfit.json`；固定尺寸：`aseprite -b *.ase --sheet-pack --sheet-width=1024 --sheet-height=1024 --sheet atlas-1024x1024.png --data atlas-1024x1024.json` [S02]。
- 分层导出：`aseprite -b --split-layers animation-with-layers.ase --sheet sheet.png --data sheet.json` [S02]。

**建议的蓝图 10 §7.8 命令模板**（[建议]，按 10 号“PNG 1× 不缩放、json hash、统一 anchor”修订）：

```sh
# 单物种导出到构建目录（固定画布，不 trim；pivot 由 slice 提供）
"$ASEPRITE_BIN" -b assets/art/src/creatures/species/wolf.aseprite \
  --sheet  build/art/sheets/wolf.png \
  --data   build/art/sheets/wolf.json \
  --format json-hash --sheet-type packed --sheet-pack \
  --shape-padding 2 --border-padding 2 \
  --ignore-empty --merge-duplicates \
  --list-tags --list-layers --list-slices \
  --filename-format '{tag}_{frame01}'
# 批量换色（同一模板，多色系）
"$ASEPRITE_BIN" -b assets/art/src/creatures/parts/torso_peasant.aseprite \
  --palette assets/art/src/palette/ramps/cloth_blue.png --save-as build/art/parts/torso_peasant_cloth_blue.png \
  --palette assets/art/src/palette/ramps/cloth_red.png  --save-as build/art/parts/torso_peasant_cloth_red.png
# 批量脚本（例：校验 tag 名与帧时长，或按规范重命名切片）
"$ASEPRITE_BIN" -b --script tools/aseprite/lint_tags.lua --script-param root=assets/art/src
```

> 注意：`--filename-format` 对 `--sheet` 下“每帧名字”的具体展开依版本而异（官方文档示例中 `--save-as output-{layer}-{frame}.png` 用于分文件场景）；我们应在打包器里以 `meta.frameTags` + 帧索引自行生成最终帧名（如 `wolf_walk_e_03`），不要依赖 Aseprite 生成业务命名 [建议][待验证]。

#### 2.2.4 JSON 元数据：json-hash 与 json-array 的真实结构

官方样例（S14/S15，Aseprite 自动导出）字段如下，两个格式只差 `frames` 的容器：

| 字段 | 类型 | 含义 | 备注 |
|---|---|---|---|
| `frames`（hash） | object：`"<帧名>" → 帧对象` | 帧名字典 | 默认格式；帧名可由 `--filename-format`/`--tagname-format` 控制 |
| `frames`（array） | array：帧对象带 `filename` | 帧列表 | `--format json-array` |
| `frame` | `{x,y,w,h}` | 在图集中的像素矩形 | 若 `trimmed=true` 是裁后矩形 |
| `rotated` | bool | 打包时是否旋转 90° | 我们应禁用旋转（像素图旋转重采样风险 + 需改 UV）[建议] |
| `trimmed` | bool | 是否裁过透明边 | 裁过则必须用下面两项还原位置 |
| `spriteSourceSize` | `{x,y,w,h}` | 裁后内容在原画布中的偏移与尺寸 | 锚点换算的依据 |
| `sourceSize` | `{w,h}` | 原画布尺寸 | 每帧画布（如 rest 24×16 应单独出文件或单独声明） |
| `duration` | int（ms） | 该帧时长 | 来自 ase 帧头 Frame duration（16 字节帧头里）[S13] |
| `meta.app/version/image/format/size/scale` | — | 应用、版本、图集名、RGBA8888、图集尺寸、缩放 | `size:{w,h}` 是图集尺寸 |
| `meta.frameTags` | `[{name, from, to, direction?}]` | `--list-tags` 时出现 | 方向/重复次数取自 Tags Chunk（0–3；Repeat N）[S13] |
| `meta.layers` | `[{name, group?, opacity?, blendMode?}]` | `--list-layers`/`--list-layer-hierarchy` 时出现 | 从底到顶 |
| `meta.slices` | `[{name,color,keys:[{frame,bounds,center?,pivot?}]}]` | `--list-slices` 时出现 | **pivot 即脚点锚的官方来源** [S09] |

**落到蓝图的规则**（AT-11）[建议]：
1. 蓝图 10 §3.1 的 `atlas_entities.ron` 中 `anchor` **不由人工填写**，由 `tools/pack_atlas` 从每帧对应 slice 的 `pivot`（或 PIVOT 图层单像素位置）换算，并断言 `anchor ∈ rect`。
2. 固定画布：`rest`（24×16 躺卧）、巨兽分段等不同画布，要么拆成独立 `.aseprite` 文件，要么在帧名前缀里区分（如 `rest_`），打包器按“画布组”分别聚合。
3. `events`（命中/脚步/落锤帧）无法从 Aseprite JSON 原生导出：建议写在切片 user data / 命名约定或单独的 `*.events.ron`，由打包器合并进 manifest（与基线调研 ART-08 一致）。Aseprite 1.3.18.6 修复了导出 user data 的换行转义，说明 user data 可随 JSON 带出 [S06]。

#### 2.2.5 Lua 脚本 API（用于批处理与校验）

脚本自 v1.2.10-beta2 引入（S12）；`Sprite` 对象方法（源码 `src/app/script/sprite_class.cpp` 的方法表）：`resize`、`crop`、`saveAs`、`saveCopyAs`、`close`、`loadPalette`、`setPalette`、`assignColorSpace`、`convertColorSpace`、`flatten`、`newLayer`、`newGroup`、`deleteLayer`、`newFrame`、`newEmptyFrame`、`deleteFrame`、`newCel`、`deleteCel`、`newTag`、`deleteTag`、`newSlice`、`deleteSlice`、`newTileset`、`deleteTileset`、`newTile`、`deleteTile`；属性含 `width/height/colorMode/frames/layers/cels/tags/slices/tilesets/palettes/selection` 等。`app` 对象：`open`、`exit`、`transaction`、`undo/redo`、`alert`、`refresh`、`useTool`、`params`、`activeSprite/activeLayer/activeFrame/activeCel/activeImage/activeTag`、`version`、`apiVersion`、`isUIAvailable`、`events`、`clipboard` 等；`Sprite:newTag(from, to)` 新建 tag（from/to 为帧号）[S12]。

示例（[建议]，按源码方法名编写，未在真实 Aseprite 上运行，标 [待验证]）：

```lua
-- tools/aseprite/lint_tags.lua：检查每个源文件的 tag 是否都在 AnimState 白名单内，并打印帧时长
local ALLOWED = { idle=1, walk=1, run=1, fight=1, hurt=1, dead=1, eat=1, rest=1,
                  gather=1, build=1, swim=1, fly=1 }
local root = app.params["root"] or "assets/art/src"
for _, fn in ipairs(app.fs.listFiles(root)) do
  if fn:match("%.aseprite$") then
    local spr = app.open(fn)
    for _, tag in ipairs(spr.tags) do
      if not ALLOWED[tag.name] then print("BAD TAG", fn, tag.name) end
    end
    spr:close()
  end
end
```

注意事项（来自源码/文档）：
- 脚本对文件与命令的访问经 `security.cpp` 校验，无权限时报 `script doesn't have access to file/execute the command`（S12）；CLI 下 `app.isUIAvailable` 为假，依赖 UI 的调用不可用 [S12]。
- 批量生成变体时，推荐“模板 `.aseprite` + `--palette` 多次 `--save-as`”，而不是在 Lua 里逐像素改色（更快、色彩映射由调色板文件控制）[S02][建议]。

#### 2.2.6 Aseprite 的坑（必须写进 10 号 §7.8 的“不要做”）

| 坑 | 证据 | 规避 |
|---|---|---|
| 把“裁剪到内容（`--trim`）”与“统一 anchor”并列写 | `--trim` 会裁每帧并写 `spriteSourceSize/sourceSize` [S02][S14] | 固定画布不裁，或 `--trim-by-grid`，锚点按 `spriteSourceSize` 换算（AT-11） |
| 开启 `rotated` 打包 | JSON 有 `rotated` 字段 [S14]；旋转后 UV 需转置，且 90° 旋转只对非对称帧安全 | 打包器禁旋转 |
| 帧名当成最终资产名 | `--filename-format` 的展开依赖版本与打包方式 [S02] | 打包器按 `tag+frame` 生成业务名，Aseprite 名仅作输入 |
| 让设计师手动填 anchor | pivot 已在 slice 里 [S09] | `--list-slices` 自动注入；打包器断言 |
| 在源码里依赖 Aseprite 二进制路径 | EULA 不允许再分发 [S04] | `ASEPRITE_BIN` 环境变量 + 版本检查（`--version` ≥ 1.3.7 以兼容插件/切片）[S47] |

### 2.3 LibreSprite 与 Pixelorama（零预算路线）

- **LibreSprite**：README 写明 “LibreSprite originated as a fork of Aseprite… moved to a proprietary license on August 26th, 2016… This fork was made on the last commit covered by the GPL version 2 license”；GPL-2.0；最新 v1.3（2026-10-02）[S21]。功能表包含实时动画预览、洋葱皮、多精灵、调色板、图层+帧、Tiled 模式、filling/polygon/shading 等像素工具 [S21]。**它没有列出 Lua、CLI 与 slices**，因此不能承接 `aseprite -b` 的自动化（[推断]）；若团队坚持全 GPL 工具链，导出需改走 Pixelorama CLI 或自写 PNG 解析。
- **Pixelorama**：MIT；Godot 4.8；1.2.4（2026-11-03）[S22]。README 明确列出的与本项目相关的能力：
  - Animation：时间线（图层+帧）、洋葱皮、音频同步、frame tags、播放时可绘制；
  - Pixel-art：Perfect pixel lines、indexed mode、cleanEdge / OmniScale / rotxel 旋转缩放；
  - Tilemap 图层：矩形/等距/六边形；
  - 非破坏性效果：outlines、gradient maps、drop shadows（做图标描边/投影很省事）；
  - 调色板管理：预置/导入/自建；
  - 导入 Aseprite/Photoshop/Krita 动画；
  - 导出 PNG、APNG、spritesheet、GIF、视频；
  - **Command Line Automation**：“Automate file exports using the command line interface for bulk exporting and streamlining workflows”；
  - **Project Metadata**：给 layers/frames/cels 附加自定义 user data；
  - 扩展系统与 3D 图层 [S22]。
  - 限制：CLI 文档页在官方文档站为 404（未取到参数表）[待验证]；非破坏性效果的输出会引入半透明边缘，像素资产导出时需关闭/收敛。
- **选型建议**：主路线 Aseprite（开源治理不是诉求、要 CLI/Lua/slices 生态）；合规敏感或零预算场景用 Pixelorama 做编辑 + 自研导出；LibreSprite 只作编辑器，不作自动化节点（AT-01）[建议]。

### 2.4 Pyxel Edit（仅作瓦片原型备选）

- 官方卖点：以 tile 为中心，“draw in one tile and every copy of it updates instantly”，tile 实例可旋转/翻转且仍引用同一 tile 数据；逐帧动画 + 洋葱皮，导出 spritesheet/GIF；可导入图集/拼图并**自动识别唯一 tile**（适合把旧图集拆解重排）；tilemap 可导出 XML/JSON/纯文本；通过 itch.io/Humble 付费获取（beta）[S23]。
- 对本项目：**不需要**。我们的地形是程序生成 + 角块过渡（§5.8），手绘 tilemap 的收益低；如果要做“手工演示关卡”或“把美术外包交来的 mockup 拆回 tile”，可临时用 Pyxel Edit 或 Tiled/Free Texture Packer 的拆图功能 [建议]。

### 2.5 地图/关卡编辑器：Tiled 与 LDtk（借规格，不借运行时）

**Tiled（v1.12.2，应用 GPL / libtiled BSD-2）**[S24–S28]：
- 许可：`COPYING` 明列 `Tiled src/tiled` 与 plugins 为 GPL，`libtiled`、`tmxrasterizer`、`tmxviewer` 为 BSD-2 [S24]。**只作为独立可执行工具使用**不触发我们的代码开源；但不要拷贝其源码或链接 `libtiled`。
- 与本项目最相关的是 **Terrain Sets**（S25）：Corner Set（按角匹配，双地形 16 张）、Edge Set（按边匹配，16 张）、Mixed Set（角+边，双地形 256 张，可用 47-tile Blob 精简集）；单个 terrain set 至多 254 种地形；Terrain Brush 会自动调整邻格；Stamp/Bucket/Shape Fill 支持随机地形。**这给出了“地形过渡图集要画多少张、按什么掩码编号”的行业标准**，我们的 16 角块 / 47-blob 方案可直接沿用其掩码语义（AT-17）。
- Automapping（S28）：用规则地图自动放/换 tile，1.9 起重写，可“边画边自动映射”；与 LDtk Auto-layers 思想一致（S32）。我们可以把同样规则思想放到 **烘焙期**：用“邻域 8 格生境掩码 → 角块帧号”的查找表在 Rust 里直接算（不需要 Tiled 运行时）[建议]。
- JSON 导出（S26）：`File > Export As` 或 CLI `--export-map`；字段含 map/layer/tileset/wangset/wangtile/property 等；JS 脚本可 `--evaluate/-e <file.js>` 无 UI 执行并读写 map/tileset（S27）。
- **结论**：Tiled 用作“角块掩码标注/规格对照/手工演示地图”的外部工具；不作为运行时地图格式（我们的世界由 `wb_sim`/`wb_world` 生成，蓝图 02 已定 RON 数据驱动）[建议]。

**LDtk（1.5.3，MIT）**[S29–S32]：
- 官方：“Fast. Free. Open source.”，作者 Sébastien Bénard（Dead Cells 总监）；**直接加载 `*.aseprite` 并热重载**（“without any whatsoever intermediate PNG conversion”）；Auto-rendering（Auto-layers 基于 IntGrid 图层 + 图集 + 规则）；Super Simple Export（每关 PNG + 小 JSON）；JSON 有 schema、可 QuickType 生成类型；可选导出 Tiled TMX；“can be used for free without any limitation”（可自愿付费）[S29][S31][S32]。
- 对本项目：LDtk 的 **Auto-layer 规则**（“某格有 X 且上方无 X → 画某瓦片”）与我们的“邻域掩码 → 角块”同构，可作设计师表达过渡规则的可视化工具与规格来源 [S32][建议]。若需要手做教程关/试玩房间，LDtk（MIT）比 Tiled（GPL）在许可上更省心。

### 2.6 图集打包与压缩工具对比

| 维度 | Aseprite 内置（`--sheet-pack`） | Free Texture Packer 0.6.7（MIT） | TexturePacker 9.0.0（商业） |
|---|---|---|---|
| 许可/成本 | 随 Aseprite（$19.99/人） | 免费、MIT | $49.99/人永久；试用 7 天；Essential 免费仅非商用；CI/Docker 另购 [S34–S36] |
| 算法 | 内置“special packing algorithm to avoid waste of space” [S02] | 旋转、trim、multipack | Grid/Basic/MaxRects/Polygon [S33] |
| 元数据 | json-hash/json-array + frameTags/layers/slices [S02][S14] | JSON/XML/CSS/pixi.js/Godot/Phaser/cocos2d + Mustache 自定义模板 [S38] | 48+ 引擎/格式，含 JSON Hash/Array、Godot 4 等 [S33] |
| 特色 | pivot 由 slice 带出；`--extrude` 防渗色；`--split-tags` | 拆图、ZIP 导入、Web 版 | pivot 可视化编辑器、9-patch、动画预览、别名检测、smart update、pngquant/Zopfli、硬件纹理（ASTC/ETC2/BC 等）[S33][S37] |
| CLI | 原生 | `free-tex-packer-cli --project x.ftpp --output dir`（Node ≥20.9；失败不写文件）[S39] | `TexturePacker --format … --data … --sheet … folder` 或 `.tps`；只重打变化项 [S37] |
| 维护状态 | 活跃（v1.3.18.7，2026-12-15）[S06] | 作者声明只修严重 bug [S38] | 活跃（9.0.0）[S33] |
| 对本项目 | **默认**：每个 `.aseprite` 单文件导出 + 自研 `tools/pack_atlas` 跨文件合并（输出 RON，带 anchor/events/group/version） | 原型期可用；或直接复用其 `rectpack` 思路 | 仅当需要多边形打包、pivot 可视化或 9-patch 工作流时购买；试用产出禁止发布 [S36] |

**建议**（AT-12）[建议]：`tools/pack_atlas` 自研（Rust，纯数据输入，不依赖外部二进制），算法用 MaxRects-BSSF 或 Skyline，**强制**：无旋转、gutter=2 px（实体）/1 px（fx）/2 px（UI）、POT 页（1024/2048/4096）、同名唯一、anchor 在 rect 内、输出 `atlas_*.png + atlas_*.ron + manifest 版本号`。理由：蓝图 10 §3.1 已要求 `atlas.ron` 为生成物且“禁止手填 UV”；Free Texture Packer 输出格式与 RON/events 不符；TexturePacker 输出也需二次转换，且引入每人 $49.99 成本与许可约束 [S02][S33][S34]。

### 2.7 Lospec：调色板库、限制与合规使用

- **内容与下载**：调色板页（如 Endesga 32、Sweetie 16、PICO-8、Deep Sea）提供 16/32 色等色表，以及 PNG(1x/8x/32x)、PAL(JASC)、Photoshop ASE、Paint.net TXT、GIMP GPL、HEX 下载与 “Open In App” [S40–S43]。调色板有“color count / downloads / tags”等元数据，但 **页面不显示 license 字段** [S41][S42]。
- **许可现状**：抓取的三个主流调色板页（Endesga 32、Sweetie 16、PICO-8）均无许可声明；提交表单**没有 CC0/许可选项**，只要求“非原创须在描述里写明来源与链接”；服务条款中未见对用户提交调色板的授权/版权归属条款 [S45][S46]。只有少数调色板在**描述正文**里写明 CC0（如 Paleto 的 Vol.01/02：“Part of Paleto Vol. 01 — CC0 pixel art color palettes”），可用 tag `cc0` 筛出 [S43]。
- **限制**：API 限流（Free 500 次/小时，1 key；付费档 2,500–50,000 次/小时）[S44]；不要批量爬取全站；使用 API 需自备 key。
- **合规用法**（AT-06）[建议]：
  1. **默认自建主调色板**（修复 10 号 P22/P60 重复，与基线调研 ART-01 一致）；Lospec 只作配色参考。
  2. 若采用 Lospec 调色板：只选**正文/描述明确写 CC0** 的，或直接联系作者取得书面许可；在 `CREDITS.csv` 记录 `source_url + 抓取日期 + 作者 + 许可原文`。
  3. 不使用调色板页上的**示例像素画**（那些是画廊作品，另有版权）——只取颜色数值。
  4. 不在产品中宣称与 Lospec/作者合作或背书。
  5. 法律备注：纯颜色数值在多数法域难主张版权，但调色板的**名称、描述、示例图**受保护；“颜色本身通常不受版权保护”属 [推断]，不构成法律意见。

### 2.8 AI 像素素材工具：能力、价格、ToS 与局限

#### 2.8.1 PixelLab（S47）

- **能力**（官网与文档）：文生像素图（Pixflux/Pixen/Bitforge 多模型）、图生像素（image-to-pixelart）、inpaint/编辑、reduce colors、unzoom、resize、remove background、**normal map**（8–512 px、动画条 ≤32 帧，OpenGL/DirectX 两套）、旋转与 **8 方向**、文生动画（4–16 帧）、骨骼摆姿势动画（3–15 帧，≤256²）、VFX（≤512²×32 帧，输出 GIF/spritesheet+JSON 带 anchor）、tileset/等距瓦片/地图/场景、UI 元素；接入方式：Web、Pixelorama 网页版、**Aseprite 扩展**、MCP、REST API（`api.pixellab.ai`）[S47]。
- **价格量级**（API 估算价，抓取时）：文生图 64² $0.00793、400² $0.0132（Pixflux）；Pixen 512² $0.0169；normal-map 92² $0.0065、512² $0.0077；`animate-with-text` 64²×4 帧 $0.01565；`animate-with-text-v3` 32²×4 帧 $0.0221、128²×16 帧 $0.0424；`animate-with-skeleton-v3` 3 帧 $0.0436、15 帧 $0.0622；8 向旋转 32² $0.0293–256² $0.0377；VFX Lite $0.0048–0.024、Pro $0.0288–0.1344 [S47]。→ 生成 300 个物种草稿（每物种 1 张 64² + 4 帧动画）粗算 ≈ 300×(0.0079+0.0157) ≈ **$7.1**（[估算]，不含失败重试；按 3 倍重试约 $20），**成本不是瓶颈，人工筛修才是**。
- **ToS 关键条款**（Last Updated 2026-10-30）：1.2 不得用输出训练自有模型（除书面许可）；1.3 “You own the copyrights to your creations, permitting usage for both commercial and non-commercial purposes with no need for permission”；2.2 程序化使用**只允许走官方 API**，自建服务/转售需联系；3.3 保留所有权，但用户对输出不侵犯第三方权利负全责；3.4 不在未告知 UI 的情况下用输入/输出训练；FAQ 声称不训练、不存储图像 [S47]。
- **Aseprite 集成**：扩展安装要求 **Aseprite ≥ v1.3.7，trial 版不允许插件**；订户/试用后从账户页下载扩展 [S47]。→ 蓝图的 `ASEPRITE_BIN` 最低版本应 ≥1.3.7（[建议]，与 AT-01 一致）。
- **局限**（[归纳]）：① 输出风格/像素栅格需二次“贴格”（官方也因此提供 Pixel Art Fixer 类工具）；② 动画帧间连贯性与命中帧节拍不可控；③ 8 向视图与 3 朝向+镜像的蓝图规范不一致；④ 无版权保护保证（见 2.8.4）；⑤ 需联网与订阅；⑥ 不能直接用作“图集元数据/锚点/tag 命名”的来源。

#### 2.8.2 Retro Diffusion（S48）

- 84 种风格；真像素 16×16–384×384 输出；$0.03/图起，订阅 $10/月起、余额永不过期、新号 $0.50；**“You own your outputs and can use them in personal and commercial projects alike”**；免费工具包括 Pixel Art Fixer（贴格）、Image to Pixel Art、Color Reducer、Palette Converter（含 Lospec）、Palette Extractor（导出 .gpl/.hex/.ase）、Palette Ramp Maker、K-Centroid Downscale、Outline Generator（1 px 描边）、Pixel Art Rotate、Sprite Sheet Slicer/Maker、Sheet to GIF；提供 Aseprite 插件、REST API v2、MCP（41 tools）[S48]。
- 定位与 PixelLab 相同：草稿/变体/参考。其**免费小工具**可作为产线辅助（如 Outline/限色/拆图）——但注意上传素材到第三方服务的保密与许可风险，团队外包素材不应上传 [建议]。

#### 2.8.3 PixelDoll 与其他

- PixelDoll（MIT）：把“身体 + 每件装备”分层、跨帧与朝向对齐、按 palette ramp 换色、导出运行时格式；用 PixelLab 生成 gear 层 [S49]。它印证了“纸娃娃/部件拼装”是行业标准做法（§6.2），但其 AI 依赖与帧对齐质量不应成为蓝图的硬依赖。
- 另有大量社区 AI 工具/插件（如各类 Aseprite 扩展、ComfyUI 流程、MCP server），本次未逐一评估；原则是：**只允许作为离线草稿步骤，产物必须经人工修订并登记**（AT-28）[建议]。

#### 2.8.4 AI 素材的版权与披露（必须写进 25 章附录）

- **美国版权局**《Copyright and Artificial Intelligence, Part 2: Copyrightability》（2025-01-29）结论（原文要点）：版权不延伸至纯 AI 生成或人类对表达要素控制不足的材料；“prompts alone do not provide sufficient human control to make users of an AI system the authors of the output”；但人类作者在 AI 输出中可感知的自身作品、对输出材料的创造性选择/协调/编排、或对输出的创造性修改，可受版权保护 [S50]。→ 我们的操作含义（[建议]）：入仓 AI 草稿后**必须有人工重绘/重组**（描边、限色、改轮廓、重排帧），并保留“AI 草稿 → 人工修改稿”的源文件与记录，使“人类作者贡献”可证。
- **平台披露**：Steam 内容调查表含 “Generative Artificial Intelligence Content” 一节，要求申报随游戏发行的 AI 生成内容（美术、音频、叙事、本地化等）及开发中使用的 AI 服务 [S51]；itch.io 页面有 “Content: No generative AI was used” 元数据位 [S64][S65][S69]。→ 建立资产字段 `ai_assisted: bool` 与 `ai_tools`，便于发行时填报（AT-28）。
- **第三方权利**：PixelLab ToS 3.3 明确“用户对确保内容合规、不侵犯第三方权利负全责”[S47]；用商业游戏角色做 prompt/参考图/init image 的侵权风险由使用者承担。→ 禁止清单（AT-04）+ prompt 审查记录。

### 2.9 三档工具组合与成本（[建议]）

| 档位 | 编辑器 | 图集 | 检查/脚本 | 成本（首年，单人） | 适用 |
|---|---|---|---|---|---|
| **A 推荐（小团队主线）** | Aseprite ×N（每人一份） | 自研 `pack_atlas`（Rust） | Rust 检查器 + Lua lint | Aseprite $19.99×人数 + 0 | 有预算、要 CLI/Lua/slices 生态 |
| **B 零许可风险** | Pixelorama（MIT）+ LibreSprite（GPL） | 自研，或 Free Texture Packer CLI（MIT） | 同上 | $0 | 预算为零或合规敏感；接受 Pixelorama CLI 文档较少 |
| **C 加购** | A + TexturePacker（$49.99/人，仅需者） | TexturePacker（多边形/pivot/9-patch） | 自研检查器仍保留 | +$49.99×人数 | 需要可视化 pivot/9-patch、多边形打包 |
| **AI 辅助（可叠加）** | PixelLab（API 或 Aseprite 插件）或 Retro Diffusion | — | 人工修订 + `ai_assisted` 登记 | 按量约 $0.01–$0.05/图 | 草稿、变体、背景纹理、概念图 |

---

## 3. 素材许可调研

> 本节不是法律意见；所有条款均给出来源原文要点，落地前由项目负责人复核。

### 3.1 许可速查表（用于外部素材准入）

| 许可 | 商用 | 修改 | 署名 | 传染/ShareAlike | DRM/技术措施条款 | 进主线仓库 | 备注（原文要点） |
|---|---|---|---|---|---|---|---|
| **CC0 1.0** | 是 | 是 | 不要求 | 无 | 无 | **允许（白名单）** | “waiving all of his or her rights… including all related and neighboring rights… even for commercial purposes, all without asking permission” [S58] |
| **CC-BY 4.0** | 是 | 是 | **必须**：适当署名 + 许可链接 + **注明是否修改**；不得暗示背书 | 无 | 不得施加“额外法律或技术限制”[S59] | 允许（白名单，须进 CREDITS） | “You must give appropriate credit, provide a link to the license, and indicate if changes were made” [S59] |
| **CC-BY 3.0** | 是 | 是 | 必须（3.0 不强制标注修改，但建议） | 无 | 含反 DRM 条款（部分作者明示放弃，如 Tiny 16：“The anti-DRM clause of CC-BY 3.0 is waved”）[S55] | 谨慎；仅在作者明示豁免或发行渠道无 DRM 时 | — |
| **CC-BY-SA 3.0/4.0** | 是 | 是 | 必须 | **改编作品须同许可分发** [S60] | 同 CC-BY | **默认禁止**；仅“独立 mod 包/整包同协议”且主进程批准 | LPC 大量素材是 CC-BY-SA 3.0 [S62] |
| **OGA-BY 3.0/4.0** | 是 | 是 | 必须 | 无 | **移除反 DRM 限制**（为允许 DRM 平台而生） | 允许（白名单，须署名） | OGA FAQ：“derivatives of the CC-BY licenses which removes the restriction against technical measures…” [S54]；LPC README：“Must credit the authors, may encrypt in DRM protected games” [S62] |
| **GPL 2.0/3.0（素材）** | 是 | 是 | 视为需要（OGA 按 §7(b)） | **衍生素材须同许可** | 与 App Store 条款冲突（OGA FAQ 明确提示） | **默认禁止** | OGA FAQ：“Apple's App Store… usage terms that conflict with… GNU GPL, CC-BY-SA, and CC-BY”；LPC README：“Must distribute any derivative artwork or modifications under GPL 3.0 or later” [S54][S62] |
| **CC-BY-NC** | **否** | 是 | 必须 | — | — | **禁止** | 非商用素材（如 itch 的 Sprout Lands Free、Mystic Woods Free）[S66][S67] |
| **自定义 itch 许可（免费包）** | 逐包看 | 逐包看 | 逐包看 | 通常禁止再分发/转售 | — | 仅登记后允许 | 例：Tiny Swords 免费包“可商用可改、不可再分发转售”；LimeZu “可商用、不可转售、须署名” [S63][S68] |
| **OFL 1.1（字体）** | 是 | 是 | 保留版权声明 | 字体本身修改后须同许可；文档嵌入不受限 | 无 | 允许 | 11 号 §6.2 已选 Noto/JetBrains Mono 等 OFL 字体；打包需附 OFL 文本 [草案 11 §6.2] |

### 3.2 用于商业游戏的含义与注意点（逐条）

1. **署名是“可操作的动作”**：CC-BY 4.0 要求“适当署名 + 许可链接 + 是否修改”；OGA FAQ 给出通用格式：“`<asset name>` by `<author>` licensed `<license(s)>`: `<asset url>`”，优先按作者在 “Copyright/Attribution Notice” 里写的格式 [S54][S59]。→ 游戏内 Credits 屏 + 发行包内 `THIRD_PARTY_NOTICES.txt` 双落点（AT-29）。
2. **多许可素材可以任选其一**：OGA FAQ 明确“You must follow only one of the licenses”，并建议再分发时保留全部许可 [S54]。→ LPC 素材常同时给 OGA-BY 3.0 / CC-BY-SA 3.0 / GPL 3.0，**优先选 OGA-BY 3.0**（无 ShareAlike、明确允许 DRM 平台）[S62]。
3. **许可不可撤回**：艺术家事后换许可不影响你已按旧许可取得的权利（OGA FAQ：“the license you obtained it under is irrevocable”）[S54]；但为减少争议，仍应保存抓取日页面快照。
4. **“免费包”不是一种许可**：itch.io 的 Asset license 元数据只对 CC0 等标准许可自动显示；自定义许可写在正文，必须逐字读。Tiny Swords、Sprout Lands、Mystic Woods、LimeZu 的条款各不相同（§3.3）[S63–S68]。
5. **ShareAlike/GPL 的“传染”对象是“衍生素材”而非你的代码**：把 CC-BY-SA 图的像素改动后仍须 CC-BY-SA；把 GPL 素材放进游戏不会自动让代码变 GPL，但衍生美术须 GPL，且发行渠道条款（App Store/DRM）可能冲突 [S54][S62]。→ 主线仓库禁用，物色外包素材时优先 CC0/OGA-BY。
6. **DRM 现实**：Steam、App Store、主机商店均带 DRM/加密；LPC 生成器 README 明确建议要上这类平台就只用 CC0 和/或 OGA-BY [S62]。→ 白名单以 **CC0 + OGA-BY** 为第一梯队，CC-BY 4.0 为第二梯队（需确认无 3.0 反 DRM 条款），CC-BY-SA/GPL 默认禁（AT-03）。
7. **作者与雇主/外包的权属**：外部画师交付需在合同里写清“著作权转让或独占许可、原始 `.aseprite` 与切片/调色板交付、不得复用/转售、AI 工具使用声明”（[建议]，对应 Q-AT-05）。
8. **商标/角色形象独立于版权**：即使素材是 CC0（如 Kenney 包），也不能把“Kenney”logo 当自己的品牌使用（Kenney：“Refrain from using the 'Kenney' logo seen on top of the page separately”）[S52]；不得让公众误以为与某商业游戏/IP 有关联（AT-04）。
9. **AI 素材**：见 §2.8.4；平台申报 + 人类修改留痕 + 禁止他人 IP。

### 3.3 来源站点与资产包核查实录

#### 3.3.1 Kenney（CC0 的“最省心”来源）

- 官方支持页：“all game assets on the asset pages are public domain licensed (CC0). You're free to use them, even in commercial projects”；署名非必需（可提 “Kenney” 或用徽章）[S52]。
- 像素/UI 相关包（页面均标 “CC0 License”）[S53]：Tiny Town（130 assets，16×16，v1.1 2025-01-01）、Roguelike/RPG pack（1,700 assets，16×16）、Pixel UI Pack（750 assets）、1-Bit Pack（1,078 assets，16×16）、UI Pack – Pixel Adventure、Cursor Pixel Pack、Mini Map Pack 等。
- 用法建议：**仅作占位与对照**（风格与蓝图“暖色光、材质层次、1 px 暖棕描边”不一致，Tiny Town 偏冷灰绿）；若要采用需过“统一调色板 + 重描边”工序并记录来源（CC0 也记，便于审计）[建议]。

#### 3.3.2 OpenGameArt（OGA）：条款最透明，素材最杂

- OGA FAQ 要点（S54）：商业闭源可用但须遵守各素材许可；“多许可任选其一”；艺术家可改许可但不影响既得许可；App Store 等与 GPL/CC-BY-SA/CC-BY 可能冲突，需作者单独许可；GPL 署名按 §7(b) 视为需要。
- 实例：
  - **Tiny 16: Basic**（Sharm，16×16 瓦片）：CC-BY 4.0 / CC-BY 3.0 / OGA-BY 3.0；署名 “Please credit Lanea Zimmerman. The anti-DRM clause of CC-BY 3.0 is waved.” [S55]。
  - **Dungeon Crawl 32x32 tiles**：CC0（评论区提醒其与 denzi 的 CC-BY-SA 素材不可混用）[S56]。
  - **LPC Base Assets**：CC-BY-SA 3.0 / GPL 3.0；署名按 CREDITS.TXT；Sharm/Redshrike 部分可另走 CC-BY/OGA-BY 3.0 [S57]。
- 用法建议：OGA 适合找**可改造的瓦片基座**，但每包许可组合复杂；入库前必须用 `CREDITS.csv` 记录作者、许可、URL、是否修改（§3.5）。

#### 3.3.3 itch.io 免费像素包：六种条款对照（最重要的“避坑”表）

| 包（作者） | 页面标注许可/元数据 | 商用 | 修改 | 再分发/转售 | 署名 | 结论 |
|---|---|---|---|---|---|---|
| **Tiny Swords**（Pixel Frog）[S63] | 正文自定义；“Animations speed: 10fps or 100ms”；页内附 “TS_old version_CC0 Licensed” 旧版文件 | 免费包：可 | 可 | **不可** | 非必需 | 可用（登记；勿再分发；注意新旧版差异） |
| **Pixel Adventure**（Pixel Frog）[S64] | Asset license: CC0；20 FPS / 50 ms | 可 | 可 | 可 | 不必 | 白名单（CC0） |
| **DungeonTileset II**（0x72）[S65] | Asset license: CC0；Code license: MIT | 可 | 可 | 可 | 不必 | 白名单（CC0） |
| **Sprout Lands**（Cup Nooble）[S66] | 自定义：Premium（≥$3.99）可商用；Free 仅非商用 | Free 否；Premium 是 | 可 | **不可** | 需署名 | **免费版禁用**；商用须买 Premium 并登记 |
| **Mystic Woods**（Game Endeavor）[S67] | 自定义：Free 仅非商用；Paid 可商用 | Free 否；Paid 是 | 可 | **不可** | 感谢非必需 | **免费版禁用**；商用须买 Paid |
| **Modern Interiors**（LimeZu）[S68] | 自定义：Complete（≥$1.50）可商用/非商用；不可转售；Credits required | 是（付≥$1.50） | 可 | 不可 | **必须** | 付费后可用（须署名） |

> 归纳：**看到 “free pixel pack” 先找 “License” 段**：是否是 CC0/CC-BY/OGA-BY、是否允许 commercial、是否禁止 redistribution、是否要求 credit。itch 的 “Asset license” 标签只有标准许可才显示，自定义许可只在正文。

#### 3.3.4 Universal LPC Spritesheet Character Generator（部件拼装 + 许可台账的范本）

- 仓库 GPL-3.0（代码），素材逐图多许可（CC0 / CC-BY-SA 4.0 / CC-BY 4.0 / OGA-BY / GPL 3.0）[S62]。
- README：“Each piece of artwork distributed from this project (all images in `spritesheets`) is licensed under one or more of the following…”，并逐项解释义务；提醒 CC-BY/CC-BY-SA 的 DRM 条款不明确，“use CC0 and/or OGA-BY assets only if you intend to publish on such platforms”；署名须列出所用素材的全部作者，可随项目分发 `CREDITS.csv` 或组合清单，且必须在游戏内可发现（Credits 屏或可见链接）[S62]。
- `CREDITS.csv`：**697 行**；字段 `filename, notes, authors, licenses, url1..url15, status`；许可组合统计（Top）：`CC-BY-SA 3.0, GPL 3.0` 135、`OGA-BY 3.0` 112、`OGA-BY 3.0, CC-BY-SA 3.0, GPL 3.0` 78、`CC0` 58、`OGA-BY 3.0, GPL 3.0` 30、`CC-BY-SA 3.0` 30、`OGA-BY 3.0+, CC-BY 3.0+, GPL 3.0` 30 ……（本次脚本统计）[S62]。
- `sheet_definitions/` 10 类；`body/body.json` 展示的元数据字段：`name`、`priority`、`layer_1{zPos, male, muscular, female, pregnant, teen, child}`、`match_body_color`、`animations`（`spellcast, thrust, walk, slash, shoot, hurt, watering, idle, jump, run, sit, emote, climb, combat, 1h_slash, 1h_backslash, 1h_halfslash` 共 17 个）、`credits[{file, notes, authors[], licenses[], urls[]}]` [S62]。
- 换色：`PALETTE_RECOLOR_GUIDE.md`——1 张源图 + palette JSON（颜色映射），RGB 容差 ±1，支持 1–32 色；GPU（WebGL）90–120 ms/预览 vs CPU 190–230 ms/预览；`recolors` 字段声明可换色系 [S62]。
- 结论：LPC 的**数据模型**（部件 × 动画 × zPos × 许可）与**台账做法**（CREDITS.csv + 游戏内 Credits）可直接借用到蓝图 25 章；其素材本身因 CC-BY-SA/GPL 占比高，**不建议直接采购进主线**（AT-03、AT-21、AT-29）。

#### 3.3.5 Lospec 调色板

见 §2.7：无统一许可字段，只把正文明确 CC0 的（如 Paleto）列入可选，默认自建（AT-06）。

### 3.4 明确禁止：商业游戏素材只能参考风格

以下为**禁止清单**（写入 01 号“约束”与 10/11/25 号“素材来源”）[建议]：

- **WorldBox**（Maxim Karpenko / Maxim K）：全部贴图、单位表、建筑、图标、音效、UI。
- **Sea of Stars**（Sabotage Studio）、**Octopath Traveler / HD-2D 系列**（Square Enix）、**Stardew Valley**（ConcernedApe）、**Eastward**（Pixpil）、**Hades**（Supergiant）、**Kingdom Two Crowns**（Raw Fury 等）、**RimWorld**（Ludeon）、**Songs of Syx**（Gamaton）、**Tiny Glade**（Pounce Light）等：禁止下载/提取/解包/描摹/像素化重绘/作为 AI 的 prompt 或 init image/用于训练或微调。
- 允许：阅读其公开商店页、官方文档、访谈、Wiki 的**规格与设计原则**（如“1 px 描边”“左右镜像”“局部帧动画”“图标一物一图”），并按本项目规格原创实现。
- 粉丝作品例外：不采用；社区重制/整合包（如“WorldBox 素材包”）同样禁止。
- 近似风险：角色剪影、配色与标志性配件（如某游戏的标志性头盔/徽记）组合得“可识别”也可能构成实质性相似；外包 brief 中应明确“不得参考具体商业角色，只给文字规格与原创 moodboard”[建议]。

### 3.5 许可核查方法与记录模板（五步法）

**五步核查**（每引入一个外部素材执行一次）[建议]：

1. **留证**：抓取资产页 HTML/JSON 与下载包内的 `LICENSE*`/`README*`/`CREDITS*` 原件，存入 `web_refs/ext-art/raw/`（调研期）或 `assets/licenses/<source_id>/`（生产期），记录 `source_url`、`fetched_at`、`page_title`、`author`。
2. **读许可字段**：先看标准化字段（itch “Asset license”、OGA “License(s)”、Kenney “CC0 License”、仓库 LICENSE），再读正文 “License/Attribution” 段；对 CC-BY 记下版本（3.0/4.0）与是否豁免反 DRM；对多许可选定**实际采用的那一个**。
3. **过白名单**：CC0 → 通过；OGA-BY → 通过（需署名）；CC-BY 4.0 → 通过（需署名+注明修改）；其他 → 进“人工审批”队列（默认不通过）。
4. **登记**：写入 `assets/licenses/SOURCES.csv`（下表字段）+ `CREDITS.csv`（面向作者的署名字段）。
5. **验证**：CI 检查“仓库内每个外部二进制资产都有 `source_id` 且 `license ∈ 白名单`”，并生成 `THIRD_PARTY_NOTICES.txt`；发行前人工复核一次。

**`assets/licenses/SOURCES.csv` 字段模板**：

| 字段 | 示例 | 说明 |
|---|---|---|
| `source_id` | `OGA-TINY16` | 与 LICENSES/ 子目录同名 |
| `asset_paths` | `assets/art/src/tiles/tiny16/*.png` | 可多个，用 `;` 分隔 |
| `title` | `Tiny 16: Basic` | 原始标题 |
| `author` | `Lanea Zimmerman (Sharm)` | 作者全名/ID |
| `source_url` | `https://opengameart.org/content/tiny-16-basic` | 抓取页 |
| `download_url` | `https://opengameart.org/sites/default/files/tinydungeon.zip` | 实际下载地址 |
| `fetched_at` | `2026-12-17` | 抓取日期 |
| `license_listed` | `CC-BY 4.0; CC-BY 3.0; OGA-BY 3.0` | 页面列出的全部许可 |
| `license_chosen` | `OGA-BY 3.0` | 我们实际遵守的一个 |
| `drM_clause_waived` | `true` | 是否明示豁免反 DRM |
| `attribution_text` | `"Tiny 16: Basic" by Lanea Zimmerman, licensed OGA-BY 3.0: <url>` | 直接进 CREDITS 的文本 |
| `modified` | `true` | 是否修改（CC-BY 4.0 必须注明） |
| `modification_note` | `重限色到主盘 64 色；描边改 #2a1a12` | 修改说明 |
| `ai_assisted` | `false` | 是否经 AI 生成/辅助 |
| `sha256` | `…` | 原始文件哈希（防调包） |
| `snapshot_dir` | `assets/licenses/KENNEY-TINYTOWN/` | 许可原文快照位置 |
| `approved_by` | `lead-art` | 审批人 |
| `notes` | `仅作占位，已重绘 80%` | 备注 |

### 3.6 许可风险清单与缓解

| 风险 | 触发场景 | 后果 | 缓解 |
|---|---|---|---|
| 免费包当 CC0 用 | itch 自定义许可、OGA 多许可误读 | 下架/索赔 | 五步法；白名单；正文许可段截图 |
| CC-BY 3.0 反 DRM | 上 Steam/App Store | 条款违约 | 优先 OGA-BY/CC0；仅作者明示豁免时用 CC-BY 3.0 |
| CC-BY-SA/GPL 污染 | 改造 LPC 素材后闭源发行 | 衍生美术须同许可 | 默认禁止；用独立 mod 包隔离 |
| 署名缺失 | 忘记进 Credits 或删了许可链接 | 违约 | CI 生成 `THIRD_PARTY_NOTICES.txt`；Credits 屏做测试（文本包含全部 `attribution_text`） |
| 调色板/示例画误用 | 取 Lospec 调色板时连带用示例图 | 侵犯画廊作者 | 只用颜色数值；选正文 CC0 的；自建主盘 |
| AI 生成接近他人 IP | Prompt/参考图带商业角色 | 侵权 + 平台下架 | 禁止清单；prompt 审查；`ai_assisted` 记录；关键轮廓人工重绘 |
| AI 输出不可版权 | 直接发售 AI 原图 | 无法阻止他人复制 | 人工修改/编排留痕 [S50]；不要以 AI 原图做商标/核心卖点 |
| 字体未附 OFL | 打包 Noto/JetBrains Mono | 违约（虽然少见） | 随包附 `OFL.txt`；保留字体版权声明 |
| 外包素材复用/转售 | 画师把同一图卖给多项目 | 撞车/纠纷 | 合同写明独占/转让、源文件交付、不得转售、AI 使用声明 |

---
<!-- PART2 -->
