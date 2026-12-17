# 42 条链接全量核验表（2026-12-17，curl，Git Bash，直连可通；`extremelearning.com.au` 走 Wayback）

说明：
- “行”为 `repos/37-procgen-links/README.md` 行号；“序号”为本表编号。
- 抓取命令与原始响应保存在 `reports/37-procgen-links/tools/check_one.sh`、`external/_status.tsv`；原始 HTML 在 `external/_raw/`，正文抽取在 `external/_extracted/`；文章卡在 `external/NN-*.md`。
- 所有 URL 均为 README 原文，未改动。

| 序号 | README 行 | URL（README 原文） | 归类 | HTTP 结果 | 正文/备注 | 卡片 |
|---|---|---|---|---|---|---|
| 1 | 6 | https://github.com/ArdorDeosis/procgenspace/blob/main/public/resources.json | 链接集合 | 200（GitHub blob，951724 B）；raw JSON 另抓 200，63979 B | JSON 共 308 条；见统计卡 | `external/25-procgenspace-resources-json.md` |
| 2 | 7 | http://pcg.wikidot.com/ | 链接集合/维基 | 200（35844 B，抽取 5724 字符） | PCG Wiki 首页：定义、游戏目录、栏目入口 | `external/26-directory-site-cards.md` |
| 3 | 8 | https://wiki.nikiv.dev/computer-graphics/procedural-generation | 链接集合/维基 | **402**（重定向到 https://nikiv.dev/wiki，正文 “Payment required / DEPLOYMENT_DISABLED”） | 站点已下线/迁移，不可读 | — |
| 4 | 9 | https://pinboard.in/u:amitp/t:gamedev/ | 链接集合（Amit Patel 书签） | 200，但为验证码页（4113 B，“Access to this page requires this annoying captcha…”） | 内容不可读 | `external/24-redblobgames-home-amit-patel.md` |
| 5 | 10 | https://roguebasin.com/index.php/Articles | 链接集合/维基 | 200（52987 B，抽取 9222 字符） | Roguelike 文章总目录（Map/AI/FOV/Time/Extensibility） | `external/26-directory-site-cards.md` |
| 6 | 14 | https://nickmcd.me/ | 从业者博客 | 200（28891 B），正文 JS 动态加载，抽取仅 25 字符 | 仅得站名；需浏览器 | `external/26-directory-site-cards.md` |
| 7 | 15 | https://heredragonsabound.blogspot.com/ | 从业者博客 | 200（190352 B，抽取 3825 字符） | 首页最新文：保守式 vs 创造式生成器 | `external/14-heredragonsabound-home.md` |
| 8 | 16 | https://forhinhexes.blogspot.com/ | 从业者博客 | 200（137052 B，抽取 6392 字符）；二级文 2 篇 200 | 首页最新文非主题；二级《Tectonics: a Primer》《Rain, Rain, Go Away》已抓 | `external/13-forhinhexes-tectonics-rain.md` |
| 9 | 17 | https://undiscoveredworlds.blogspot.com/ | 从业者博客 | 200（105642 B，抽取 3165 字符） | 首页最新文：12 个月河流流量追踪 | `external/21-undiscoveredworlds-river-flow.md` |
| 10 | 18 | https://mewo2.com/ | 从业者博客 | 200（1622 B，抽取 457 字符） | 站点已变为个人主页；`/notes/terrain/` 实测 404 | `external/26-directory-site-cards.md` |
| 11 | 19 | https://www.redblobgames.com/ | 从业者博客 | 200（45337 B，抽取 5695 字符） | Amit Patel / Red Blob 首页与教学理念 | `external/24-redblobgames-home-amit-patel.md` |
| 12 | 20 | https://donjon.bin.sh/ | 从业者博客/工具 | 200（61942 B，抽取 12810 字符） | RPG 随机生成器工具集首页 | `external/26-directory-site-cards.md` |
| 13 | 21 | https://azgaar.wordpress.com/ | 从业者博客 | 200（121658 B），首页抽取 385 字符；二级文 200（抽取 12970 字符） | 首页为文章摘要页；二级《Biomes generation and rendering》已抓 | `external/12-azgaar-biomes.md` |
| 14 | 22 | https://www.boristhebrave.com/ | 从业者博客 | 200（88325 B，抽取 2776 字符）；二级文 2 篇 200 | 首页最新文非生成主题；二级 Fractal Jittered Voronoi / NetHack 地牢已抓 | `external/15-boristhebrave-fractal-jittered-voronoi.md` |
| 15 | 23 | https://frozenfractal.com/blog/ | 从业者博客 | 200（20145 B，抽取 515 字符） | 首页最新：Around The World Part 26: Biomes | `external/26-directory-site-cards.md` |
| 16 | 24 | https://jobtalle.com/ | 从业者博客 | 200（18118 B，抽取 4754 字符） | 文章列表：水力侵蚀、立方噪声、生态系统、群集等 | `external/26-directory-site-cards.md` |
| 17 | 29 | https://github.com/Zematus/Worlds | 程序化历史 | 200（245813 B，抽取 3215 字符） | Worlds README：高度图导入、编辑器快捷键、速度档位 | `external/16-worldhistorysim-worlds.md` |
| 18 | 29 | https://drtardigrade.itch.io/worldhistorysim | 程序化历史 | 200（35547 B，抽取 5354 字符） | itch 页：特性列表、Mod 支持、Status=On hold | `external/16-worldhistorysim-worlds.md` |
| 19 | 30 | https://acko.net/blog/making-worlds-introduction/ | 世界生成（渲染系列） | 200（8106 B，抽取 1622 字符） | 系列开篇，Ogre/C++/实时星球目标 | `external/08-acko-making-worlds-intro.md` |
| 20 | 31 | https://demiansky.itch.io/songs-of-the-eons | 程序化历史 | 200（39212 B，抽取 6819 字符） | SotE 0.2：板块/气候/水文/土壤/植被/雪；In development；已停更声明 | `external/17-songs-of-the-eons.md` |
| 21 | 33 | https://github.com/ShiJbey/neighborly | 社会模拟 | 200（302706 B，抽取 6949 字符） | neighborly：ECS、低精度社会模拟、插件、caveats；已归档（2026-04-07） | `external/18-neighborly.md` |
| 22 | 34 | https://github.com/Kontari/Village/ | 社会模拟 | 200（206747 B，抽取 974 字符） | Village Simulator：OCEAN 人格、关系、受 DF 历史生成启发 | `external/19-village.md` |
| 23 | 35 | https://github.com/joonspk-research/generative_agents | 社会模拟（LLM） | 200（293681 B，抽取 11153 字符） | Generative Agents README：双服务器、10 秒/步、存档/分叉/回放 | `external/20-generative-agents.md` |
| 24 | 37 | https://extremelearning.com.au/how-to-evenly-distribute-points-on-a-sphere-more-effectively-than-the-canonical-fibonacci-lattice/ | 球面几何（Fibonacci Sphere） | 直连 **TLS 失败**（curl exit 35）；Wayback 快照 200（101077 B，抽取 20544 字符） | 斐波那契格点公式、ε 阶梯表、δ* 3.09→3.35 | `external/05-extremelearning-fibonacci-sphere.md` |
| 25 | 38 | https://www.redblobgames.com/x/1842-delaunay-voronoi-sphere/ | 球面几何（Fibonacci Sphere） | 200（37854 B，抽取 8166 字符） | 立体投影做球面 Delaunay；质心替代外心 | `external/02-redblob-delaunay-voronoi-sphere.md` |
| 26 | 39 | https://www.redblobgames.com/x/1843-planet-generation/ | 球面几何（Fibonacci Sphere） | 200（53725 B，抽取 12543 字符） | 板块随机填充、阈值 -0.75、群系/河流 | `external/01-redblob-planet-generation.md` |
| 27 | 41 | https://www.redblobgames.com/x/1938-square-tiling-of-sphere/ | 球面几何（Square tiled planet） | 200（39514 B，抽取 11762 字符） | 柏拉图立体对比、立方体↔球面、跨面坐标 | `external/03-redblob-square-tiling-sphere.md` |
| 28 | 42 | https://www.redblobgames.com/x/1939-planetary-dungeon/ | 球面几何（Square tiled planet） | 200（50476 B，抽取 15492 字符） | tile id 编码、房间/门解耦、跨面回卷、罗盘 | `external/04-redblob-planetary-dungeon.md` |
| 29 | 43 | https://catlikecoding.com/unity/tutorials/procedural-meshes/cube-sphere/ | 球面几何（Square tiled planet） | 200（41471 B，抽取 23842 字符） | Unity CubeSphere：Side 结构、替代映射公式、失真不可避免 | `external/06-catlikecoding-cube-sphere.md` |
| 30 | 44 | https://acko.net/blog/making-worlds-1-of-spheres-and-cubes/ | 球面几何（Square tiled planet） | 200（15909 B，抽取 7706 字符） | quadcube 选型、chunked LOD 四叉树、chunk 数据独立 | `external/07-acko-making-worlds-1.md` |
| 31 | 45 | https://github.com/smcameron/gaseous-giganticus | 世界生成工具 | 200（292339 B，抽取 4073 字符） | 气态巨行星 cubemap 生成；加流体未必提升观感 | `external/22-gaseous-giganticus.md` |
| 32 | 46 | https://www.andrewwillmott.com/tech-notes | 世界生成工具/技术 | 200（13107 B，抽取 9445 字符） | Spore cube map 参数化与 Jacobian；高度图阴影单遍线性扫描 | `external/09-willmott-tech-notes.md` |
| 33 | 47 | https://github.com/vraid/earthgen-old | 世界生成工具 | 200（227406 B，抽取 1504 字符） | 21872/196832 瓦片二十面体球；风/湿度/干旱度/季节 | `external/23-earthgen-old.md` |
| 34 | 48 | https://web.archive.org/web/20190830102238/http://experilous.com/1/blog | 世界生成（博客快照） | 200（74961 B，抽取 2747 字符） | 快照为停更公告，非星球生成正文 | `external/26-directory-site-cards.md` |
| 35 | 49 | https://www.patrickcelentano.com/blog/planet-sim-part-1 | 世界生成（GPU） | 200（重定向到 patrickcelentano.com；20433 B，抽取 6033 字符） | Voronoi→cubemap compute shader→SPH；“计算便宜、内存昂贵” | `external/10-patrickcelentano-planet-sim-1.md` |
| 36 | 50 | https://davidar.io/post/sim-glsl | 世界生成（GPU/GLSL） | 200（18648 B，抽取 11721 字符） | 全套公式：陨击、板块、侵蚀、气候、Lotka–Volterra | `external/11-davidar-sim-glsl.md` |
| 37 | 51 | https://www.shadertoy.com/view/XttcWn | GPU 着色器演示 | **403**（11 B，Cloudflare 拦截 curl） | 未能取得正文/GLSL | — |
| 38 | 52 | https://www.shadertoy.com/view/XtffW8（Tectonics） | GPU 着色器演示 | **403** | 同上 | — |
| 39 | 53 | https://www.shadertoy.com/view/XsGBDt（Protoplanet） | GPU 着色器演示 | **403** | 同上 | — |
| 40 | 54 | https://www.shadertoy.com/view/XsVBRm（Hydraulic Erosion） | GPU 着色器演示 | **403** | 同上 | — |
| 41 | 55 | https://www.shadertoy.com/view/MdGBWG（Global Wind circulation） | GPU 着色器演示 | **403** | 同上 | — |
| 42 | 56 | https://www.shadertoy.com/view/NtjSzd（Erosion on a Sphere） | GPU 着色器演示 | **403** | 同上 | — |

## 汇总
- README 共 **56 行**（含 5 个空行/标题行），**42 个 URL**；其中 1 行（`README.md:29`）含 2 个 URL（已分别抓取为 `29a`/`29b`）。
- 直连结果：**HTTP 200 = 34**（其中 `README.md:9` 验证码页、`README.md:14` JS 动态页、`README.md:18` 站点已改名，正文不可用/与主题无关）；**HTTP 402 = 1**（`README.md:8`，重定向到 nikiv.dev/wiki 并返回 Payment required）；**TLS 失败改走 Wayback 成功 = 1**（`README.md:37`）；**HTTP 403 = 6**（`README.md:51-56` Shadertoy，Cloudflare 拦截 curl）。按“URL 可达（HTTP 200 或 Wayback 快照 200）”计为 **35/42**；按“可抽取到与条目主题相关的正文”计为 **32/42**（扣除验证码、JS、改名/主题不符的 3 条）。
- 额外抓取（非 README 直接 URL，均由 README 条目的页面内链接发现）：azgaar 二级文 1 篇、forhinhexes 二级文 2 篇、boristhebrave 二级文 2 篇、mewo2 `/notes/terrain/`（404 探测）、raw resources.json、Wayback 版 extremelearning。
