# 扩展调研：可采用的合法像素美术素材包、字体、工具与调色板

> **性质**：外部联网调研（只写本文件、`-SUMMARY.md` 与 `web_refs/ext-artpacks/SOURCES.md`，并在 `INBOX.md` 追加 1 条发现）。**访问日期**：2026-12-17。**方法**：`curl -L -x http://127.0.0.1:7892` 直取 Kenney / OpenGameArt / itch.io / GitHub / Lospec 官方页面与 API，逐包读取 `License(s)` 字段、页面元数据或正文 License 段；来源台账见 `[APK-Sxx]`（`web_refs/ext-artpacks/SOURCES.md`）。**与既有文档分工**：`[X-AT]`（`ext-research-art-tools-assets.md`）已核 Aseprite/Pixelorama/LibreSprite/TexturePacker/TexturePacker CLI/free-tex-packer、PixelLab/Retro Diffusion、Lospec 许可风险与 AT-01…32；`[ART-B]`（`art-baseline-research.md`）已管 WorldBox 实测与 ART-01…36；`[R-PIPE]`（`ART_CONTENT_PIPELINE_PLAN.md`）给出 16 px/格、640×360、64 色板 P01–P64（P60=`#ff3b30`）、T0–T3、581 帧过渡、Fusion Pixel 与白名单。**本文只补它们没有的东西**：一份经过许可排雷、逐包可查的候选素材/字体/工具/调色板清单，以及直接可执行的“下载—改色—入库—署名—验收”建议。
> **证据标记**：`[官方]` 页面/仓库/API 原文；`[元数据]` itch “Asset license” 字段；`[作者陈述]` 作者在评论区/描述中的非正式表态；`[推断]`；`[待验证]`；`[前次]` 指 `[X-AT]` 已核、本次未重复抓取。

---

## 0. 结论速览与白/黑名单

### 0.1 十条结论

1. **CC0 的可用面比预期大，但“能直接变成本作成品”的包几乎为零**。Kenney（20 个像素包，全部 CC0）[APK-S02、S10–S30]、0x72 DungeonTileset II（CC0，v1.7 含 autotiles）[APK-S74]、Pixel Frog 的 Pixel Adventure 1/2、Treasure Hunters、Kings and Pigs（CC0）[APK-S75–S78]、Ninja Adventure（CC0，16×16）[APK-S80]、Buch Colony sim assets 与 Extended（CC0，16×16 地形+建筑三色变体+DB32 重着色）[APK-S51/S52]、ArMM1998 Zelda-like（CC0，16×16 + 角色剑动画）[APK-S53]、Jetrel 16×16 RPG items（CC0）[APK-S55]、Blarumyrran Dragons（CC0）[APK-S49]、ansimuz 的 Tiny RPG 系列与 SunnyLand（CC0）[APK-S72/S88–S92] 都是“可商用、可改、零署名”的一手来源。**但它们多为侧视/roguelike 风格、尺寸 16×16 或 18×18、每包几十到 1,700 件的小件**，与蓝图需要的“俯视 16 px/格 + 16×24 人物 + 64×48 神话 + 五轴对称模板 + P01–P64 64 色”仍有风格与规格距离。
2. **最大许可陷阱不是“免费”，而是 CC-BY 3.0-only**。现行白名单是 CC0 / OGA-BY 3.0+ / CC-BY 4.0；而 Game-icons.net（CC-BY 3.0）[APK-S06]、Toen's Medieval Strategy（CC-BY 3.0，308 件 16×16 中世纪策略图，最接近“上帝模拟”题材）[APK-S57]、Ravenmore 图标（CC-BY 3.0）[APK-S61]、700+ RPG Icons（Lorc/Slipyx，CC-BY 3.0）[APK-S60]、Various inventory 24 px（CC-BY 3.0/SA）[APK-S62]、Deer Rework（CC-BY 3.0）[APK-S132] 都**只有 CC-BY 3.0**，带“反技术措施（anti-DRM）”条款，因此**按现行白名单全部在盘外**。要么主进程裁决扩大白名单（接受 CC-BY 3.0 并人工逐条注明“DRM clause waived”），要么这些只能作风格参考（APK-01、APK-15）。
3. **多许可包要“挑白名单里的那一项”，而不是整包判死**。OGA 上大量条目同时列出 2–7 个许可：Tiny 16: Basic 列 CC-BY 4.0/CC-BY 3.0/OGA-BY 3.0（选 CC-BY 4.0 或 OGA-BY 3.0）[APK-S31]；Fox/Wolf、King Cobra、Bat、Centaur 同时有 CC-BY 4.0 与 OGA-BY 3.0/4.0[APK-S39/S40/S42/S43]；Monsters of Nature 甚至含 CC0[APK-S45]；**wulax 的 `[LPC] Medieval fantasy character sprites` 也列 OGA-BY 3.0**[APK-S70]——说明“LPC 一律禁”是错的：LPC Base Assets 只有 CC-BY-SA 3.0 + GPL 3.0 才是禁例[APK-S05]，个别 LPC 衍生包可按 OGA-BY 3.0 采用。`SOURCES.csv` 必须新增 `license_options[]` 与 `license_chosen`，并记录选择理由。
4. **itch 免费包是六种条款混在一起，文档里的六包对照依然成立**：Tiny Swords 免费包“可商用、可改、不要求署名，但禁再分发/转售/重打包”，且页面仍提供 `TS_old version_CC0 Licensed` 文件；其网格 64×64、10 fps/100 ms，不能当 16 px 管线底板[APK-S79]。Sprout Lands 与 Sprout Lands UI 免费版仅非商用、付 ≥$3.99 才商用、禁再分发、要求署名[APK-S81/S82]；Mystic Woods 免费版仅非商用、付费可商用、禁再分发[APK-S83]。LimeZu 的 Serene Village revamped 元数据是 **CC-BY 4.0**（可商用、须署名）[APK-S84]，而 Modern Interiors/Exteriors 是自定义“付费可商用、禁再分发、须署名”[APK-S85/S86]。Cainos Top Down Basic 自定义“可商用可改、无需署名、禁再分发/转售”[APK-S87]。Anokolisa 页面根本没有 License 段，只有作者评论“free license for commercial use”[APK-S94/S95] → 灰名单。
5. **CraftPix 要分“站内 Freebie 自定义许可”与“OGA 上的 OGA-BY 3.0 上传”两条线**：站内 Freebie 允许商用/修改且**无需署名**，但禁止再分发源文件与改版、禁止导出给终端用户[APK-S07]；他们在 OGA 的 `Game Icons Fantasy things` 明确以 OGA-BY 3.0 发布[APK-S71]。若采用 CraftPix 素材，优先走 OGA-BY 3.0 上传（付署名换白名单合规）；站内 Freebie 属“自定义许可”，需主进程批准并留快照。
6. **字体：Fusion Pixel 仍是唯一首选，数据比原计划更硬**。最新 release `2026.11.10`：12px 比例模式 **38,213 字符**，CJK Unified Ideographs **19,546/20,992（93.11%）**，Hangul 11,172/11,172（100%），平假名/片假名 100%，CJK 标点 64/64；8/10/12 px 各有等宽/比例、latin/zh-Hans/zh-Hant/zh-HK/zh-TW/ja/ko 版本；OFL-1.1 + 构建程序 MIT[APK-S102–S104]。注意 **12px 比例 TTF 整包 zip 48.88 MiB**（含多语言/多格式），不可整包入仓；应只取 `zh_hans` 单 TTF 或按需抽取并记录 sha256。
7. **Ark Pixel 不能当等位“备选”**。最新 `2026.11.10` 的 12px 比例只有 **26,181 字符、CJK 18,715/20,992（89.15%）**，其 README 自述“仍缺大量字符，10/12px 请考虑 Fusion Pixel”，并宣布 **16px 已废弃**（最后含 16px 版本 2026.09.01）[APK-S105–S107]。原蓝图 §1.5 的“备选”应降级为“仅缺字回退、不排入 v1 主栈”；16px 回退改看 Unifont（许可/路径 [待验证]）。
8. **Zpix 确认不可用**：商用单产品 **USD $1000 / RMB 7000**，个人/教育免费，且**所有授权版本均禁止修改、转换、拆分**；12px、22,237 字符[APK-S109]。Cubic 11 是 OFL-1.1、繁体取向（常用國字 4,808、Big5 第一字面 5,401、GB2312 L1、通用规范汉字表一级），保留名 “Cubic / 俐方體”，禁止单独出售字体文件[APK-S108]——可作 zh-Hant 回退，不宜作简体主字体。DotGothic16 是 OFL-1.1 的日文 16px 像素字体[APK-S110]，可作 ja 回退。
9. **Lospec 的 10 个常见调色板页面/API 全部没有 license 字段**（JSON 只有 `name/author/colors`）[APK-S121–S127]，因此 Endesga 32、Sweetie 16、PICO-8、DB16/DB32、AAP-64、Resurrect 64、Nyx8、Vinik24 均**不能按“CC0”直接锁定**；Resurrect 64 页面作者/评论仅称“AI 不 AI，只要你画的是原创就行”，不是许可授权。结论：维持 `[R-PIPE]` D-ART-02/AT-06——**默认用自建 P01–P64**，Lospec 调色板只作配色参考并致谢；若采用某盘，必须取作者正文明确写 CC0 或书面许可（前次记录的 Paleto 本次 404 未能复验[APK-S128]）。
10. **“材料库”与“管线验证素材”要分开**。`[R-PIPE]` 的 T0 40 种/300 种 ≈4,060 帧、581 帧地形过渡必须原创（模板+换色+部件）；外部包的正确定位是：① M0–M1 管线占位与验收测试语料（ART-T01/T02/T07/T19/T23 的“已知真值”样本）；② 非 T0 的参考/构图/动画节奏/配色标本；③ 少量 CC-BY/OGA-BY 包在“调色板映射 + 重描边 + 改轮廓 + 记录修改”后可局部采用（如 UI 羊皮纸、16×16 物品图标、地形角块灵感）。**不得整包 bulk import 进图集**（Kenney Roguelike/RPG 1,700 件、496 icons、1,500 slimes 会瞬间击穿预算与 M-06 轮廓唯一性）。

### 0.2 白 / 灰 / 黑名单（许可分级，直接写入 25 章与 `SOURCES.csv` 校验）

| 级别 | 许可/条款形态 | 处置 | 代表来源（本次核验） |
|---|---|---|---|
| A 白名单·首选 | **CC0 1.0** | 可商用、可改、无需署名；仍须登记 `source_id` + 快照 | Kenney 全系、0x72、Pixel Adventure 1/2、Treasure Hunters、Kings and Pigs、Ninja Adventure、Buch Colony sim、ArMM1998 Zelda-like、Jetrel items、1,500 Slimes（OGA-BY 4.0 为 B）、Dragons、Tiny Characters、Skeletons Rework、SunnyLand/Tiny RPG/GothicVania/Mountain Dusk、finalbossblues OpenRTP |
| B 白名单·须署名 | **OGA-BY 3.0 / OGA-BY 4.0**（已豁免 anti-DRM，允许 DRM 平台） | 可商用、可改；**必须按原文署名**并保留许可链接 | Tiny 16 Basic（OGA-BY 3.0 选项）、Tiny 16 Expanded、Redshrike enemies、Cabbit 24×32、Fox/Wolf、King Cobra、Bat、Centaur、wulax LPC（OGA-BY 选项）、1,500 Slimes（OGA-BY 4.0）、CraftPix 的 OGA 上传 |
| C 白名单·须署名+注明修改 | **CC-BY 4.0** | 可商用、可改；必须署名 + 注明“已修改” + 许可链接；无 anti-DRM | DawnLike、Zoria、Sharm Forest/Snowy、Kyrise 图标、Pixel Parchment UI、RPGui HUD、Tiny Adventure、Chibi Builder v3、8 Color Full Game、tapatilorenzo LPC animals、Pixel Dinosaurs、64×64 Creatures、Spell animations、LimeZu Serene Village revamped（元数据） |
| D 盘外·需裁决 | **CC-BY 3.0-only**、CC-BY 3.0 选项（未选 4.0/OGA） | 默认**禁入主线**；如主进程扩白名单，需逐条记录“CC-BY 3.0 + DRM 条款处理方式” | Game-icons.net、Toen's Medieval Strategy、Ravenmore、700+ RPG Icons、Various inventory 24px、Deer Rework、Beastlands 若选 3.0 |
| E 条件·自定义许可 | itch/CraftPix/作者自定义：可商用可改但**禁再分发源文件**，或须付费/署名 | **不入白名单**；仅当主进程按 `approved_by` 逐包批准、留快照与原文引用、并在 `license_chosen` 标 `custom:<id>` | Tiny Swords 免费包、LimeZu Modern Interiors/Exteriors、Cainos Top Down Basic、CraftPix Freebie、finalbossblues Wolf Pack、Anokolisa、Penzilla（付费） |
| F 禁·非商用/自由共享 | CC-BY-NC、Sprout Lands/Mystic Woods 免费版、无正式 License 的免费包 | **禁止入库**；需要则走付费商业档并重新核条款 | Sprout Lands 免费版、Sprout Lands UI 免费版、Mystic Woods 免费版、Anokolisa（无 License 段） |
| G 禁·同许可传染/平台冲突 | CC-BY-SA 3.0/4.0、GPL 2.0/3.0、GFDL；商业游戏素材；未授权字体 | **严禁主线**；仅独立 mod 包且主进程批准；商业游戏素材连下载/描摹/喂 AI 都禁止；Zpix 禁用 | LPC Base Assets、Roguelike Monsters、Golden UI、Kraken、32×32 fantasy tileset、Shattered Pixel Dungeon（GPL-3.0）、WorldBox/星之海/星露谷等 |
| H AI 直接成品 | 生成式 AI 输出 | 按 `[R-PIPE]` §6.6：仅草稿；T0 关键轮廓 AI 直接像素 0%；全项目 AI 直接像素 ≤30%；逐帧登记、保留人类修改证据链 | PixelLab / Retro Diffusion / Scenario（未核许可） |

### 0.3 候选规模

本报告共登记 **82 条素材包/资产条目**（地形 `TER-01…32`、角色/生物 `CRE-01…28`、建筑/物品/UI/特效 `BIU-01…22`），外加 **10 条字体（FNT）**、**16 条工具（TOL）**、**10 条调色板（PAL）**与 **10 条禁例/风险（BAN）**。其中：CC0 可直接入库或作占位语料 **41 条**（TER 23 / CRE 10 / BIU 8）；OGA-BY/CC-BY 4.0 须署名可改造 **25 条**（TER 7 / CRE 14 / BIU 4）；盘外 CC-BY 3.0 **5 条**（TER 1 / BIU 4）；自定义/非商用/灰名单 **11 条**（TER 1 / CRE 4 / BIU 6）。所有“✅”条目均于 2026-12-17 抓到页面原文并由许可字段直接判定；未取到正文的只有 Scenario、Unifont、Silver 与 Paleto（标 `○`）。

---

## 1. 地形 tileset 候选（TER，16×16 为主）

> 选型口径：`[R-PIPE]` §4.1 需要 26 生境 ×（≥4 基瓦变体）+ 26×16=416 角块 + 3×47=141 blob + 24 高频过渡 = 581 帧，单帧 ≤8 色、非透明率 55%–85%、色簇 3–7。外部包**没有任何一个**按 dual-grid/blob 组织；它们的价值是：① 评估 16×16 基瓦细节密度与跟格手法；② 可作角块/基瓦的“改色改造素材”；③ 为 `gen_tiles` 提供对照样本。凡采用必须做 P01–P64 映射与 1 px `#2a1a12` 重描边。

| ID | 名称 / 作者 | 许可（已核） | 尺寸 / 体量 | 俯视？/ 风格 | 署名 | 商用 | 改 | 结论 |
|---|---|---|---|---|---|---|---|---|
| TER-01 | Roguelike/RPG pack / Kenney | CC0 [APK-S10] | 16×16，1,700 件（含 UI/家具/角色） | 是 / 经典 roguelike | 否 | 是 | 是 | **P0 占位与测试语料**；风格过杂，不入 T0 |
| TER-02 | Tiny Dungeon / Kenney | CC0 [APK-S11] | 16×16，130 件 | 是 / 地牢 | 否 | 是 | 是 | P1 参考（地牢/石质纹理语法） |
| TER-03 | Tiny Town / Kenney | CC0 [APK-S12] | 16×16，130 件 | 是 / 小镇 overland | 否 | 是 | 是 | P1 参考（房屋/道路/树） |
| TER-04 | Roguelike Caves & Dungeons / Kenney | CC0 [APK-S13] | 520 件 | 是 / 洞穴矿洞 | 否 | 是 | 是 | P1 参考（崖壁/矿脉） |
| TER-05 | Roguelike Modern City / Kenney | CC0 [APK-S14] | 1,036 件 | 是 / 现代城市 | 否 | 是 | 是 | 仅参考（题材不符） |
| TER-06 | Micro Roguelike / Kenney | CC0 [APK-S15 邻近，APK-S16] | 8×8，320 件 | 是 / 1-bit 微缩 | 否 | 是 | 是 | 研究“低分辨率下可读性”对照 |
| TER-07 | 1-Bit Pack / Kenney | CC0 [APK-S17] | 16×16，1,078 件 | 是 / 单色 | 否 | 是 | 是 | 参考剪影与二值轮廓（ART-T07 语料） |
| TER-08 | Pixel Platformer / Kenney | CC0 [APK-S18] | 18×18，200 件 | 否（侧视） | 否 | 是 | 是 | 仅道具/地块参考，非俯视 |
| TER-09 | Pixel Platformer Industrial Expansion / Kenney | CC0 [APK-S19] | 18×18，110 件 | 否 | 否 | 是 | 是 | 同上（工业风建筑构件） |
| TER-10 | Pixel Platformer Food Expansion / Kenney | CC0 [APK-S20] | 110 件 | 否 | 否 | 是 | 是 | 可作 16×16 食物图标构图参考 |
| TER-11 | Sokoban / Kenney | CC0 [APK-S22] | 100 件 | 是 | 否 | 是 | 是 | 仅参考 |
| TER-12 | Pixel Shmup / Kenney | CC0 [APK-S23] | 16×16，128 件 | 是（空战） | 否 | 是 | 是 | 可作飞禽/飞行器俯视参考 |
| TER-13 | DawnLike v1.81 / DragonDePlatino | CC-BY 4.0 [APK-S33] | 16×16 通用 roguelike 大图集 | 是 / 经典 roguelike | **是（另须署名 DawnBringer）** | 是 | 是 | **P1 强候选**（生物/道具/地形的 16×16 语法标本；采用须双署名） |
| TER-14 | Zoria Tileset / DragonDePlatino | CC-BY 4.0 [APK-S34] | 16×16 塞尔达风 | 是 / 原创重皮 | 是 | 是 | 是 | P1 参考（overworld 过渡/边角） |
| TER-15 | Tiny 16: Basic / Sharm | CC-BY 4.0（另有 CC-BY 3.0、OGA-BY 3.0）[APK-S31] | 16×16；7 文件（tiles/characters/things/dead/font） | 是 / DB16 限色 | 是（“credit Lanea Zimmerman”） | 是 | 是 | **P1 强候选**：DB16 限色 + 2 帧动画 + 8×8 角块思路，适合改造为 16 生境角块参考 |
| TER-16 | Beastlands / surt | CC-BY 4.0（另有 3.0、GPL）[APK-S129] | 8×8 硬件瓦/16×16 元瓦 | 否（平台） | 是 | 是 | 是 | 仅参考（8×8→16×16 元瓦组织法） |
| TER-17 | 16x16 Forest Tiles / Sharm | CC-BY 4.0（多许可含 SA/GPL，按 4.0 选）[APK-S130] | 16×16，单 GIF 图集 | 是 / 林地 | 是（且须署 surt、MrBeast 原素材作者） | 是 | 是 | 仅参考；多作者链，登记复杂 |
| TER-18 | 16x16 Snowy Town Tiles / Sharm | CC-BY 4.0（多许可，按 4.0 选）[APK-S131] | 16×16 | 是 / 雪镇 | 是（须署 surt） | 是 | 是 | 仅参考（季节变体思路） |
| TER-19 | Zelda-like tilesets and sprites / ArMM1998 | CC0 [APK-S53] | 16×16：overworld/cave/indoor + 角色剑动画 + 特效/UI | 是 / 塞尔达风 | 否 | 是 | 是 | **P0 测试语料 + P1 参考**（最接近“地表+房+洞+UI”完整片） |
| TER-20 | Colony sim assets / Buch | CC0 [APK-S51] | 16×16 地形 + 建筑三色变体 + DB32 重着色 | 是 / 殖民模拟 | 否 | 是 | 是 | **P0/P1 最贴题**：建筑三色变体=阵营色思路，直接对照 `palette ramp` |
| TER-21 | Colony Sim Extended Version / rubberduck | CC0 [APK-S52] | 扩展地形/5 新建筑/蓝色地面 + Tiled/tmx | 是 | 否 | 是 | 是 | 同上；含 Tiled 示例可作 `biome_art` 布局参考 |
| TER-22 | Toen's Medieval Strategy Sprite Pack v1.0 / Toen | **CC-BY 3.0（盘外）** [APK-S57] | 16×16，308 件：地形/塔/城镇/城堡/房/单位 | 是 / 中世纪战棋 | 是 | 是 | 是 | **题材最贴但盘外**：建议主进程裁决是否扩白名单（APK-01/15） |
| TER-23 | Dungeon Crawl 32×32 tiles / MedicineStorm 等 | CC0 [APK-S54] | 32×32，3,000+ 图块（3/4 俯视） | 是 | 否 | 是 | 是 | 仅参考（32 px 与 16 px 密度对照；体量太大勿入仓） |
| TER-24 | DungeonTileset II v1.7 / 0x72 | CC0 [APK-S74] | 16×16，406 kB zip；含 autotiles、含动画角色 | 是 / 地牢 roguelike | 否 | 是 | 是 | **P0 必备测试语料**（CC0 + autotile + 动画，直接跑 ART-T02/T07/T19） |
| TER-25 | Ninja Adventure Asset Pack / Pixel-Boy & AAA | CC0 [APK-S80] | 16×16 大型俯视包（Godot 工程开源） | 是 / 俯视冒险 | 否 | 是 | 是 | **P0/P1**（俯视 16×16 最大 CC0 综合包之一；挑选用，不整包） |
| TER-26 | Serene Village revamped / LimeZu | CC-BY 4.0（页面元数据）[APK-S84] | 16×16，地形/树/石/蘑菇/24 房屋/动画物件 | 是 / 温馨 | 是 | 是 | 是 | **P1 强候选**（16 生境外景/房屋改造底） |
| TER-27 | Pixel Art Top Down Basic / Cainos | 自定义：可商用可改、无需署名、禁再分发 [APK-S87] | 32×32，48 props + 15 grasses + 3 trees + 4 图集 | 是 / 现代简洁 | 否 | 是 | 是 | 灰名单（条件）；仅参考（32×32） |
| TER-28 | Tiny RPG Adventure / ansimuz | CC0 [APK-S89] | 16×16，forest + dungeon（付费档）zip | 是 / 明快 | 否 | 是 | 是 | P1 参考（16×16 套装完整） |
| TER-29 | Tiny RPG Fantasy / ansimuz | CC0 [APK-S90] | 16×16，town 包 2.6 MB | 是 | 否 | 是 | 是 | P1 参考（城镇/建筑） |
| TER-30 | GothicVania Cemetery / ansimuz | CC0 [APK-S91] | 横向墓地场景+动画 | 否（横版） | 否 | 是 | 是 | 仅背景/氛围参考 |
| TER-31 | Mountain Dusk Parallax / ansimuz | CC0 [APK-S92] | 视差背景分层 | 否（横版） | 否 | 是 | 是 | 参考天空/远景分层（640×360 主画布配色） |
| TER-32 | Open RPG Fantasy Tilesets / finalbossblues | CC0 [APK-S98] | 奇幻 RPG 图块 | 是 | 否 | 是 | 是 | P1 参考（CC0 且量足） |

**阶段建议**：M0–M1 用 `TER-01/19/20/21/24/25` 六包做 `palette_lint`、`pack_atlas`、`check_art`、`gen_tiles` 的“已知真值”回归样本；M2 起只保留 `TER-13/15/26` 作改造底（CC-BY，署名），其余移出实际图集、留在测试夹具目录（不入发行包）。

---

## 2. 角色 / 生物候选（CRE）

> 需求对照：`[R-PIPE]` §1.2/§3 的人物 16×24（可见高 17 px、锚点 (8,22)）、中小型兽 12×8/16×12、大型兽 20×14/24×16/28×20、巨型 ≤64×48、神话 ≤64×48 分段；3 向（e/n/s）+ w 水平翻转；T0 全套 34 帧、T1 18 帧、T2 7 帧。外部包的尺寸几乎都不是这套（多为 16×16、24×32、32×32、64×64 且四向），**结论：不能直接填 300 物种；应作解剖/轮廓/动画节奏参考或改造底**。

| ID | 名称 / 作者 | 许可（已核） | 尺寸 / 体量 | 方向 / 动画 | 署名 | 商用 | 改 | 结论 |
|---|---|---|---|---|---|---|---|---|
| CRE-01 | Roguelike Characters / Kenney | CC0 [APK-S15] | 450 件 | 4 向/静态为主 | 否 | 是 | 是 | P0 占位 |
| CRE-02 | 16×16/16×24/32×32 RPG enemies / Redshrike | CC-BY 3.0、OGA-BY 3.0（选 OGA-BY 3.0）[APK-S35] | 16×16 / 16×24 / 32×32，单 PNG | 俯视 4 向 | 是 | 是 | 是 | **P1 强候选**：16×24 与蓝图人物/兽尺寸直接对齐 |
| CRE-03 | Tiny 16: Expanded Character Sprites / withthelove | CC-BY 3.0、OGA-BY 3.0 [APK-S32] | 16×16，6 PNG（含武器/骨架） | 2 帧步态 | 是 | 是 | 是 | P1（T2 变体/骨架部件参考） |
| CRE-04 | Tiny Characters Set / Fleurman | CC0 [APK-S56] | 32 个角色，16×16 | 静态 | 否 | 是 | 是 | P1 参考（T3 图标/群像） |
| CRE-05 | 24×32 characters with faces (big pack) / Cabbit | CC-BY 3.0、OGA-BY 3.0 [APK-S36] | 24×32；10 英雄+7 非人种+36 NPC | 4 向 | 是 | 是 | 是 | P1 参考（24×32 比例接近 16×24+头饰） |
| CRE-06 | 16×16 Chibi RPG character builder v3 / Emcee Flesher | CC-BY 4.0 [APK-S37] | 48×64 blocks 分层（人物/装备/生成器） | 分层纸娃娃 | 是 | 是 | 是 | P1 参考（纸娃娃分层=`parts.ron` 部件槽位） |
| CRE-07 | Tiny Adventure Pack / Vryell | CC-BY 4.0 [APK-S38] | 主角 Idle/Walk/Attack + 骷髅 + 宝箱 | 侧视 | 是 | 是 | 是 | 仅动画节奏参考 |
| CRE-08 | Fox (Wolf Pack Rework) / AntumDeluge | CC-BY 4.0、CC-BY 3.0、OGA-BY 3.0/4.0 [APK-S39] | fox-1.1.zip，4 向 S/W/E/N | 俯视 4 向 | 是 | 是 | 是 | **P1 强候选**（狼/狐 4 向步态与配色） |
| CRE-09 | King Cobra / AntumDeluge | CC-BY 4.0、CC-BY 3.0、OGA-BY 3.0 [APK-S40] | 96×96 & 64×64 | 4 向；idle + walk 12 帧 | 是 | 是 | 是 | P1 参考（蛇形/多体节；缩放至 16–32 px 检验） |
| CRE-10 | Monsters of Nature All Pack / qwerty2723 | 多许可（含 **CC0** 可选）[APK-S45] | 动画包，单 zip | 侧视/2D 动画 | 否（选 CC0） | 是 | 是 | 仅参考（季相怪物配色） |
| CRE-11 | Pixel Dinosaurs! / Jan125 | CC-BY 4.0 [APK-S47] | 动画恐龙+Readme | 侧视/斜视 | 是 | 是 | 是 | 参考（巨兽体型与步态） |
| CRE-12 | 64×64 Creature Sprites / Kiovenn | CC-BY 4.0 [APK-S48] | 10 个 64×64 生物 | 静态/少量 | 是 | 是 | 是 | P1 参考（64×48 神话画布构图） |
| CRE-13 | Dragons / Blarumyrran | CC0 [APK-S49] | 3 个龙 PNG（不同修订） | 静态 | 否（可选） | 是 | 是 | P0 参考（龙剪影/翼展） |
| CRE-14 | 1,500 Retro Slime Sprites / dmb062082 | OGA-BY 4.0 [APK-S46] | 16×16，**1,500 个唯一水滴史莱姆** | 静态表情/配色 | 是 | 是 | 是 | **P1 语料**：T2/T3 变体与 ART-T07 轮廓哈希压测；**只选 ≤16 个入包** |
| CRE-15 | Pixel Adventure 1 / Pixel Frog | CC0 [APK-S75] | 20 个敌人角色，动画 20 FPS/50 ms | 侧视 | 否 | 是 | 是 | P0 动画参考（需重采样到 10 fps） |
| CRE-16 | Pixel Adventure 2 / Pixel Frog | CC0 [APK-S76] | 20 个敌人 | 侧视 | 否 | 是 | 是 | 同上 |
| CRE-17 | Treasure Hunters / Pixel Frog | CC0 [APK-S77] | 角色/敌人动画 | 侧视 | 否 | 是 | 是 | 参考 |
| CRE-18 | Kings and Pigs / Pixel Frog | CC0 [APK-S78] | 角色动画 | 侧视 | 否 | 是 | 是 | 参考 |
| CRE-19 | Tiny Swords / Pixel Frog | 自定义：可商用可改、否署名、**禁再分发**；旧版文件标 CC0 [APK-S79] | 64×64 网格，10 fps | 俯视/等距？多向 | 否（建议署） | 是 | 是 | **仅视觉/动画节奏参考**（64 px 网格与 16 px 管线不合；不按 CC0 处理当前包） |
| CRE-20 | 8 Color Full Game Sprite & Tiles / Amaweks | CC-BY 4.0 [APK-S73] | 8 色，6 关+英雄+敌人+6 boss | 侧视 | 是 | 是 | 是 | 参考（8 色限色极限） |
| CRE-21 | Sunny Land 2D Pixel Art Pack / ansimuz | CC0 [APK-S72] | 6 主角动画+3 敌人+道具/特效 | 侧视 | 否 | 是 | 是 | P0 动画参考 |
| CRE-22 | LPC bears, deer, lions and more / tapatilorenzo | CC-BY 4.0 [APK-S41] | 熊/鹿/狮等，**动画 100 ms** | 俯视 4 向（LPC） | 是 | 是 | 是 | **P1 强候选**：与蓝图鹿/熊/狮及 10 fps 完全对上 |
| CRE-23 | Bat (Rework) / AntumDeluge | CC-BY 3.0、OGA-BY 3.0 [APK-S42] | 32×32 与 48×64 | N/E/S/W + S/W/E/N；idle+fly | 是 | 是 | 是 | P1 参考（飞行生物方向） |
| CRE-24 | Centaur / AntumDeluge | CC-BY 3.0、OGA-BY 3.0 [APK-S43] | 24×32 基座改造 | 4 向 | 是 | 是 | 是 | P1 参考（半人马/复合体型=部件拼接样板） |
| CRE-25 | Skeletons Rework / AntumDeluge | CC0 [APK-S44] | 骷髅战士/骷髅魔等 | S/W/E/N | 否 | 是 | 是 | P1 参考（亡灵套件，对应 E 类） |
| CRE-26 | Sprout Lands Asset Pack / Cup Nooble | 免费：仅非商用；付费 ≥$3.99：可商用、禁再分发、须署名 [APK-S81] | 俯视农庄角色/动物 | 俯视 | 是 | 付费后是 | 是 | **禁（免费版）**/付费可考虑，但不建议 |
| CRE-27 | Mystic Woods / Game Endeavor | 免费：仅非商用；付费：可商用、禁再分发 [APK-S83] | 16×16 俯视角色/怪物 | 俯视 | 感激 | 付费后是 | 是 | **禁（免费版）** |
| CRE-28 | Pixel Crawler free pack 等 / Anokolisa | 无正式 License，仅作者评论“free license for commercial use” [APK-S94/S95] | 16×16/32×32 俯视英雄/敌人/武器 | 俯视 4 向 | 未明 | 作者称是 | 是 | **灰名单**，不采用；如需须书面确认 |

**结论**：生物包只能覆盖“参考与素材语料”，**300 物种仍必须靠 `[R-PIPE]` 的九模板 × 五轴 × T0–T3**；最值得改造成 T0/T1 底的是 `CRE-02`（16/16×24/32×32 敌人）、`CRE-08`（狼狐 4 向）、`CRE-22`（熊鹿狮 4 向 100 ms）、`CRE-25`（骷髅 CC0）；`CRE-14` 用于验证 T2/T3 变体爆炸风险；`CRE-13/12` 参考 64×48 神话画布。

---

## 3. 建筑 / 物品 / UI / 特效候选（BIU）

| ID | 名称 / 作者 | 许可（已核） | 尺寸 / 体量 | 用途 | 署名 | 商用 | 改 | 结论 |
|---|---|---|---|---|---|---|---|---|
| BIU-01 | Pixel UI Pack / Kenney | CC0 [APK-S25] | 750 件，含 30 个 9-slice 独立 PNG + spritesheet | 面板/按钮/光标/条/勾选/滚动条 | 否 | 是 | 是 | **P0 占位**，对照 11 章 9-slice 与 UI 调色板 |
| BIU-02 | UI Pack / Kenney | CC0 [APK-S26] | 430 件 | 通用 UI | 否 | 是 | 是 | P0 占位 |
| BIU-03 | UI Pack (RPG Expansion) / Kenney | CC0 [APK-S27] | 85 件 | RPG 按钮/面板/滑块 | 否 | 是 | 是 | P1 参考 |
| BIU-04 | Input Prompts / Kenney | CC0 [APK-S28] | 1,500 件，64×64；覆盖 Xbox/PS/Switch/Steam Deck 等手柄 | 输入提示图标 | 否 | 是 | 是 | **P1 可直接采用**（键位提示，重着色入 `atlas_ui`） |
| BIU-05 | Particle Pack / Kenney | CC0 [APK-S29] | 80 件，512×512 | 粒子/爆炸/烟雾/光效 | 否 | 是 | 是 | 仅参考（非像素，需重绘为 16–32 px VFX） |
| BIU-06 | Pixel Vehicle Pack / Kenney | CC0 [APK-S24] | 50 件 | 像素车辆 | 否 | 是 | 是 | 仅参考 |
| BIU-07 | 16×16 RPG items / Jetrel | CC0 [APK-S55] | 16×16 单 PNG | 物品/装备/药水 | 否 | 是 | 是 | **P1 强候选**（直接作 16×16 掉落物/背包底，需色板映射） |
| BIU-08 | 496 pixel art icons for medieval/fantasy RPG / gnola14 | CC0 [APK-S59] | 496 个像素图标 zip | 中世纪/奇幻物品、武器、技能 | 否 | 是 | 是 | **P1 强候选**（图标清单覆盖 11 章 128+ 派生需求的参考/改造底；逐个筛） |
| BIU-09 | Kyrise's Free 16×16 RPG Icon Pack / Kyrise | CC-BY 4.0 [APK-S58] | 300+ sprites / 48+ 设计，16×16 | 物品/药水/武器图标 | 是 | 是 | 是 | **P1 强候选**（16×16 像素图标标杆） |
| BIU-10 | Pixel Parchment UI Kit / Sasquatchii | CC-BY 4.0 [APK-S63] | 羊皮纸风全套 PNG+PSD（含 Ren'Py 工程） | 图鉴/编年史/对话框 | 是 | 是 | 是 | **P1 强候选**（图鉴/编年史 UI 主题参考） |
| BIU-11 | RPGui HUD Asset Pack / Narehop | CC-BY 4.0 [APK-S64] | 16×16 HUD 免费试用（对话框/血条/指针） | HUD 9-slice 参考 | 是 | 是 | 是 | P1 参考（体量小，可手改） |
| BIU-12 | Spell animation spritesheets / Unnamed | CC-BY 4.0 [APK-S65] | 高分辨率 spritesheets（火球/冰冻等） | 法术 VFX 帧序参考 | 是 | 是 | 是 | 仅参考（非像素；需像素重绘） |
| BIU-13 | 700+ RPG Icons / Slipyx（Lorc） | **CC-BY 3.0（盘外）** [APK-S60] | 789 个黑白图标 7z | 图标剪影 | 是 | 是 | 是 | 盘外（APK-01）；仅参考 |
| BIU-14 | Fantasy Icon Pack by Ravenmore / Ravenmore | **CC-BY 3.0（盘外）** [APK-S61] | 29+12 图标，512/128/64 PNG + PSD | 手绘图标 | 是（并链 itch） | 是 | 是 | 盘外；非像素，仅参考 |
| BIU-15 | Various inventory 24 px icon set / qubodup | CC-BY 3.0、CC-BY-SA 3.0 [APK-S62] | 24×24 图标 | 背包图标 | 是 | 是 | 是 | 盘外（若扩白名单选 CC-BY 3.0） |
| BIU-16 | Game-icons.net / 多作者 | **CC-BY 3.0（盘外）** [APK-S06] | 4,000+ 游戏图标（SVG/PNG 512，可在线编辑） | 能力/神力/特性图标草稿 | 是（“Icons made by {author}. Available on https://game-icons.net”） | 是 | 是 | **盘外；D-ART-06 已定“SVG 仅草稿、像素直出”** → 只可作 32×32 图标草稿/剪影参考；禁止直接把 SVG 烘焙进 atlas |
| BIU-17 | CraftPix Freebies + OGA 上传 / CraftPix | Freebie 自定义（可商用、无需署名、禁再分发）；OGA 上传 **OGA-BY 3.0** [APK-S07/S71] | 图标/角色/背景合集 | 图标/场景参考 | Freebie 否；OGA 是 | 是 | 是 | 自定义→需主进程批准；**优先选 OGA-BY 3.0 上传** |
| BIU-18 | Modern Interiors / LimeZu | 自定义：完整版（≥$1.50）可商用可改、禁再分发、须署名 [APK-S85] | 16×16 海量家具/角色生成器（100+ 服装/200 发型） | 建筑内部/家具/角色换装参考 | 是 | 付费后是 | 是 | 灰名单（付费条件）；仅参考 + 角色生成器思路（对应 `parts.ron`） |
| BIU-19 | Modern Exteriors / LimeZu | 自定义：$5，可商用、禁再分发、须署名 [APK-S86] | 16/32/48 三尺寸外景 | 城市/道路/建筑参考 | 是 | 是（付费） | 是 | 灰名单；仅参考 |
| BIU-20 | The Wolf Pack / finalbossblues | 作者陈述：无重大限制、无需署名、禁直接再分发 [APK-S99] | 狼系角色 | 狼/坐骑 | 否 | 作者称是 | 是 | 灰名单（非正式许可），优先用 CRE-08 |
| BIU-21 | Tiny RPG – Fantasy Inventory Items / ansimuz | 付费 $5（页面未见明确 License 段）[APK-S93] | 60 个 32×32 图标 | 32×32 图标参考 | 未明 | 未明 | 未明 | 付费不采用；仅看预览学构图 |
| BIU-22 | Ultimate Animal Icon Pack / Penzilla | 付费 $8（包内 License.pdf）[APK-S97] | 200+ 动物图标（1000×1000） | 动物图标分类法参考 | 未明 | 是（付费） | 是 | 付费不采用；参考“200+ 动物分类” |

**要点**：`[R-PIPE]` §5.2 需要 40+ 神力图标与 128+ 物种/生境/资源/建筑图标（总数 250+）。外部最有用的是 **Kenney Pixel UI Pack（CC0，9-slice 样板）+ Jetrel 16×16 items（CC0）+ gnola14 496 icons（CC0）+ Kyrise 16×16（CC-BY 4.0）+ Pixel Parchment（CC-BY 4.0）**；Game-icons.net 虽大，但 CC-BY 3.0 盘外且 SVG 不能直接烘焙，只能作草稿剪影（且须注意 D-ART-06/M-06 原创轮廓要求）。

---

## 4. 字体（FNT）

| ID | 字体 / 版本 | 许可 | 覆盖（已核数据） | 体积 | 适用与注意 | 结论 |
|---|---|---|---|---|---|---|
| FNT-01 | **Fusion Pixel Font** / 2026.11.10 | OFL-1.1（字体）+ MIT（构建程序）[APK-S102–S104] | 12px 比例：38,213 字符；CJK Unified 19,546/20,992（93.11%）、Ext-A 1,777/6,592、Hangul 11,172/11,172（100%）、假名 100%、CJK 标点 64/64；12px 等宽 37,939 字符 | 12px prop TTF zip **48.88 MiB**、OTF zip 34.37 MiB、WOFF2 zip 6.47 MiB（均含多语言/多格式）；单语言 TTF 需解压自测 | 首选 UI 主字体；**取 zh_hans 比例 12px 单 TTF**，按 12/24 px 整数用；随包附 `OFL.txt`（含版权行 “Copyright (c) 2022, TakWolf”） | **P0 采用** |
| FNT-02 | Ark Pixel Font / 2026.11.10 | OFL-1.1 + MIT [APK-S105–S107] | 12px 比例：26,181 字符；CJK Unified 18,715/20,992（89.15%）；Hangul 区块缺失；**16px 已废弃** | 12px prop TTF zip 35.52 MiB | README 自述缺字多、10/12px 推荐 Fusion；仅作 Fusion 缺字回退；不排 16px | **降级为回退** |
| FNT-03 | Cubic 11（俐方體 11 號）/ v1.500（2026-06-27） | OFL-1.1；保留名 “Cubic / 俐方體”；禁单独出售字体文件 [APK-S108] | 基于 M⁺ gothic 12r；常用國字標準字體 4,808、Big5 第一字面 5,401、IICore T1A/T2A、注音、GB2312 L1、通用规范汉字表一级 | release 资产未列（仓库下载） | 繁体取向；可作 zh-Hant 回退；简体缺字风险高 | P2 回退（zh-Hant） |
| FNT-04 | Zpix（最像素）/ v3.3.0 | **商业：单产品 USD $1000 / RMB 7000**；个人/教育免费；**禁止修改/转换/拆分** [APK-S109] | 12px；22,237 字符（英/繁/简/日） | zpix.ttf 4.46 MiB、woff2 0.92 MiB、bdf 3.0 MiB | 与 `[R-PIPE]` §1.5 一致：**禁用**（个人免费不等于商用免费；且不能改） | **BAN** |
| FNT-05 | DotGothic16 | OFL-1.1 [APK-S110] | 日文 16px 像素字体（日文汉字+假名+拉丁；中文覆盖有限） | Google Fonts | ja 语言版本/标题回退；不可替代简体正文 | P2（ja） |
| FNT-06 | Noto Sans SC / Noto Serif SC | OFL-1.1 | 全量简体；图鉴/编年史长文本 | 前次实测整包 OTF 7.95 / 11.23 MiB [前次] | 必须按 UI 文案/图鉴词表子集化并 CI 测字形覆盖（`[R-PIPE]` §1.5 / ART-36 既有口径） | P0（子集化后） |
| FNT-07 | JetBrains Mono | OFL-1.1 [APK-S111] | 拉丁等宽、数字/表格 | 小 | 数字/表格 13 px 强制等宽；与 CJK 混排用回退 | P0 |
| FNT-08 | Sarasa Mono SC | OFL-1.1（Inter/Source/Iosevka 衍生，保留名 'Source'）[APK-S112] | 中文等宽 | 大（需子集） | 备选等宽 CJK；与 JetBrains Mono 二选一，避免字体句柄超限（同屏 ≤2） | P2 |
| FNT-09 | Unifont | 未核（GPL+字体例外 / OFL 双许可待查）[APK-S113] | 16px 全 BMP 覆盖 | 中 | Ark README 推荐的 16px 替代；仅在确需 16px 时评估；默认方案无 16px | 待验证 |
| FNT-10 | Silver（PoppyWorks） | 未核（仓库 404） | 像素字体（英文为主） | 未核 | 英文/数字标题可作备选；不进入 v1 依赖 | 待验证 |

**Bevy 使用注意（写给 R4/25 章）**：
- Bevy 文本通过 TTF 轮廓光栅化；像素字体必须**精确等于设计字号**（Fusion 12 → 12 px；24 → 24 px）并设 `FontSmoothing::None`、整数坐标、`Msaa::Off`；不要用 1.5× 之类非整数缩放，否则走样[依据 [X-RA] §6.4/RD-13、`[R-PIPE]` §1.5]。
- Release 里的 `ms.bitmap.ttf`（内嵌位图）与 `otb/pcf/bdf` 位图格式：Bevy/cosmic-text 是否读取内嵌位图 strike **未验证**；v1 只用 TTF 轮廓版，位图版仅在原型中对照 `[待验证]`。
- 每个（字体, 字号）组合各建一张字体图集；12 px 简体 CJK 图集很可能大于 1024²，必须用 **实际 UI 文案/图鉴词表子集化**（`pyftsubset`：`--unicodes-file` 或按文本子集）并在 CI 测“所有 RON 文案字符 ⊆ 字形表”；这是 ART-T26/B9 字体图集 ≤4 张能否达标的关键。
- **OFL 再分发注意**：① 随字体附 `OFL.txt` 原文；② 不得单独出售字体（可随游戏分发）；③ 修改字体时不得使用保留名；④ 字体文件与游戏代码许可隔离（不要写成项目整体 MIT/Apache 而漏掉 OFL 声明）；⑤ `THIRD_PARTY_NOTICES.txt` 列出 Fusion Pixel（OFL-1.1 + MIT 构建脚本）与 Noto/JetBrains。

---

## 5. 工具（TOL，补充前次 `[X-AT]` 的清单）

| ID | 工具 | 许可 / 价格（已核） | 用途 | 注意 | 结论 |
|---|---|---|---|---|---|
| TOL-01 | Aseprite v1.3.18.x | $19.99/人；EULA 禁再分发二进制；作品归作者 [前次 ext-art S02–S05；APK-S120] | 主线像素编辑 + CLI 导出 | 每人一份许可；CI 机需持有合法二进制或预生成物 | **主线** |
| TOL-02 | LibreSprite | GPL-2.0（工具本身）[前次] | 零预算备选 | 工具 GPL 不传染作品；确认 GPLv2 对导出物无附加条款 | 备选 |
| TOL-03 | Pixelorama | MIT [前次] | 零预算备选/命令行自动化 | 与 .aseprite 互操作需转 PNG/JSON | 备选 |
| TOL-04 | Piskel | Apache-2.0 [APK-S114] | 浏览器/离线轻量像素动画 | 无 Aseprite CLI 的 slice/tag 能力；仅原型/教学 | 仅参考 |
| TOL-05 | Tiled | GPL-2.0（`libtiled` BSD-2）[前次] | 地图/terrain 规则参考 | 不发布其运行时；只作规格参考 | 参考 |
| TOL-06 | LDtk | MIT [前次] | 关卡/规格参考（倾向 Q-AT-07） | 不发布其运行时 | 参考 |
| TOL-07 | TexturePacker | $49.99/人；试用产出禁发布 [前次] | 可选打包/多边形/pivot 可视化 | 主线仍用自研 `pack_atlas` | 可选 |
| TOL-08 | free-tex-packer + CLI | MIT [前次] | 替代打包/拆图 | Node ≥20.9；CLI 不支自定义 exporter | 可选 |
| TOL-09 | Leshy SpriteSheet Tool | 免费在线 HTML5；**未标许可** [APK-S118] | 在线图集预览/导出 JSON/XML/CSS/ImageMagick 脚本 | 非开源声明不明；**不进入构建依赖** | 仅参考 |
| TOL-10 | ImageMagick | ImageMagick License（Apachem 风格，GitHub NOASSERTION）[APK-S117] | 批处理、通道/调色板脚本 | 注意色彩空间/alpha 预乘；结合 `-define png:color-type` 控索引色 | P1 工具 |
| TOL-11 | oxipng | MIT [APK-S115] | 无损压 PNG：`oxipng -o 4 --strip safe` | 与 `[R-PIPE]` §6.3 一致；不改变像素 | **P0 构建步骤** |
| TOL-12 | pngquant | 有损量化（libimagequant）；GitHub 许可字段 NOASSERTION [APK-S116] | 禁止用于像素素材 | 会改调色板/生噪点，违反 ART-T01 | **禁用** |
| TOL-13 | Lospec 在线工具/API | 免费；调色板无统一 License；API 500 次/小时 [前次] | 调色板参考/量化/抖动预览 | 不把示例画/调色板当授权素材；只取颜色数值并致谢 | 参考 |
| TOL-14 | PixelLab | 商业 SaaS；ToS 称输出归用户、可商用；API/插件 [前次] | AI 草稿（概念/变体） | 仅草稿 + 人工修订 + `ai_assisted` 登记；T0 关键轮廓 0%；API key 不入库 | 可选（受 M-06 约束） |
| TOL-15 | Retro Diffusion | 商业 SaaS；$0.03/图起，$10/月；输出归用户 [前次] | AI 草稿/限色/色板转换 | 同上；优先用其 Palette/Reducer 类工具辅助而非直出成品 | 可选（受 M-06 约束） |
| TOL-16 | Scenario | 商业 AI 平台；本次 429/Vercel 挑战，许可与定价 **未核** [APK-S119] | AI 草稿 | 未核前不进入流程；若用须先审 ToS 的商用/训练/输出条款 | 待验证 |

**像素完美/一致性检查**：Aseprite 的 Pixel Perfect 笔刷只影响绘制期；入库门禁应由 `check_art` 自研断言（描边 P02 比例、抗锯齿=0 即 alpha∈{0,255}、锚点漂移 ≤1 px、左上/右下亮度比 >1.15、24 px 缩略轮廓哈希唯一），不要依赖任何外部工具的输出。

---

## 6. 调色板与观感参考（PAL）

### 6.1 常见调色板的许可现实（2026-12-17 核验）

| ID | 调色板 / 作者 | Lospec 页面许可字段 | 作者/社区可用表述 | 能否作默认/入库 | 建议 |
|---|---|---|---|---|---|
| PAL-01 | Endesga 32 / ENDESGA | **无**（API 仅 name/author/colors）[APK-S121] | 无正式许可文本 | 否（除非作者书面/正文 CC0） | 参考其“亮暖暗冷”ramp；致谢 ENDESGA |
| PAL-02 | Sweetie 16 / GrafxKid | 无 [APK-S122] | 无 | 否 | 参考 16 色限制下的明度阶梯 |
| PAL-03 | PICO-8 / Lexaloffle（平台色板） | 无 [APK-S123] | 平台事实标准，非开放许可文本 | 否 | 参考；不命名/不宣称兼容 |
| PAL-04 | DawnBringer 16 / DawnBringer | 无 [APK-S124] | 被 Tiny 16、DawnLike 等大量采用；DawnLike 强制署名 DawnBringer | 慎用：仅作参考并署名 DawnBringer | 参考（`[R-PIPE]` 的 hue-shift 参数来自 Slynyrd，不是 DB16） |
| PAL-05 | DawnBringer 32 / DawnBringer | 无 [APK-S124] | Colony sim 用其重着色；多 OGA 包标注 DB32 | 同上 | 参考 |
| PAL-06 | AAP-64 / AdigunPolack | 无 [APK-S125] | 无 | 否 | 参考（64 色规模与蓝/橙坡道） |
| PAL-07 | Resurrect 64 / Kerrie Lake | 无 [APK-S126] | 页面评论：作者 Kerrie Lake 未给正式许可；“原创画作即可”是网友回答，不是授权 | 否 | 参考其“5 阶蓝坡+5 阶青坡”结构 |
| PAL-08 | Nyx8 / 作者页 | 无 [APK-S127] | 无 | 否 | 参考夜景 8 色 |
| PAL-09 | Vinik24 | 无 [APK-S127] | 无 | 否 | 参考 |
| PAL-10 | **自建 P01–P64**（P60=`#ff3b30`） | 本项目自有（CC0/项目许可） | `[R-PIPE]` D-ART-02、AT-06 | **是，唯一默认** | 落 `assets/art/data/palette.ron` 的 `world` 段，UI 令牌另段（D-ART-10） |

**关键判断**：像素艺术中“颜色数值”本身通常难构成版权，但**以作者命名的整套 palette 是作者的署名作品**，且 Lospec 不提供许可；直接宣称“采用 Endesga 32 / Resurrect 64 作为默认盘”既有署名/署名方式争议，也与 `[R-PIPE]` 的 64 色唯一值、P60 修复与 hue-shift 规则不一致。因此维持“自建主盘 + 公开参考致谢”，不把任何 Lospec 盘写入 `palette.ron`。

### 6.2 把外部素材映射到 P01–P64 的建议流程（写给 R4，`tools/art/adopt_pack`）

1. **筛选**：只取单帧 ≤64 色的包；若原包 >64 色（Kenney Roguelike/RPG 等），先按场景裁出候选（1 个 tileset/1 个角色），不整包转换。
2. **转换**：PNG 解码为 RGBA → 丢弃 alpha<128 的噪声半透明（像素素材应二值 alpha）→ 在 **OKLab**（比 sRGB 欧氏距离更接近感知）中把每个不透明像素映射到最近 P01–P64；如保留 5 阶 ramp，先按明度排序做 **保序映射**（避免跨坡道跳色）。
3. **重描边**：检测外轮廓（4 邻域外边界）→ 统一 1 px `#2a1a12`（P02）；内部交界只做选择性描边；高光白不得超过 2% 面积（`[R-PIPE]` §1.4）。
4. **限色与抖动**：单帧色数检查（生物 ≤16、建筑 ≤24、瓦片 ≤8、图标 ≤16、特效 ≤16）；16×16 基瓦另测非透明率 55%–85%、边密度 0.20–0.45、色簇 3–7；抖动仅允许板式且 5%–35%。
5. **光照一致**：验证左上 3×3 均亮 ÷ 右下 3×3 均亮 >1.15；不一致则重画高光/阴影面（不能整帧水平翻转冒充）。
6. **透明边**：四边留 ≥1 px 全透明（图标 ≥2 px），透明像素 RGB 清零或填 P02；落地为 `.aseprite` 源 + slice/pivot 后进入正常 `make art` 管线。
7. **记录**：`SOURCES.csv` 增 `license_chosen / license_options / modified=yes / modification_note`（例：“palette remapped to P01–P64 in OKLab; 1 px P02 outline added; cropped 4×4 tiles; removed 28 of 32 frames”）；CC-BY 4.0 的 `modification_note` 必须随 CREDITS 展示或可查。
8. **门禁**：改完必须过 ART-T01/T07/T20/T23/T24；不过则放弃该素材，不得“放宽阈值”。

**若主进程裁决扩白名单到 CC-BY 3.0**：先要求/记录作者的 DRM 豁免声明（Tiny 16 的 Attribution 已写 “anti-DRM clause … is waved” 是范例）；Game-icons.net FAQ 未提供豁免，应保持盘外或仅作草稿。

---

## 7. 许可与入库流程（写给 25 章 §6.5、ART-T20 与 R4）

### 7.1 三种白名单许可的署名写法

| 许可 | 署名文本模板（写入 `CREDITS.csv` 的 `attribution_text` 与游戏内 Credits 屏） | 必填字段 | 备注 |
|---|---|---|---|
| CC0 1.0 | `“<作品名>” by <作者> — CC0 1.0 (https://creativecommons.org/publicdomain/zero/1.0/)`；可省，但建议保留 | `source_id, title, author, url, license_chosen=CC0-1.0, fetched_at, sha256` | Kenney 不要求署名；不要用 Kenney logo 作自己品牌 |
| OGA-BY 3.0（或 4.0） | `“<作品名>” by <作者> — OGA-BY 3.0 (https://opengameart.org/content/oga-by-30-faq)`；如作者要求额外措辞照抄（例：`credit Lanea Zimmerman`；DawnLike 另加 `Palette by DawnBringer`） | 同上 + `drm_clause_waived=true`（OGA-BY 自带） | OGA-BY 已豁免 anti-DRM；只需署名，无 ShareAlike |
| CC-BY 4.0 | `“<作品名>” by <作者> — CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/)；Modified: <修改说明>` | 同上 + `modified=true` + `modification_note` | CC-BY 4.0 无 anti-DRM；必须注明修改；多作者全列 |

**互斥规则**：一个素材只认 `license_chosen` 一个；若包内多许可，`license_options` 记全部、`license_chosen` 取白名单优先级 `CC0 > OGA-BY 4.0 > OGA-BY 3.0 > CC-BY 4.0`（同等优先选“最省署名”）；不得“按 CC0 下载、按 CC-BY 宣传”含糊混用。

### 7.2 禁例/风险清单（BAN）

| ID | 对象 | 原因（已核） | 处置 |
|---|---|---|---|
| BAN-01 | LPC Base Assets | CC-BY-SA 3.0 + GPL 3.0 [APK-S05] | 主线禁；独立 mod 需批准 |
| BAN-02 | Roguelike Monsters / Golden UI / Kraken / 32×32 fantasy tileset | CC-BY-SA 3.0/4.0 [APK-S66–S69] | 禁 |
| BAN-03 | Shattered Pixel Dungeon | GPL-3.0 [APK-S09] | 禁（不下载、不拆包、不描摹） |
| BAN-04 | Sprout Lands / Sprout Lands UI / Mystic Woods 免费版 | 页面正文：免费版仅非商用 [APK-S81–S83] | 免费版禁；付费版仍为自定义许可，不建议 |
| BAN-05 | 商业游戏素材（WorldBox、Sea of Stars、Stardew Valley、Eastward、Hades、Kingdom Two Crowns、Octopath、RimWorld、Songs of Syx、Tiny Glade 等） | 版权；`[R-PIPE]` §0.2 不变量 1 | 严禁下载/解包/描摹/像素化重绘/作 prompt 或 init image；只读公开规格与原则 |
| BAN-06 | CC-BY 3.0-only（Game-icons.net、Toen's、Ravenmore、700+ RPG Icons、Deer Rework 等） | 不在现行白名单 + anti-DRM [APK-S06/S57/S60/S61/S132] | 默认禁；待主进程裁决（Q-APK-01） |
| BAN-07 | Zpix 字体 | 商用 $1000；禁修改 [APK-S109] | 禁 |
| BAN-08 | Anokolisa 全系 / Penzilla 付费包 / finalbossblues Wolf Pack / CraftPix Freebie / LimeZu Modern 系列 / Cainos / Tiny Swords 当前免费包 | 无正式许可或自定义“可商用但禁再分发” [APK-S79/S85–S87/S94–S99] | 灰名单：默认不采用；确需时逐包 `approved_by` + 原页面快照 + 仅用“游戏内呈现”不导出源件；预算允许则购买并复核条款 |
| BAN-09 | AI 直接成品 | `[R-PIPE]` §6.6 / M-06：T0 关键轮廓 0%、总 AI 直接像素 ≤30% | 仅草稿，须登记 `ai_assisted`、`ai_tools`、`human_edit_note`，保留修改两版 |
| BAN-10 | Screenshot/示例画/预览 GIF 里的第三方角色 | 例：Sprout Lands/Kenney 宣传图含示例场景 | 只取包内许可文件覆盖的源文件；预览图不入库、不裁切当素材 |

### 7.3 `credits.csv` / `SOURCES.csv` 模板与 `assets/README` 声明

在 `[R-PIPE]` §6.5 字段基础上新增（与 ART-T20 对应）：

```csv
source_id,asset_paths,title,author,source_url,download_url,fetched_at,license_listed,license_options,license_chosen,drm_clause_waived,attribution_text,modified,modification_note,ai_assisted,sha256,snapshot_dir,approved_by,notes
kenney-tiny-dungeon,assets/art/build/placeholders/tiny_dungeon/*.png,Tiny Dungeon,Kenney,https://kenney.nl/assets/tiny-dungeon,https://kenney.nl/media/pages/assets/...,2026-12-17,CC0-1.0,CC0-1.0,CC0-1.0,true,,no,,false,<sha256>,assets/art/licenses/LICENSES/kenney-tiny-dungeon/,,pipeline placeholder only
oga-tiny-16-basic,assets/art/src/tiles/tiny16_base/*.aseprite,Tiny 16: Basic,Sharm (Lanea Zimmerman),https://opengameart.org/content/tiny-16-basic,...,2026-12-17,"CC-BY 4.0; CC-BY 3.0; OGA-BY 3.0","CC0-1.0; OGA-BY 3.0; CC-BY 4.0",CC-BY-4.0,true,"“Tiny 16: Basic” by Lanea Zimmerman — CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/); Modified: palette remapped to P01–P64, re-outlined",yes,"palette remap + 1px P02 outline + cropped",false,<sha256>,assets/art/licenses/LICENSES/oga-tiny-16-basic/,<orchestrator-id>,adopted base
```

- 目录：`assets/art/licenses/SOURCES.csv`、`licenses/LICENSES/<source_id>/{LICENSE*,README*,page_snapshot.html,excerpt.txt,sha256.txt}`；`CREDITS.csv` 由 `make art` 从 `SOURCES.csv` 生成（不手写）；`THIRD_PARTY_NOTICES.txt` 发版生成。
- `assets/README.md`（或 `assets/art/README.md`）固定声明三段：① “World-layer source art is original or derived from the sources listed in `licenses/SOURCES.csv`; all external assets pass CC0 / OGA-BY 3.0+ / CC-BY 4.0 and are recorded.”；② “Fonts: Fusion Pixel Font (OFL-1.1, © TakWolf), Noto Sans/Serif SC (OFL-1.1), JetBrains Mono (OFL-1.1) — see `assets/fonts/*/OFL.txt`.”；③ “Commercial game art (WorldBox, Sea of Stars, Stardew Valley, etc.) was not used; AI-assisted pixels are registered per-frame and ≤30% (§6.6).”
- `source_id` 命名：`<origin>-<slug>`，全小写、`[a-z0-9-]`，例：`kenney-tiny-dungeon`、`oga-dawnlike`、`itch-0x72-dungeontileset2`、`font-fusion-pixel`。

### 7.4 素材入库 PR 审核“六步法”（在 `[R-PIPE]` 五步法上补第 0 步）

0. **先问原创是否已覆盖**：`species_art.ron`/`biome_art.ron`/`icon_registry.ron` 模板 + 部件 + ramp 能否直接画？外部素材只解决“缺参考/缺占位/缺测试语料”，不替代 `[R-PIPE]` T0 原创；
1. **留证**：抓页面 + 包内 `LICENSE*`/`README*`/`License.pdf` 到 `LICENSES/<source_id>/`，记 `fetched_at`、`sha256`、`author`、`source_url`；ich 自定义许可须保存正文 License 段纯文本摘录；
2. **读许可字段**：先看标准字段（itch “Asset license”、OGA “License(s)”、Kenney “CC0 License”、仓库 LICENSE），再读正文 License/Attribution 段；多许可列全并 `license_chosen`；CC-BY 3.0 检出即拦；
3. **过白名单**：`CC0 / OGA-BY 3.0+ / CC-BY 4.0` 才自动通过；自定义/CC-BY 3.0 须 `approved_by` 非空 + 记录理由，否则 CI 失败；
4. **改造 + 质量门**：调色板映射（OKLab）→ 重描边 → 限色 → 锚点/透明边 → ART-T01/T07/T23/T24；记录 `modified` 与 `modification_note`；
5. **登记与署名**：写入 `SOURCES.csv`，由脚本生成 `CREDITS.csv`、`THIRD_PARTY_NOTICES.txt`；UI Credits 屏文本测试覆盖全部 `attribution_text`（含作者要求额外句式，如 DawnBringer、Lanea Zimmerman）；
6. **预算与去重**：单包只选 ≤N 件入图集（建议：图标 ≤32、瓦片 ≤64、角色 ≤8），同源近重复轮廓去重（M-06）；`pack_atlas --report` 复核页占用率 ≥75%。

### 7.5 下载/入库优先级建议（可直接排期）

| 优先级 | 内容 | 理由 | 建议下载到 |
|---|---|---|---|
| **P0 立即**（CC0，占位+测试夹具） | Kenney Tiny Dungeon/Tiny Town/Roguelike-RPG pack、0x72 DungeonTileset II、ArMM1998 Zelda-like、Ninja Adventure（选用子集）、Buch Colony sim assets+Extended、Jetrel 16×16 items、Fleurman Tiny Characters、Blarumyrran Dragons、Kenney Pixel UI Pack、Pixel Adventure 1（动画时序对照） | 零署名、零法律负担；提供 autotile、9-slice、动画帧、16×16 图标真实样本，可直接喂 ART-T01/T02/T07/T19/T23 与 `adopt_pack` 单测 | `assets/art/licenses/LICENSES/<source_id>/` 只存许可与快照；素材本体放 `tools/art/testdata/external/`（不进发行 atlas） |
| **P1 采用底**（OGA-BY/CC-BY 4.0，须署名） | Sharm Tiny 16 Basic、DawnLike、Zoria、tapatilorenzo LPC bears/deer/lions、Redshrike 16/16×24/32×32 enemies、Fox/Wolf、Cabbit 24×32、wulax LPC（OGA-BY 3.0 选项）、Kyrise 16×16 icons、gnola14 496 icons（CC0 其实可放 P0）、Pixel Parchment UI、RPGui HUD、LimeZu Serene Village revamped、1,500 Slimes（仅测试语料） | 尺寸/动画节奏（100 ms）与蓝图最接近；改造后可作为非 T0 物种/UI/图标的“派生底”，全部须调色板映射与署名 | 按 §7.2 流程，入 `assets/art/src/...` + `SOURCES.csv` |
| **P2 仅参考**（不下载或只存链接与截图笔记） | Toen's（CC-BY 3.0）、Game-icons.net（CC-BY 3.0）、Ravenmore、700+ RPG Icons、Caitos/LimeZu Modern/CraftPix Freebie/Tiny Swords 当前包/Anokolisa/Penzilla、商业游戏 | 盘外或自定义/付费；只看构图、配色、UI 布局、动画节奏，不把文件放进仓库 | 仅 `web_refs/ext-artpacks/SOURCES.md` 记录 |
| **P3 永不** | BAN-01…BAN-10 | 许可/版权红线 | — |

---

## 8. 对蓝图 10/11/25 章与 `ART_CONTENT_PIPELINE_PLAN.md` 的修改建议（APK-01…APK-26）

| 编号 | 落点 | 建议 | 依据 / 优先级 |
|---|---|---|---|
| APK-01 | 25 §6.5 / ART_T20 / `SOURCES.csv` | 增 `license_options[]`、`license_chosen`、`approved_by`、`snapshot_dir`；明确多许可优先级 `CC0 > OGA-BY 4.0 > OGA-BY 3.0 > CC-BY 4.0`；新增枚举 `CC-BY-3.0-OUT`（默认拦截）与 `custom:<id>`（需 approved_by） | [APK-S31/S39/S70]；P0 |
| APK-02 | 25 §6.5/§0.2 | 明文写“**CC-BY 3.0-only 不在白名单**”：Game-icons.net、Toen's、Ravenmore、700+ RPG Icons、Various inventory 24px、Deer Rework 等默认禁入；需主进程裁决 Q-APK-01 后才可解锁 | [APK-S06/S57/S60/S61/S62]；P0 |
| APK-03 | 25 §6.5 示例 | 把 LPC 从“一律禁”改为“**LPC Base Assets（CC-BY-SA 3.0/GPL 3.0）禁**；列有 OGA-BY 3.0 选项的 LPC 衍生包可按 OGA-BY 3.0 采用（例 wulax `[LPC] Medieval fantasy character sprites`）” | [APK-S05/S70]；P0 |
| APK-04 | 25 §1.5 | Fusion Pixel 更新为 release `2026.11.10`；记录 12px 比例 38,213 字符、CJK 19,546/20,992（93.11%）、Hangul 100%；指定取 `zh_hans` 比例 12px 单 TTF（不从 48.88 MiB 整包装入），大小以解压实测回填 `ART-T36/B9` | [APK-S102–S104]；P0 |
| APK-05 | 25 §1.5 | Ark Pixel 从“备选”降级为“仅缺字回退”；注明 12px CJK 89.15%（18,715/20,992）、16px 已废弃（最后版本 2026.09.01）、其 README 自荐 Fusion；不再规划 Ark 16px | [APK-S105–S107]；P0 |
| APK-06 | 25 §1.5 | 字体表补 DotGothic16（OFL-1.1，ja 16px 回退）与 Unifont（16px 候选，许可/路径待核）；Cubic 11 注明繁体取向（常用國字 4,808/Big5 5,401），只作 zh-Hant 回退；Zpix 一行补“单产品 $1000/RMB 7000、禁修改” | [APK-S108–S110/S113]；P1 |
| APK-07 | 25 §1.5 / 11 章字体 | Bevy 用 TTF 精确 12/24 px、`FontSmoothing::None`；位图 strike（ms.bitmap.ttf/otb）在 Bevy 的可用性标 `[待验证]`；把“按 UI 文案+图鉴词表子集化并 CI 测字形覆盖”写成 ART-T 自动项（覆盖 Fusion/Noto 两者） | `[R-PIPE]` §1.5；P0 |
| APK-08 | 25 §1.5 | 字体许可清单落到 `THIRD_PARTY_NOTICES.txt`：Fusion Pixel（OFL-1.1+MIT，OFL 文本必须随包）、Noto（OFL）、JetBrains Mono（OFL）、DotGothic16（OFL）；保留名与“禁单独出售字体”写入 README | [APK-S102/S110–S112]；P1 |
| APK-09 | 25 §6.5 / 10 东 §7.4 / 13 章 | 调色板补充结论：Lospec 10 个常见盘页面/API **无 license 字段** → 不得把 Endesga 32/Sweetie 16/PICO-8/DB16/DB32/AAP-64/Resurrect 64 等写成“CC0 可用”；维持自建 P01–P64 为唯一默认；参考盘仅致谢（DawnBringer 需署名） | [APK-S121–S127]；P0 |
| APK-10 | 25 §3 生物素材 / §6.4 | 增“外部素材改造流程”为 `tools/art/adopt_pack`（§6.2 八步）：OKLab 最近色/保序 ramp 映射、1 px P02 重描边、限色、透明边、修改记录；写进 `make art` 前置步骤与 `art.lock.json` 的 `source_id/modification_note` | 本文 §6.2；P1 |
| APK-11 | 25 §0.2/§6.4 | 明确外部包只能做三件事：M0–M1 占位与测试夹具、非 T0 参考、CC-BY/OGA-BY 改造底；**禁止 bulk import**（Kenney Roguelike/RPG 1,700 件、496 icons、1,500 slimes 只按子集登记） | 本文 §0.1/§7.5；P0 |
| APK-12 | 25 §6.2 工具表 | 补 Piskel（Apache-2.0）、oxipng（MIT，P0 压缩步骤）、ImageMagick（ImageMagick License）、Leshy（免费在线未标许可，不进构建）、pngquant（有损，像素禁用）、Scenario（未核，不进入流程） | [APK-S114–S119]；P1 |
| APK-13 | 25 §6.2/§6.6 | AI 工具条目：PixelLab/Retro Diffusion 明确“输出归用户但只作草稿”；Scenario 待核；增“AI 草稿→人工修订两版留档 + `ai_prompt_digest`”与 T0 0% 自动检查（已有 ART-T21，补 Scenario 白名单限制） | [APK-S119]；P1 |
| APK-14 | 25 §4.1 地形 | 增“外部地形包对照样本”表：Kenney Roguelike/RPG、0x72、Colony sim、Zelda-like、DawnLike、Sharm Tiny 16；明确它们均非 dual-grid/blob，581 帧仍自产；可借 Sharm 的 8×8 角块思路与 DB 限色法 | 本文 §1；P1 |
| APK-15 | 25 §3.1/§3.4 | 生物对照表：16×24 对齐 Redshrike；4 向→3 向+翻转的转换代价（LPC/Stendhal 4 向不可直接喂 `flip` 管线）；100 ms 动画（tapatilorenzo、Tiny 16、Tiny Swords）与 D-ART-04 一致，Pixel Adventure 50 ms 必须重采样 | [APK-S35/S41/S75/S79]；P1 |
| APK-16 | 25 §3.2/§6.4 | 1,500 Slimes 只作 T2/T3 变体语料与 M-06 轮廓哈希压测：展示“1,500 唯一轮廓”代价；最终入包的 T2 变体仍须 `variants[]` 白名单（T0 ≤6、T2 ≤2） | [APK-S46]；P2 |
| APK-17 | 25 §6.5 禁例表 | 增 itch 自定义许可清单（Tiny Swords 当前包、LimeZu Modern Interiors/Exteriors、Cainos、CraftPix Freebie、finalbossblues Wolf Pack、Anokolisa）为“条件/灰名单”；增“Tiny Swords 旧版 CC0 文件”标注：使用前须解压核 LICENSE，且 64×64 网格不作为 16 px 底板 | [APK-S79/S84–S87/S94–S99]；P1 |
| APK-18 | 25 §6.5 | Sprout Lands / Sprout Lands UI / Mystic Woods：把“可商用不可再分发”修正为“**免费版仅非商用**；付费版可商用、禁再分发、须署名”；`BAN-04` 进 ART-T20 拒绝集 | [APK-S81–S83]；P0 |
| APK-19 | 25 §5.1/11 章 | UI 参考来源：Kenney Pixel UI Pack（9-slice 30 个独立 PNG）、Pixel Parchment（CC-BY 4.0）、RPGui HUD（CC-BY 4.0）、LimeZu UI（自定义）；Input Prompts（CC0，1,500 件 64×64）可作手柄提示图标来源 | [APK-S25/S28/S63/S64]；P1 |
| APK-20 | 25 §5.2/图标 | 图标候选：Jetrel 16×16（CC0）、gnola14 496（CC0）、Kyrise 16×16（CC-BY 4.0）；Game-icons.net 仅草稿剪影（CC-BY 3.0 盘外 + D-ART-06 SVG 不入库）；保持“每图标 ≤16 色、1 px P02 描边、32×32 网格” | [APK-S55/S58/S59/S06]；P1 |
| APK-21 | 25 §7.2 ART-T20 | 自动校验扩展：`source_id` 正则；LICENSE 快照目录非空；`license_chosen ∈ {CC0-1.0, OGA-BY-3.0, OGA-BY-4.0, CC-BY-4.0}`；`license_chosen ∈ license_options`；`modified=true → modification_note 非空`；多许可未选白名单项=失败；自定义许可缺 `approved_by`=失败；`sha256` 与快照一致；Credits 屏包含所有 attribution_text | 本文 §7.3/§7.4；P0 |
| APK-22 | 25 §7.2 ART-T21 | 增 `ai_tools` 白名单（pixellab/retrodiffusion/scenario 需已审 ToS），T0 关键轮廓帧 `human_redrawn=true`；总比例按直接像素计；两版源文件留档路径 `src/ai_drafts/`（git LFS） | `[R-PIPE]` §6.6；P1 |
| APK-23 | 25 §7.2 ART-T01/T23 | 增测试夹具（CC0 测试语料）目录 `tools/art/testdata/external/<source_id>/expected/*.json`：对同一输入跑 `adopt_pack`，断言输出色域 ⊆ P01–P64、单帧色数、描边占比 ≥25%、左上/右下亮度比 >1.15；作为回归基准 | 本文 §6.2/§7.5；P1 |
| APK-24 | 25 §6.1 目录 / 10 章 | 目录树增 `tools/art/testdata/external/`（不入 atlas）、`assets/art/licenses/LICENSES/<source_id>/` 快照内容规范（page_snapshot.html、excerpt.txt、LICENSE 原文件、sha256.txt）；`assets/art/README.md` 三段声明模板 | 本文 §7.3；P1 |
| APK-25 | 10 章 §7.7 / 25 附录 | 增加“**外部素材黑名单与风格参考边界**”表（WorldBox、Sea of Stars、Stardew Valley、Eastward、Hades、Kingdom Two Crowns、Octopath、RimWorld、Songs of Syx、Tiny Glade、Shattered Pixel Dungeon），并写“只读公开规格与原则，禁止下载/解包/描摹/像素化重绘/作 prompt 或 init image”（与 §0.2 不变量 1 同文） | `[R-PIPE]` §0.2；P0 |
| APK-26 | 25 §6.5/§7.1 人工闸 | 人工闸检查单加 4 项：① 新增外部素材是否先证明“原创模板无法覆盖”；② 是否只选子集而非整包；③ 是否已记录 `license_options` 与选择；④ 署名是否包含“额外要求”（Lanea Zimmerman、DawnBringer、surt、MrBeast 等） | 本文 §7.4；P1 |

### 开放问题（Q-APK-01…Q-APK-09）

| 编号 | 问题 | 倾向 |
|---|---|---|
| Q-APK-01 | 是否把 CC-BY 3.0-only（Game-icons.net、Toen's、Ravenmore、700+ RPG Icons 等）纳入白名单？若纳入，如何满足 anti-DRM（Steam 属技术保护措施）？ | 倾向不扩：保持“CC0 / OGA-BY 3.0+ / CC-BY 4.0”；CC-BY 3.0 仅参考。若业务确需 Game-icons.net 图标草稿，可人工重绘为原创 32×32 像素而不沿用其线条（仍须律师视域确认） |
| Q-APK-02 | 自定义“可商用但禁再分发”的 itch 素材（Tiny Swords 当前包、LimeZu、Cainos、CraftPix Freebie）是否允许作为改造底入主线？ | 倾向禁入白名单：只在“购买版 + 游戏内呈现 + 不发布源文件 + 逐包 approved_by + 快照”下按条件允许，且不进核心 T0；T0 必须原创 |
| Q-APK-03 | 是否采购 Tiny Swords 旧版 CC0 / Sprout Lands premium / LimeZu Serene Village（CC-BY 4.0）作参考或改造底？ | 倾向只用 CC-BY 4.0 的 Serene Village；Sprout Lands 免费版禁；其他不采购（预算留给原创/外包） |
| Q-APK-04 | 哪些 OGA/itch 包列入“正式采用底”清单（P1）？ | 倾向 CRE-02/08/22/25、TER-13/15/26、BIU-04/07/08/09/10/11（共 13 包，均 CC0/OGA-BY/CC-BY 4.0） |
| Q-APK-05 | `adopt_pack` 的色差阈值与“逐瓦片 8 色”是否可放宽到 10 色？ | 倾向严格按 `[R-PIPE]` M-01/M-17：瓦片 ≤8；OKLab ΔE 阈值先以 500 个样本标定再定（默认最大欧氏 OKLab 距离 0.06，[待验证]） |
| Q-APK-06 | 字体子集范围：只 UI 文案，还是含图鉴/编年史全量动态文本？ | 倾向“运行时全量简体（Fusion 12px zh_hans）+ 文案子集化到图鉴词表”；两档并存会增字体图集，须 B9 实测后定 |
| Q-APK-07 | 是否仍保留 Ark Pixel 为回退？16px 回退选 Unifont 还是 Noto/像素化？ | 倾向 Ark 仅缺字回退；默认无 16px 档；Unifont 待核许可与覆盖后再议 |
| Q-APK-08 | AI 工具（PixelLab/Retro Diffusion/Scenario）是否列入正式采购？ | 倾向保持“可选、不进构建依赖、不入库原图”；Scenario 未核前不采购 |
| Q-APK-09 | 旧版 Tiny Swords “CC0 Licensed” 文件是否可作为 CC0 语料？ | 倾向：先解压核 LICENSE 文本与包内作者声明；若确为 CC0 可作 P0 语料（但 64×64 网格与 16 px 管线不符，不入 atlas） |

---

## 9. 来源与局限

- **主要来源**：`web_refs/ext-artpacks/SOURCES.md`（APK-S01…S128，全部 2026-12-17 抓取）；Kenney 20 个像素包页面 + support；OpenGameArt 高级搜索（CC0/CC-BY 3.0/CC-BY 4.0/OGA-BY 3.0/OGA-BY 4.0/CC-BY-SA 3.0 过滤）+ 50 余个条目页；itch.io 创作者页与 30 余个素材页；GitHub：Fusion Pixel/Ark Pixel/Cubic 11/Zpix/DotGothic16/JetBrains Mono/Sarasa/Piskel/oxipng/pngquant/ImageMagick；Lospec 9 个调色板页面 + Endesga 32 JSON；Game-icons.net、CraftPix、Tarrasque.io、Shattered Pixel Dungeon LICENSE。
- **局限与未核实**：① 各包**压缩包内**的 LICENSE/README 本次未逐一解压（页面/元数据已核，入库前必须按 §7.4 步骤 1 再核）；② Scenario、Unifont、Silver、Paleto 未取到正文；③ itch 页面 “Asset license” 元数据对自定义许可不显示，只能依赖正文，正文可能随作者更新漂移（快照+日期是唯一可复现办法）；④ OGA 搜索结果只取前 24 条/查询，不是全集；⑤ 候选包体量/尺寸为页面描述值，未逐个下载验证像素级细节（如非透明率、色数）；⑥ 调色板“颜色是否受版权保护”因法域而异，本报告只给出保守合规路线（自建盘+参考致谢），不构成法律意见。
- **明确不做**：不下载/不存档任何商业游戏素材；不把任何本报告候选包直接写入 `assets/` 或 `palette.ron`；不修改 `repos/`；不改除指定三文件与 INBOX 追加之外的任何文件。
