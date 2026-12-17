# 37-procgen-links 逐文件精读台账（READING_LOG）

> 说明：本项目仓库仅有 1 个文件（`repos/37-procgen-links/README.md`，56 行），已全文精读。为满足“精读核心文件数”精神，本台账把“精读”扩展到本报告抓取并持久化的外部正文（`external/_extracted/*.md`）、外部资料卡（`external/[0-9][0-9]-*.md`）、核验表与本报告工具脚本；所有“行数”为对应文件的真实行数。行号锚点均可在该文件内复核。

| 文件 | 行数 | 阅读方式(全文/分段/检索) | 覆盖子系统 | 提取的精华要点(1–3条) | 关键锚点 |
|---|---|---|---|---|---|
| `repos/37-procgen-links/README.md` | 56 | 全文 | 仓库全部 | 42 个 URL、三层分类（Link Collections/Wikis 5、Practitioner Blogs 11、World Generation 26 含 3 子簇）；无元数据；`README.md:29` 一行两 URL | `README.md:1-56`、`README.md:4,12,26,29` |
| `external/_status.tsv` | 42 | 全文 | 抓取状态 | 42 条 HTTP 结果：200×34、402×1、TLS 失败×1、403×6 | `external/_status.tsv:1-42` |
| `external/_status.md` | 56 | 全文 | 抓取状态/全量核验表 | 42 条逐条状态与归类；汇总可达 35/42、可读且主题相关 32/42 | `external/_status.md:12,33,46-51,55` |
| `external/_raw/resources.json` | 2578 | 分段+脚本统计 | 结构化二级索引 | 308 条、字段 title/url/medium/tags/game/pdf；无 description；41 个标签；DF 相关 3 条演讲 | `external/_raw/resources.json:2-9` |
| `external/_raw/_meta.json` | — | 全文 | 抽取元数据 | 每个抽取文件的 title/selector/chars 记录 | `external/_extracted/_meta.json` |
| `external/_extracted/39.md` | 267 | 全文 | 球面星球生成 | 板块随机填充 N=10–50；阈值 Δdistance<-0.75；三距离场；随机湿度捷径；河流图可复用；自承 bug 与参数锁死 | `external/_extracted/39.md:40,59-118,155-160,170,196` |
| `external/_extracted/38.md` | 80 | 全文 | 球面 Delaunay+Voronoi | 立体投影 + 未修改 2D Delaunay + 南极补点；质心替代外心；“改输入不改算法” | `external/_extracted/38.md:23-39,26,53,57` |
| `external/_extracted/41.md` | 120 | 全文 | 球面方形瓦片 | 柏拉图立体奇点表；cube→sphere 归一化；三类跨面；失真三不可兼得；NASA HEALPix/FV3 | `external/_extracted/41.md:27-36,66-73,92,118` |
| `external/_extracted/42.md` | 393 | 全文 | 球面地牢 | tile id `face·N²+x·N+y`；并行 vs 串行 BFS；门扫描 (room,room) 哈希表；wrapTileId 四种旋转；双轴 wrap 抛错；罗盘 | `external/_extracted/42.md:18-27,87-111,141-177,257-314,326-368` |
| `external/_extracted/37.md` | 260 | 全文 | 斐波那契球 | 公式与 Python 代码；canonical δ*=3.09；ε 阶梯表；δ* 最高 3.35；ε=0.36 平均最近邻最优 | `external/_extracted/37.md:23-43,104-122,154,189-199,219-223` |
| `external/_extracted/43.md` | 690 | 分段 | Unity Cube Sphere | Side 结构；顶点复用；每 quad 法线/切线；角点失真不可避免；替代映射公式 | `external/_extracted/43.md:90-92,192-220,601,632,679-686` |
| `external/_extracted/44.md` | 74 | 全文 | Making Worlds 1 | quadcube 选型；cube map 失真小于经纬网格；chunked LOD 四叉树；chunk 数据互不依赖 | `external/_extracted/44.md:30-42,44-58` |
| `external/_extracted/46.md` | 56 | 全文 | Willmott Tech Notes | Spore inflated cube map + Jacobian；cube 空间直线=球面大圆；高度图阴影单遍线性；CUDA 并行思路 | `external/_extracted/46.md:20-28,48-56` |
| `external/_extracted/49.md` | 130 | 全文 | Celentano planet-sim | Voronoi 多边形 CPU 瓶颈；compute shader 板块不形变；SPH 粒子；内存比算力贵 | `external/_extracted/49.md:29-49,53-100,106-107` |
| `external/_extracted/50.md` | 156 | 全文 | davidar 全流程 GLSL | 陨坑 5 层 LOD；流功率侵蚀；MSLP/温度/科里奥利；Lotka–Volterra；人类碳排放 | `external/_extracted/50.md:23-32,78-82,96-130,140-152,156` |
| `external/_extracted/91.md` | 114 | 全文 | Azgaar 群系 | 温度/海拔公式；100×10 矩阵 modifier=12；22 种群系表；作者自评 messy | `external/_extracted/91.md:41-43,48-52,61-83` |
| `external/_extracted/92.md` | 11 | 全文 | 板块边界类型学 | cOO/cOC/cCC/dOO/dCC 对应地貌 | `external/_extracted/92.md:3-12` |
| `external/_extracted/93.md` | 13 | 全文 | 地形降水 | ΔP=max(0,0.005z−7.6)；冰点以下不计液态降雨 | `external/_extracted/93.md:9,13` |
| `external/_extracted/15.md` | 28 | 全文 | Here Dragons Abound | 创意 vs 可接受权衡；组合失败率放大；反馈闭环幻觉；保守规则； `{0}/{10}/{50}` 温度权重 | `external/_extracted/15.md:7-28` |
| `external/_extracted/17.md` | 19 | 全文 | Undiscovered Worlds | 1/7 月不可外推；12 个月逐月向上游累计 | `external/_extracted/17.md:5-7,19` |
| `external/_extracted/94.md` | 168 | 全文 | 分形抖动 Voronoi | 分层 jittered Voronoi + 父链追溯；5×5/7×7 邻域；自适应停止半径 2√2·s | `external/_extracted/94.md:9-102,104-168` |
| `external/_extracted/95.md` | 22 | 全文 | NetHack 矿洞 CA | 40% floor + 4 遍 CA；Pass1 非缓冲；其余缓冲 | `external/_extracted/95.md:7-20` |
| `external/_extracted/29a.md` | 62 | 全文 | Worlds README | 高度图映射 -15000..15000 m；8 档速度；编辑器工具 | `external/_extracted/29a.md:7-13,38-48,55-62` |
| `external/_extracted/29b.md` | 70 | 全文 | WorldHistorySim itch | 特性列表；Mod 支持；On hold（2022-10）；MIT | `external/_extracted/29b.md:16-26,38,45,62` |
| `external/_extracted/31.md` | 74 | 全文 | Songs of the Eons | post-4X；板块/气候/水文/土壤/植被/雪/资源；0.3 才到人类社会；已停更声明 | `external/_extracted/31.md:14,23-27,31-42` |
| `external/_extracted/33.md` | 176 | 全文 | neighborly | 低精度社会模拟；ECS；插件 load_plugin(sim)；caveats（单聚落/单职业/无位置）；已归档 | `external/_extracted/33.md:8,12,19-38,118-127` |
| `external/_extracted/34.md` | 37 | 全文 | Village Simulator | 受 DF 历史生成启发；OCEAN 五维人格；favor 关系；configGlobals.py | `external/_extracted/34.md:6-8,13-37` |
| `external/_extracted/35.md` | 168 | 全文 | Generative Agents | 双服务器；10 秒/步；storage/forked simulation；replay/demo；LLM 限流挂起 | `external/_extracted/35.md:43-60,63-109,85,115-135` |
| `external/_extracted/10.md` | 352 | 全文 | RogueBasin 目录 | Implementation 栏目：Map/AI/FOV/Time/Extensibility 文章标题清单 | `external/_extracted/10.md:20-29,204-333` |
| `external/_extracted/7.md` | 77 | 全文 | PCG Wiki | PCG 定义（影响玩法的内容）；栏目入口 | `external/_extracted/7.md:12-34` |
| `external/_extracted/19.md` | 90 | 全文 | Red Blob 首页 | Amit Patel 自述；交互式讲解；站内待读条目列表 | `external/_extracted/19.md:4-41,45-66` |
| `external/_extracted/20.md` | 722 | 分段 | donjon | 工具清单（Markov 名称、分形世界、天气、地牢等） | `external/_extracted/20.md:8-30` |
| `external/_extracted/24.md` | 85 | 全文 | Job Talle | 文章列表（水力侵蚀、立方噪声、L-System、生态、群集） | `external/_extracted/24.md:4-84` |
| `external/_extracted/45.md` | 100 | 全文 | Gaseous Giganticus | 输入约 200×1200 PNG → 6 面 cubemap；加流体未显著改善观感 | `external/_extracted/45.md:13-39,61-68` |
| `external/_extracted/47.md` | 34 | 全文 | earthgen-old | 二十面体六边形 21872/196832 瓦片；风/湿度/干旱度→植被密度；32 季 | `external/_extracted/47.md:10,16-30` |
| `external/_extracted/48.md` | 11 | 全文 | Experilous（Wayback） | 快照为停更公告，非星球生成正文 | `external/_extracted/48.md:3-11` |
| `external/_extracted/30.md` | 19 | 全文 | Acko 引言 | Ogre/C++；实时星球目标；短文 | `external/_extracted/30.md:7-15` |
| `external/_extracted/21.md` | 3 | 全文 | Azgaar 首页 | 首页仅摘要，指引二级文 | `external/_extracted/21.md:1-3` |
| `external/_extracted/22.md` | 19 | 全文 | BorisTheBrave 首页 | 首页最新文为思维实验（非生成主题） | `external/_extracted/22.md:1-19` |
| `external/_extracted/16.md` | 31 | 全文 | forhinhexes 首页 | 首页最新文与主题无关 | `external/_extracted/16.md:1-5` |
| `external/_extracted/14.md` | 3 | 全文 | Nick's Blog | JS 动态页，仅 25 字符 | `external/_extracted/14.md:1-3` |
| `external/_extracted/9.md` | 7 | 全文 | Pinboard | 验证码页，不可读 | `external/_extracted/9.md:3` |
| `external/_extracted/8.md` | 7 | 全文 | nikiv wiki | 402 Payment required | `external/_extracted/8.md:1-3` |
| `external/_extracted/18.md` | 12 | 全文 | mewo2 | 已改为个人主页 | `external/_extracted/18.md:4-12` |
| `external/_extracted/23.md` | 10 | 全文 | Frozen Fractal | 首页最新：Around The World Part 26: Biomes | `external/_extracted/23.md:4-8` |
| `external/_extracted/51b.md` 等（51–56 空壳 + Wayback 429） | 3–729 | 检索 | Shadertoy | 403/429，无正文 | `external/_status.md:46-51` |
| `external/01-…-27-*.md`（27 篇） | 共 67655 字符/中文字符 16979 | 全文（本报告撰写） | 外部资料证据卡 | 每篇含对应 README 行、抓取状态、要点、公式、摘录、局限；锚点逐条回填 | `external/01-redblob-planet-generation.md:1-38` 等 |
| `tools/check_one.sh` | 12 | 全文 | 抓取脚本 | curl -L -m 30 -A UA 输出 http_code/size/content_type/url_effective | `tools/check_one.sh:1-12` |
| `tools/extract.py` | 130 | 全文 | 抽取脚本 | BeautifulSoup+lxml；候选选择器；转 markdown-ish；_meta.json | `tools/extract.py:1-130` |
| `tools/links.tsv` | 42 | 全文 | 链接清单 | 行号/URL/标签（label 部分为空） | `tools/links.tsv:1-42` |
| `notes/implemented/process/2026-12-17-link-health-verification.md` | 17 | 全文 | Agent Note | 三指标核查（可达/可读/相关）与 34/1/1/6 数字 | 同左 |
| `notes/implemented/architecture/2026-12-17-graph-first-sphere-world.md` | 16 | 全文 | Agent Note | 图（Voronoi 区域邻接）而非栅格作为球面世界核心 | 同左 |
| `notes/implemented/process/2026-12-17-evidence-card-with-anchors.md` | 16 | 全文 | Agent Note | 证据卡逐句锚点 + 缺口核查卡 | 同左 |
| `notes/implemented/feature/2026-12-17-conservative-first-generator.md` | 17 | 全文 | Agent Note | 生成器默认保守规则 + temperature 权重 | 同左 |
| `notes/rejected/process/2026-12-17-attribute-df-principles-to-repo.md` | 19 | 全文 | Agent Note（rejected） | 不得把 DF/Tarn Adams 原则归因于本仓库 | 同左 |
| `APPENDIX.md` | 494 | 全文（本报告撰写） | 附录 | A 字段表、B 常量表、C 公式/伪代码 8 段、D 端到端链路、E 110 条锚点、F 术语、G 未验证清单 | `APPENDIX.md:1-494` |
| `ESSENCE.md` | 137 | 全文（本报告撰写） | 精华卡 | 12 条精华（机制+洞察+可迁移模式+边界+落点） | `ESSENCE.md:1-137` |

## 未读文件与原因

- **`repos/37-procgen-links/.git/`**：不读（git 内部对象；`git log -1` 与 GitHub API 已取到 commit/历史元数据）。
- **`README.md:51-56`（Shadertoy 6 条）**：直连 HTTP 403（Cloudflare），Wayback 返回 429 或压缩响应未解码；未取得 GLSL 源码，统一归入 `external/_status.md:46-51` 的不可读项。
- **`README.md:8`（nikiv wiki）**：HTTP 402，不可读；`README.md:9`（Pinboard）验证码页，不可读；`README.md:14`（Nick's Blog）为 JS 动态页，静态抽取仅 25 字符；`README.md:18`（mewo2）站点已改为个人主页，原始博客内容不可得。
- **`README.md:48`（Experilous Wayback）**：快照内容为停更公告而非星球生成文章；其真实文章（`external/_extracted/39.md:238` 的链接）未再追抓，列为未验证项。
- **外部二级文章**：Here Dragons Abound 除首页最新文外的历年文章、Undiscovered Worlds 历年文章、Frozen Fractal 除首页外的系列文章、PCG Wiki/RogueBasin 的二级文章正文均未逐篇抓取（仅目录/摘要），原因：本报告以“清单直接条目 + 最高价值二级文”为抓取范围（27 篇证据卡已覆盖 15 篇 Top 外部文章）。
- **`resources.json` 条目 187/188/193 的 YouTube 页面与字幕**：未抓取（无法确认演讲内容是否涉及 Metadata-driven RAWs/Story Sifting），列为未验证项（`APPENDIX.md` G 节第 8 条）。
- **其他 `repos/<其他id>` 目录与 `web_refs/`**：按任务纪律不读取。
