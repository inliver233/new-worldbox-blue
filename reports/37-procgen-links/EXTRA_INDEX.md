# 37-procgen-links EXTRA_INDEX — 全部额外文档登记

> 主文件：`REPORT.md`（含 0–15 章 + 第 16 章分类必读 Top/检索地图）与 `SUMMARY.md`（导航摘要）。以下为除这两个主文件外的全部本报告产物（相对 `reports/37-procgen-links/`），每行格式：`相对路径 — 一句话内容 — 中文字符数`。中文字符数由 `[一-龥]`（U+4E00–U+9FFF）统计，与 `workspace/scripts/audit_deep.mjs` 同口径。

## 一、顶层文档

- `ESSENCE.md` — 精华提炼卡 12 条（机制+洞察+可迁移模式+边界代价+对自研落点） — 3803 字
- `APPENDIX.md` — 附录：字段表/常量表/8 段公式伪代码/端到端链路/110 条锚点索引/术语/未验证清单 — 4496 字
- `READING_LOG.md` — 逐文件精读台账（仓库 README + 抽取正文 + 证据卡 + 工具 + notes），含未读原因 — 1441 字

## 二、外部资料证据卡（27 篇）与状态表

- `external/01-redblob-planet-generation.md` — Red Blob 球面星球生成：板块随机填充/阈值造山/群系/河流证据卡 — 935 字
- `external/02-redblob-delaunay-voronoi-sphere.md` — Red Blob 球面 Delaunay+Voronoi：立体投影、南极补点、质心替代外心 — 725 字
- `external/03-redblob-square-tiling-sphere.md` — Red Blob 球面方形瓦片：柏拉图立体对比、跨面坐标、失真三不可兼得 — 894 字
- `external/04-redblob-planetary-dungeon.md` — Red Blob 行星地牢：tile id 编码、房间/门解耦、wrapTileId 旋转表 — 881 字
- `external/05-extremelearning-fibonacci-sphere.md` — Extreme Learning 斐波那契球公式与 ε 阶梯表（Wayback 抓取） — 713 字
- `external/06-catlikecoding-cube-sphere.md` — Catlike Coding Cube Sphere：Side 结构、替代映射公式、角点失真 — 628 字
- `external/07-acko-making-worlds-1.md` — Acko Making Worlds 1：quadcube 选型与 chunked LOD 四叉树 — 725 字
- `external/08-acko-making-worlds-intro.md` — Acko Making Worlds 引言：Ogre/C++ 实时星球目标（短文） — 445 字
- `external/09-willmott-tech-notes.md` — Willmott Tech Notes：Spore cube map 大圆性质、单遍高度图阴影 — 821 字
- `external/10-patrickcelentano-planet-sim-1.md` — Celentano planet-sim Part 1：Voronoi→compute shader→SPH 与内存教训 — 704 字
- `external/11-davidar-sim-glsl.md` — davidar GLSL 星球：陨坑/板块/侵蚀/气候/生态全套公式 — 838 字
- `external/12-azgaar-biomes.md` — Azgaar 群系生成：温度/海拔公式、100×10 矩阵、22 种群系（二级文） — 726 字
- `external/13-forhinhexes-tectonics-rain.md` — for h in hexes 板块边界类型学与地形降水公式（二级文） — 682 字
- `external/14-heredragonsabound-home.md` — Here Dragons Abound：保守式 vs 创造式生成器与规则温度权重 — 745 字
- `external/15-boristhebrave-fractal-jittered-voronoi.md` — BorisTheBrave 分形抖动 Voronoi 与 NetHack 矿洞 CA（二级文） — 602 字
- `external/16-worldhistorysim-worlds.md` — Worlds/WorldHistorySim：8 档速度、高度图映射、政体/Mod、On hold — 544 字
- `external/17-songs-of-the-eons.md` — Songs of the Eons 0.2：板块/气候/水文/土壤/植被/雪分层清单 — 707 字
- `external/18-neighborly.md` — neighborly：低精度社会模拟、ECS、插件契约、caveats、已归档 — 554 字
- `external/19-village.md` — Village Simulator：受 DF 历史生成启发、OCEAN 人格、favor 关系 — 363 字
- `external/20-generative-agents.md` — Generative Agents：双服务器、10 秒/步、存档/分叉/回放、LLM 限流 — 417 字
- `external/21-undiscoveredworlds-river-flow.md` — Undiscovered Worlds：河流流量必须 12 个月逐月累计 — 572 字
- `external/22-gaseous-giganticus.md` — Gaseous Giganticus：气态巨行星 cubemap；加流体未显著改善观感 — 326 字
- `external/23-earthgen-old.md` — Earthgen：二十面体六边形瓦片、干旱度→植被密度、32 季 — 475 字
- `external/24-redblobgames-home-amit-patel.md` — Red Blob Games 首页与 Amit Patel 教学理念（附 Pinboard 验证码记录） — 479 字
- `external/25-procgenspace-resources-json.md` — resources.json 结构分析：308 条、字段/medium/tags 统计、DF 相关 3 条 — 395 字
- `external/26-directory-site-cards.md` — 目录/工具型条目速览：PCG Wiki、RogueBasin、donjon、Job Talle 等 — 479 字
- `external/27-dwarf-fortress-tarn-adams-in-repo.md` — 核查报告：本仓库不含 Dwarf Fortress/Tarn Adams/Story Sifting 条目 — 604 字
- `external/_status.md` — 42 条 URL 全量核验表（状态/归类/备注/卡片路径）与汇总统计 — 1039 字

## 三、Agent Notes（write-notes-like-deepseek 结构化记录，5 篇：4 implemented + 1 rejected，两条 verify 均 ok）

- `notes/implemented/architecture/2026-12-17-graph-first-sphere-world.md` — 以 Voronoi 区域图而非栅格作为球面世界生成核心数据结构 — 914 字
- `notes/implemented/feature/2026-12-17-conservative-first-generator.md` — 世界生成器默认保守规则 + 可调 temperature 权重 — 993 字
- `notes/implemented/process/2026-12-17-evidence-card-with-anchors.md` — 证据卡逐句标注抽取行号 + 缺口单列核查卡不补写 — 1001 字
- `notes/implemented/process/2026-12-17-link-health-verification.md` — 用“可达性+正文可读性+主题相关性”三指标核查链接清单 — 901 字
- `notes/rejected/process/2026-12-17-attribute-df-principles-to-repo.md` — （rejected）把本清单当作 DF/Tarn Adams 原则一手资料——已否 — 527 字

## 四、原始抓取与抽取正文（external/_raw、external/_extracted）

- `external/_raw/` — 原始抓取 HTML/JSON（53 个文件；含 `37_wayback.body`、`resources.json`、`_status.tsv`），非中文文本，0 字
- `external/_extracted/` — 由 `tools/extract.py` 抽取的正文文本（52 个 `.md` + `_meta.json`；编号对应 README 行 URL 序号，`29a/29b` 为 README 行 29 两个 URL，`37` 为 Wayback 版，`90–95` 为二级抓取，`51b` 为 Wayback 原始响应）— 抽取正文，供行号锚点复核 — 294 字
- `external/_status.tsv` — 42 条 curl 原始状态行（idx/url/http_code/size/content_type/url_effective）— 制表符分隔，0 字

## 五、工具与抓取记录

- `tools/check_one.sh` — 单条 URL 的 curl 状态检查脚本（-L -m 30 -A UA，输出 4 字段）— 0 字
- `tools/extract.py` — BeautifulSoup/lxml 正文抽取脚本（候选选择器 → markdown-ish 文本 → _meta.json）— 2 字
- `tools/links.tsv` — 从 README 正则提取的 42 行清单（行号\tURL\t标签），非 md — 0 字

## 六、补充说明

- 所有外部正文为网络抓取留存，仅用于内部分析与短引文；版权归原作者。
- 状态统计：直连 HTTP 200=34、402=1（README:8）、TLS 失败转 Wayback=1（README:37）、403=6（README:51-56）；可达 35/42，可读且主题相关 32/42（见 `external/_status.md`）。
- 本报告所有“锚点”格式为 `repos/37-procgen-links/README.md:<行>` 或 `external/_extracted/<NN>.md:<行>`，可在本目录内直接复核。

## 七、主文件字数（供参考）

- `REPORT.md` — 主报告/摘要（不在“额外文档”统计内）— 10952 字
- `SUMMARY.md` — 主报告/摘要（不在“额外文档”统计内）— 1219 字
