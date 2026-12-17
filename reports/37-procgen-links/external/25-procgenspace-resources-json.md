# 外部资料卡 25：Procgenspace `resources.json` 结构分析（`README.md:6`）

- 对应仓库条目：`README.md:6`（Link Collections / Wikis 下第 1 条：`https://github.com/ArdorDeosis/procgenspace/blob/main/public/resources.json`）
- 抓取状态：GitHub blob 页 HTTP 200（951724 字节，`external/_extracted/6.md`）；同时抓取 raw 文件 `https://raw.githubusercontent.com/ArdorDeosis/procgenspace/main/public/resources.json` HTTP 200，63979 字节，存 `external/_raw/resources.json`（本卡统计基于 raw 文件，非仓库 README 本身）
- 性质：机器可读的程序化生成资源清单（JSON 数组），是“链接清单”这套做法的更结构化对照组
- 对应自研支柱：数据驱动/知识库、检索地图

## 统计（用 `tools/` 下的一次性分析命令得出，可由 `external/_raw/resources.json` 复现）
1. **条目数**：308 条。
2. **字段**：每条均有 `title`、`url`；285 条有 `medium`，282 条有 `tags`，44 条有 `game`，24 条有 `pdf`；**0 条有 description**（无摘要字段）。
3. **medium 分布**：Article 135、Talk 54、Video 50、Paper 31、（缺失）23、talk 12（大小写不一致）、Book 2、Resource 1。
4. **tags**：共 433 次标签、41 个不同标签；Top 为 Terrain 45、Houdini 28、Dungeon 27、Noise 24、Buildings 23、Workmode 20、Map 19、Erosion 18、Levels 16、Cities 16、Curves 13、Voronoi 12、Wave Function Collapse 12、Grammars 12、Texture 11、Maze 11、Narrative 11、Graph 9、Floor Plans 8、Cellular Automata 7、Modular 7、Animation 6、Plants 6、Point Sampling 6、Text 6、Puzzle 5、Delaunay Triangulation 5、Biomes 5、Caves 4、Simulation 4、Midpoint Displacement 4、Tiles 4、Boids 4、RNG 4、Design Aspects & Analysis 4、Music 4、Interpolation 4、Subdivision 3、Roads 3、Evolutionary Algoritms 2（原文拼写如此）、Voronoi 等。
5. **来源域名 Top**：youtube.com 101、youtu.be 14、en.wikipedia.org 12、github.com 9、gamedeveloper.com 7、iquilezles.org 6、80.lv 6、reddit.com 5、entropicparticles.com 5、redblobgames.com 5、procjam.com 5、artstation.com 4、nickmcd.me 4、researchgate.net 4、decarpentier.nl 4；其余如 roguebasin.com 3、azgaar.wordpress.com 3、boristhebrave.com 2 等。
6. **与 Dwarf Fortress 相关条目**（全文大小写不敏感搜索 “dwarf” 命中 5 处字符串，对应 3 条）：
   - index 187：`Dwarf Fortress, Moon Hunters, and Practices in Procedural Generation - Part 1`（YouTube `v8zwPdPvN10`，medium Talk，tags Levels/Map，game Moon Hunters）；
   - index 188：同名 Part 2（`youtu.be/v8zwPdPvN10?t=9m20s`，tags Narrative，game Dwarf Fortress）；
   - index 193：`Dwarf Fortress`（YouTube `yDPb0jqRr3o`，medium Talk，tags Simulation/Narrative，game Dwarf Fortress）。
   - 注意：**未出现** “Tarn Adams”、“Story Sifting”、“Metadata”、“RAW” 等条目/标签（对 raw JSON 与仓库 README 的 grep 均无命中，见 `external/27-dwarf-fortress-tarn-adams-in-repo.md`）。

## 可迁移结论
- 这是“链接清单应长什么样”的证据：可机读（JSON）、有类型（medium）、有主题标签（tags），但**无摘要/无日期/无校验状态**；自研内部知识库应至少再加 `description`、`checked_at`、`status_code`、`read_priority` 四个字段。
- 308 条中 YouTube/视频占约一半（101+14+50+54 Talk），论文仅 31 条；说明“程序化生成”网络资源以视频/演讲为主，检索时需区分“可深读”与“可速览”。

## 原文摘录
> 例：`{"title": "Generation and Evaluation of Diverse Buildings", "url": "http://anja-haumann.de/...", "pdf": true, "medium": "Paper", "tags": ["Buildings", "Floor Plans"]}`（`external/_raw/resources.json:2-9`）

## 局限
统计由本报告执行的一次性 Python 脚本完成（未纳入仓库，命令可在 `tools/` 复现）；`tags` 有大小写/拼写不一致；`resources.json` 属于 ArdorDeosis/procgenspace 仓库，不在本次调研的只读源码目录内，只是作为 README 链接目标抓取。
