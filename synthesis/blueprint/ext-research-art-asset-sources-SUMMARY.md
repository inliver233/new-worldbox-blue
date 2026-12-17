# 扩展调研摘要：合法像素素材包、字体、工具与调色板

> 主报告：`synthesis/blueprint/ext-research-art-asset-sources.md`（约 8,700 中文字）；来源台账：`web_refs/ext-artpacks/SOURCES.md`（APK-S01…S132，访问日期 2026-12-17）。分工：`[X-AT]` 管工具/许可框架，本文给逐包可查的候选清单与入库建议。

## 核心结论

1. **候选规模**：登记素材包/条目 82 条（地形 32 / 角色生物 28 / 建筑物品 UI 特效 22），另有字体 10、工具 16、调色板 10、禁例 10。许可分布：CC0 41 条、OGA-BY/CC-BY 4.0 25 条、CC-BY 3.0-only 5 条、自定义/非商用/灰名单 11 条。
2. **CC0 首选语料**：Kenney 20 个像素包（Tiny Dungeon/Tiny Town/Roguelike RPG 1,700 件等）、0x72 DungeonTileset II、Pixel Adventure 1/2、Treasure Hunters、Kings and Pigs、Ninja Adventure、Buch Colony sim assets（16×16 建筑三色变体）、ArMM1998 Zelda-like、Jetrel 16×16 items、Dragons、ansimuz Tiny RPG；全部可商用可改无需署名，适合 M0–M1 占位与 ART-T/T 测试夹具，不替代 T0 原创。
3. **最大许可陷阱=CC-BY 3.0-only**：Game-icons.net、Toen's Medieval Strategy（308 件 16×16）、Ravenmore、700+ RPG Icons 等均只有 CC-BY 3.0（含 anti-DRM），在现行白名单（CC0/OGA-BY 3.0+/CC-BY 4.0）之外，需主进程裁决；多许可包可选 OGA-BY 3.0，如 wulax LPC 角色包可按 OGA-BY 3.0 用（LPC Base 才是 CC-BY-SA/GPL 禁例）。
4. **itch 条款分层**：Tiny Swords 当前免费包可商用不可再分发（旧版文件标 CC0，64×64 网格）；Sprout Lands/Sprout Lands UI/Mystic Woods 免费版仅非商用；Serene Village revamped 元数据为 CC-BY 4.0；LimeZu Modern 系列、Cainos 为付费/自定义；Anokolisa 无 License 段仅评论表态→灰名单；CraftPix 站内 Freebie 自定义、OGA 上传为 OGA-BY 3.0。
5. **字体**：Fusion Pixel `2026.11.10` 12px 比例 38,213 字符、CJK 19,546/20,992（93.11%）、Hangul 100%，OFL 1.1+MIT；12px TTF 整包 zip 48.88 MiB 须只取 zh_hans 单 TTF。Ark Pixel 仅 26,181 字符、CJK 89.15%、16px 已废弃且 README 自荐 Fusion→降为回退。Cubic 11 繁体取向；Zpix 商用 $1000 且禁修改→禁；DotGothic16（OFL）可作日文回退。
6. **调色板**：Lospec 10 个常见盘页面/API 均无 license 字段，Endesga 32/Sweetie 16/PICO-8/DB16/DB32/AAP-64/Resurrect 64 等不能按 CC0 采用；维持自建 P01–P64（P60=#ff3b30）唯一默认，参考盘仅致谢；外部素材须按 OKLab 映射、1 px P02 重描边、限色与修改登记。
7. **建议**：APK-01…26（多许可优先级/CC-BY 3.0 拦截/LPC 纠正/字体数据/调色板/`adopt_pack` 流程/ART-T20 扩展到六步法等）+ Q-APK-01…09。

## 未核实/局限

Scenario、Unifont、Silver、Paleto 未取到正文；压缩包内 LICENSE 未逐一解压（入库前必核）；OGA 搜索非全集；Lospec 无许可字段。
