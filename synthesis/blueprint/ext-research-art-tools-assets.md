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
6. **动画规范的外部证据支持“低帧率 + 好节奏”**：Aseprite 官方导出样例的帧时长为 100 ms（10 fps），帧时长以毫秒逐帧存储；Tiny Swords 公开标注 “Animations speed: 10fps or 100ms”；Pixel Adventure 为 “20 FPS or 50 MS” [S63][S64]；Slynyrd 的步态教程给出 8 帧最优、6 帧折中、4 帧只保留关键姿势，关键帧为 contact / down / pass / swing，头部起伏呈三角波而非正弦 [S70]；俯视角色 walk 4 帧 / run 8 帧，侧面反射得左右 [S71]。10 号 §3.3 的 idle “2 fps 循环”偏慢，建议改 4–6 fps 或做“呼吸 + 眨眼”两段式；其余距离驱动步态保留（AT-08、AT-09）[S70][S71]。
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
| 1 工具链：Aseprite / LibreSprite / Pixelorama / Pyxel Edit / Tiled / LDtk / TexturePacker / Free Texture Packer / Lospec / PixelLab 等 AI 工具 | §2，总表 §2.1，选型 §2.9 | 许可、版本、价格、CLI/脚本、能力边界、坑 |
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
| **PixelLab** | 在线服务（持续更新） | 商业 SaaS（ToS 2026-10-30） | API 按次约 $0.007–$0.134；订阅档位见站内 [S47] | Web、Aseprite 插件（≥1.3.7）、Pixelorama 网页版、MCP、API | 文生像素图、图生像素、inpaint、8 向旋转、文字/骨骼动画（3–15 帧，≤256²）、normal map、VFX、tileset、UI 元素、角色生成 [S47] | **草稿/变体/参考**：先出概念，再人工重绘入仓 | 付费；需联网；ToS 禁止用输出训练模型与绕开 API；版权/披露见 §2.8.4；输出风格一致性需人工统一 |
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
| `drm_clause_waived` | `true` | 是否明示豁免反 DRM |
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
## 4. 像素动画规范

> 本节给的是“外部证据 + 可直接写进蓝图 25 章的默认值”；与基线调研 §3.1 的修订表方向一致，编号式条目仍由基线调研的 ART-xx 承担，本节新增的是**外部出处、关键帧分解、Aseprite 操作规范、元数据与测试**。

### 4.1 12 条动画原则在像素下的落点

> “12 原则”出自 Frank Thomas 与 Ollie Johnston《The Illusion of Life》(1981)：Squash & Stretch、Anticipation、Staging、Straight ahead / Pose to pose、Follow through & Overlapping、Slow in & Slow out、Arcs、Secondary action、Timing、Exaggeration、Solid drawing、Appeal [背景知识，Wikipedia 抓取 429 未取正文]。下表只写“像素化之后怎么做、怎么验收”。

| 原则 | 像素下的具体做法 | 禁止 / 反例 | 验收挂钩 |
|---|---|---|---|
| **挤压拉伸** | 用 1–2 帧的整像素轮廓变化表现（如落地帧压扁 1 px、起跳帧拉长 1 px）；只改中心躯干与四肢轮廓，不改锚点 | 非整数缩放/旋转造成模糊；每帧都“呼吸”导致抖动 | M-08、M-13 |
| **预备** | 攻击/起跳/投掷前 1–2 帧反向蓄势（后仰、下蹲、举臂）；预备帧时长可略长（100–150 ms） | 蓄势帧与打击帧同样短（看不出意图）；蓄势时脚点移动 | M-11、M-14 |
| **舞台化（Staging）** | 一帧只读一个主动作；剪影可辨（纯黑填充也能认出）；图标/角色只有一个主体与一个焦点 | 手、武器、特效同时抢轮廓；背景装饰与角色同亮度 | M-05、M-06 |
| **逐帧 vs 关键帧** | 像素资产推荐 **pose-to-pose**：先画 contact/down/pass/swing 或 预备/打击/收招 关键帧，再补中间帧；先用纯色 dummy 定动作（Slynyrd 做法 [S70][S71]） | 从第 1 帧逐帧“摸”到哪算哪（全身比例漂移）；直接拿 AI 动画当成品 | §6.4、M-13 |
| **跟随与重叠** | 尾巴、披风、背负物、帽子、武器比身体晚 1 帧；巨兽翼/触腕用相位差摆动；受击后仰时帽子先动 | 披风与身体同帧僵硬；所有肢体同相位（“木偶感”） | M-13、§4.6 |
| **缓入缓出** | 像素没有补间，靠**帧时长**与“停顿帧”实现：起势慢（120 ms）、加速（60 ms）、极限帧停 1–2 帧（80 ms）、回落（60 ms） | 所有帧等时长（机械匀速）；靠非整数位移伪造缓动 | M-12、4.2 节 |
| **弧线** | 挥砍、投掷、跳跃、受击后仰走 1 px 台阶近似弧线；武器轨迹用 1–2 帧弧形残影/smear 表达 | 直线瞬移；武器贴图旋转重采样 | §4.4、§4.6 |
| **次要动作** | 走路时眨眼/摆动负载/脚印粒子；待机时呼吸或张望；庆典时彩带 | 次要动作幅度大于主动作；每帧都加粒子 | M-10、M-11 |
| **节奏（Timing）** | 帧数 + 帧时长共同决定“重量”：轻（1–2 帧蓄势、2 帧收招）、重（3 帧蓄势、停顿 1 帧、3 帧收招）；命中帧只用 1 帧 | 蓄势与打击等长；命中帧拖 3 帧以上 | M-11、M-12、M-14 |
| **夸张** | 夸张轮廓、头身比与姿态幅度（武器放大 20%、受击后仰 2 px），而不是扭曲像素格 | 对像素做变形滤镜；把一个 16×24 角色撑出画布 | M-09、M-13 |
| **立体感（Solid drawing）** | 统一左上光源、明暗两面 + 1 条高光；俯视 3/4 透视下“上面亮、下面暗、右下最暗” | 每帧光源位置漂移；同一角色不同帧明暗面相反 | 5.5 节、M-24 |
| **吸引力（Appeal）** | 清晰剪影 + 2–3 个特征器官（角、冠、尾、耳、纹章）；稀有度用配件/色阶/粒子表达而非重画全套 | 同模板换色后剪影完全相同且无配件（“换皮怪”） | M-06、§7.4 |

### 4.2 帧率与节奏：外部证据与默认值

**外部证据（一手）**：
- Aseprite 每帧时长字段以毫秒计（帧头 “Frame duration (in milliseconds)”）；旧版全局 Speed 字段已弃用（“DEPRECATED: You should use the frame duration field from each frame header”）[S13]。Aseprite 对话框默认值未在文档中给数字，但常见导出样例 `duration: 100`（即 10 fps）[S14]。
- Tiny Swords（Pixel Frog）：`Animations speed: 10fps or 100ms` [S63]。
- Pixel Adventure（Pixel Frog）：`All animations have a speed of 20 FPS or 50 MS` [S64]。
- Slynyrd 步态教程：8 帧是“经济与流畅的平衡”，6 帧为折中，4 帧只保留关键姿势；超过 8 帧“更多是审美选择，不是功能必需”[S70]；俯视角色 walk 4 帧 / run 8 帧 [S71]。
- Lospec 教程索引（animation 标签 115 条）中 Pedro Medeiros 的《Walk Cycle》《Character Idle》《Motion Blur》是公认参考（部分为图，未取正文）[S73][S74]。
- 基线调研引用的外部摘要（idle 4–8 fps、walk 8–12 fps、run 10–15 fps、特效 12–24 fps）在本次抓取中**未找到同口径官方页面**，本文以下默认值按“Aseprite 100 ms、两位作者教程的帧数、60 Hz 显示整除”重新推导并标 [建议]。

**显示同步的算术（[推断]，但在实现上很重要）**：
- 60 Hz 屏每帧 16.67 ms。若以“每帧显示 n 个刷新”为单位，**等时长像素动画**最干净的帧时长是 16.67 的整数倍：33.3 ms（30 fps，2 刷新）、50 ms（20 fps，3）、66.7 ms（15 fps，4）、83.3 ms（12 fps，5）、100 ms（10 fps，6）、125 ms（8 fps，7.5 → 60 Hz 上不稳）、166.7 ms（6 fps，10）、250 ms（4 fps，15）。
- 12 fps 在 120 Hz/144 Hz 下也整除（10/12 个刷新），但 Aseprite 的毫秒整数只能写 83 ms（≈12.05 fps，略快）或 84 ms（≈11.90 fps，略慢），两者都不是 60 Hz 的整数刷新（每帧应 5 刷新 = 83.33 ms），长期播放会累积 0/1 帧偏差；→ **默认基准用 10 fps（100 ms，恰为 6 个刷新）**，需要更快时用“每帧 50 ms（20 fps）的 2 帧一组”或“每帧 83 ms 但在显示层按累计时间取整” [建议]。
- 游戏若锁定 60 Hz 更新，建议显示层以“累计毫秒 → 帧索引”的方式求帧（`idx = Σduration` 查找），不要用固定帧率计数器，这样 Aseprite 的可变帧时长（攻击蓄力/打击/收招）才能原样播放 [建议]。

**默认节奏表**（[建议]，与基线调研 ART-09 一致）：

| 动作 | 典型帧时长（ms） | 有效帧率 | 说明 |
|---|---|---|---|
| idle 呼吸 | 250 / 250 / 250 / 250（或 166×4） | 4 fps（或 6 fps） | 2 段式：呼吸 4 帧 + 偶发眨眼 2 帧（独立概率/错相） |
| walk | 100（10 fps）；T0 可 83 | 10–12 fps | 距离驱动，`phase = dist_m / stride_m × N`；静止冻结 |
| run / flee | 80–100 | 10–12.5 fps | 提高步幅（stride/1.3–1.6）或降帧数，不要超过 15 fps |
| 攻击（轻） | 蓄势 100、预备 100、打击 50、停顿 50、收招 80×2 | 不等长 | 命中帧 = 打击帧，事件 `hit` 对齐裁决 tick |
| 攻击（重） | 蓄势 150×2、预备 100、打击 50×2、停顿 100、收招 100×3 | 不等长 | 重击用“停顿”表达重量 |
| 受击 | 50 + 50 | 20 fps 的 2 帧 | 叠加闪白 tint（不新增帧） |
| 死亡 | 80/100/120（3 帧，停顿渐长） | ≈8–10 fps | 末帧遗骸停住，按 10 号“保留 200 tick 后淡出” |
| 采集/建造 | 250 ms/拍（4 Hz 敲击节拍） | 4 fps | 与 10 号 §3.3 的 4 Hz 敲击一致 |
| 特效（火/水花/爆炸） | 40–80 | 12–25 fps | 比角色快；粒子层用绝对时间直算 |
| UI 动效（选中环/提示） | 150–250 | 4–6 fps | 不抢世界信息；减少动效设置下关闭 |

### 4.3 状态帧数、循环与事件（默认表）

> 帧数为“全身/全图独立帧”的数量；`dir` 方向不计入（只画 e/n/s）。T0/T1/T2 为资产分级（§7.6）。

| 状态（tag） | T0 | T1 | T2 | 循环 | 关键事件 `events` | 外部依据 / 备注 |
|---|---|---|---|---|---|---|
| `idle` | 4（+眨眼 2） | 4 | 2 | 是 | — | 4 帧呼吸循环；错相 `hash(id)%64` [S70] 的 Character Idle 思路 |
| `walk` | 8 | 6 | 4 | 是 | `(0,"footstep"),(4,"footstep")`（8 帧，contact 帧） | 8/6/4 三档见 Slynyrd [S70]；俯视 walk 4 帧来自 run 子集 [S71] |
| `run` | 8 | 6 | 4 | 是 | `footstep` ×2 | 俯视 run 8 帧 [S71] |
| `fight`（攻击） | 5 | 4 | 3 | 否 | `(2,"hit")`（5 帧版）；命中帧固定 | 预备/蓄力/打击/收招；命中帧与裁决 tick 对齐（10 §3.3） |
| `hurt` | 2 | 2 | 1 | 否 | `(0,"hurt")` | 可与闪白 tint 叠加；不打断行走相位（仅叠色 + 1 帧后仰） |
| `dead` | 3 | 2 | 1 | 否 | `(0,"death"),(last,"corpse")` | 倒地 2 + 遗骸 1；200 tick 后淡出（10 §3.3） |
| `gather` / `build` | 4 | 4 | — | 是（静止作业时） | `(3,"impact")` | 4 Hz 节拍；行走时一律播 walk（10 §3.3、前作“行走优先”） |
| `eat` | 4 | 4 | — | 是 | — | 两帧吃相循环 |
| `rest` | 2 | 2 | — | 否 | — | 独立画布 24×16（10 §3.3）；锚点单独声明 |
| `swim` | 4 | 4 | — | 是 | — | 仅水生物/可涉水种；与 `Layer` 枚举一致 |
| `fly` | 4 | 4 | — | 是 | — | 鸟类/飞行神话；`altitude` 影响影子偏移 |
| `spawn` / `emerge` | 4 | 2 | — | 否 | — | 投放/孵化/召唤的出场（可选，若图集预算紧可省） |
| 巨兽附属肢体 | 4–8 | — | — | 是 | — | 翼/尾/触腕独立图层或独立段，`phase + Δ` 摆动（10 §7.2） |

**循环与首尾衔接**：
- 循环动画的首帧应能接在末帧之后（接触帧相接）；若做不到，Aseprite tag 用 `Ping-pong`（文件规范方向码 2，`Ping-pong Reverse` 为 3）[S13]。
- `idle` 的呼吸循环建议做“上 2 帧 / 下 2 帧”的对称，首尾相同可无缝；眨眼用单独的 2 帧叠加层按 `hash(id, display_time)` 触发，不与呼吸同相位 [建议]。
- `walk` 的 8 帧＝前 4 帧（contact/down/pass/swing）+ 后 4 帧镜像（见 §4.4）[S70]。

### 4.4 关键帧分解

**步态（side view，8 帧，Slynyrd S70 原文要点）**：
1. **contact**：前脚跟触地，手臂与腿在摆动极限，身体最低；
2. **down**：前脚掌放平、重心后移，后脚离地前摆；
3. **pass**：双腿交叉，身体最高；
4. **swing**：后腿最前摆（离地）；
5–8 为 1–4 的镜像（微调透视）；手臂与对侧腿同相；头部在序列中呈**三角波**而不是正弦波（正弦会显得机械）[S70]。
- 俯视（3 朝向）版本：Slynyrd 用 **walk 4 帧 / run 8 帧**，walk 直接取 run 的子集并放慢；手臂摆动帧在 up/down 方向可镜像 [S71]。
- 蓝图采用 16×24、距离驱动的 6 帧或 8 帧；建议 8 帧版按 contact 在 0 帧、down 在 1、pass 在 2、swing 在 3、镜像的 contact/pass 在 4/6 排布，脚步事件落在 contact 帧 0 与 4 [建议]。

**攻击（5 帧通用结构）**（[建议]，与基线调研 ART-09 一致）：
- 0 预备（反向蓄势，100 ms）→ 1 蓄力/起手（100 ms）→ 2 打击（50 ms，**命中帧**，`events: [(2,"hit")]`）→ 3 停顿/随挥（50–80 ms）→ 4 收招（80–100 ms）。
- 判断命中用模拟 tick（裁决），动画只负责在命中 tick 显示第 2 帧；**挥空也播完整收招**，不中途切走。
- 远程/施法可用 4 帧：0 抬手、1 聚能（`cast` 事件）、2 释放（`projectile` 事件）、3 收手。

**受击（2 帧）**：0 帧后仰 1–2 px + 闪白；1 帧回正；若正在行走，只叠 tint 与帧内 1 px 抖动，不重置 walk 相位 [建议]。

**死亡（3 帧）**：0 踉跄（80 ms）→ 1 倒地（100 ms，身体压扁 1 px，武器脱手可单独粒子）→ 2 遗骸（120 ms，停住）；200 tick 后按 10 号规则淡出（建议 60 tick 线性或 16 级抖动淡出，避免 alpha 渐变产生半透明像素）[建议]。

**采集/建造（4 帧）**：举—落—触—收；`impact` 事件对齐进度变化 tick；只在静止时播放，行走时播 walk 并保留背负物（10 §3.3、§6.3）。

### 4.5 尺寸、碰撞盒、锚点、朝向与翻转

- **尺寸取 tile 的整数倍或明确画布**：Slynyrd 建议以 tile 为单位决定角色尺寸（1 格宽×2 格高最常见），碰撞盒也以 tile 单位定义；画布不要留过多空白（与相邻精灵/地形产生空隙），也不要让像素溢出（X 轴溢出尤其混乱，Y 轴上半部允许压住上方精灵以表现纵深）[S71]。→ 蓝图 16×24 人物（1×1.5 格）和 10×8–64×48 动物成立；建议在 25 章为每一类给“画布 / 内容区 / 锚点 / 碰撞盒 / 排序点”五元组表。
- **锚点与脚点**：`anchor = 脚点像素坐标`（10 §3.1 公式 `world_pos - (anchor - size/2) × pixel_scale` 保留）；建议 anchor 由 Aseprite slice 的 `pivot` 导出（S09），并在打包器断言 `anchor ∈ rect`、`anchor.y ≥ 内容最高点`。
- **碰撞盒 ≠ 精灵**：碰撞用模拟坐标（10 §3.5），拾取形状来自 `HitShape`；建议在物种 art 元数据中给 `hit: [Rect]`（相对脚点、单位：格），巨兽给分段矩形（10 §3.5 已要求“翼尖与触腕不算命中区”）。
- **朝向与翻转**：只画 `e`（右）+ `n` + `s`，`w` 水平翻转（10 §7.7）；外部佐证：RimWorld 帽子南/北/东三向、西向镜像东向，武器朝右画 [基线调研 §2.3]；Slynyrd：侧面反射即得左右 [S71]。**非对称元素**（武器、背包、盾、纹章、不对称衣摆）必须作为独立叠层，翻转时按朝向决定是否镜像与 x 偏移，否则会“换手”（基线调研 ART-10/§3.4）；镜像后若出现文字/圣徽，需单独画 w 向替换件。
- **8 方向**：Slynyrd 认为 4 方向用于 8 方向移动在 16-bit 时代常见且可接受，只有角色“大而精细”时才明显违和 [S71]。→ 蓝图 3+镜像足够；斜向移动用 4/8 向阈值映射（如 `|dx|>|dy|` 取 e/w，否则 n/s），阈值带 0.4 的滞回防抖 [建议]。
- **y 排序与同格**：排序键 `(foot_y×256, layer, id)` 保留；同格微偏移只用于显示、不进模拟（基线调研建议）。

### 4.6 表现层：影子、描边、受击闪白、残影、粒子

| 表现 | 做法（[建议]，与 10 号一致的部分注明） | 不做什么 |
|---|---|---|
| **接触阴影** | 脚下一枚 3–5 px 宽、40–50% 透明度的椭圆/扁块（用 `#000` 或调色板最暗色 + alpha）；树/建筑用 L2 斜切剪影（10 §5.4） | 不给每个小动物画长投影；不做软边模糊 |
| **描边** | 外轮廓 1 px `#2a1a12`（10 §7.5）；内部结构线用选择性描边（selective outlining：只在暗侧/交界画）；金属可加 1 px 高光边（P27） | 全图描黑（内部糊成一团）；抗锯齿描边；描边用纯黑（与暖棕主调冲突） |
| **受击闪白** | 着色器 `mix(albedo, vec3(1.0), flash)`，0.1 s（6 帧@60Hz 或 2 帧@20fps），由受击事件 tick + 显示时钟算，**不新增图集帧**（10 §3.2 `Instance.tint` 已留通道） | 为闪白单独画一套白图；把闪白写进模拟状态 |
| **残影 / smear** | 仅用于高速动作（冲刺、挥砍、龙翼、闪电）：1–2 帧半透明拷贝（50%/25%）沿运动方向偏移 1–2 px；或画 1 帧“弧形拖尾”专用帧 | 全角色常驻残影；高倍率下每 tick 生成残影拖垮批次 |
| **受击/足迹/烟尘粒子** | 3–4 帧小图集（`atlas_fx`）；位置由事件位置 + 世界种子哈希决定；绝对时间直算（10 §1 L7） | 给每个实体挂持续粒子；粒子用模拟随机流 |
| **高亮/选中** | L8 选中环 2 帧脉动 + 描边膨胀（4/8 邻域 alpha，1 设备像素），不参与 y 排序与光照 | 改变精灵本身的调色板（选中即变色） |

### 4.7 Aseprite 图层、标签、切片规范（建议写入 10 §7.8 与 25 章）

**源文件目录**：`assets/art/src/<category>/<name>.aseprite`（category ∈ `creatures/base|creatures/parts/<slot>|creatures/species|humans|tiles|deco|bld|fx|ui|palette`）。

**图层（自底向上）**（沿用 10 §7.8 并补全）：
1. `L0_shadow`（可选，仅建筑/大树/巨兽的接触影或投影烘焙）；
2. `L1_body`（基色/主色块，索引色或 RGBA）；
3. `L2_shade`（阴影面，主色亮度 ×0.62、色相 +8° 偏冷，10 §7.4）；
4. `L3_light`（受光面，亮度 ×1.25、色相 −6° 偏暖）；
5. `L4_highlight`（高光/金属边/眼睛高光）；
6. `L5_contour`（外轮廓与结构线，`#2a1a12` 1 px）；
7. `PIVOT`（单像素标记，仅编辑器内可见）**或**改用 slice pivot（推荐，导出即用，二选一）；
8. 纸娃娃额外组：`body/`、`head/`、`hat/`、`back/`、`weapon/`、`carry/`（组内再分 `L1…L5`，10 §7.8 的 `--layer "head/hat"` 语法支持组路径 [S02]）。
- 导出时 `PIVOT` 层须 `--ignore-layer "PIVOT"` 或保持隐藏（默认隐藏层不导出）[S02]；`L0_shadow` 不要混进实体图集（会破坏 y 排序与批次）。
- 连续图层（Continuous Layers）可减少空 cel，适合长动画；但换色/导出脚本要确认 `--merge-duplicates` 后时长一致 [S02]。

**标签（tag = 动画状态）**：
- 命名 = `AnimState` 枚举的 `lower_snake`（`idle, walk, run, fight, hurt, dead, gather, build, eat, rest, swim, fly` …），CI 校验白名单（§2.2.5 示例）。
- 每个 tag 一个连续帧区间；方向：循环动作用 Forward；呼吸类可 Ping-pong；单次动作（fight/hurt/dead）用一次并在元数据标 `loop:false`。
- **帧时长逐帧设**（攻击/死亡用可变时长，§4.2），不要只设全局 Speed [S13]。
- tag 顺序固定（`idle` 在最前），便于跨文件 diff 与 JSON 对照；`meta.frameTags` 示例：`[{"name":"idle","from":0,"to":3,"direction":"forward"},{"name":"walk","from":4,"to":11,"direction":"forward"}]`（direction 字段名以 Aseprite 实际版本为准，[待验证]）。

**切片（slice）**：
- 每个“画布组/动画”建一个 slice：`name = <anim>`，绑定首帧的 `bounds = 画布` 与 `pivot = 脚点`；不同画布的动画（rest、巨兽主体/肢体）各自一个 slice（S09 支持 `keys[].frame`，可按帧改 bounds/pivot）[S09]。
- 建筑额外 slice：`hp_bar`（血条锚点）、`door`（门/窗灯位，供 10 §5.3 的窗灯对齐校验）；UI 面板用 9-slice 的 `center` 字段 [S09]。
- 导出后由打包器读 `meta.slices` 生成 `anchor/hp_anchor/lights`，不再人工填。

### 4.8 Spritesheet 命名与元数据规范

**最终帧名（业务名，打包器生成）**：
- 生物/人：`<id>_<anim>_<dir>_<frame:02>`，如 `wolf_walk_e_03`、`person_gather_s_02`；`dir ∈ {e,n,s}`，**不落盘 `w`**。
- 建筑：`bld_<type>_<stage>_<damage>_<dir>_<frame>`（或静态建筑不带 anim）；`<stage> ∈ {base,frame,shell,roof,done}`，`<damage> ∈ {d0,d1,d2}`（对应 75/36 阈值）。
- 地形：`tile_<biome>_<variant:02>`；过渡：`tile_<biome>_corner_<mask:02>`（mask 为 4 位邻域码 0–15，与 Tiled Corner Set 的 16 张对应 [S25]）；装饰：`deco_<kind>_<variant:02>`。
- 特效：`fx_<name>_<frame:02>`；图标：`icon_<category>_<name>`（与 11 号一致）；UI：`ui_<widget>_<state>_<slice>`。
- 变体后缀在小写主名后追加：`_v01`（同种多套外观）、`_juv/_adult/_elder`（成长）、`_spring/_summer/_autumn/_winter`（季节）、`_elite/_boss`（稀有度外观）。

**图集清单（`atlas_entities.ron`，[建议] 在 10 §3.1 上扩展）**：

```ron
// 生成物，勿手改。由 tools/pack_atlas 输出；version 变更即触发截图回归。
Atlas(
  name: "atlas_entities",
  texture: "atlas_entities_0.png",
  size: (2048, 2048),
  version: 3,
  source_hash: "sha256:9f2c…",          // 所有源 .aseprite 的哈希聚合
  frames: [
    Frame(
      name: "wolf_walk_e_00", group: "species/wolf", anim: "walk", frame: 0, dir: "e",
      rect: (0, 0, 16, 12), rotated: false, trimmed: false,
      canvas: (16, 12), anchor: (8, 11),    // 脚点像素；来自 slice pivot
      duration_ms: 100, loop: true,
      events: [(0, "footstep"), (4, "footstep")],
      hit: [Rect(2, 3, 12, 8)],             // 仅拾取需要精确形状的物种
      normals: false, ai_assisted: false,
    ),
    // ……
  ],
)
```

字段与 Aseprite JSON 的对应：`rect←frame`、`rotated←rotated`、`trimmed←trimmed`、`canvas←sourceSize`、`duration_ms←duration`、`anchor←slice pivot`、`events←*.events.ron`、`group/species` 来自源文件路径与 `meta.layers` [S14][S09]。**禁止手填 UV**（10 §3.1）；图集版本号进入截图回归的固定输入。

### 4.9 动画验收测试（CI 可跑）

| 测试 | 判定 | 依据 |
|---|---|---|
| `stationary_freezes_phase` | 位移 0 时步态相位不变（10 §10.2 已有） | 10 §6.2 |
| `gait_phase_is_distance_over_stride` | 走一步 phase+1（10 §10.2 已有） | 10 §6.2 |
| `tag_whitelist_and_coverage` | 每个 T0/T1 物种具备 `idle/walk/fight/hurt/dead` 5 个 tag；无未知 tag；无空 tag | §4.3 |
| `duration_bounds` | 所有帧 `duration_ms ∈ [40, 300]`；idle/walk 为 80–250；短于此视为数据错误 | §4.2 |
| `event_frames_exist` | 每个 `fight` 有且仅有一个 `hit` 事件且帧号 < 帧数；`gather/build` 有 `impact`；`dead` 有末帧 `corpse` | 10 §3.3、6.3 |
| `foot_anchor_drift` | 站立/作业动画各帧脚底不透明像素最低 y 的极差 ≤ 1 px；`anchor` 在每帧 rect 内且同一像素 | 10 §7.9 第 4 条、§10.2 |
| `loop_seam` | 循环动画首帧与末帧的像素差 ≤ 相邻中间帧差的最大值 ×1.5（防止跳帧）；非循环动画首/末帧无此约束 | §4.3 |
| `no_vertical_flip_no_rotation` | 图集 `rotated=false`；运行时翻转标志仅 bit0（水平） | 10 §7.9 第 9 条（修 §3.2 bit1 冲突，AT-13） |
| `frame_naming_regex` | 帧名全部匹配 §4.8 正则；无空格、无大写、无重复 | 10 §7.9 第 7 条 |
| `hit_event_aligns_verdict_tick` | 集成测试：一次近战裁决 tick 与播放的第 2 帧 `hit` 事件同一 tick | 10 §3.3、基线 ART-08 |

---

## 5. 高精度像素观感（“星之海 / WorldBox ProMax”级）的构成与量化验收

### 5.1 观感拆成 8 个可测维度

| 维度 | 决定什么 | 可测代理指标 |
|---|---|---|
| D1 像素密度与缩放 | 是否“像像素画”、是否锐利 | 原生分辨率、整数缩放、`nearest`、取样偏移、可见像素块大小 |
| D2 调色板与明度层次 | 高级感/统一感、是否“脏” | 色数、色相偏移、明度直方图、饱和度峰值位置、对比度 |
| D3 抖动与渐变 | 材质/氛围的细腻度，是否“塑料” | 抖动覆盖率、抖动图案种类、渐变带数 |
| D4 光照与阴影 | 体积与时段感 | 主光方向一致率、阴影颜色/长度、点光数量、发光像素亮度 |
| D5 氛围（粒子/后期/天气） | 生命感与“电影感” | 粒子密度、层数、雾/光束档位、是否破坏像素格 |
| D6 UI 与图标 | 可读性、体系感 | 24 px 唯一轮廓、对比度、色阶数、三类语法盲测正确率 |
| D7 地形过渡与细节密度 | 大世界是否“有信息” | 角块完整率、装饰/变体数、非透明像素率/边密度 |
| D8 内容量与变体 | 是否“ProMax” | 物种/生境/图标/变体数（基线调研 §1.7 已给目标） |

### 5.2 分辨率与像素密度

- **Sea of Stars 的官方口径只有“动态光照 + 自研渲染管线”**（“Full-on dynamic lighting. Our custom-made render pipeline… pushing the limits of 2D pixel-art games”），另有“脱离格子绑定”的移动 [S75]；分辨率“640×360”仅来自 Steam 社区帖 [S76][社区][待验证]。→ 可确定的借鉴是：**低原生分辨率 + 像素完美放大 + 光照/阴影/后处理在低分辨率语义下统一**，而不是“更高的素材分辨率”。
- **落地规则**（[建议]）：
  1. 世界层渲染到低分辨率目标（或按 `px_per_cell` 直接光栅化），再整数放大（1×/2×/3×，10 §4）；放大用 `nearest`，关闭 mipmap；相机位置量化到物理像素（pixel-perfect camera）。
  2. 图集纹理采样 `nearest`、无各向异性过滤；UI 文字/矢量元素可在独立相机上按屏幕分辨率渲染（11 号已用独立相机），但**像素图标**仍按整数倍显示（32/48/64）。
  3. 光照/法线/阴影缓冲可半分辨率（10 §5.4），但最终合成必须在低分辨率语义下完成，避免 1 px 高光被采样成 2×2 块。
  4. 不默认上 2× 素材密度（32 px/格）；若做“高精度档”，做成可替换素材源（`*_hd` 目录）并仅换图集，不改 `px_per_cell` 语义（与基线调研结论 2 一致）[建议]。

### 5.3 调色板与明度层次

- **hue-shift 色带**：Slynyrd 的实操参数——每条 ramp 9 个色阶、相邻色阶 **+20° 色相偏移**（“20 is about as high as I go”）；亮度单调上升、通常不从 0 开始；饱和度在中间达峰且不到 100%；“高饱和 + 高亮度”是最大错误；全盘 8 条 ramp 各偏 45° 覆盖 360° [S72]。
- **蓝图落点**（AT-07）[建议]：
  - 主盘 64 色（修复 P22/P60 重复）；按家族组织（中性/肤色/毛发/布衣/金属火/草/土木/石/水沙，10 §7.4）；
  - 每家族 ≥5 阶（阴影/暗/主/亮/高光），相邻阶明度差 ≥ 6%（L* 或 HSV V 相对差）；主色→阴影色相偏冷 +6–8°，→高光偏暖 −4–6°（与 10 §7.4 一致）；
  - 单资产单帧色数上限：生物 ≤ 16、建筑 ≤ 24、瓦片 ≤ 8（含透明，不含运行时 tint/光照结果）；图标 ≤ 16（11 号“五级色阶”的最低要求为 5）；
  - 禁止大面积纯黑 `#000000` 与纯白 `#ffffff`（允许 ≤ 2% 像素做高光/眼睛），最暗用 P01 `#0d0604`/描边 P02，最亮用 P08 或 P27；
  - 运行时昼夜/季节/受击/选中 tint 不计入素材色数，但必须在着色后仍满足对比度（M-05）。
- **明度层次检查**：把资产转灰度后统计直方图：应呈“双峰/多峰 + 中段有过渡”，主峰不低于 15% 像素；单帧灰度标准差建议 18–45（8-bit 尺度）[建议，阈值需实物校准]。

### 5.4 抖动（dithering）与渐变

- **工具能力**：Aseprite CLI 支持 RGB→Indexed 时 `--dithering-algorithm none|ordered|old` 与 `--dithering-matrix bayer8x8|bayer4x4|bayer2x2`（默认矩阵在 bayer-matrices 扩展里）[S02]；GUI 有自定义抖动笔刷 [S01]。
- **用法规则**（[建议]）：
  - 允许：天空/水面/沙地/大面积墙面/夜色叠加的 2–3 阶过渡；用 **Bayer 4×4** 或自定义 3–4 个 4×4 图案；板式抖动（ordered）优先于误差扩散（后者产生孤立的“噪点簇”）。
  - 禁止：角色轮廓与描边处抖动；图标内抖动（缩小后变噪点）；50% 棋盘满铺（读作“透明/网格”）；每帧变化的抖动相位（会闪）。
  - 量化：抖动像素占所在渐变区 5%–35%；整图抖动像素占比 ≤ 25%；渐变带 ≤ 4 阶；相邻带色差 ΔE(76) ≤ 18。
  - 导出链：源文件保持 RGBA 源层或索引色；用 `--dithering-algorithm none` 导出，避免二次量化改变已画好的抖动 [S02]。

### 5.5 光照、阴影与氛围

- **一个主光 + 少量点光**：统一左上暖主光（10 §7.5），右下冷阴影；太阳四时段色表 + 窗灯/营火/火格点光（10 §5.2–5.3）；**夜空与室内靠点光读图**，夜间环境色不可把发光像素（窗、火、萤火、月面）乘暗——需要 emissive 掩码或阈值，避免“夜景全糊”（基线调研 ART-20 已提出）[建议]。
- **阴影颜色**：不要用“主色 × 灰”；阴影 = 主色 × 0.62 + 色相 +8° 偏冷 + 饱和度略降（10 §7.4）；投影长影用最深家族色 40–55% alpha，不用纯黑硬边。
- **光斑/光束/雾**：只在 high 档开启（10 §8 的黄昏体积光束、苔原极光）；中档用调色板染色 + 1 层滚动雾；低档仅调色板。所有后处理都不得产生 1 px 以下的模糊（保持在低分辨率语义内）[建议]。
- **统一语言**：所有资产共用同一 `lighting.wgsl`（10 §8 已采纳）；材质高光位置随光源方向一致（金属左上高光、水面左上亮纹，10 §7.6）；同一生境同一时段只能有一组环境色参数。
- **可测**：逐帧左上/右下亮度比（左上 3×3 区域平均亮度 ÷ 右下 3×3）> 1.15；主光方向一致率 100%（人工抽检 30 帧）；夜间发光像素亮度 ≥ 0.9 的像素数占点光半径内 ≥ 2%。

### 5.6 粒子与后期

- **分层与预算**：天气全屏 shader（雨/雪/雾）+ GPU 粒子（烟/火/水花/碎片）+ 事件粒子（敲击/受击/尘土）；数量上限沿用 10 §9.3（128/512/2048）；同屏粒子批次 ≤ 2。
- **时间**：绝对时间直算，暂停时即时特效仍播完（10 §1）；不消耗模拟随机流（`hash(world_seed, cell, salt, frame)`）。
- **后期顺序**（[建议]）：低分辨率场景 → 2D 光照（HDR）→ 点光/自发光 → tonemap → 天气/雾/光束（可选）→ 低分辨率 UI 以外的选中环/L8 → 整数放大 → UI 相机。**禁止**：全屏 DoF/移轴/高斯模糊（会破坏像素格）；默认关闭 CRT 扫描线/色差（放“滤镜”选项，默认关）；Bloom 仅对高于阈值的发光像素生效，且限制半径 ≤ 2 像素（低分辨率下）并在 high 档。
- **可测**：任一帧中因后处理产生“半透明/中间色”的像素占世界层 ≤ 3%；发光像素泛光半径 ≤ 2 px；粒子数量不超档位上限。

### 5.7 UI 图标一致性与可读性

- **规格（沿用 11 号并补外部量化）**：32×32 网格、内容 28×28、四边 2 px 留白；1 px `#2a1a12` 描边；五级色阶（阴影/主体/受光/高光/描边）；一物一图；三类视觉语法（工具=圆底盘+手/器械+动作线；物种=纯侧身剪影；生境=方/六边形底盘+土层剖面）[草案 11 §4.2–4.3]。
- **外部量化**：
  - **对比度**：非文字图形（图标主体、UI 组件、焦点环）对相邻色 ≥ **3:1**（WCAG 2.1 SC 1.4.11）[S78]；正文文字 ≥ **4.5:1**、大字 ≥ 3:1（SC 1.4.3）[S77]。11 号 §6.3 已写“正文 ≥ 4.5:1，大字与图标 ≥ 3:1”，建议在 25 章补上算法：对比度 = `(L1+0.05)/(L2+0.05)`，L 为 WCAG 相对亮度 [S77]。
  - **缩小可辨**：24 px 轮廓哈希唯一（11 号已有）；补 **16 px 缩略**仍能区分三类语法（仅要求类别可分，不要求个体唯一）。
  - **色盲**：用 deuteranopia/protanopia 模拟（矩阵或在线工具）后，三类语法与选中/禁用状态仍可分；不要仅靠红/绿区分“可/不可用”（用形状 + 明度 + 图标叠加斜杠/锁）。
  - **状态**：normal / hover（亮度 +10% 或金色 1 px 内描边）/ active（压下 1 px 或加金边）/ disabled（去饱和 60% + 透明度 45%，保留轮廓）/ selected（鎏金 2 px 外框 `#ffe9b4`），状态不得改变轮廓（防“一图标多轮廓”）。
  - **禁用色数爆炸**：图标从主盘 64 色取子集（每图标 ≤ 16 色），不允许为单个图标新增盘外色（WorldBox 图标 28×28 48 色是“原生小画布”做法（基线调研 §1.5 实测），我们的 32×32 像素源应限色到 ≤16 色）[归纳][建议]。
- **测试**：11 号 §5.3 五道门（XML/RGBA 唯一/轮廓唯一/四边透明/覆盖完整）保留；新增：对比度测试（渲染到主题底色上计算）、24 px 与 16 px 缩小后唯一性/类别测试、色盲模拟回归、禁用态可读性抽检、图标与 `toolbar.ron`/`species.ron`/`biomes.ron` 并集一致性（AT-16）。

### 5.8 地形过渡与细节密度

- **过渡图集的行业规格**：Tiled Terrain Sets 给出三种粒度——Corner（16 张/双地形）、Edge（16）、Mixed（256，可用 47-blob 精简）[S25]。我们的“每生境一张角块图集 16 帧”就是 Corner Set 的 4-bit 掩码（0–15）；水岸/崖边/道路可各用一套 16 张或 47-blob。26 个生境 × 16 = 416 帧；对比两两配对 1,300 帧（基线调研 ART-11）[S25][归纳]。
- **双网格（dual-grid）实现**：角块中心落在格点上，每格取 4 邻域生境拼掩码；与 10 号 §2.1 的“共享角点 + 顶点色平均”是两条路线——**角块走贴图（锐利、可见混合图案），顶点色走平滑（无硬边）**；建议：主地表用顶点色平均 + 细节瓦片，地貌边界（水/沙/石/雪/路）用角块叠加（AT-17）[建议]。
- **细节密度**（D7 可测代理，[建议]）：
  - 16×16 基瓦：非透明像素率 55%–85%（水/沙可全满；雪可留 10% 透明边做起伏）；不同色簇（连通域）3–7 个；单簇面积 ≤ 40 px（避免大色块单调）；
  - 边密度：相邻像素异色率 0.20–0.45（低于 0.2 显平，高于 0.5 显噪）；
  - 每生境配额：基瓦 ≥ 4 变体（T0）、角块 16、装饰 ≥ 8（T0）/4（T1）、地表过渡到 3 个常见邻居（水、沙、石或雪）；树/灌木 3 生长阶段 × 4 季（仅阔叶/落叶类）；
  - 同屏重复率：任一 16×16 基瓦在 12×12 格可见范围内同变体重复 ≤ 8 次（由 `hash(cell, salt) % 4` 选变体，避免图案化）[建议]。
- **禁止**：把不同生境硬切（无过渡）；用 4 个过渡帧硬拼任意两生境（不可维护）；在瓦片上画超过 1 px 的随机噪点（10 §7.6 已禁“均匀噪点”）。

### 5.9 量化验收指标总表（M-01…M-28）

> 门槛为建议默认值，可按低/中/高档位放宽 1 档；“工具”一列中 `CI` 指 Rust 检查器/脚本，`人工` 指评审清单。

| 编号 | 指标 | 定义/计算 | 门槛（默认） | 对象 | 工具 |
|---|---|---|---|---|---|
| M-01 | 单帧色数 | 唯一非透明 RGB 数 | 生物 ≤16、建筑 ≤24、瓦片 ≤8、图标 ≤16；全盘 ≤64 | 全部 | CI |
| M-02 | 调色板闭合率 | 颜色 ∈ 批准盘的比例 | 100%（素材）；透明像素 RGB 为 0 或描边色 ≥99% | 全部 | CI |
| M-03 | 描边与 Alpha | 外轮廓 1 px 且为 `#2a1a12` 的比例；alpha∉{0,255} 像素占比 | ≥90%；半透明像素 ≤0.5%（渐变/发光另设层除外） | 角色/建筑/图标 | CI |
| M-04 | 明度层次 | 灰度直方图峰数、最小/最大亮度级差（L*） | ≥5 个可分辨亮度级；明暗极差 ≥25 L* | 角色/建筑/图标 | CI |
| M-05 | 轮廓对比 | 轮廓像素均色对草地/沙地/夜底的 WCAG 对比度 | ≥3:1（或描边像素占比 ≥25%） | 角色/生物/图标 | CI |
| M-06 | 轮廓唯一 | 二值轮廓哈希两两不同 | 同类别 100% 唯一；换色变体允许同轮廓但须有色系哈希 | 图标/物种 | CI |
| M-07 | 24 px 可读 | 缩到 24 px 后轮廓哈希唯一、连通域 ≤3、最小特征 ≥1 px | 100% | 图标 | CI |
| M-08 | 脚点锚 | 动画各帧脚底最低不透明 y 的极差；anchor 在 rect 内 | ≤1 px；anchor 同一像素 | 角色/生物 | CI |
| M-09 | 画布边距 | 每帧四边透明像素 | ≥1 px（图集 gutter ≥2；fx ≥1） | 全部 | CI |
| M-10 | 状态覆盖 | 必备 tag 集合 | T0/T1：idle/walk/fight/hurt/dead；T0 加 gather/build/eat/rest | 物种 | CI |
| M-11 | 帧数下限 | 每个 tag 帧数 | 按 §4.3 表 | 物种 | CI |
| M-12 | 帧时长 | `duration_ms` 范围与状态典型值 | 40–300 ms；idle/walk 80–250；无 1 fps 级 | 物种/特效 | CI |
| M-13 | 循环衔接 | 首尾差 / 中间最大帧差 | ≤1.5×；非循环不检 | 循环动画 | CI |
| M-14 | 事件帧 | `hit/impact/footstep/corpse` 存在且与裁决 tick 对齐 | 100% | 战斗/作业/死亡 | CI + 集成 |
| M-15 | 翻转 | 落盘方向 ⊂ {e,n,s}；运行时只水平翻转；非对称叠层不翻 | 100% | 角色/生物 | CI |
| M-16 | 抖动 | 抖动区覆盖率；图案种类；相位 | 5%–35%；图案 ≤4 种；循环内相位固定 | 地形/特效 | CI + 人工 |
| M-17 | 细节密度 | 非透明率、边密度、色簇数 | 55%–85%；0.20–0.45；3–7 簇 | 16×16 瓦片 | CI |
| M-18 | 过渡完整 | 每生境 16 角块（或 47/256）全存在；边界无硬切 | 100% | 地形 | CI |
| M-19 | 变体配额 | 每生境基瓦/装饰/树阶段数 | 基瓦 ≥4；装饰 ≥8(T0)/4(T1)；树 3 阶段×4 季 | 地形/植被 | CI |
| M-20 | 图集正确性 | 重叠/越界/anchor/重名/利用率/POT | 0 错误；利用率 ≥75%；POT | 图集 | CI |
| M-21 | 图集内存 | 各页尺寸×4 字节之和 | ≤ 档位预算（见 §6.5） | 图集 | CI |
| M-22 | UI 对比 | 图标/组件对底 3:1；文字 4.5:1（大字 3:1） | 100% 文本节点；图标主体 ≥3:1 | UI/图标 | CI |
| M-23 | 图标覆盖 | 注册表并集覆盖；孤儿；重复 | 覆盖 100%；孤儿 0；RGBA/轮廓重复 0 | 图标 | CI |
| M-24 | 光源一致 | 左上/右下亮度比；人工抽检 | 比 >1.15；一致率 100% | 全部 | CI + 人工 |
| M-25 | 截图回归 | 12 张基准（四时段×三缩放）平均绝对差 / 变化像素比 | ≤2/255；≤0.5%（10 §10.1） | 场景 | CI |
| M-26 | AI 占比 | 直接 AI 输出像素占比；登记率 | ≤30%（T0 关键轮廓 0%）；登记 100% | 全部 | 人工 + CI |
| M-27 | 许可合规 | 外部资产有 source_id 且许可 ∈ 白名单 | 100%；白名单外 0 | 外部资产 | CI |
| M-28 | 源文件体积 | 单个 `.aseprite` 大小；图集 PNG 大小（优化后） | 源 ≤2 MB（LFS）；PNG ≤4 MB/页 | 资产 | CI |

### 5.10 验收流程（三道闸）

1. **自动闸（每次提交）**：`make art-check` 跑 M-01～M-03、M-06～M-15、M-18～M-23、M-27（纯数据可测项）；失败阻断合并。
2. **构建闸（每次 content drop）**：`make art` 生成图集 + 清单 + contact sheet + 动画 GIF 预览；跑 M-25 截图回归；输出 `art_report.html`（各项指标与超限项）。
3. **人工闸（每周评审）**：按 12 项评审清单抽检（M-04、M-05、M-16、M-17、M-24、M-26 + 观感项）：光源与体积感、轮廓可读（24 px 贴条）、三底色（黑/白/草地）测试、色盲模拟、动静对比（GIF）、高倍率跳帧检查；评审人签字后该批资产才进“可发布”标签。

---

## 6. 批量生产管线

### 6.1 管线总览（[建议]）

```text
[规格/注册表]          [源文件]                        [构建]                                  [产物/入仓]
wb_data species/biome →  .aseprite 模板/部件/物种  →  aseprite -b 导出 json-hash  →  pack_atlas + 检查器  →  atlas_*.png/.ron
icon_registry.ron       palette/*.ron/.gpl/.png      →  调色板换色 (--palette)   →  manifest.json / lock    →  CREDITS.csv / THIRD_PARTY_NOTICES
anim_sets.ron           events/*.events.ron          →  events 合并                →  contact_sheet.png       →  git (LFS) + 版本号
                        licenses/SOURCES.csv         →  AI 草稿/人工修订登记       →  preview/*.gif           →  CI 通过标签 content-vX.Y
```

核心原则：**源（src）与产物（build/atlas）分层**；所有产物可重建且带 `source_hash`；**禁止手改生成物**；命名与元数据由脚本生成而不是手工同步（对应基线调研引用的“帧字段三处手工同步”教训）。

### 6.2 模板、换色与部件拼装（LPC 生成器模式）

**可抄的数据模型**（S62）：
- **部件槽位**：`body`、`head`、`hair`、`headwear`、`torso`、`legs`、`feet`、`arms`、`tools`、`weapons`（LPC 的 10 类）[S62]；本项目的俯视沙盒可定为：`base`（体型模板：biped_s/m、quadruped_s/m、avian、serpent、aquatic、swarm、giant）× `skin/head` × `hair/mane` × `headwear`（王冠/头盔/草帽/兜帽）× `back`（翼/壳/披风/旗）× `weapon` × `carry`（粮袋/木捆/矿石/鱼）× `feet`（可选）。
- **层级与优先级**：每个部件声明 `priority` 与 `layer zPos`（LPC `body.json`：`priority: 10`，`layer_1.zPos: 10`，不同体型目录 male/female/child…）[S62]；运行时/烘焙期的绘制顺序 = zPos 升序，再按 y 排序（10 §3.4）。
- **只做 3 朝向**：`e/n/s` + 镜像；LPC 是 4 行（up/left/down/right），我们少一行，图集更省。
- **换色 = 1 源 N 色**：LPC 用“1 张源图 + palette JSON（颜色映射）”，匹配容差 RGB ±1（“A pixel matches a palette color if RGB values are within tolerance… tolerance = 1”），支持 1–32 色，避免为每个颜色存一份 PNG；GPU 90–120 ms、CPU 190–230 ms/预览 [S62]。
  - 对本项目：**制作期**用 Aseprite `--palette` 批量导出（精确映射，无容差问题；Aseprite 索引色/调色板天然精确）[S02]；**运行期**若要“表型/阵营色实时换色”，用 1D LUT（调色板纹理）或通道遮罩（基线调研 §3.7 已列），但 **T0 资产的最终成品仍预烘到图集**，保证截图回归确定性（[建议]，与 10 号“外观确定”硬约束一致）。
  - 色系定义：每个 `ramp` 5 阶（阴影/暗/主/亮/高光）；一次换色只替换同一 ramp 的 5 个颜色；描边 `#2a1a12` 与高光白不参与换色（固定）。
- **组合数控制**：蓝图 10 已有“4 肤色 × 4 发色 × 8 衣色 = 128 组合”（固定色；草案 10 §7.4 家族表 [推断]）。用 LPC 模式：1 套人形 base（6 动画 × 3 向）+ 4 肤色 ramp + 4 发色 ramp + 8 衣色 ramp = 源文件 1 + 16 个调色板文件，运行时/烘焙期组合出 128 外观；再加 5 种头饰 × 3 种背包 × 4 种工具 = 大量组合，但**只对“高频组合”预烘**（如平民 32 种），其余运行期叠层（基线调研 §3.5 的“高频离线 + 低频叠层”建议保留）。
- **纸娃娃参考**：PixelDoll 把“身体与每件装备分图层、跨帧与朝向对齐、按 palette ramp 换色”做成工具 [S49]——证明该模型可行；我们不需要它的 AI，只需要它的数据结构：`part → {frames[], anchor, z, flip_with_body, palette_ramp}`。

**建议的 `parts.ron`**（[建议]）：

```ron
Torso( id: "torso_peasant", slot: "torso", priority: 20, z: 20,
  bodies: ["biped_s", "biped_m"],           // 适用体型
  canvas: (16, 16), anchor: (8, 14),        // 相对脚点的部件锚点
  frames: { idle: 4, walk: 8, run: 8, fight: 5 },
  palette_ramps: ["cloth"],                  // 可换色 ramp
  credits: [Credit(author: "in-house", license: "Proprietary", url: "")],
)
```

### 6.3 程序化变体（用规则生成“多”，但不牺牲一致性）

| 变体维度 | 规则（[建议]） | 存储方式 | 数量级示例 |
|---|---|---|---|
| 表型/色系 | 每个色系 5 阶 ramp；颜色偏移与 10 §7.4 的色相规则一致 | ramp 文件 + 模板 | 12 个 ramp ×5 阶 = 60 色 |
| 旗帜/阵营色 | 8–16 个单色 + 2 个纹章叠加层（用 hash 选） | 运行期 tint/预烘 | 16 色 ×4 纹章 = 64 |
| 季节（仅植被） | 阔叶树冠/草 4 季换 ramp（春嫩绿/夏高饱和/秋橙/冬褐+雪顶）；不重画轮廓 | ramp 替换 | 每树种 ×4 |
| 生长阶段 | 树 3 阶段（苗/小/成）；作物 4 阶段（空/芽/生长/成熟）；动物 juvenile（幼体 0.6 比例，共用帧） | 独立帧/缩放 | 树 3×4 季 |
| 损坏/施工 | 建筑：4 施工阶段（基/框/壳/顶）+ 3 耐久（完好/一级 ≤75/二级 ≤36）；损坏用叠加裂纹/破洞层 + 换 ramp | 叠加层或独立帧 | 每建筑 4+3 |
| 稀有度 | 普通 = 基础；精英 = ramp 提 1 阶 + 1 个配件（角/披风）；首领 = +1 配件 + 粒子/光环（fx，不新增帧） | 组合 | 每物种 ≤2 变体 |
| 群系适应 | 雪地/沙漠个体仅换 1–2 个 ramp（毛色/衣色），轮廓不变 | ramp | 稀疏声明 |
| 随机个体差异 | 同帧的 2–3 个“微小差异层”（疤痕/斑点/花纹）按 `hash(id)` 叠加；或 2 套变体帧轮换 | 叠层 | 每类 2–3 |

**程序化不是“无限随机”**：所有变体必须在 `species.art.ron` 中白名单声明（`variants: [...]`）；运行时只用 `hash(world_seed, id, "appearance")` 选已声明的变体，确保**同种子同外观**、截图回归可复现 [建议]。

### 6.4 自动生成与人工精修结合（AI 草稿的三道过滤）

[建议] 流程：`prompt/init（仅原创描述，不含他人 IP）→ 生成 3–5 候选 → 人工筛选（剪影/比例/光源三看）→ 限色到 ramp（Retro Diffusion Color Reducer / Aseprite indexed / 自写脚本）→ 重绘轮廓与描边（1 px `#2a1a12`）→ 对齐锚点与画布（贴到 16×24/16×12 网格，脚点固定）→ 打 tag/帧时长/事件 → 跑 M 指标 → 登记 ai_assisted`。

- **允许 AI 的资产类型**：概念草图、背景/天空/纹理底、图标初稿、变体/配件初稿、非 T0 物种的 idle/walk 基础帧。
- **禁止由 AI 直接定稿**：T0 物种的关键轮廓与图标（M-26：T0 关键轮廓 AI 占比 0%）、所有“命中帧/事件帧”（必须人工摆）、描边与调色板（必须脚本化处理）。
- **记录字段**：`ai_assisted: bool`、`ai_tools: ["pixellab:create-image-pixen@2026-12", "retrodiffusion:rd-lite"]`、`ai_prompt_digest`（不必存全文）、`ai_date`、`human_edit_note`（如“重绘 60% 像素、重描边、重新限色”）、`ai_reviewer`。
- **估算**：AI 候选筛选通过率按 1/3–1/5 计；单物种从“AI 草稿 + 人工精修”约 2–4 h，纯手绘 6–10 h（[估算]，见 §6.8）。

### 6.5 图集打包与压缩

**内存算术**（RGBA8，每像素 4 字节）[推断]：1024²=4 MiB；2048²=16 MiB；4096²=64 MiB。
- 10 号 §9.2 的“图集总内存 64 MiB”与 §9.3 的“high 档 4096² 图集”**互相冲突**（一张 4096² 就用完 64 MiB，再加 terrain/fx/ui 超限；baseline ART-04 已指出）。
- 建议档位预算（[建议]，总纹理 ≤64 MiB 含法线/UI/字体时更紧）：

| 档 | 实体 | 地形 | 特效 | UI | 合计（图集） | 说明 |
|---|---|---|---|---|---|---|
| low | 1024²（4） | 1024²（4） | 512²（1） | 512²（1） | 10 MiB | 不加载法线 |
| medium | 2×2048²（32） | 2048²（16） | 1024²（4） | 1024²（4） | 56 MiB | 留 8 MiB 余量 |
| high | 3×2048²（48） | 2048²（16）或 4096² 仅地形（64→超） | 2048²（16） | 1024²（4） | 84 MiB → 需把“纹理总预算”上调到 128 MiB（与 10 §9.2 一致）或 high 实体 2 页 + 地形 2048² | 需主进程裁决（Q-AT-4） |

> 给改写者的处方：**把 10 §9.2/§9.3 与 13 §7 的纹理预算收敛为一张表**：“low ≤16 MiB、medium ≤64 MiB、high ≤128 MiB（含法线/UI/字体另计或明列）”，并列出各档页数上限（AT-18 与基线 ART-04 对齐）。

**打包规则**（[建议]）：页边距 `border 2 px`、帧间距 `shape 2 px`（fx 1 px）、`inner 0`；**禁旋转**；`extrude` 可选（若用，UV 仍按原 rect，`extrude` 只多写 1 px 边缘供采样，需在打包器里正确算 rect）；POT 页；同组资产尽量同页（减少批次，10 §3.2 要求实体批 ≤8）；清零透明像素 RGB（或填描边色，防线性采样白边——基线调研引用的 RimWorld 经验）。
**压缩规则**（[建议]）：
- PNG 8-bit 索引色（≤256 色）或 8-bit RGBA；不使用 16-bit；`tRNS` 仅用于 1-bit 透明；不保留 ICC/元数据垃圾（Aseprite 导出后由 `oxipng -o 4 --strip safe` 或 zopfli 无损再压）。
- **不要用 pngquant 类有损量化**处理像素素材（会改变调色板并产生抖动噪点）；TexturePacker 首页宣传的 pngquant 是“有损压缩”选项，仅对非像素/照片类可用 [S33]。
- 硬件压缩（ASTC/ETC2/BC）对有索引色/锐利边缘的像素风可能引入块状伪影；只在大图集且实测无可见损伤时启用（基线调研 §2.3 提到 128 ppt 的 RimWorld 经验，不直接适用）[建议]。
- 图集页文件名带版本/哈希（`atlas_entities_0.v3.png`）或由 `atlas.ron` 的 `version` 标明；CI 校验 `source_hash` 与 lock。

### 6.6 命名、目录与版本管理

- **目录**（见 §7.1 完整树）：`assets/art/src/`（可编辑源）、`assets/art/build/`（中间导出）、`assets/art/atlas/`（入包产物 + manifest + lock）、`assets/art/licenses/`、`assets/art/data/`、`assets/art/preview/`。
- **版本管理**：Git + Git LFS 跟踪 `*.aseprite`、`*.png`、`*.psd`、`*.gif`（LFS 单文件上限：GitHub Free/Pro 2 GB、Team 4 GB、Enterprise 5 GB [S79]）；`.gitattributes` 入库；**二进制不手改**；每个 content drop 打 tag `art-vX.Y`；`atlas.ron` 的 `version` 与 `source_hash` 随每次 `make art` 更新；`icons.lock.json`（11 号）扩为 `art.lock.json`（每个帧名 → 像素哈希 + rect + anchor）。
- **变更规则**：改图 → 重新导出 → 打包器重算 → lock 变 → 截图回归基线**必须显式更新**（`make art-accept` 生成新基线并附 diff 图），禁止“一键覆盖基线”。
- **可追溯**：每个外部资产 `source_id`；每个 AI 辅助帧 `ai_assisted`；每个变体父模板 id；每个 T0 物种有 `owner`（画师/日期）。

### 6.7 预览与审查流程

| 产出 | 内容 | 频次 | 用途 |
|---|---|---|---|
| `contact_<category>.png` | 每个资产 1×/2×/4× 三档并排 + 24 px 缩略条 + 黑/白/草地三底色 | 每次构建 | 一眼看轮廓/对比度/色数 |
| `preview/<id>_<anim>.gif`（或 APNG） | 按真实帧时长播放，2× 整数放大 | 每次构建 | 节奏/循环/锚点抖动检查 |
| 动画八宫格 `anim_sheet_<id>.png` | 每帧加帧号与 duration 标尺 | 每周 | 关键帧/接触帧审查 |
| 截图基准（12 张） | 四时段 × 三缩放（避开 LOD 滞回边界：建议 3.5 / 14 / 48 px/格，见基线 ART-24） | 每个 content drop | 整体观感回归（M-25） |
| 色盲模拟图 | deuteranopia/protanopia 两版 contact sheet | 每个 content drop | 图标/状态可达性 |
| `art_report.html` | M 指标表、超限项、图集利用率、内存占用、许可清单 | 每次构建 | 评审/签字 |

评审清单（12 项，[建议]）：① 剪影/轮廓可辨；② 左上光源一致；③ 调色板闭合；④ 5 级明度层次；⑤ 脚点不漂；⑥ 动画节奏（蓄势/打击/收招）读得出；⑦ 循环无跳帧；⑧ 24 px 图标可读；⑨ 禁用态可辨；⑩ 过渡无硬边；⑪ 无“换皮怪”式同轮廓多物种（或已配特征配件）；⑫ 外部/AI 资产登记齐全。

### 6.8 工作量估算与排期（[估算]，误差 ±50%）

| 资产类 | 规格（默认） | 单件工时（首版） | 数量 | 小计（h） | 备注 |
|---|---|---|---|---|---|
| T0 物种 | 8 状态 ≈ 34 帧 × 3 向 + 图标 | 6–10 h（模板复用后 3–5 h） | 40 | 240–400 | 含 2 变体 |
| T1 物种 | 5 状态 ≈ 18 帧 × 3 向 + 图标 | 3–5 h | 80 | 240–400 | 复用 T0 模板 |
| T2 物种 | 共享模板 6–8 帧 + 换色 + 图标变体 | 0.5–1 h | 180 | 90–180 | 不新画轮廓 |
| 人形 base + 部件 | base 6 动画 + 10 类部件 ×（3–6 件） | 60–100 h | 1 套 | 60–100 | 配 16–30 个 ramp |
| 地形 | 26 生境 ×（4 基瓦 + 16 角块 + 8 装饰 + 2 过渡组） | ≈ 10–14 h/生境 | 26 | 260–360 | 角块可批量模板 |
| 建筑 | 10 类 ×（4 施工 + 1 完成 + 2 损坏）× 4 族 | 1.5–3 h/单价 | 280 | 420–840 | 四族共用结构、换顶/换色可减半 |
| 图标 | 32×32，一物一图 | 0.5–1 h/个 | ≈113 起（随注册表） | 60–110 | 含 5 道门检查 |
| 特效/粒子 | 4–8 帧/组 | 2–4 h/组 | 20–30 组 | 40–120 | 可外包 |
| 管线/脚本/CI | 导出、打包、检查、预览 | — | 1 次 | 60–100 | 一次性 |
| **合计** | | | | **≈ 1,470–2,610 h** | 2 名美术全职约 5–8 个月（按 40 h/周 × 80% 有效） |

排期建议（[建议]）：M1 管线+调色板+人形 base+20 个 T0 物种（验证帧预算/图集页数）→ M2 地形 26 生境 + 建筑 2 族 → M3 剩余 T0/T1 + 图标全量 + 特效 → M4 T2 批量（模板+换色）+ 高精度档评估。每阶段以 `art_report.html` 的 M 指标与截图回归为出口条件。

---

## 7. 数百种生物/地形/图标的素材清单组织

### 7.1 目录结构（[建议]）

```text
assets/
├─ art/
│  ├─ src/                                # 可编辑源（Git LFS）
│  │  ├─ palette/  master.png/.gpl/.ron, ramps/{skin,hair,cloth,fur,wood,stone,water,season}.ron
│  │  ├─ creatures/
│  │  │  ├─ base/     biped_s.aseprite, biped_m.aseprite, quadruped_s.aseprite, quadruped_m.aseprite,
│  │  │  │            avian.aseprite, serpent.aseprite, aquatic.aseprite, swarm.aseprite, giant.aseprite
│  │  │  ├─ parts/    head/ hair/ headwear/ back/ weapon/ carry/ feet/   (每件一个 .aseprite)
│  │  │  └─ species/  wolf.aseprite, deer.aseprite, dragon_ember.aseprite …
│  │  ├─ humans/      person.aseprite, clothing/…
│  │  ├─ tiles/       grass.aseprite, sand.aseprite, water.aseprite, corner_grass.aseprite …
│  │  ├─ deco/  bld/  fx/  ui/  icons/
│  ├─ data/                               # 手写注册表（非生成物）
│  │  ├─ species_art.ron, biome_art.ron, icon_registry.ron, anim_sets.ron, parts.ron
│  │  └─ events/  wolf.events.ron …       # 帧事件（或写进 species_art.ron）
│  ├─ build/                              # 中间导出（可重建，git 忽略或仅 CI 缓存）
│  │  ├─ sheets/<group>.png/.json
│  │  └─ parts/<id>_<ramp>.png
│  ├─ atlas/                              # 入包产物
│  │  ├─ atlas_entities.png/.ron, atlas_terrain.png/.ron, atlas_fx.png/.ron, atlas_ui.png/.ron
│  │  ├─ art_manifest.json, art.lock.json
│  ├─ licenses/  SOURCES.csv, LICENSES/<source_id>/*, THIRD_PARTY_NOTICES.txt(生成)
│  ├─ preview/   contact_*.png, anim_*.gif, shots/ (12 基准)
│  └─ CREDITS.csv                         # 生成：作者/许可/URL/修改
└─ art_tools/ → tools/art/                # 脚本（export.sh, pack_atlas, check_art, make_preview）
```

与 10 号草案的差异：草案把 `assets/art/src/*.aseprite` 与图集都放在 `assets/art/` 下；建议拆出 `data/`（手写元数据）、`build/`（可丢弃）、`atlas/`（入包），避免“源/生成物混放”导致手改 UV（10 §3.1 已要求 atlas.ron 为生成物）[建议]。

### 7.2 ID 与命名体系

- **统一 ID 规则**：全小写 ASCII、`[a-z0-9_]+`、无空格、无大写；物种/生境/图标/工具/建筑 id 与 `wb_data` 的注册表 id 完全一致（图标 id 由 `icon_<cat>_<id>` 派生，11 号 §4.5 已有）。
- **文件层命名**（正则，CI 校验）：
  - 源：`^(species|base|part|person|tile|corner|deco|bld|fx|ui|icon)_[a-z0-9_]+\.aseprite$`（分区目录可放宽前缀）。
  - 帧：`^[a-z0-9]+_[a-z0-9]+_[ens]_\d{2}$`（生物）；`^tile_[a-z0-9]+_(v\d{2}|corner_\d{2})$`；`^icon_[a-z]+_[a-z0-9_]+$`。
  - 变体：`_v\d{2}`、`_juv/_adult/_elder`、`_spring/_summer/_autumn/_winter`、`_d[012]`、`_elite/_boss`（互斥维度按固定顺序追加：`<id>_<anim>_<dir>_<frame>[_<variant>]` 仅用于帧名；文件名用 `<id>_<variant>.aseprite`）。
- **稳定 ID 原则**：物种改外观不改 id；删除 id 只能通过弃用表（`deprecated_ids`）；图标与物种 id 1:1；变体不新建物种 id。
- **变体键**（用于图集/清单索引）：`<id>@<anim>/<dir>/<variant>#<frame>`，如 `wolf@walk/e/base#03`、`house_human@done/d0/e#00`。

### 7.3 元数据 schema（建议写入 25 章）

**物种美术元数据 `species_art.ron`（示例）**：

```ron
// assets/art/data/species_art.ron（手写；与 wb_data/species.ron 的 id 对齐；CI 校验双向覆盖）
SpeciesArt(
  id: "wolf", tier: T0, rarity: Common,
  base: "quadruped_m",                       // 模板
  parts: ["fur_wolf", "eye_amber"],          // 可选部件/固有特征
  palette_ramps: ["fur_wolf", "eye_amber"],  // 允许换色的 ramp
  canvas: (16, 12), anchor: (8, 11),         // 来自模板；每 anim 可覆盖（如 rest）
  hit: [Rect(2, 3, 12, 8)],                  // 相对脚点、单位：格
  anims: {
    "idle":  Anim(tag: "idle",  frames: 4, loop: true,  events: []),
    "walk":  Anim(tag: "walk",  frames: 8, loop: true,  events: [(0, "footstep"), (4, "footstep")]),
    "run":   Anim(tag: "run",   frames: 8, loop: true,  events: [(0, "footstep"), (4, "footstep")]),
    "fight": Anim(tag: "fight", frames: 5, loop: false, events: [(2, "hit")]),
    "hurt":  Anim(tag: "hurt",  frames: 2, loop: false, events: [(0, "hurt")]),
    "dead":  Anim(tag: "dead",  frames: 3, loop: false, events: [(0, "death"), (2, "corpse")]),
  },
  variants: [
    Variant(kind: "juvenile", scale: 0.6, anim_suffix: "_juv"),
    Variant(kind: "elite", ramp_swap: [("fur_wolf", "fur_wolf_dark")], attach: ["back_spiked_collar"], fx: "aura_red"),
  ],
  icon: "icon_species_wolf",
  atlas: "atlas_entities",
  credits: [Credit(author: "in-house", license: "Proprietary", url: "", ai_assisted: false)],
)
```

**字段说明**（25 章表格可直接用）：

| 字段 | 类型 | 语义 | 约束 |
|---|---|---|---|
| `id` | string | 物种 id | 必须在 `wb_data` 物种表存在（CI 双向覆盖） |
| `tier` | enum T0/T1/T2/T3 | 资产分级（§7.6） | 决定帧数/变体预算 |
| `rarity` | enum Common/Uncommon/Rare/Legendary/Mythic | 稀有度 | 只影响外观变体与图鉴展示，不影响基础帧 |
| `base` / `parts` | string[] | 体型模板与身体固有部件 | 模板必须存在 |
| `palette_ramps` | string[] | 可换色色系 | 必须在 palette 注册表 |
| `canvas` / `anchor` | (u16,u16) / (u16,u16) | 默认画布与脚点 | 与模板一致；每 anim 可覆盖 |
| `hit` | Rect[] | 拾取/命中矩形（相对脚点、格） | 巨兽分段；翼尖不命中 |
| `anims` | map<string, Anim> | 状态 → tag/帧数/循环/事件 | 必备集合见 M-10 |
| `variants[]` | Variant[] | 成长/精英/群系等稀疏变体 | 未声明不得运行时生成 |
| `icon` | string | 物种图标 id | 必须在 icon 注册表与图标图集存在 |
| `atlas` | string | 所属图集 | 实体/地形/UI 分页 |

**其他三张注册表**（简述）：
- `biome_art.ron`：`biome_id → {tileset: "tiles_<biome>", base_variants: 4, corner_set: "corner_<biome>"(16), deco: ["deco_grass_*"], water_edge: "corner_water_to_<biome>", seasons: [spring,summer,autumn,winter](bool) }`；与 03 号生境表 id 一致。
- `icon_registry.ron`：`icon_id → {category: tool|spawn|power|layer|panel|speed|nav|species|biome, source: "icons/src/icon_….aseprite", states: [normal, hover, active, disabled, selected] }`；由 `toolbar.ron`、`species.ron`、`biomes.ron` 并集派生校验（11 号已有 `toolbar.ron` 前例）。
- `anim_sets.ron`：`AnimSet(id, tags: [...], fps_hint, events)`，供跨物种复用（如 `biped`、`quadruped`、`giant`）。

### 7.4 变体 / 成长阶段 / 稀有度 / 季节 / 群系矩阵

| 维度 | 取值 | 适用对象 | 存储策略 | 命名 |
|---|---|---|---|---|
| 表型（色系） | 8–12 ramp × 5 阶 | 人、家畜、部分野兽 | ramp 文件（共享） | `ramp_<family>_<name>` |
| 成长阶段 | juv / adult / elder（动物 juv 仅当可繁殖/可驯养） | 树、作物、可成长动物、神话幼体 | juv 共用帧 + 0.6 缩放或 2–4 专用帧 | `_juv/_adult/_elder` |
| 稀有度 | common / elite / boss（Mythic 用独立物种 id） | 所有物种 | elite=ramp+1 配件；boss=+fx（不新增帧） | `_elite/_boss` |
| 季节 | spring / summer / autumn / winter | 仅阔叶树、草、农田、地表色调（着色器） | 树冠 ramp ×4；其余靠 10 §5.5 季节色偏 | `_spring` … |
| 群系 | 雪地/沙漠/沼泽/火山等适应型 | 少数广布物种（狼、鹿、人） | 仅 1–2 个 ramp 替换；稀疏声明 | `_snow/_desert/…` |
| 建筑阶段/损坏 | 4 施工 + 1 完成 + 2 损坏 | 所有建筑 | 独立帧/叠加层 | `_base/_frame/_shell/_roof/_done`、`_d0/_d1/_d2` |
| 随机个体差 | 2–3 个叠加层 | 人形、常见动物 | `hash(id)` 选层 | `layer_<slot>_<nn>` |

**规则**：只把“乘法中玩家真的会看到”的组合落地；稀疏声明（`variants` 列表）而非全笛卡尔积；**同一物种不同变体的二值轮廓可相同，但单帧 RGBA 哈希必须唯一**（防“完全一样的两个图标/帧”混入）；T2 物种变体 ≤2，T0 ≤6 [建议]。

### 7.5 注册表驱动与 CI 校验（把“漏图”变成构建失败）

| 检查 | 内容 | 失败等级 |
|---|---|---|
| 双向覆盖 | `wb_data` 物种/生境/工具注册表 ↔ `species_art/biome_art/icon_registry` ↔ 图集帧名 三向覆盖 | 阻断 |
| 孤儿检测 | 图集/源目录里有而注册表没有的帧（允许白名单：旧版保留 `_deprecated` 目录） | 阻断 |
| 引用完整 | `base`/`parts`/`palette_ramps`/`icon`/`atlas` 全部存在 | 阻断 |
| 名字正则 | §7.2 正则 | 阻断 |
| 帧数/事件 | §4.9 的 `tag_whitelist_and_coverage`、`event_frames_exist` | 阻断 |
| 指标 | M-01～M-24、M-27 | 阻断（M-04/05/24 报警告 + 人工） |
| 许可 | 外部资产 `source_id` 存在且许可 ∈ 白名单；`CREDITS.csv` 含全部 `attribution_text` | 阻断 |
| 锁 | `art.lock.json` 与当前产物一致；源文件 `source_hash` 匹配 | 阻断（需 `make art-accept` 显式更新） |
| 规模预算 | 每图集页数、内存 ≤ 档位；每物种帧数 ≤ tier 上限 | 警告/阻断 |

### 7.6 内容量目标与分级预算

| 级别 | 定义 | 物种数（目标） | 每物种帧数（3 向） | 变体 | 帧数小计（[估算]） | 图集占用（[估算]） |
|---|---|---|---|---|---|---|
| T0 | 核心可交互/可驯养/常见 | 40 | 约 34（idle 4+walk 8+run 8+fight 5+hurt 2+dead 3+gather 2+eat 2） | ≤6 | 1,360 | 16×24 帧 ≈ 0.52 M px；含变体 ≈ 1.6 M px |
| T1 | 常见野生动物/文明变体 | 80 | 约 18（idle 4+walk 6+fight 4+hurt 2+dead 2） | ≤2 | 1,440 | 16×12 帧 ≈ 0.28 M px；含变体 ≈ 0.6 M px |
| T2 | 稀有/区域/图鉴种 | 180 | 约 7（idle 2+walk 4+dead 1，共享模板 + 换色） | ≤2 | 1,260 | 共享帧 + ramp 替换；≈ 0.4 M px |
| T3 | 仅数据/事件/图鉴文本 | 任意 | 0（共用 T2 模板） | — | — | 仅图标 |
| 合计 | | 300 | | | **≈ 4,060 帧** | ≈ 2.6 M px ≈ **1.5–2.5 页 2048²**（含打包损耗） |

> 对比 10 号现状“40 物种 + 每物种 6 帧步态”，扩到 300 种如果都按 T0 画（34 帧 × 3 向）将是 ≈ 30,600 帧、需 20+ 页 2048²，不可行；**分级**是唯一可行解（AT-27）。图标方面：按 04 的 40 物种 + 03 的 26 生境 + 11 号的 51 个已有 `icon_*` 计约 113 个起，每新增物种/生境/工具自动 +1（AT-16）[归纳]。

---

## 8. 对蓝图的修改建议清单（AT-xx）与开放问题

> 编号说明：AT 条目是“外部来源/管线视角”的建议，与基线调研的 ART 条目互补；凡与 ART 主题重合处已在“对应”列注明，合并时取并集即可。

| 编号 | 对象 | 建议 | 理由/证据 |
|---|---|---|---|
| **AT-01** | 10 §7.8 / 25 | 把 §2.2.3 的 `aseprite -b` 命令模板、`ASEPRITE_BIN` 环境变量、最低版本（≥1.3.7，建议 1.3.18.x）与“缺失即失败”写进蓝图；封装 `tools/art/export.sh` | EULA 不可再分发二进制 [S04]；PixelLab 扩展要求 ≥1.3.7 [S47]；最新 v1.3.18.7 [S06] |
| **AT-02** | 01 / 10 / 11 / 25 | 新增 `assets/art/licenses/SOURCES.csv` + `assets/art/CREDITS.csv`；CI 校验外部资产 100% 登记；发版生成 `THIRD_PARTY_NOTICES.txt` 与游戏内 Credits 屏 | OGA 署名格式 [S54]；LPC README 要求 Credits 可发现 [S62]；11 号 `icons.lock.json` 先例 [草案 11 §5.4] |
| **AT-03** | 01 / 25 | 明示外部素材白名单：**CC0、OGA-BY 3.0/4.0、CC-BY 4.0（无 3.0 反 DRM 问题）**；CC-BY-SA/GPL 素材默认禁止（仅独立 mod 包或主进程批准）；CC-BY-NC 禁止 | OGA FAQ App Store 冲突提示 [S54]；LPC README 的 DRM 提醒 [S62]；[S58–S60] |
| **AT-04** | 01 / 10 / 11 / 25 | 写入商业游戏素材禁止清单（WorldBox、Sea of Stars、Stardew Valley、Octopath、Eastward、Hades、Kingdom、RimWorld 等）与“只参考公开规格/原则”；外包 brief 明令不得参考具体商业角色；禁止作为 AI init image/prompt | 版权 + 商标 + 平台风险；PixelLab ToS 3.3 用户全责 [S47] |
| **AT-05** | 25 | 源/构建/产物三分层：`src/`（LFS 入库）、`data/`（手写元数据）、`build/`（可丢弃）、`atlas/`（入包 + manifest + lock）；`make art` 一键重建 | 10 §3.1“生成物勿手改”的延伸 [草案 10 §3.1] |
| **AT-06** | 10 §7.4 | 调色板自建为主（修复 P22/P60 重复）；Lospec 只作参考；若采用只选正文写明 CC0 的（如 Paleto）并登记；禁用其示例画 | Lospec 无统一许可字段 [S41–S46] |
| **AT-07** | 10 §7.4 | 色系 = 5–9 阶 hue-shift ramp（相邻 +6–10°、总 ≤20°；饱和峰值居中；亮度单调）；量化门槛见 M-01/M-04/M-05；禁止大面积纯黑纯白 | Slynyrd 9 阶/20° 实测参数 [S72]；WCAG [S77][S78] |
| **AT-08** | 10 §3.3 | 默认帧率改为 10 fps（100 ms）基准；idle 4–6 fps；walk 8–12 fps；attack/death 用可变帧时长；显示层按累计毫秒取帧；注明 12 fps 的 83 ms 近似问题 | Aseprite 帧时长 ms [S13]；Tiny Swords 10 fps/100 ms [S63]；Pixel Adventure 20 fps [S64] |
| **AT-09** | 10 §3.3 | 补全状态表：hit/stun 2 帧、swim/fly 4–6、death 3 帧、attack 5 帧（含 `hit` 事件）；每状态写 `events`；dead 淡出时长（60 tick）与方式（整数抖动/线性）写明 | 基线调研 ART-09；Slynyrd 步态关键帧 [S70] |
| **AT-10** | 10 §7.8 / 25 | Aseprite 源规范：图层 `L1_body…L5_contour` + `PIVOT`/slice pivot 二选一（推荐 slice pivot）；tag = AnimState 枚举；帧时长逐帧设；tag 顺序固定；纸娃娃组路径 `head/hat` 等 | Aseprite layers/tags/slices/tilemap 文档 [S02][S07–S10] |
| **AT-11** | 10 §3.1/§7.8 | 删除“裁剪到内容 + 统一 anchor”的组合；改为固定画布（不裁或 `--trim-by-grid`）；anchor 只来自 slice pivot；打包器禁旋转；`rotated=false`；元数据结构采用 §4.8 | `--trim` 会写 `spriteSourceSize/sourceSize` [S02][S14]；slice pivot [S09] |
| **AT-12** | 10 §7.8 | 自研 `tools/pack_atlas`（Rust，MaxRects/Skyline，gutter≥2，POT，输出 RON + 版本 + source_hash）；Free Texture Packer 仅原型；TexturePacker 仅在需要多边形/pivot 可视化时购买（$49.99/人，试用产出禁发布） | 工具对比 §2.6；[S34][S36][S38] |
| **AT-13** | 10 §3.2 vs §7.9 | 删除 `Instance.flip` 的 bit1（与 §7.9 第 9 条“禁止垂直翻转”冲突），只留水平翻转；非对称叠层（武器/背包）单独翻转策略 | 草案 10 §3.2/§7.9 自相矛盾；RimWorld/Slynyrd 镜像做法 [S71] |
| **AT-14** | 11 §4.2/§6.3 | 图标加三道量化门：非文字对比 ≥3:1、文字 ≥4.5:1、色盲模拟可分；状态（normal/hover/active/disabled/selected）不改轮廓；每图标 ≤16 色 | WCAG 1.4.11/1.4.3 [S77][S78]；11 号原有五道门保留 |
| **AT-15** | 11 §5.1 | 图标源改用 32×32 像素源（.aseprite/PNG），不再用 SVG 烘焙；若保留 SVG，必须 nearest + 关抗锯齿 + 限 5 色阶 + 禁渐变/滤镜 | baseline GAP-14“两套美术语言”；usvg 抗锯齿未证 [待验证] |
| **AT-16** | 11 §4.5/§9 | 图标数量与清单改为由 `toolbar.ron`/`species.ron`/`biomes.ron` 注册表并集派生（删除写死的 ≥30/≥18）；CI：覆盖 100%、孤儿 0、RGBA/轮廓/24 px 唯一、边缘透明 | 基线调研 ART-28；11 号 §4.5 [草案 11] |
| **AT-17** | 10 §7.9 #11 / 03 | 删除“任意两生境 4 个过渡帧”；改为 dual-grid 角块：每生境 16 帧（4-bit 掩码 0–15，对齐 Tiled Corner Set）；水/崖/路可另用 16 张或 47-blob | Tiled Terrain Sets 16/16/256/47-blob [S25]；基线 ART-11 |
| **AT-18** | 10 §9.2/§9.3 / 13 §7 | 纹理预算收敛为一张表：low ≤16 MiB、medium ≤64 MiB、high ≤128 MiB（或 high 实体 2 页 + 地形 2048²）；每档列页数上限；与 ART-04 一致 | 4096² RGBA8=64 MiB 与“总 64 MiB”冲突 [推断] + 基线 ART-04 |
| **AT-19** | 25（新增） | 新增 `species_art/biome_art/icon_registry/anim_sets/parts` 五张 RON 与字段表（§7.3 示例）；`species.ron` 的 `art` 字段引用 `species_art.id` | 10 §3.3“映射是数据”；基线调研的 `art` 字段建议 |
| **AT-20** | 25 / 04 / 05 | 变体只做稀疏声明：成长（juv/adult/elder）、稀有度（elite ramp+配件；boss +fx）、季节（仅植被 4 套）、群系（1–2 ramp）；T2 ≤2、T0 ≤6；未声明不得运行时生成 | §7.4；控制图集页数 |
| **AT-21** | 25 / 10 §7.3 | 纸娃娃部件表 `parts.ron`（slot/base/priority/z/canvas/anchor/frames/palette_ramps/credits）；高频组合离线烘、低频运行期叠；T0 模板 9 种体型 | LPC 10 类部件与 zPos/priority 数据模型 [S62]；PixelDoll [S49] |
| **AT-22** | 10 §7.2 / 25 | 换色规范：制作期 Aseprite `--palette` 精确换色；运行期仅用 1D LUT/通道遮罩；色系 5 阶 ramp；描边/高光不换色；成品预烘进图集 | Aseprite `--palette` [S02]；LPC 1 源 N 色（±1 容差、1–32 色）[S62] |
| **AT-23** | 25 | 定义 `make art` 流水线与产物清单（atlas、manifest、lock、CREDITS、contact sheet、GIF、art_report.html）；失败即阻断；禁止手改生成物 | §6.1/§6.7 [建议] |
| **AT-24** | 10 §10.1 | 截图回归缩放点避开 LOD 滞回边界（4/16 → 建议 3.5/14/48 px/格），并固定画质档与粒子关闭；更新基线须 `make art-accept` 显式提交 diff | 10 §10.1 与 §4 滞回 4.0/3.2、16.0/12.8 冲突；基线 ART-24 |
| **AT-25** | 25 | 版本：`art-vX.Y` tag；`atlas.ron.version` + `source_hash`；`art.lock.json`；二进制入 Git LFS（.gitattributes）；变更须显式更新基线 | Git LFS 上限 [S79]；11 号 lock 先例 |
| **AT-26** | 10 §7.7 / 11 §4.5 | 统一命名正则（§7.2）；帧名 `w` 不落盘；变体/季节/损坏/成长后缀固定；图标 `icon_<category>_<id>` 与注册表 id 一致；CI 正则校验 | 10 §7.7 与 11 §4.5 命名风格不一 [草案 10/11] |
| **AT-27** | 25 / 04 / 05 | 引入 T0–T3 资产分级与帧数预算（§7.6）；T0 ≤40 种、T1 ≤80、T2 余量；每级帧数上限写入 schema 校验 | 300 种 × 34 帧不可行 [估算]；内容量目标见基线 §1.7 |
| **AT-28** | 25 附录 / 01 | AI 使用政策：仅草稿/变体/背景；入仓前限色/重描边/调锚点/重绘关键帧；`ai_assisted` 字段 + 工具/日期/prompt 摘要/人工修改说明；T0 关键轮廓 AI 占比 0%；总 AI 直接像素 ≤30%；按 Steam/itch 要求披露；禁止他人 IP | 美国版权局报告 [S50]；Steam 内容调查 [S51]；PixelLab/Retro ToS 与价格 [S47][S48] |
| **AT-29** | 01 / 25 | 许可台账与快照：`assets/art/licenses/SOURCES.csv` 字段模板（§3.5）；`LICENSES/<source_id>/` 存原文；季度复核；发版生成 `THIRD_PARTY_NOTICES.txt`；Credits 屏自动化测试 | §3.5；OGA/LPC 署名要求 [S54][S62] |
| **AT-30** | 25 / 10 §7.3 | 建筑/大型资产补 `hp_bar`、`door/light` 等 slice 锚点；`lights` 由 slice 导出，校验 10 §5.3 的窗灯位与耐久阈值 75/36 对齐 | Aseprite slices + pivot [S09]；10 §5.3/§7.9 #15/#17 |
| **AT-31** | 25 / 11 | 增加“预览与评审”章节：contact sheet（1×/2×/4×/24 px/三底色）、GIF 预览、色盲模拟、12 项评审清单、签字门 | §6.7（[建议]） |
| **AT-32** | 25 / 01 / 11 | 把“美术外包合同要点”写入 25 附录：独占/转让、源文件（.aseprite+slices+tags+调色板）交付、禁复用/转售、AI 声明、验收以 M 指标为准、付款节点 | 降低权属与交付风险（[建议]） |

**开放问题（待主进程/用户裁决）**：

| 编号 | 问题 | 选项/倾向 |
|---|---|---|
| Q-AT-01 | CC-BY-SA / GPL 素材是否完全禁止？ | 倾向：主线禁；独立 mod 包例外；需主进程确认（影响 LPC 等大库能否直接采购） |
| Q-AT-02 | AI 像素素材的入仓比例与披露口径？ | 倾向：≤30% 直接像素、T0 关键轮廓 0%、逐帧登记、发行时按平台申报（Steam 调查表 + itch 元数据） |
| Q-AT-03 | 是否做 2× 高精度素材档（32 px/格）？ | 倾向：不默认；做成可替换 `*_hd` 源，仅在原型验证收益后决定 |
| Q-AT-04 | high 档纹理预算 64 还是 128 MiB？图集打包自研还是买 TexturePacker？ | 倾向：high 128 MiB（含法线/UI）或 high 实体 2 页；packer 自研，TexturePacker 仅在需要多边形/pivot 可视化时按人头买 |
| Q-AT-05 | 外包合同模板与源文件交付标准？ | 倾向：AT-32；`.aseprite` + slices + tags + palette ramp + 分层 PNG 必须交付 |
| Q-AT-06 | 图标源用像素源还是继续 SVG？ | 倾向：像素源（与 10 号统一）；SVG 仅作概念稿 |
| Q-AT-07 | Tiled/LDtk 是否进工具链？ | 倾向：只作规格参考与“演示房间/教程关”可选工具；LDtk（MIT）优于 Tiled（GPL） |
| Q-AT-08 | 主调色板自建还是基于 CC0 调色板改造？ | 倾向：自建（64 色，修复重复），参考 Lospec/Endesga 的色带方法而非直接采用未标许可的盘 |
| Q-AT-09 | 角色朝向 3+镜像是否足够？是否需要俯视 8 向？ | 倾向：3+镜像（e/n/s）；仅巨兽/坐骑在原型期评估 nw/ne |
| Q-AT-10 | 是否把 AI 工具（PixelLab/Retro Diffusion）列为“官方推荐采购”？ | 倾向：列为可选辅助，不进入构建依赖；不把 API key 写进仓库 |

---

## 9. 结语与来源

- **对三条蓝图的净增量**：10 号得到“可直接复制的 Aseprite CLI/元数据/打包规则 + 帧率与状态表 + 纹理预算表”；11 号得到“图标量化门（对比度/色盲/状态）+ 注册表驱动 + 像素源替代 SVG”；25 号得到“目录树 + 五张注册表 schema + T0–T3 分级预算 + `make art` 管线 + M-01…M-28 验收表 + 许可/AI 合规条款”。
- **最重要的三条判断**：① 工具链的许可风险主要来自“分发工具”与“外部素材”，而不是“用工具做的作品”——Aseprite 付费即可、产出归作者 [S03][S04]；② 免费素材的许可必须逐包读正文，CC0/OGA-BY 优先，CC-BY-SA/GPL 默认不进主线 [S54][S62][S63–S68]；③ 画质差距主要靠“统一调色板/光照 + 内容与变体密度 + 可测的验收”，不靠提高单格像素数 [S72][S75][S50]。
- 全部来源编号、URL、抓取日期与原文要点见 `web_refs/ext-art/SOURCES.md`；原文快照在 `web_refs/ext-art/raw/`，文本抽取在 `web_refs/ext-art/txt/`（脚本 `web_refs/ext-art/_scripts/html2txt.py`、`ddg.py`）。

