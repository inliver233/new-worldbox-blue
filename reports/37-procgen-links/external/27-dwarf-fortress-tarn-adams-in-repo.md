# 外部资料卡 27：核查报告——《矮人要塞》Tarn Adams、Metadata-driven RAWs、抽象层级、Story Sifting 是否在仓库中？

本卡回应任务关注点，给出可复现的核查证据，**不引入仓库外未经抓取的说法**。

## 核查方法
1. 对仓库唯一文件 `repos/37-procgen-links/README.md`（56 行、42 个 URL）做大小写不敏感检索：关键词 `dwarf`、`tarn`、`rimworld`、`worldbox`、`sifting`、`metadata`、`raw`（`raw` 可匹配 URL 中的 `raw.githubusercontent` 等噪声）。命中数：**0**。
2. 对 `README.md:6` 指向的 `resources.json`（308 条，`external/_raw/resources.json`）做同样检索：
   - `dwarf` 命中 5 处字符串，对应 3 条资源（见 `external/25-procgenspace-resources-json.md`）：两条 GDC 演讲《Dwarf Fortress, Moon Hunters, and Practices in Procedural Generation - Part 1/Part 2》与一条题为《Dwarf Fortress》的演讲；标签均为 Levels/Map/Narrative/Simulation 等。
   - `tarn`、`sifting`、`story sift`、`metadata` 命中数：**0**。
3. 对本次成功抓取的全部外部正文（`external/_extracted/*.md`）检索：`dwarf fortress` 仅出现在 3 处二手提及：
   - `external/_extracted/33.md:12`（neighborly 的 README：列 Dwarf Fortress、RimWorld、WorldBox 等为灵感来源）；
   - `external/_extracted/34.md:8`（Village 的 README：“Heavily inspired from the history generation system Dwarf Fortress”）；
   - 无任何页面出现 “Tarn Adams”、“Story Sifting”、“Metadata-driven RAWs”、“抽象层级低一层”。

## 结论
- **这份 `procgen_links` 清单本身不含任何 Dwarf Fortress 官方/开发者资料，也不含 Tarn Adams 的模拟原则、Metadata-driven RAWs、抽象层级或 Story Sifting 条目。** README 的 42 条链接集中在：链接集合/维基（5）、从业者博客（11）、程序化历史与社会模拟项目（7，其中含 Gemini/LLM 的 generative_agents）、球面几何与行星地图（12 左右的去重条目）、GPU 着色器演示（6）。
- 主题最接近的条目是：
  1. `README.md:33` neighborly：README 明列 Dwarf Fortress / RimWorld / WorldBox 为灵感来源，并以“低精度社会模拟模拟数百年历史”为核心能力（`external/_extracted/33.md:12,22`）；
  2. `README.md:34` Village：README 明言“Heavily inspired from the history generation system Dwarf Fortress”（`external/_extracted/34.md:4-8`）；
  3. `README.md:6` → resources.json 条目 187/188/193 的 Dwarf Fortress 演讲（仅有标题与 URL，无摘要文本）。
- 因此，本报告**不编造** Tarn Adams 原则的“仓库原文”。[推断] 若主进程需要在同一主题下补齐 Tarn Adams 原则 / Story Sifting，应把它作为本清单的缺口项，在研究地图中标注为“需另找一手来源（Bay12 官方博客、GDC 演讲录像、DF 的 raw 文件结构文档）”，而不是归因于此仓库。

## 可迁移结论（对学习地图）
- 对自研 WorldBox-like 的“历史生成/叙事”学习路径：本清单给出的入口是 `neighborly` → `Village` → `generative_agents` → `Songs of the Eons` → `Worlds/WorldHistorySim`；DF 风格的历史生成要点需通过 neighborly/Village 的二手实现反推，或另行补充一手资料。
- 对“Metadata-driven RAWs / 数据驱动”主题：本清单的替代入口是 `resources.json` 的 tags（`Narrative` 11、`Simulation` 4 等）与 neighborly 的插件契约（`load_plugin(sim)`，`external/_extracted/33.md:118-127`）、Worlds 的 Mod 支持（`external/_extracted/29b.md:26`）、SotE 的可调生成参数（`external/_extracted/31.md:36`）。

## 原文摘录
> 仓库 README 全文仅 2 行说明 + 4 个二级标题 + 42 条链接，无正文段落（`repos/37-procgen-links/README.md:1-56`）。

## 局限
- 本地 `repos/37-procgen-links` 为浅克隆（`git rev-list --count HEAD` = 1）；GitHub API 显示上游共 10 次提交（2023-05-28 至 2026-03-08），本次未读取历史版本内容，无法排除早期版本曾含相关条目。
- resources.json 的 3 条 DF 演讲仅抓取了 JSON 元数据，未抓取 YouTube 页面/字幕，无法判断其具体内容中是否提到 Metadata-driven RAWs 或 Story Sifting。
